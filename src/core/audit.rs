//! JSONL 审计日志。所有写入与关键读操作都记录一条。

use serde_json::{Map, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const SENSITIVE_KEYS: &[&str] = &["password", "passwd", "secret", "token", "key"];

pub fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_lowercase();
    SENSITIVE_KEYS.iter().any(|s| lower.contains(s))
}

/// 把敏感字段替换成 ***（递归处理 object / array）。
pub fn redact(v: &Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, val) in map {
                if is_sensitive_key(k) {
                    out.insert(k.clone(), Value::String("***".to_string()));
                } else {
                    out.insert(k.clone(), redact(val));
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(redact).collect()),
        other => other.clone(),
    }
}

pub struct AuditLog {
    pub path: PathBuf,
    pub disabled: bool,
}

impl AuditLog {
    /// 环境变量 FORGEPILOT_AUDIT_LOG 可覆盖路径；设为 "off" 可关闭（仅测试用）。
    pub fn from_env() -> Self {
        if let Ok(p) = std::env::var("FORGEPILOT_AUDIT_LOG") {
            if p.eq_ignore_ascii_case("off") {
                return Self { path: PathBuf::from(p), disabled: true };
            }
            return Self { path: PathBuf::from(p), disabled: false };
        }
        Self {
            path: crate::repo_root().join("var/audit/audit.jsonl"),
            disabled: false,
        }
    }

    pub fn with_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), disabled: false }
    }

    /// 追加一条记录，返回写入的 JSON 值。
    pub fn log(&self, event: &str, fields: Value) -> Value {
        let mut obj = Map::new();
        obj.insert("ts".to_string(), Value::String(now_iso8601()));
        obj.insert("event".to_string(), Value::String(event.to_string()));
        match redact(&fields) {
            Value::Object(m) => {
                for (k, v) in m {
                    obj.insert(k, v);
                }
            }
            other => {
                obj.insert("fields".to_string(), other);
            }
        }
        let rec = Value::Object(obj);
        if !self.disabled {
            if let Some(parent) = self.path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(mut fh) = OpenOptions::new().create(true).append(true).open(&self.path) {
                let _ = writeln!(fh, "{}", rec);
            }
        }
        rec
    }

    /// 读取最后 n 条记录。
    pub fn tail(&self, n: usize) -> Vec<Value> {
        if self.disabled {
            return vec![];
        }
        let Ok(text) = fs::read_to_string(&self.path) else {
            return vec![];
        };
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let start = lines.len().saturating_sub(n);
        lines[start..]
            .iter()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect()
    }
}

pub fn now_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_epoch(secs)
}

/// 把 Unix 秒格式化为 UTC ISO8601（YYYY-MM-DDTHH:MM:SSZ）。
pub fn format_epoch(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Howard Hinnant 的 civil_from_days 算法。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
