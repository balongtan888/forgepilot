//! 光猫自动化适配框架演示（Mock）—— 全 Rust。
//! 运行：cargo run --example ont-framework

use forgepilot::adapters::ont::tr069_acs::GenieAcsClient;
use forgepilot::adapters::ont::OntAdapter;
use forgepilot::core::{BaseAdapter, ConsentGuard, DeviceContext};
use serde_json::json;
use std::sync::{Arc, Mutex};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("== ForgePilot 光猫自动化适配框架演示（Mock） ==");

    // 1. 华为光猫：信号识别 → identify → compatibility_check
    let huawei = OntAdapter::huawei();
    let ctx = DeviceContext::new("192.168.1.1").with_extra(json!({
        "console_url": "http://192.168.1.1/",
        "signals": {"http_title": "华为 HG8145V5 天翼网关", "html_text": "华为技术 Huawei Technologies"},
        "observed": {"vendor": "huawei", "model": "HG8145V5", "hardware_version": "V5", "firmware_version": "V5R020C00S100"}
    }));
    println!("[1] detect(huawei-ont)      : {}", huawei.detect(&ctx));
    let id = huawei.identify(&ctx)?;
    println!(
        "    identify                : vendor={} model={} hw={} fw={}",
        id.vendor,
        id.model,
        id.hardware_version.clone().unwrap_or_default(),
        id.firmware_version.clone().unwrap_or_default()
    );
    println!("    evidence                : {:?}", id.evidence);
    let c = huawei.compatibility_check(&id, None);
    println!(
        "    compatibility_check     : ok={} reasons={:?} warnings={:?}",
        c.ok, c.reasons, c.warnings
    );
    println!("    capabilities            : {:?}", huawei.capabilities());

    // 2. status.read 计划（只读）
    let plan = huawei.plan("status.read", &ctx)?;
    println!(
        "[2] plan status.read        : {} steps, requires_confirmation={}",
        plan.steps.len(),
        plan.requires_confirmation()
    );
    for (i, s) in plan.steps.iter().enumerate() {
        println!(
            "    {}. {:<24} risk={:<13} {}",
            i + 1,
            s.name,
            s.risk,
            s.description
        );
    }

    // 3. firmware.upgrade 计划（L3 需人工确认）
    let up = huawei.plan("firmware.upgrade", &ctx)?;
    println!(
        "[3] plan firmware.upgrade   : {} steps, requires_confirmation={}",
        up.steps.len(),
        up.requires_confirmation()
    );
    for s in &up.steps {
        if s.requires_confirmation {
            println!(
                "    需确认步骤: {} risk={} — {}",
                s.name, s.risk, s.description
            );
        }
    }
    let guard = ConsentGuard::new(true, "demo-operator", |_| true);
    let dry = huawei.apply(&up, &ctx, &guard)?;
    println!(
        "    apply(dry-run)          : ok={} detail={}",
        dry.ok, dry.detail
    );

    // 4. 通用光猫画像降级：不支持 firmware.upgrade
    let generic = OntAdapter::generic_web();
    match generic.plan("firmware.upgrade", &DeviceContext::new("192.168.1.1")) {
        Ok(_) => println!("[4] generic-ont upgrade    : 允许（不应发生）"),
        Err(e) => println!("[4] generic-ont upgrade    : 拒绝 → {e}"),
    }

    // 5. GenieACS 只读客户端（假 transport）
    let calls: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let c2 = calls.clone();
    let body = json!([{
        "_id": "001122-ABC",
        "Device": {"DeviceInfo": {
            "Manufacturer": {"_value": "Huawei"},
            "ModelName": {"_value": "HG8145V5"},
            "SoftwareVersion": {"_value": "V5R020"},
            "HardwareVersion": {"_value": "V5"}
        }},
        "_lastInform": "2026-12-27T00:00:00Z"
    }])
    .to_string();
    let acs = GenieAcsClient::with_transport("http://acs.local:7557", move |m, u| {
        c2.lock().unwrap().push(format!("{m} {u}"));
        (200, body.clone().into_bytes())
    });
    let devices = acs.list_devices(50)?;
    println!(
        "[5] GenieACS list_devices   : {} 台（只读 GET）",
        devices.len()
    );
    for d in &devices {
        println!(
            "    summarize               : {}",
            GenieAcsClient::summarize(d)
        );
    }
    println!("    request trace           : {:?}", calls.lock().unwrap());
    match acs.request("POST", "tasks/", &[]) {
        Ok(_) => println!("    POST 写请求             : 允许（不应发生）"),
        Err(e) => println!("    POST 写请求             : 拒绝 → {e}"),
    }

    println!("== demo OK ==");
    Ok(())
}
