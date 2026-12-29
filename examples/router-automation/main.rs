//! 路由器自动化案例（OpenWrt）—— 全 Rust 演示。
//! 运行：cargo run --example router-automation

use forgepilot::adapters::routers::openwrt::OpenWrtRouterAdapter;
use forgepilot::core::{BaseAdapter, ConsentGuard, DeviceContext};
use serde_json::json;
use std::sync::{Arc, Mutex};

const RELEASE: &str = "DISTRIB_ID='OpenWrt'\nDISTRIB_RELEASE='24.10.0'\nDISTRIB_REVISION='r28427-6df0e3d02a'\nDISTRIB_DESCRIPTION='OpenWrt 24.10.0'\n";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== ForgePilot 路由器自动化案例（OpenWrt，mock transport） ==");
    let adapter = OpenWrtRouterAdapter::new();

    let ctx_dry = DeviceContext {
        host: "192.0.2.10".into(),
        port: Some(22),
        username: Some("root".into()),
        password_ref: Some("env:FORGEPILOT_ROUTER1_PASSWORD".into()),
        dry_run: true,
        extra: json!({
            "signals": {"ssh_banner": "SSH-2.0-dropbear_2022.83", "http_title": "OpenWrt - LuCI"},
            "observed": {
                "openwrt_release": RELEASE,
                "sysinfo_model": "Xiaomi Mi Router 4A Gigabit Edition\n",
                "firmware": {"current_version": "23.05.5", "target_version": "24.10.0", "sha256": "8f1c-demo-sha256"}
            }
        }),
    };

    // 1. detect
    println!("[1] detect                 : {}", adapter.detect(&ctx_dry));

    // 2. identify
    let id = adapter.identify(&ctx_dry)?;
    println!(
        "[2] identify               : vendor={} model={} firmware={}",
        id.vendor,
        id.model,
        id.firmware_version.clone().unwrap_or_default()
    );
    println!("    evidence               : {:?}", id.evidence);

    // 3. compatibility_check
    let compat = adapter.compatibility_check(&id, Some("24.10.0"));
    println!(
        "[3] compatibility_check    : ok={} reasons={:?} warnings={:?}",
        compat.ok, compat.reasons, compat.warnings
    );

    // 4. plan("firmware.upgrade")
    let plan = adapter.plan("firmware.upgrade", &ctx_dry)?;
    println!(
        "[4] plan firmware.upgrade  : {} steps, requires_confirmation={}",
        plan.steps.len(),
        plan.requires_confirmation()
    );
    for (i, s) in plan.steps.iter().enumerate() {
        println!(
            "    {}. {:<22} risk={:<13} confirm={} — {}",
            i + 1,
            s.name,
            s.risk,
            s.requires_confirmation,
            s.description
        );
    }
    println!("    notes                  : {:?}", plan.notes);

    // 5. apply：未授权 → NotAuthorized
    let denied = adapter.apply(&plan, &ctx_dry, &ConsentGuard::denied());
    println!(
        "[5] apply 未授权             : {:?}",
        denied.err().map(|e| e.to_string())
    );

    // 5b. apply dry-run：已授权，只返回计划，不请求确认
    let guard = ConsentGuard::new(true, "demo-operator", |_| true);
    let dry = adapter.apply(&plan, &ctx_dry, &guard)?;
    println!(
        "[5] apply dry-run           : ok={} detail={}",
        dry.ok, dry.detail
    );

    // 6. 真实执行：mock SSH transport（不会触达真实设备）
    let commands: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let cmds = commands.clone();
    let adapter_exec = OpenWrtRouterAdapter::new().with_transport(move |cmd| {
        cmds.lock().unwrap().push(cmd.to_string());
        if cmd.starts_with("sysupgrade -b") {
            Ok("backup written: /tmp/backup.tar.gz".to_string())
        } else if cmd.starts_with("sysupgrade -v") {
            Ok("sysupgrade started, rebooting...".to_string())
        } else if cmd.contains("openwrt_release") {
            Ok(RELEASE.to_string())
        } else {
            Ok("ok".to_string())
        }
    });
    let ctx_real = DeviceContext {
        dry_run: false,
        ..ctx_dry.clone()
    };
    let real_plan = adapter_exec.plan("firmware.upgrade", &ctx_real)?;
    let prompts: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let pp = prompts.clone();
    let real_guard = ConsentGuard::new(true, "demo-operator", move |p| {
        pp.lock().unwrap().push(p.to_string());
        true
    });
    let res = adapter_exec.apply(&real_plan, &ctx_real, &real_guard)?;
    println!(
        "[6] apply 真实执行(mock)     : ok={} detail={}",
        res.ok, res.detail
    );
    println!(
        "    transport 执行命令       : {:?}",
        commands.lock().unwrap()
    );
    println!(
        "    人工确认提示             : {:?}",
        prompts.lock().unwrap()
    );

    // 7. verify
    let v = adapter_exec.verify(&real_plan, &ctx_real)?;
    println!(
        "[7] verify                 : ok={} detail={}",
        v.ok, v.detail
    );

    // 8. health
    let h = adapter.health(&ctx_dry)?;
    println!(
        "[8] health                 : ok={} checks={:?}",
        h.ok, h.checks
    );

    println!("== demo OK ==");
    Ok(())
}
