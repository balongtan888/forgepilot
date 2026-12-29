//! OpenWrt 路由器适配器（官方镜像 + sysupgrade，带配置备份、SHA-256 校验、人工确认）。

use crate::core::adapter::{default_compatibility_check, match_evidence, BaseAdapter};
use crate::core::audit::AuditLog;
use crate::core::consent::ConsentGuard;
use crate::core::errors::{AdapterError, Result};
use crate::core::models::*;
use crate::core::profile::{load_profile, Profile};
use serde_json::Value;
use std::collections::HashMap;

/// SSH 命令执行器（生产环境对接 russh/ssh2，测试与示例注入假实现）。
pub type CommandTransport = Box<dyn Fn(&str) -> Result<String>>;

/// 解析 /etc/openwrt_release（DISTRIB_ID='OpenWrt' 这样的 KEY='VALUE' 行）。
pub fn parse_openwrt_release(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        if k.is_empty() || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let v = v.trim().trim_matches('\'').trim_matches('"').to_string();
        out.insert(k.to_string(), v);
    }
    out
}

/// 从 `cat /tmp/sysinfo/model` 提取型号（去空行）。
pub fn parse_sysinfo_model(text: &str) -> String {
    text.lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}

pub struct OpenWrtRouterAdapter {
    profile: Option<Profile>,
    audit: AuditLog,
    transport: Option<CommandTransport>,
}

impl OpenWrtRouterAdapter {
    pub fn new() -> Self {
        Self {
            profile: load_profile("openwrt-generic"),
            audit: AuditLog::from_env(),
            transport: None,
        }
    }

    pub fn with_transport(mut self, transport: impl Fn(&str) -> Result<String> + 'static) -> Self {
        self.transport = Some(Box::new(transport));
        self
    }

    fn run(&self, cmd: &str) -> Result<String> {
        match &self.transport {
            Some(t) => t(cmd),
            None => Err(AdapterError::ConnectionFailed(
                "未提供 SSH transport；请使用 OpenWrtRouterAdapter::with_transport 注入，或先做 dry-run 计划".to_string(),
            )),
        }
    }
}

impl Default for OpenWrtRouterAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseAdapter for OpenWrtRouterAdapter {
    fn name(&self) -> &str {
        "openwrt-router"
    }

    fn vendor(&self) -> &str {
        "openwrt"
    }

    fn family(&self) -> &str {
        "router"
    }

    fn profile_id(&self) -> &str {
        "openwrt-generic"
    }

    fn profile(&self) -> Option<&Profile> {
        self.profile.as_ref()
    }

    fn audit(&self) -> &AuditLog {
        &self.audit
    }

    fn summary(&self) -> &str {
        "OpenWrt 路由器：识别 / 兼容性检查 / firmware.upgrade 计划与 sysupgrade 执行"
    }

    fn identify(&self, ctx: &DeviceContext) -> Result<DeviceIdentity> {
        let observed = ctx.observed();
        let signals = ctx.signals();
        if observed.is_none() && signals.is_none() {
            return Err(AdapterError::ConnectionFailed(
                "identify 需要 ctx.extra['observed'] 或 ctx.extra['signals']".to_string(),
            ));
        }

        let mut parsed: HashMap<String, String> = HashMap::new();
        if let Some(o) = observed {
            if let Some(rel) = o.get("openwrt_release") {
                if let Some(s) = rel.as_str() {
                    parsed = parse_openwrt_release(s);
                } else if let Some(obj) = rel.as_object() {
                    for (k, v) in obj {
                        if let Some(s) = v.as_str() {
                            parsed.insert(k.clone(), s.to_string());
                        }
                    }
                }
            }
        }

        let obs_str = |k: &str| -> Option<String> {
            observed
                .and_then(|o| o.get(k))
                .and_then(Value::as_str)
                .map(String::from)
        };

        let mut model = obs_str("model").unwrap_or_default();
        if model.is_empty() {
            model = obs_str("sysinfo_model")
                .map(|s| parse_sysinfo_model(&s))
                .unwrap_or_default();
        }
        if model.is_empty() {
            model = "unknown".to_string();
        }

        let mut version = obs_str("firmware_version").unwrap_or_default();
        if version.is_empty() {
            if let Some(r) = parsed.get("DISTRIB_RELEASE") {
                let rev = parsed
                    .get("DISTRIB_REVISION")
                    .or_else(|| parsed.get("DISTRIB_DESCRIPTION"))
                    .cloned()
                    .unwrap_or_default();
                version = if rev.is_empty() {
                    r.clone()
                } else {
                    format!("{r} ({rev})")
                };
            }
        }

        let mut evidence = match (&self.profile, signals) {
            (Some(p), Some(sig)) => match_evidence(p, sig),
            _ => vec![],
        };
        if let Some(id) = parsed.get("DISTRIB_ID") {
            evidence.push(format!("openwrt_release:DISTRIB_ID={id}"));
        }

        Ok(DeviceIdentity {
            vendor: obs_str("vendor").unwrap_or_else(|| "openwrt".to_string()),
            model,
            hardware_version: obs_str("hardware_version"),
            firmware_version: if version.is_empty() {
                None
            } else {
                Some(version)
            },
            serial: obs_str("serial"),
            evidence,
        })
    }

    fn compatibility_check(
        &self,
        identity: &DeviceIdentity,
        target_version: Option<&str>,
    ) -> CompatibilityResult {
        let mut res = default_compatibility_check(self.profile(), identity, target_version);
        if identity.vendor != "openwrt" {
            res.reasons.push(format!(
                "厂商 {:?} 不是 openwrt，拒绝走 OpenWrt 官方镜像流程",
                identity.vendor
            ));
            res.ok = false;
        }
        res
    }

    fn plan(&self, operation: &str, ctx: &DeviceContext) -> Result<Plan> {
        let fw = self.firmware_info(ctx);
        let steps = match operation {
            "firmware.upgrade" => vec![
                PlanStep::new("preflight", "只读探测：/etc/openwrt_release、/tmp/sysinfo/model、剩余空间与内核版本")
                    .risk(RiskLevel::L0Read),
                PlanStep::new("backup_config", "sysupgrade -b /tmp/backup-<ts>.tar.gz 备份当前配置并下载到操作端")
                    .risk(RiskLevel::L0Read)
                    .tool("ssh"),
                PlanStep::new(
                    "verify_image_sha256",
                    "校验官方镜像 SHA-256 与 openwrt.org 公布值/Authenticode 签名一致，不通过立即中止",
                )
                .risk(RiskLevel::L0Read),
                PlanStep::new("upload_image", "通过 SSH/SCP 上传官方 sysupgrade 镜像到 /tmp")
                    .risk(RiskLevel::L2Input)
                    .tool("ssh"),
                PlanStep::new(
                    "sysupgrade",
                    "执行 sysupgrade -v /tmp/<image>.bin（默认保留配置；如有不兼容提示则改用 -n 并人工确认）",
                )
                .risk(RiskLevel::L3Commit)
                .confirm()
                .tool("ssh"),
                PlanStep::new("wait_reboot", "等待设备重启并重新连上 SSH（超时 5 分钟，失败即停止并报告）")
                    .risk(RiskLevel::L0Read),
                PlanStep::new("verify_version", "读取 /etc/openwrt_release 确认 DISTRIB_RELEASE 与目标版本一致")
                    .risk(RiskLevel::L0Read),
            ],
            "config.backup" => vec![
                PlanStep::new("preflight", "只读探测：确认 OpenWrt 版本与 SSH 可用").risk(RiskLevel::L0Read),
                PlanStep::new("backup_config", "sysupgrade -b /tmp/backup-<ts>.tar.gz 备份并下载到操作端")
                    .risk(RiskLevel::L0Read)
                    .tool("ssh"),
            ],
            "status.read" => vec![
                PlanStep::new("preflight", "只读：读取 /etc/openwrt_release 与 /tmp/sysinfo/model").risk(RiskLevel::L0Read),
            ],
            other => {
                return Err(AdapterError::UnsupportedCapability(format!(
                    "openwrt-router 不支持操作 {other:?}"
                )))
            }
        };
        let mut notes = vec![
            "写操作必须先通过 ConsentGuard.authorize 与人工确认".to_string(),
            "目标固件必须来自 downloads.openwrt.org 官方或自建 ImageBuilder（校验 SHA-256）"
                .to_string(),
        ];
        if let Some(v) = fw.current_version.as_deref() {
            notes.push(format!("当前版本: {v}"));
        }
        if let Some(v) = fw.target_version.as_deref() {
            notes.push(format!("目标版本: {v}"));
        }
        if let Some(s) = fw.sha256.as_deref() {
            notes.push(format!("目标镜像 sha256: {s}"));
        }
        Ok(Plan::new(self.name(), operation, &ctx.host, steps, ctx.dry_run).with_notes(notes))
    }

    fn execute(&self, plan: &Plan, _ctx: &DeviceContext) -> Result<ActionResult> {
        match plan.operation.as_str() {
            "firmware.upgrade" => {
                let backup = self.run("sysupgrade -b /tmp/backup.tar.gz")?;
                let upgrade = self.run("sysupgrade -v /tmp/firmware.bin")?;
                Ok(ActionResult {
                    ok: true,
                    detail: "已备份配置并提交 sysupgrade".to_string(),
                    data: serde_json::json!({"backup": backup.trim(), "sysupgrade": upgrade.trim()}),
                    verified: None,
                })
            }
            "config.backup" => {
                let backup = self.run("sysupgrade -b /tmp/backup.tar.gz")?;
                Ok(ActionResult {
                    ok: true,
                    detail: "配置备份完成".to_string(),
                    data: serde_json::json!({"backup": backup.trim()}),
                    verified: None,
                })
            }
            "reboot" => {
                let out = self.run("reboot")?;
                Ok(ActionResult {
                    ok: true,
                    detail: "已下发 reboot".to_string(),
                    data: serde_json::json!({"output": out.trim()}),
                    verified: None,
                })
            }
            other => Err(AdapterError::UnsupportedCapability(format!(
                "openwrt-router 不支持执行操作 {other:?}"
            ))),
        }
    }

    fn verify(&self, _plan: &Plan, ctx: &DeviceContext) -> Result<ActionResult> {
        if self.transport.is_some() {
            let out = self.run("cat /etc/openwrt_release")?;
            let release = parse_openwrt_release(&out);
            let Some(version) = release.get("DISTRIB_RELEASE") else {
                return Err(AdapterError::VerificationFailed(
                    "读不到 DISTRIB_RELEASE，设备可能尚未正常启动".to_string(),
                ));
            };
            if let Some(target) = self.firmware_info(ctx).target_version {
                let target = target.trim();
                if !target.is_empty() && target != version.trim() {
                    return Err(AdapterError::VerificationFailed(format!(
                        "固件版本不匹配：目标 {target}，设备实际为 {version}"
                    )));
                }
            }
            let detail = format!(
                "OpenWrt {} ({})",
                version,
                release.get("DISTRIB_REVISION").cloned().unwrap_or_default()
            );
            return Ok(ActionResult {
                ok: true,
                detail,
                data: serde_json::to_value(&release).unwrap_or(Value::Null),
                verified: Some(true),
            });
        }
        let identity = self.identify(ctx)?;
        let ok = !identity.model.is_empty() && identity.model != "unknown";
        Ok(ActionResult {
            ok,
            detail: format!(
                "verify: model={} firmware={:?}",
                identity.model, identity.firmware_version
            ),
            data: serde_json::to_value(&identity).unwrap_or(Value::Null),
            verified: Some(ok),
        })
    }

    fn rollback(
        &self,
        plan: &Plan,
        ctx: &DeviceContext,
        guard: &ConsentGuard,
    ) -> Result<ActionResult> {
        guard.authorize(
            self.name(),
            &format!("{}.rollback", plan.operation),
            Some(plan),
        )?;
        guard.request_confirmation(&format!(
            "[openwrt-router] 回滚 {} @ {}：需要人工上传备份或进入 failsafe 模式",
            plan.operation, ctx.host
        ))?;
        Ok(ActionResult {
            ok: false,
            detail: "OpenWrt 无自动回滚：请用备份配置 + failsafe 模式人工恢复".to_string(),
            ..Default::default()
        })
    }
}
