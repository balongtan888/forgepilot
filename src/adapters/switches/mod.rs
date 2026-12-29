//! 通用交换机适配器占位：遵循 BaseAdapter 契约，能力待对应画像/驱动补齐。

use crate::core::adapter::BaseAdapter;
use crate::core::audit::AuditLog;
use crate::core::errors::{AdapterError, Result};
use crate::core::models::*;
use crate::core::profile::{load_profile, Profile};

pub struct GenericSwitchAdapter {
    profile: Option<Profile>,
    audit: AuditLog,
}

impl GenericSwitchAdapter {
    pub fn new() -> Self {
        Self {
            profile: load_profile("generic-switch"),
            audit: AuditLog::from_env(),
        }
    }
}

impl Default for GenericSwitchAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseAdapter for GenericSwitchAdapter {
    fn name(&self) -> &str {
        "generic-switch"
    }

    fn vendor(&self) -> &str {
        "generic"
    }

    fn family(&self) -> &str {
        "switch"
    }

    fn profile_id(&self) -> &str {
        "generic-switch"
    }

    fn profile(&self) -> Option<&Profile> {
        self.profile.as_ref()
    }

    fn audit(&self) -> &AuditLog {
        &self.audit
    }

    fn summary(&self) -> &str {
        "通用交换机适配器占位（SNMP/SSH 只读），写能力不实现"
    }

    fn identify(&self, _ctx: &DeviceContext) -> Result<DeviceIdentity> {
        Err(AdapterError::UnsupportedCapability(
            "generic-switch 尚未实现 identify()：请按 vendor 补齐具体交换机适配器".to_string(),
        ))
    }
}
