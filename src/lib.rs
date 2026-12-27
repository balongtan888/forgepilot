//! ForgePilot —— 开源 AI 硬件自动化与 Computer Use 技术集成项目（Rust 实现）。
//!
//! 模块布局：
//! - [`core`]：统一契约（模型、错误、授权、审计、设备画像、适配器 trait、注册表）
//! - [`adapters`]：设备适配器（光猫 ONT、OpenWrt 路由器、交换机、通用设备）
//! - [`validate`]：对 integrations / profiles / workflows 的 schema 与一致性校验

pub mod adapters;
pub mod core;
pub mod validate;

/// 仓库根目录（编译期确定 = Cargo.toml 所在目录）。
pub const REPO_ROOT: &str = env!("CARGO_MANIFEST_DIR");

pub fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(REPO_ROOT)
}
