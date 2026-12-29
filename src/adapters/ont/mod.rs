//! 光猫（ONT）适配框架：华为 / 中兴 / 烽火 / 通用 Web 光猫。
//!
//! 设计原则：
//! - 只读优先（status.read / config.read）；
//! - 固件升级必须走「官方固件 + 校验和 + 人工确认 + 可回滚」流程；
//! - 不实现、不绕过运营商锁网/超级密码/签名校验（见 docs/policies/safety-and-legal.md）。

pub mod tr069_acs;

use crate::core::adapter::{match_evidence, BaseAdapter};
use crate::core::audit::AuditLog;
use crate::core::errors::{AdapterError, Result};
use crate::core::models::*;
use crate::core::profile::{load_profile, Profile};
use serde_json::Value;

pub struct OntAdapter {
    name: String,
    vendor: String,
    profile_id: String,
    profile: Option<Profile>,
    audit: AuditLog,
}

impl OntAdapter {
    pub fn new(name: &str, vendor: &str, profile_id: &str) -> Self {
        Self {
            name: name.to_string(),
            vendor: vendor.to_string(),
            profile_id: profile_id.to_string(),
            profile: load_profile(profile_id),
            audit: AuditLog::from_env(),
        }
    }

    pub fn huawei() -> Self {
        Self::new("huawei-ont", "huawei", "huawei-ont")
    }

    pub fn zte() -> Self {
        Self::new("zte-ont", "zte", "zte-ont")
    }

    pub fn fiberhome() -> Self {
        Self::new("fiberhome-ont", "fiberhome", "fiberhome-ont")
    }

    pub fn generic_web() -> Self {
        Self::new("generic-web-ont", "generic", "generic-ont")
    }

    /// 只读 Web 控制台操作步骤（L0 读取）。
    fn web_console_steps(&self, ctx: &DeviceContext, goal: &str) -> Vec<PlanStep> {
        let console_url = ctx
            .extra
            .get("console_url")
            .and_then(|v| v.as_str())
            .unwrap_or("http://<gateway-ip>/");
        vec![
            PlanStep::new(
                "open_console",
                &format!("浏览器打开光猫管理页：{console_url}（仅访问网关内网地址）"),
            )
            .risk(RiskLevel::L1Navigate)
            .tool("computer_use.browser"),
            PlanStep::new(
                "login",
                "由操作员本人在页面上输入运营商账号登录（凭据不进入自动化脚本，不落盘）",
            )
            .risk(RiskLevel::L2Input)
            .tool("computer_use.desktop"),
            PlanStep::new("navigate", &format!("进入目标页面：{goal}")).risk(RiskLevel::L1Navigate),
            PlanStep::new(
                "read_fields",
                "读取页面上可见的状态字段，记录到 Plan.notes / 审计日志",
            )
            .risk(RiskLevel::L0Read)
            .tool("computer_use.vision"),
            PlanStep::new(
                "close_without_change",
                "只读操作：不改任何配置，直接关闭页面",
            )
            .risk(RiskLevel::L0Read),
        ]
    }

    /// 固件升级步骤（高风险：人工确认 + 官方固件校验）。
    fn web_console_upgrade_steps(&self, ctx: &DeviceContext) -> Vec<PlanStep> {
        let console_url = ctx
            .extra
            .get("console_url")
            .and_then(|v| v.as_str())
            .unwrap_or("http://<gateway-ip>/");
        vec![
            PlanStep::new(
                "open_console",
                &format!("浏览器打开光猫管理页：{console_url}"),
            )
            .risk(RiskLevel::L1Navigate)
            .tool("computer_use.browser"),
            PlanStep::new("login", "操作员本人登录（凭据不进入自动化）").risk(RiskLevel::L2Input),
            PlanStep::new("navigate_firmware_page", "进入「系统管理 → 固件升级」页面")
                .risk(RiskLevel::L1Navigate),
            PlanStep::new(
                "verify_firmware_source",
                "确认固件来自设备厂商官方渠道，且 SHA-256 与官方公布值一致（见 firmware.verify）",
            )
            .risk(RiskLevel::L0Read),
            PlanStep::new(
                "upload_firmware",
                "上传官方固件到升级页（仅官方签名固件；不得使用来路不明的“破解/降级”固件）",
            )
            .risk(RiskLevel::L3Commit)
            .confirm()
            .tool("computer_use.desktop"),
            PlanStep::new("wait_upgrade", "等待升级完成并自动重启（期间不得断电）")
                .risk(RiskLevel::L3Commit),
            PlanStep::new(
                "verify_version",
                "重启后登录管理页读取版本号，确认与目标版本一致",
            )
            .risk(RiskLevel::L0Read),
        ]
    }
}

impl BaseAdapter for OntAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn vendor(&self) -> &str {
        &self.vendor
    }

    fn family(&self) -> &str {
        "ont"
    }

    fn profile_id(&self) -> &str {
        &self.profile_id
    }

    fn profile(&self) -> Option<&Profile> {
        self.profile.as_ref()
    }

    fn audit(&self) -> &AuditLog {
        &self.audit
    }

    fn summary(&self) -> &str {
        "光猫（ONT）Web 控制台适配器：只读状态采集 + 官方固件升级（带人工确认）"
    }

    fn identify(&self, ctx: &DeviceContext) -> Result<DeviceIdentity> {
        let observed = ctx.observed();
        let signals = ctx.signals();
        if observed.is_none() && signals.is_none() {
            return Err(AdapterError::ConnectionFailed(
                "ONT 适配器需要 ctx.extra['observed'] 或 ctx.extra['signals']（页面/接口观测结果）"
                    .to_string(),
            ));
        }

        let evidence = match (&self.profile, signals) {
            (Some(p), Some(sig)) => match_evidence(p, sig),
            _ => vec![],
        };

        let get = |key: &str| -> Option<String> {
            observed
                .and_then(|o| o.get(key))
                .and_then(Value::as_str)
                .map(String::from)
        };

        let evidence = if evidence.is_empty() {
            match observed {
                Some(o) => vec![format!("observed:{o}")],
                None => evidence,
            }
        } else {
            evidence
        };

        Ok(DeviceIdentity {
            vendor: get("vendor").unwrap_or_else(|| self.vendor.clone()),
            model: get("model").unwrap_or_else(|| "unknown".to_string()),
            hardware_version: get("hardware_version"),
            firmware_version: get("firmware_version"),
            serial: get("serial"),
            evidence,
        })
    }

    fn plan(&self, operation: &str, ctx: &DeviceContext) -> Result<Plan> {
        let steps = match operation {
            "status.read" | "config.read" => self.web_console_steps(ctx, "状态/网络信息页"),
            "firmware.upgrade" => {
                if !self
                    .capabilities()
                    .iter()
                    .any(|c| c == capability::FIRMWARE_UPGRADE)
                {
                    return Err(AdapterError::UnsupportedCapability(format!(
                        "{}: 该光猫画像不支持固件升级（仅支持只读状态读取）",
                        self.name
                    )));
                }
                self.web_console_upgrade_steps(ctx)
            }
            other => {
                return Err(AdapterError::UnsupportedCapability(format!(
                    "{} 不支持操作 {:?}",
                    self.name, other
                )))
            }
        };
        Ok(Plan::new(
            &self.name,
            operation,
            &ctx.host,
            steps,
            ctx.dry_run,
        ))
    }
}
