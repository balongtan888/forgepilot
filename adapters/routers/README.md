# 路由器适配器

| 适配器 | 画像 | 状态 |
| --- | --- | --- |
| `openwrt::OpenWrtRouterAdapter`（`openwrt-router`） | `profiles/openwrt-generic.yaml` | **已实现**（识别 / 计划 / dry-run / transport 注入执行 / 验证） |
| 其他厂商（TP-Link、小米、华为、华硕） | `profiles/*.yaml` | 仅画像 + Web 后台（Computer Use / Playwright MCP）流程 |

## OpenWrt 适配器用法

```rust
use forgepilot::adapters::routers::openwrt::OpenWrtRouterAdapter;
use forgepilot::core::{BaseAdapter, ConsentGuard, DeviceContext};
use serde_json::json;

let adapter = OpenWrtRouterAdapter::new();
let ctx = DeviceContext {
    host: "192.168.1.1".into(),
    username: Some("root".into()),
    password_ref: Some("env:FORGEPILOT_ROUTER_PASSWORD".into()),
    dry_run: true,
    extra: json!({
        "signals": {"ssh_banner": "OpenWrt 23.05 dropbear"},
        "observed": {
            "openwrt_release": "DISTRIB_ID='OpenWrt'\nDISTRIB_RELEASE='23.05.5'",
            "sysinfo_model": "Xiaomi Mi Router 4A Gigabit Edition"
        }
    }),
    ..Default::default()
};
let identity = adapter.identify(&ctx)?;
let compat = adapter.compatibility_check(&identity, Some("23.05.5"));
let plan = adapter.plan("firmware.upgrade", &ctx)?;
let guard = ConsentGuard::new(true, "operator", |_| true);   // 仅在你确实授权操作该设备时
let result = adapter.apply(&plan, &ctx, &guard)?;   // ctx.dry_run=true → 只返回计划，不下发
```

完整演示：`examples/router-automation/main.rs`（`cargo run --example router-automation`）。
