//! 通用设备适配器：只做识别与只读健康检查的最小骨架。

use crate::core::adapter::BaseAdapter;
use crate::core::audit::AuditLog;
use crate::core::errors::{AdapterError, Result};
use crate::core::models::*;
use crate::core::profile::{load_profile, Profile};

pub struct GenericDeviceAdapter {
    profile: Option<Profile>,
    audit: AuditLog,
}

impl GenericDeviceAdapter {
    pub fn new() -> Self {
        Self {
            profile: load_profile("generic-device"),
            audit: AuditLog::from_env(),
        }
    }
}

impl Default for GenericDeviceAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseAdapter for GenericDeviceAdapter {
    fn name(&self) -> &str {
        "generic-device"
    }

    fn vendor(&self) -> &str {
        "generic"
    }

    fn family(&self) -> &str {
        "generic"
    }

    fn profile_id(&self) -> &str {
        "generic-device"
    }

    fn profile(&self) -> Option<&Profile> {
        self.profile.as_ref()
    }

    fn audit(&self) -> &AuditLog {
        &self.audit
    }

    fn summary(&self) -> &str {
        "通用设备适配器：nmap/lshw 只读采集，不提供写操作"
    }

    fn identify(&self, ctx: &DeviceContext) -> Result<DeviceIdentity> {
        let observed = ctx.observed();
        let signals = ctx.signals();
        if observed.is_none() && signals.is_none() {
            return Err(AdapterError::ConnectionFailed(
                "generic-device 需要 ctx.extra['observed'] 或 ctx.extra['signals']".to_string(),
            ));
        }
        let get = |key: &str| -> Option<String> {
            observed
                .and_then(|o| o.get(key))
                .and_then(|v| v.as_str())
                .map(String::from)
        };
        Ok(DeviceIdentity {
            vendor: get("vendor").unwrap_or_else(|| "unknown".to_string()),
            model: get("model").unwrap_or_else(|| "unknown".to_string()),
            hardware_version: get("hardware_version"),
            firmware_version: get("firmware_version"),
            serial: get("serial"),
            evidence: vec!["generic:observed".to_string()],
        })
    }
}
