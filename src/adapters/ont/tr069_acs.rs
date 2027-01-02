//! GenieACS（TR-069 ACS，AGPL-3.0，独立进程服务，仅通过 HTTP API 调用）只读客户端。
//!
//! 本客户端只允许 GET 请求；任何写操作（POST/PUT/DELETE、预设任务）都会被拒绝。

use crate::core::errors::{AdapterError, Result};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

const HTTP_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const HTTP_IO_TIMEOUT: Duration = Duration::from_secs(15);
/// Upper bound for an ACS response body; a single device projection is small,
/// so an endless or hostile HTTP response must not be read into memory without
/// limit.
const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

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
                .map(|(k, v)| format!("{}={}", percent_encode(k), percent_encode(v)))
                .collect();
            url.push('?');
            url.push_str(&q.join("&"));
        }

        let (status, body) = match &self.transport {
            Some(t) => t(method, &url),
            None => http_get(&url, self.username.as_deref(), self.password.as_deref())?,
        };
        if !(200..300).contains(&status) {
            return Err(AdapterError::ConnectionFailed(format!(
                "GenieACS 返回非成功 HTTP {status}: {url}"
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

    /// Look up one device by its TR-069 serial number (DeviceInfo.SerialNumber._value).
    pub fn find_by_serial(&self, serial: &str) -> Result<Option<Value>> {
        let serial = serial.trim();
        if serial.is_empty() {
            return Err(AdapterError::Other("序列号不能为空".to_string()));
        }
        let query = serde_json::json!({
            "Device.DeviceInfo.SerialNumber._value": {"$eq": serial}
        })
        .to_string();
        let list = self.request(
            "GET",
            "devices/",
            &[("query", query), ("limit", "1".to_string())],
        )?;
        Ok(list.into_iter().next())
    }

    /// List devices and return normalized summaries, capping the page size.
    pub fn list_summarized(&self, limit: usize) -> Result<Vec<Value>> {
        let limit = limit.clamp(1, 1000);
        Ok(self.list_devices(limit)?.iter().map(Self::summarize).collect())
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
    if hostport.is_empty()
        || hostport
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
        || path.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0)
    {
        return Err(AdapterError::ConnectionFailed(
            "GenieACS 地址包含非法字符".to_string(),
        ));
    }
    let addr = if hostport.contains(':') {
        hostport.to_string()
    } else {
        format!("{hostport}:80")
    };
    let addrs: Vec<SocketAddr> = addr
        .to_socket_addrs()
        .map_err(|e| AdapterError::ConnectionFailed(format!("解析 {addr} 失败: {e}")))?
        .collect();
    if addrs.is_empty() {
        return Err(AdapterError::ConnectionFailed(format!(
            "解析 {addr} 未得到可用地址"
        )));
    }
    let mut last_err = None;
    let mut stream = None;
    for candidate in addrs {
        match TcpStream::connect_timeout(&candidate, HTTP_CONNECT_TIMEOUT) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => last_err = Some(e),
        }
    }
    let mut stream = stream.ok_or_else(|| {
        AdapterError::ConnectionFailed(format!(
            "连接 {addr} 失败: {}",
            last_err
                .map(|e| e.to_string())
                .unwrap_or_else(|| "未知错误".to_string())
        ))
    })?;
    stream
        .set_read_timeout(Some(HTTP_IO_TIMEOUT))
        .and_then(|_| stream.set_write_timeout(Some(HTTP_IO_TIMEOUT)))
        .map_err(|e| AdapterError::ConnectionFailed(format!("设置 HTTP 超时失败: {e}")))?;
    let req =
        format!("GET {path} HTTP/1.0\r\nHost: {hostport}\r\nAccept: application/json\r\n\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|e| AdapterError::ConnectionFailed(format!("发送请求失败: {e}")))?;
    let mut buf = Vec::new();
    let mut tmp = [0u8; 16 * 1024];
    loop {
        let n = match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                return Err(AdapterError::ConnectionFailed(format!(
                    "读取响应失败: {e}"
                )))
            }
        };
        if buf.len() + n > MAX_RESPONSE_BYTES {
            return Err(AdapterError::Other(format!(
                "GenieACS HTTP 响应超过 {MAX_RESPONSE_BYTES} 字节上限，已中止读取"
            )));
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    let pos = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| AdapterError::Other("HTTP 响应格式异常".to_string()))?;
    let head = String::from_utf8_lossy(&buf[..pos]);
    let status_line = head.lines().next().unwrap_or("");
    let status_token = status_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| AdapterError::Other("HTTP 响应缺少状态码".to_string()))?;
    let status: u16 = status_token
        .parse()
        .ok()
        .filter(|code| (100..=599).contains(code))
        .ok_or_else(|| AdapterError::Other(format!("HTTP 响应状态码非法: {status_token}")))?;
    Ok((status, buf[pos + 4..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn query_keys_and_values_are_percent_encoded() {
        let client = GenieAcsClient::with_transport("http://acs.local:7557", |_, url| {
            assert!(
                url.ends_with("?a%26limit=1&query=%7B%22x%22%3A1%7D"),
                "unexpected url: {url}"
            );
            (200, b"[]".to_vec())
        });
        let rows = client
            .request(
                "GET",
                "devices/",
                &[("a&limit", "1".to_string()), ("query", "{\"x\":1}".to_string())],
            )
            .unwrap();
        assert!(rows.is_empty());
    }

    #[test]
    fn http_get_parses_small_response_and_rejects_oversized_body() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = [0u8; 512];
            let _ = stream.read(&mut req);
            let body = br#"[{"_id":"dev-1"}]"#;
            let head = format!(
                "HTTP/1.0 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(body).unwrap();
        });
        let client = GenieAcsClient::new(&format!("http://{addr}"));
        let devices = client.list_devices(1).unwrap();
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0]["_id"], "dev-1");
        server.join().unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = [0u8; 512];
            let _ = stream.read(&mut req);
            if stream
                .write_all(b"HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n")
                .is_err()
            {
                return;
            }
            let chunk = vec![b' '; 64 * 1024];
            let mut sent = 0usize;
            while sent <= MAX_RESPONSE_BYTES {
                if stream.write_all(&chunk).is_err() {
                    break;
                }
                sent += chunk.len();
            }
        });
        let client = GenieAcsClient::new(&format!("http://{addr}"));
        let err = client.request("GET", "devices/", &[]).unwrap_err();
        assert!(
            err.to_string().contains("字节上限"),
            "expected size-limit error, got {err}"
        );
        server.join().unwrap();
    }

    #[test]
    fn request_rejects_redirects_and_not_modified_instead_of_treating_as_empty_success() {
        for status in [301u16, 302, 304] {
            let client = GenieAcsClient::with_transport("http://acs.local:7557", move |_, _| {
                (status, b"[]".to_vec())
            });
            let err = client.list_devices(1).unwrap_err();
            assert!(
                matches!(err, AdapterError::ConnectionFailed(ref m) if m.contains(&status.to_string())),
                "status {status} must be rejected, got {err:?}"
            );
        }
    }

    #[test]
    fn http_get_rejects_malformed_status_line() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = [0u8; 512];
            let _ = stream.read(&mut req);
            stream.write_all(b"NOTHTTP\r\n\r\n[]").unwrap();
        });
        let client = GenieAcsClient::new(&format!("http://{addr}"));
        let err = client.list_devices(1).unwrap_err();
        assert!(
            matches!(err, AdapterError::Other(ref m) if m.contains("状态码")),
            "malformed status must not default to 0/ok, got {err:?}"
        );
        server.join().unwrap();
    }

    #[test]
    fn find_by_serial_queries_serial_number_and_normalizes_result() {
        let client = GenieAcsClient::with_transport("http://acs.local:7557", |_, url| {
            assert!(url.contains("Device.DeviceInfo.SerialNumber._value"), "{url}");
            assert!(url.contains("serial-123"), "{url}");
            assert!(url.contains("limit=1"), "{url}");
            (
                200,
                br#"[{"_id":"HW-ONT-serial-123","Device":{"DeviceInfo":{"Manufacturer":{"_value":"Huawei"},"ModelName":{"_value":"HG8145X6"},"SoftwareVersion":{"_value":"V5R020"},"HardwareVersion":{"_value":"10"}}}}]"#.to_vec(),
            )
        });
        let found = client.find_by_serial(" serial-123 ").unwrap().expect("device");
        assert_eq!(found["_id"], "HW-ONT-serial-123");
        let summary = GenieAcsClient::summarize(&found);
        assert_eq!(summary["vendor"], "Huawei");
        assert_eq!(summary["model"], "HG8145X6");
        assert!(client.find_by_serial("   ").is_err());
    }

    #[test]
    fn list_summarized_caps_limit_and_maps_each_device() {
        let client = GenieAcsClient::with_transport("http://acs.local:7557", |_, url| {
            assert!(url.contains("limit=1000"), "limit should be capped: {url}");
            (
                200,
                br#"[{"_id":"A","Device":{"DeviceInfo":{"Manufacturer":{"_value":"Acme"},"ModelName":{"_value":"M1"}}}},{"_id":"B","Device":{"DeviceInfo":{"Manufacturer":{"_value":"Acme"},"ModelName":{"_value":"M2"}}}}]"#.to_vec(),
            )
        });
        let rows = client.list_summarized(10_000).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["serial"], "A");
        assert_eq!(rows[1]["model"], "M2");
    }
}
