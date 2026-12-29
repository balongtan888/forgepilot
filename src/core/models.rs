//! 统一数据模型：设备身份、固件信息、计划、结果、风险等级。

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

/// 操作风险分级（见 docs/computer-use/safety-model.md）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RiskLevel {
    #[default]
    #[serde(rename = "L0_read")]
    L0Read,
    #[serde(rename = "L1_navigate")]
    L1Navigate,
    #[serde(rename = "L2_input")]
    L2Input,
    #[serde(rename = "L3_commit")]
    L3Commit,
    #[serde(rename = "L4_destructive")]
    L4Destructive,
}

impl RiskLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskLevel::L0Read => "L0_read",
            RiskLevel::L1Navigate => "L1_navigate",
            RiskLevel::L2Input => "L2_input",
            RiskLevel::L3Commit => "L3_commit",
            RiskLevel::L4Destructive => "L4_destructive",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "L0_read" => Some(RiskLevel::L0Read),
            "L1_navigate" => Some(RiskLevel::L1Navigate),
            "L2_input" => Some(RiskLevel::L2Input),
            "L3_commit" => Some(RiskLevel::L3Commit),
            "L4_destructive" => Some(RiskLevel::L4Destructive),
            _ => None,
        }
    }
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 适配器能力常量（与画像 capabilities 字段一致）。
pub mod capability {
    pub const STATUS_READ: &str = "status.read";
    pub const CONFIG_READ: &str = "config.read";
    pub const CONFIG_WRITE: &str = "config.write";
    pub const FIRMWARE_UPGRADE: &str = "firmware.upgrade";
    pub const BACKUP: &str = "backup";
    pub const REBOOT: &str = "reboot";
    pub const HEALTH_READ: &str = "health.read";
}

/// 一次适配器调用的上下文。`dry_run` 默认 true；密码只存环境变量引用。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceContext {
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password_ref: Option<String>,
    #[serde(default = "default_true")]
    pub dry_run: bool,
    #[serde(default)]
    pub extra: Value,
}

fn default_true() -> bool {
    true
}

impl Default for DeviceContext {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: None,
            username: None,
            password_ref: None,
            dry_run: true,
            extra: Value::Null,
        }
    }
}

impl DeviceContext {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.to_string(),
            ..Default::default()
        }
    }

    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    pub fn with_extra(mut self, extra: Value) -> Self {
        self.extra = extra;
        self
    }

    pub fn signals(&self) -> Option<&Value> {
        self.extra.get("signals")
    }

    pub fn observed(&self) -> Option<&Value> {
        self.extra.get("observed")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceIdentity {
    pub vendor: String,
    pub model: String,
    pub hardware_version: Option<String>,
    pub firmware_version: Option<String>,
    pub serial: Option<String>,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FirmwareInfo {
    pub current_version: Option<String>,
    pub target_version: Option<String>,
    pub source: Option<String>,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CompatibilityResult {
    pub ok: bool,
    pub reasons: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub risk: RiskLevel,
    #[serde(default)]
    pub requires_confirmation: bool,
    #[serde(default)]
    pub tool: Option<String>,
}

impl PlanStep {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            risk: RiskLevel::L0Read,
            requires_confirmation: false,
            tool: None,
        }
    }

    pub fn risk(mut self, risk: RiskLevel) -> Self {
        self.risk = risk;
        self
    }

    pub fn confirm(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    pub fn tool(mut self, tool: &str) -> Self {
        self.tool = Some(tool.to_string());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub adapter: String,
    pub operation: String,
    pub device: String,
    pub steps: Vec<PlanStep>,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Plan {
    pub fn new(
        adapter: &str,
        operation: &str,
        device: &str,
        steps: Vec<PlanStep>,
        dry_run: bool,
    ) -> Self {
        Self {
            adapter: adapter.to_string(),
            operation: operation.to_string(),
            device: device.to_string(),
            steps,
            dry_run,
            notes: Vec::new(),
        }
    }

    pub fn with_notes(mut self, notes: Vec<String>) -> Self {
        self.notes = notes;
        self
    }

    pub fn requires_confirmation(&self) -> bool {
        self.steps.iter().any(|s| s.requires_confirmation)
    }

    pub fn confirmation_steps(&self) -> Vec<&str> {
        self.steps
            .iter()
            .filter(|s| s.requires_confirmation)
            .map(|s| s.name.as_str())
            .collect()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ActionResult {
    pub ok: bool,
    pub detail: String,
    pub data: Value,
    pub verified: Option<bool>,
}

impl ActionResult {
    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HealthStatus {
    pub ok: bool,
    pub checks: BTreeMap<String, bool>,
    pub detail: String,
}
