//! BaseAdapter —— ForgePilot 设备适配器统一契约（Rust trait）。
//!
//! 必须实现（或继承默认实现）的 9 项（见 docs/hardware/adapter-spec.md）：
//! 1 detect  2 identify  3 firmware_info  4 connection_methods
//! 5 capabilities  6 operation_flow  7 compatibility_check
//! 8 错误处理（errors.rs）  9 测试案例（tests/）
//!
//! 生命周期：plan() → ConsentGuard.authorize() → apply() → verify() → health()

use crate::core::audit::AuditLog;
use crate::core::consent::ConsentGuard;
use crate::core::errors::{AdapterError, Result};
use crate::core::models::*;
use crate::core::profile::Profile;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

static REGEX_CACHE: OnceLock<RwLock<HashMap<String, Regex>>> = OnceLock::new();

/// Compiles `(?i)<pattern>` once and reuses it across calls. The cache key is
/// the raw pattern so hot paths do not allocate a prefixed copy on every hit.
fn cached_regex(pattern: &str) -> Option<Regex> {
    let cache = REGEX_CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Ok(guard) = cache.read() {
        if let Some(re) = guard.get(pattern) {
            return Some(re.clone());
        }
    }
    let re = Regex::new(&format!("(?i){pattern}")).ok()?;
    if let Ok(mut guard) = cache.write() {
        if guard.len() < 4096 {
            guard.insert(pattern.to_string(), re.clone());
        }
    }
    Some(re)
}

/// 极简 glob 匹配：支持 `*` 与 `?`。
pub fn glob_match(pattern: &str, text: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if !pattern.contains(['*', '?']) {
        return pattern == text;
    }
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// 按画像 match 规则匹配可观测信号；返回命中的证据列表。
/// 信号键 = type 去掉 `_regex` 后缀：http_title_regex → signals["http_title"]。
pub fn match_evidence(profile: &Profile, signals: &Value) -> Vec<String> {
    let mut hits = Vec::new();
    let Some(map) = signals.as_object() else {
        return hits;
    };
    for rule in &profile.match_rules {
        let key = rule.kind.strip_suffix("_regex").unwrap_or(&rule.kind);
        let Some(text) = map.get(key).and_then(|v| v.as_str()) else {
            continue;
        };
        if text.is_empty() || rule.pattern.is_empty() {
            continue;
        }
        if let Some(re) = cached_regex(&rule.pattern) {
            if re.is_match(text) {
                hits.push(format!("{key}~/{}/", rule.pattern));
            }
        }
    }
    hits
}

/// 通用兼容性检查：型号/版本是否在画像允许范围内。
pub fn default_compatibility_check(
    profile: Option<&Profile>,
    identity: &DeviceIdentity,
    target_version: Option<&str>,
) -> CompatibilityResult {
    let mut reasons = Vec::new();
    let mut warnings = Vec::new();

    let models: &[String] = profile.map(|p| p.models.as_slice()).unwrap_or(&[]);
    let model_allowed = if models.is_empty() {
        true
    } else {
        models.iter().any(|m| glob_match(m, &identity.model))
    };
    if !model_allowed {
        let allowed: Vec<&str> = if models.is_empty() {
            vec!["*"]
        } else {
            models.iter().map(String::as_str).collect()
        };
        reasons.push(format!(
            "型号 {:?} 不在画像允许列表: {:?}",
            identity.model, allowed
        ));
    }

    if let (Some(tv), Some(p)) = (target_version, profile) {
        if !p.firmware.allowed_targets.is_empty()
            && !p.firmware.allowed_targets.iter().any(|a| glob_match(a, tv))
        {
            reasons.push(format!(
                "目标版本 {:?} 不在允许范围: {:?}",
                tv, p.firmware.allowed_targets
            ));
        }
    }

    if let Some(p) = profile {
        if !p.hardware_versions.is_empty() {
            if let Some(hw) = identity.hardware_version.as_deref() {
                if !p.hardware_versions.iter().any(|h| h == hw) {
                    warnings.push(format!(
                        "硬件版本 {hw} 不在画像已验证列表 {:?}，请人工确认",
                        p.hardware_versions
                    ));
                }
            }
        }
    }

    CompatibilityResult {
        ok: reasons.is_empty(),
        reasons,
        warnings,
    }
}

pub trait BaseAdapter {
    fn name(&self) -> &str;
    fn vendor(&self) -> &str;
    fn family(&self) -> &str;

    fn profile_id(&self) -> &str {
        ""
    }

    fn profile(&self) -> Option<&Profile> {
        None
    }

    fn audit(&self) -> &AuditLog;

    fn summary(&self) -> &str {
        ""
    }

    /// 1. 设备识别：基于可观测证据（信号）判断是否为本适配器支持的设备。
    fn detect(&self, ctx: &DeviceContext) -> bool {
        match (self.profile(), ctx.signals()) {
            (Some(p), Some(sig)) => !match_evidence(p, sig).is_empty(),
            _ => false,
        }
    }

    /// 2. 型号识别：返回厂商/型号/硬件版本/固件版本/序列号 + 证据。
    fn identify(&self, ctx: &DeviceContext) -> Result<DeviceIdentity>;

    /// 3. 固件信息：当前版本 + 目标版本（来自 ctx.extra 的已观测数据）。
    fn firmware_info(&self, ctx: &DeviceContext) -> FirmwareInfo {
        let raw = ctx
            .extra
            .get("firmware")
            .or_else(|| ctx.extra.get("observed").and_then(|o| o.get("firmware")));
        raw.and_then(|v| serde_json::from_value::<FirmwareInfo>(v.clone()).ok())
            .unwrap_or_default()
    }

    /// 4. 连接方式：ssh / http / serial / tr069 / tftp / snmp ...
    fn connection_methods(&self) -> Vec<String> {
        self.profile()
            .map(|p| p.connection_methods.clone())
            .unwrap_or_default()
    }

    /// 5. 支持功能枚举。
    fn capabilities(&self) -> Vec<String> {
        self.profile()
            .map(|p| p.capabilities.clone())
            .unwrap_or_default()
    }

    /// 6. 操作流程：某操作对应的步骤名列表。
    fn operation_flow(&self, operation: &str) -> Vec<String> {
        if let Some(p) = self.profile() {
            if let Some(steps) = p.operations.get(operation) {
                return steps.clone();
            }
        }
        vec![
            "observe".into(),
            "identify".into(),
            "plan".into(),
            "confirm".into(),
            "apply".into(),
            "verify".into(),
            "record".into(),
        ]
    }

    /// 7. 兼容性检查：型号/版本是否在画像允许范围内。
    fn compatibility_check(
        &self,
        identity: &DeviceIdentity,
        target_version: Option<&str>,
    ) -> CompatibilityResult {
        default_compatibility_check(self.profile(), identity, target_version)
    }

    /// 生成计划（always dry-run first）。默认不支持。
    fn plan(&self, operation: &str, _ctx: &DeviceContext) -> Result<Plan> {
        Err(AdapterError::UnsupportedCapability(format!(
            "{} 不支持操作 {:?}",
            self.name(),
            operation
        )))
    }

    /// 执行计划：强制授权 → dry-run 短路 → 风险确认 → 子类 execute()。
    fn apply(
        &self,
        plan: &Plan,
        ctx: &DeviceContext,
        guard: &ConsentGuard,
    ) -> Result<ActionResult> {
        guard.authorize(self.name(), &plan.operation, Some(plan))?;

        if plan.dry_run || ctx.dry_run {
            self.audit().log(
                "apply.dry_run",
                serde_json::json!({
                    "adapter": self.name(),
                    "operation": plan.operation,
                    "host": ctx.host,
                    "steps": plan.steps.len(),
                    "operator": guard.operator,
                }),
            );
            return Ok(ActionResult {
                ok: true,
                detail: "dry-run: 未下发任何变更（仅返回计划）".to_string(),
                data: serde_json::json!({"steps": plan.steps.len(), "operation": plan.operation}),
                verified: None,
            });
        }

        if plan.requires_confirmation() {
            let steps = plan.confirmation_steps().join(", ");
            guard.request_confirmation(&format!(
                "[{}] {} @ {} 包含需确认步骤: {}",
                self.name(),
                plan.operation,
                plan.device,
                steps
            ))?;
        }

        let result = self.execute(plan, ctx)?;
        self.audit().log(
            "apply.execute",
            serde_json::json!({
                "adapter": self.name(),
                "operation": plan.operation,
                "host": ctx.host,
                "ok": result.ok,
                "detail": result.detail,
                "operator": guard.operator,
            }),
        );
        Ok(result)
    }

    /// 真正执行写操作的钩子。默认未实现（子类覆盖）。
    fn execute(&self, _plan: &Plan, _ctx: &DeviceContext) -> Result<ActionResult> {
        Err(AdapterError::UnsupportedCapability(format!(
            "{} 尚未实现写操作 execute()（当前只有计划能力）",
            self.name()
        )))
    }

    /// 刷后/改后验证。默认：确认身份与目标一致。
    fn verify(&self, _plan: &Plan, ctx: &DeviceContext) -> Result<ActionResult> {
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

    /// 回滚（若画像声明支持）。
    fn rollback(
        &self,
        plan: &Plan,
        _ctx: &DeviceContext,
        guard: &ConsentGuard,
    ) -> Result<ActionResult> {
        guard.authorize(
            self.name(),
            &format!("{}.rollback", plan.operation),
            Some(plan),
        )?;
        let supported = self
            .profile()
            .map(|p| p.rollback_supported)
            .unwrap_or(false);
        if !supported {
            return Ok(ActionResult {
                ok: false,
                detail: "该设备画像未声明支持自动回滚".to_string(),
                ..Default::default()
            });
        }
        Err(AdapterError::UnsupportedCapability(format!(
            "{} 未实现 _rollback()",
            self.name()
        )))
    }

    /// 状态检测（只读）。
    fn health(&self, ctx: &DeviceContext) -> Result<HealthStatus> {
        let identity = self.identify(ctx)?;
        let mut checks = std::collections::BTreeMap::new();
        checks.insert("identified".to_string(), !identity.model.is_empty());
        let ok = checks.values().all(|v| *v);
        Ok(HealthStatus {
            ok,
            checks,
            detail: String::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::glob_match;

    #[test]
    fn glob_matching_supports_star_and_question() {
        assert!(glob_match("*", "anything"));
        assert!(glob_match("HG8*", "HG8145V5"));
        assert!(glob_match("HG8*", "HG8"));
        assert!(!glob_match("HG8*", "HN8145X6"));
        assert!(glob_match(
            "Xiaomi Mi Router 4A*",
            "Xiaomi Mi Router 4A Gigabit Edition"
        ));
        assert!(glob_match("r?0", "r20"));
        assert!(!glob_match("r?0", "r200"));
        assert!(!glob_match("abc", "abd"));
    }
}
