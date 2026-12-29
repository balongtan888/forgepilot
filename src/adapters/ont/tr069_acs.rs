//! GenieACS（TR-069 ACS，AGPL-3.0，独立进程服务，仅通过 HTTP API 调用）只读客户端。
//!
//! 本客户端只允许 GET 请求；任何写操作（POST/PUT/DELETE、预设任务）都会被拒绝。

use crate::core::errors::{AdapterError, Result};
use serde_json::Value;
use std::io::{Read, Write};

/// transport(method, url) -> (status_code, body_bytes)
pub type Transport = Box<dyn Fn(&str, &str) -> (u16, Vec<u8>)>;

pub struct GenieAcsClient {
    pub base_url: String,
    pub username: Option<String>,
    pub password: Option<String>,
    transport: Option<Transport>,
}

impl GenieAcsClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: format!("{}/", base_url.trim_end_matches('/')),
            username: None,
            password: None,
            transport: None,
        }
    }

    /// 使用自定义 transport（测试/离线示例用）。
    pub fn with_transport(
        base_url: &str,
        transport: impl Fn(&str, &str) -> (u16, Vec<u8>) + 'static,
    ) -> Self {
        let mut c = Self::new(base_url);
        c.transport = Some(Box::new(transport));
        c
    }

    /// 只读请求入口：method 必须是 GET。
    pub fn request(
        &self,
        method: &str,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<Vec<Value>> {
        if method != "GET" {
            return Err(AdapterError::Other(
                "GenieAcsClient 为只读客户端：只允许 GET，拒绝任何写操作".to_string(),
            ));
        }
        let mut url = format!("{}{}", self.base_url, path.trim_start_matches('/'));
        if !params.is_empty() {
            let q: Vec<String> = params
                .iter()
                .map(|(k, v)| format!("{}={}", k, percent_encode(v)))
                .collect();
            url.push('?');
            url.push_str(&q.join("&"));
        }

        let (status, body) = match &self.transport {
            Some(t) => t(method, &url),
            None => http_get(&url, self.username.as_deref(), self.password.as_deref())?,
        };
        if status >= 400 {
            return Err(AdapterError::ConnectionFailed(format!(
                "GenieACS 返回 HTTP {status}: {url}"
            )));
        }
        if body.is_empty() {
            return Ok(vec![]);
        }
        let val: Value = serde_json::from_slice(&body)
            .map_err(|e| AdapterError::Other(format!("GenieACS JSON 解析失败: {e}")))?;
        Ok(match val {
            Value::Array(a) => a,
            other => vec![other],
        })
    }

    pub fn list_devices(&self, limit: usize) -> Result<Vec<Value>> {
        self.request(
            "GET",
            "devices/",
            &[
                ("projection", "_id,Device.DeviceInfo".to_string()),
                ("limit", limit.to_string()),
                ("skip", "0".to_string()),
            ],
        )
    }

    pub fn get_device(&self, device_id: &str) -> Result<Option<Value>> {
        let q = serde_json::json!({"$eq": device_id});
        let query = serde_json::json!({"_id": q}).to_string();
        let list = self.request(
            "GET",
            "devices/",
            &[("query", query), ("limit", "1".to_string())],
        )?;
        Ok(list.into_iter().next())
    }

    /// 把 GenieACS 设备文档压成统一摘要。
    pub fn summarize(device: &Value) -> Value {
        let s = |v: Option<&Value>| v.and_then(Value::as_str).unwrap_or("").to_string();
        let serial = s(device.get("_id"));
        let serial = if serial.is_empty() {
            s(walk_value(
                device,
                &["Device", "DeviceInfo", "SerialNumber"],
            ))
        } else {
            serial
        };
        serde_json::json!({
            "serial": serial,
            "vendor": s(walk_value(device, &["Device", "DeviceInfo", "Manufacturer"])),
            "model": s(walk_value(device, &["Device", "DeviceInfo", "ModelName"])),
            "firmware": s(walk_value(device, &["Device", "DeviceInfo", "SoftwareVersion"])),
            "hardware": s(walk_value(device, &["Device", "DeviceInfo", "HardwareVersion"])),
            "last_inform": s(device.get("_lastInform")),
        })
    }
}

/// 读取 TR-069 参数树中的值：叶子节点可能是 {"_value": x}，也可能是裸值。
pub fn walk_value<'a>(doc: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut cur = doc;
    for key in path {
        cur = cur.get(*key)?;
    }
    if let Some(obj) = cur.as_object() {
        if let Some(v) = obj.get("_value") {
            return Some(v);
        }
    }
    Some(cur)
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// 极简 HTTP/1.0 GET（仅 http:// 内网地址；生产环境建议用 reqwest/ureq 等带 TLS 的客户端）。
fn http_get(url: &str, _user: Option<&str>, _pass: Option<&str>) -> Result<(u16, Vec<u8>)> {
    let rest = url.strip_prefix("http://").ok_or_else(|| {
        AdapterError::ConnectionFailed(
            "GenieACS 仅支持 http:// 内网地址（内置最小客户端）".to_string(),
        )
    })?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let addr = if hostport.contains(':') {
        hostport.to_string()
    } else {
        format!("{hostport}:80")
    };
    let mut stream = std::net::TcpStream::connect(&addr)
        .map_err(|e| AdapterError::ConnectionFailed(format!("连接 {addr} 失败: {e}")))?;
    let req =
        format!("GET {path} HTTP/1.0\r\nHost: {hostport}\r\nAccept: application/json\r\n\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| AdapterError::ConnectionFailed(format!("发送请求失败: {e}")))?;
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| AdapterError::ConnectionFailed(format!("读取响应失败: {e}")))?;
    let pos = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| AdapterError::Other("HTTP 响应格式异常".to_string()))?;
    let head = String::from_utf8_lossy(&buf[..pos]);
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    Ok((status, buf[pos + 4..].to_vec()))
}
