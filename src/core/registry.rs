//! 适配器注册表：按适配器名查找、列出内置适配器。

use crate::core::adapter::BaseAdapter;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterInfo {
    pub name: String,
    pub vendor: String,
    pub family: String,
    pub profile: String,
    pub capabilities: Vec<String>,
    pub connection_methods: Vec<String>,
}

pub struct AdapterRegistry {
    adapters: Vec<Box<dyn BaseAdapter>>,
}

impl AdapterRegistry {
    pub fn new() -> Self {
        Self {
            adapters: Vec::new(),
        }
    }

    /// 内置适配器：光猫 4 个 + OpenWrt 路由器 + 通用交换机 + 通用设备。
    pub fn with_builtins() -> Self {
        Self {
            adapters: builtin_adapters(),
        }
    }

    pub fn register(&mut self, adapter: Box<dyn BaseAdapter>) {
        self.adapters.push(adapter);
    }

    pub fn get(&self, name: &str) -> Option<&dyn BaseAdapter> {
        self.adapters
            .iter()
            .find(|a| a.name() == name)
            .map(|a| a.as_ref())
    }

    pub fn names(&self) -> Vec<String> {
        self.adapters.iter().map(|a| a.name().to_string()).collect()
    }

    pub fn list(&self) -> Vec<AdapterInfo> {
        self.adapters
            .iter()
            .map(|a| AdapterInfo {
                name: a.name().to_string(),
                vendor: a.vendor().to_string(),
                family: a.family().to_string(),
                profile: a.profile_id().to_string(),
                capabilities: a.capabilities(),
                connection_methods: a.connection_methods(),
            })
            .collect()
    }
}

impl Default for AdapterRegistry {
    fn default() -> Self {
        Self::with_builtins()
    }
}

pub fn builtin_adapters() -> Vec<Box<dyn BaseAdapter>> {
    use crate::adapters::generic::GenericDeviceAdapter;
    use crate::adapters::ont::OntAdapter;
    use crate::adapters::routers::openwrt::OpenWrtRouterAdapter;
    use crate::adapters::switches::GenericSwitchAdapter;
    vec![
        Box::new(OpenWrtRouterAdapter::new()),
        Box::new(OntAdapter::huawei()),
        Box::new(OntAdapter::zte()),
        Box::new(OntAdapter::fiberhome()),
        Box::new(OntAdapter::generic_web()),
        Box::new(GenericSwitchAdapter::new()),
        Box::new(GenericDeviceAdapter::new()),
    ]
}

pub fn list_adapters() -> Vec<AdapterInfo> {
    AdapterRegistry::with_builtins().list()
}

/// 创建一个注册表并尝试取回适配器（便捷函数，供示例与测试使用）。
pub fn get_adapter(name: &str) -> Option<Box<dyn BaseAdapter>> {
    builtin_adapters().into_iter().find(|a| a.name() == name)
}
