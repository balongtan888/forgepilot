//! 适配器错误层级（对应 docs/hardware/adapter-spec.md 的「错误处理」）。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterError {
    /// 未提供合法授权（ConsentGuard.authorized=false）。
    NotAuthorized(String),
    /// 人工确认被拒绝。
    ConfirmationDenied(String),
    /// 连接失败（SSH/HTTP/串口/SNMP 等）。
    ConnectionFailed(String),
    /// 设备/适配器不支持请求的能力。
    UnsupportedCapability(String),
    /// 兼容性检查未通过。
    CompatibilityError(String),
    /// 执行后验证失败。
    VerificationFailed(String),
    /// 回滚失败，需人工介入。
    RollbackFailed(String),
    Other(String),
}

impl fmt::Display for AdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdapterError::NotAuthorized(m) => write!(f, "NotAuthorized: {m}"),
            AdapterError::ConfirmationDenied(m) => write!(f, "ConfirmationDenied: {m}"),
            AdapterError::ConnectionFailed(m) => write!(f, "ConnectionFailed: {m}"),
            AdapterError::UnsupportedCapability(m) => write!(f, "UnsupportedCapability: {m}"),
            AdapterError::CompatibilityError(m) => write!(f, "CompatibilityError: {m}"),
            AdapterError::VerificationFailed(m) => write!(f, "VerificationFailed: {m}"),
            AdapterError::RollbackFailed(m) => write!(f, "RollbackFailed: {m}"),
            AdapterError::Other(m) => write!(f, "AdapterError: {m}"),
        }
    }
}

impl std::error::Error for AdapterError {}

pub type Result<T> = std::result::Result<T, AdapterError>;
