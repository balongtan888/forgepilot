//! JSONL 审计日志。所有写入与关键读操作都记录一条。

use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const SENSITIVE_KEYS: &[&str] = &["password", "passwd", "secret", "token", "key"];

pub fn is_sensitive_key(key: &str) -> bool {
    // ASCII case-insensitive substring matching without allocating a lowercase
    // copy of every key (redaction walks every field of every audit record).
    let bytes = key.as_bytes();
    SENSITIVE_KEYS.iter().any(|needle| {
        let needle = needle.as_bytes();
        bytes.len() >= needle.len()
            && bytes
                .windows(needle.len())
                .any(|w| w.iter().zip(needle).all(|(a, b)| a.eq_ignore_ascii_case(b)))
    })
}

/// 把敏感字段替换成 ***（递归处理 object / array）。
pub fn redact(v: &Value) -> Value {
    let mut out = v.clone();
    redact_in_place(&mut out);
    out
}

fn redact_in_place(v: &mut Value) {
    match v {
        Value::Object(map) => {
            for (k, val) in map.iter_mut() {
                if is_sensitive_key(k) {
                    *val = Value::String("***".to_string());
                } else {
                    redact_in_place(val);
                }
            }
        }
        Value::Array(arr) => {
            for val in arr {
                redact_in_place(val);
            }
        }
        _ => {}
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
                return Self {
                    path: PathBuf::from(p),
                    disabled: true,
                };
            }
            return Self {
                path: PathBuf::from(p),
                disabled: false,
            };
        }
        Self {
            path: crate::repo_root().join("var/audit/audit.jsonl"),
            disabled: false,
        }
    }

    pub fn with_path(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            disabled: false,
        }
    }

    /// 追加一条记录，返回写入的 JSON 值。
    pub fn log(&self, event: &str, fields: Value) -> Value {
        let mut obj = Map::new();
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
        // Reserved metadata is written last so caller-supplied fields cannot
        // spoof the audit timestamp or event name.
        obj.insert("ts".to_string(), Value::String(now_iso8601()));
        obj.insert("event".to_string(), Value::String(event.to_string()));
        let rec = Value::Object(obj);
        if !self.disabled {
            if let Some(parent) = self.path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(mut fh) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
            {
                let _ = writeln!(fh, "{}", rec);
            }
        }
        rec
    }

    /// 读取最后 n 条记录。只从文件尾部按块倒读，避免把大日志整份载入内存。
    pub fn tail(&self, n: usize) -> Vec<Value> {
        if self.disabled || n == 0 {
            return vec![];
        }
        let Ok(mut fh) = File::open(&self.path) else {
            return vec![];
        };
        let Ok(len) = fh.metadata().map(|m| m.len()) else {
            return vec![];
        };
        if len == 0 {
            return vec![];
        }
        const CHUNK: u64 = 8192;
        // Collect chunks from the tail and concatenate once. The previous
        // version prepended each chunk into a growing Vec (re-copying the
        // whole tail on every iteration), which was quadratic when tail()
        // spanned many chunks.
        let mut chunks: Vec<Vec<u8>> = Vec::new();
        let mut pos = len;
        let mut total_newlines = 0usize;
        let mut ends_with_newline = false;
        while pos > 0 {
            let take = CHUNK.min(pos);
            pos -= take;
            let mut chunk = vec![0u8; take as usize];
            if fh.seek(SeekFrom::Start(pos)).is_err() || fh.read_exact(&mut chunk).is_err() {
                return vec![];
            }
            if chunks.is_empty() {
                ends_with_newline = chunk.last() == Some(&b'\n');
            }
            total_newlines += chunk.iter().filter(|&&b| b == b'\n').count();
            chunks.push(chunk);
            let effective = if ends_with_newline {
                total_newlines.saturating_sub(1)
            } else {
                total_newlines
            };
            if effective >= n {
                break;
            }
        }
        let total_len: usize = chunks.iter().map(Vec::len).sum();
        let mut buf: Vec<u8> = Vec::with_capacity(total_len);
        for chunk in chunks.iter().rev() {
            buf.extend_from_slice(chunk);
        }
        // If the chunked read stopped before byte 0, the buffer may start in
        // the middle of an older line (and even mid UTF-8 character). Drop
        // that partial line so the oldest requested record is not corrupted.
        if pos > 0 {
            if let Some(nl) = buf.iter().position(|&b| b == b'\n') {
                buf.drain(..=nl);
            }
        }
        let text = String::from_utf8_lossy(&buf);
        let mut lines: Vec<&str> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(n)
            .collect();
        lines.reverse();
        lines
            .into_iter()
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

#[cfg(test)]
mod tail_tests {
    use super::*;

    #[test]
    fn redact_nested_and_ascii_case_keys() {
        let v = serde_json::json!({
            "password": "p",
            "nested": {"API_TOKEN": "t", "ok": [{"Secret": "s", "n": 1}]}
        });
        let r = redact(&v);
        assert_eq!(r["password"], "***");
        assert_eq!(r["nested"]["API_TOKEN"], "***");
        assert_eq!(r["nested"]["ok"][0]["Secret"], "***");
        assert_eq!(r["nested"]["ok"][0]["n"], 1);
    }

    #[test]
    fn is_sensitive_key_matches_ascii_case_variants_without_allocation() {
        assert!(is_sensitive_key("password"));
        assert!(is_sensitive_key("API_TOKEN"));
        assert!(is_sensitive_key("PassWord"));
        assert!(is_sensitive_key("tokenizer"));
        assert!(!is_sensitive_key("monarch"));
        assert!(!is_sensitive_key("pässword"));
        assert!(!is_sensitive_key("ke"));
    }

    #[test]
    fn tail_reads_across_many_chunks_without_losing_records() {
        let path = std::env::temp_dir().join(format!(
            "forgepilot-audit-chunks-{}.jsonl",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        let log = AuditLog::with_path(&path);
        for i in 0..2000 {
            log.log("tick", serde_json::json!({"i": i}));
        }
        let tail = log.tail(1500);
        assert_eq!(tail.len(), 1500);
        assert_eq!(tail[0]["i"], 500);
        assert_eq!(tail[1499]["i"], 1999);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn log_reserved_fields_cannot_spoof_timestamp_or_event() {
        let path = std::env::temp_dir().join(format!(
            "forgepilot-audit-reserved-{}.jsonl",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        let log = AuditLog::with_path(&path);
        let rec = log.log(
            "real.event",
            serde_json::json!({"ts": "1999-01-01T00:00:00Z", "event": "spoofed", "i": 1}),
        );
        assert_eq!(rec["event"], "real.event");
        assert_ne!(rec["ts"], "1999-01-01T00:00:00Z");
        let tail = log.tail(1);
        assert_eq!(tail[0]["event"], "real.event");
        assert_ne!(tail[0]["ts"], "1999-01-01T00:00:00Z");
        assert_eq!(tail[0]["i"], 1);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn tail_reads_last_records_from_large_file() {
        let path =
            std::env::temp_dir().join(format!("forgepilot-audit-{}.jsonl", std::process::id()));
        let _ = fs::remove_file(&path);
        let log = AuditLog::with_path(&path);
        for i in 0..2000 {
            log.log("tick", serde_json::json!({"i": i}));
        }
        let tail = log.tail(7);
        assert_eq!(tail.len(), 7);
        assert_eq!(tail[0]["i"], 1993);
        assert_eq!(tail[6]["i"], 1999);
        assert_eq!(log.tail(0).len(), 0);
        let _ = fs::remove_file(&path);
    }
}
