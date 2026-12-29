//! 光猫适配框架测试：信号识别、只读计划、升级确认、通用画像降级、TR-069 只读客户端。

use forgepilot::adapters::ont::tr069_acs::{walk_value, GenieAcsClient};
use forgepilot::adapters::ont::OntAdapter;
use forgepilot::core::{AdapterError, BaseAdapter, ConsentGuard, DeviceContext, RiskLevel};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, Once};

fn init_audit_off() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("FORGEPILOT_AUDIT_LOG", "off"));
}

#[test]
fn huawei_ont_detected_from_web_signals() {
    init_audit_off();
    let adapter = OntAdapter::huawei();
    let ctx = DeviceContext::new("192.168.1.1").with_extra(json!({
        "console_url": "http://192.168.1.1/",
        "signals": {"http_title": "华为 HG8145V5 天翼网关"},
        "observed": {"vendor": "huawei", "model": "HG8145V5", "firmware_version": "V5R020C00S100", "hardware_version": "V5"}
    }));
    assert!(adapter.detect(&ctx));
    let id = adapter.identify(&ctx).unwrap();
    assert_eq!(id.vendor, "huawei");
    assert_eq!(id.model, "HG8145V5");
    assert_eq!(id.firmware_version.as_deref(), Some("V5R020C00S100"));
    assert!(!id.evidence.is_empty());
    assert_eq!(adapter.family(), "ont");
    assert_eq!(adapter.profile_id(), "huawei-ont");
    assert!(adapter
        .capabilities()
        .iter()
        .any(|c| c == "firmware.upgrade"));
    assert!(adapter.connection_methods().contains(&"http".to_string()));

    // 信号不匹配 → detect 为 false
    let other = DeviceContext::new("192.168.1.1")
        .with_extra(json!({"signals": {"http_title": "TP-LINK 路由器"}}));
    assert!(!adapter.detect(&other));
}

#[test]
fn status_read_plan_is_readonly() {
    init_audit_off();
    for adapter in [
        OntAdapter::huawei(),
        OntAdapter::zte(),
        OntAdapter::fiberhome(),
        OntAdapter::generic_web(),
    ] {
        let ctx = DeviceContext::new("192.168.1.1");
        let plan = adapter.plan("status.read", &ctx).unwrap();
        assert!(
            !plan.requires_confirmation(),
            "{} 的只读计划不应要求确认",
            adapter.name()
        );
        for s in &plan.steps {
            assert!(
                matches!(
                    s.risk,
                    RiskLevel::L0Read | RiskLevel::L1Navigate | RiskLevel::L2Input
                ),
                "{}: {} 风险过高: {}",
                adapter.name(),
                s.name,
                s.risk
            );
            assert!(!s.requires_confirmation);
        }
    }
}

#[test]
fn ont_firmware_upgrade_requires_confirmation() {
    init_audit_off();
    let adapter = OntAdapter::huawei();
    let ctx = DeviceContext::new("192.168.1.1");
    let plan = adapter.plan("firmware.upgrade", &ctx).unwrap();
    assert!(plan.requires_confirmation());
    assert!(plan
        .steps
        .iter()
        .any(|s| s.risk == RiskLevel::L3Commit && s.requires_confirmation));
    let names: Vec<&str> = plan.steps.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"verify_firmware_source"));
    assert!(names.contains(&"upload_firmware"));
    assert!(names.contains(&"verify_version"));

    // dry-run 计划 + 已授权 → 仅返回计划，不请求确认
    let guard = ConsentGuard::new(true, "tester", |_| panic!("dry-run 不应请求确认"));
    let res = adapter.apply(&plan, &ctx, &guard).unwrap();
    assert!(res.ok);
    assert!(res.detail.contains("dry-run"));

    // 未授权 → NotAuthorized
    assert!(matches!(
        adapter
            .apply(&plan, &ctx, &ConsentGuard::denied())
            .unwrap_err(),
        AdapterError::NotAuthorized(_)
    ));

    // 真实执行（dry_run=false）：确认后走 execute → 默认 UnsupportedCapability（ONT 只做计划）
    let real_ctx = ctx.clone().with_dry_run(false);
    let real_plan = adapter.plan("firmware.upgrade", &real_ctx).unwrap();
    assert!(!real_plan.dry_run);
    let ok_guard = ConsentGuard::new(true, "tester", |_| true);
    let err = adapter.apply(&real_plan, &real_ctx, &ok_guard).unwrap_err();
    assert!(
        matches!(err, AdapterError::UnsupportedCapability(_)),
        "{err:?}"
    );
}

#[test]
fn generic_ont_cannot_upgrade_firmware() {
    init_audit_off();
    let adapter = OntAdapter::generic_web();
    let ctx = DeviceContext::new("192.168.1.1");
    let err = adapter.plan("firmware.upgrade", &ctx).unwrap_err();
    assert!(
        matches!(err, AdapterError::UnsupportedCapability(_)),
        "{err:?}"
    );
    assert!(adapter.plan("status.read", &ctx).is_ok());

    let ctx2 = DeviceContext::new("192.168.1.1").with_extra(json!({"observed": {"model": "XXX"}}));
    let id = adapter.identify(&ctx2).unwrap();
    assert_eq!(id.model, "XXX");
    assert_eq!(id.vendor, "generic");
}

#[test]
fn ont_identify_requires_observation() {
    init_audit_off();
    let adapter = OntAdapter::huawei();
    let err = adapter
        .identify(&DeviceContext::new("192.168.1.1"))
        .unwrap_err();
    assert!(matches!(err, AdapterError::ConnectionFailed(_)), "{err:?}");
    assert!(adapter
        .plan("config.write", &DeviceContext::new("192.168.1.1"))
        .is_err());
}

#[test]
fn tr069_client_is_readonly_and_parses_devices() {
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let c2 = calls.clone();
    let body = json!([{
        "_id": "001122-ABC",
        "Device": {"DeviceInfo": {
            "Manufacturer": {"_value": "Huawei"},
            "ModelName": {"_value": "HG8145V5"},
            "SoftwareVersion": {"_value": "V5R020"},
            "HardwareVersion": {"_value": "V5"},
            "SerialNumber": {"_value": "SN123"}
        }},
        "_lastInform": "2026-12-27T00:00:00Z"
    }])
    .to_string();

    let client = GenieAcsClient::with_transport("http://acs.local:7557", move |m, u| {
        c2.lock().unwrap().push(format!("{m} {u}"));
        (200, body.clone().into_bytes())
    });

    let devices = client.list_devices(50).unwrap();
    assert_eq!(devices.len(), 1);
    let s = GenieAcsClient::summarize(&devices[0]);
    assert_eq!(s["serial"], "001122-ABC");
    assert_eq!(s["vendor"], "Huawei");
    assert_eq!(s["model"], "HG8145V5");
    assert_eq!(s["firmware"], "V5R020");
    assert_eq!(s["hardware"], "V5");
    assert_eq!(s["last_inform"], "2026-12-27T00:00:00Z");
    {
        let c = calls.lock().unwrap();
        assert_eq!(c.len(), 1);
        assert!(
            c[0].starts_with("GET http://acs.local:7557/devices/?"),
            "{}",
            c[0]
        );
        assert!(c[0].contains("limit=50"));
    }

    // 只读：POST/PUT/DELETE 一律拒绝
    for m in ["POST", "PUT", "DELETE"] {
        let err = client.request(m, "tasks/", &[]).unwrap_err();
        assert!(matches!(err, AdapterError::Other(_)), "{m}: {err:?}");
    }
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "被拒绝的写请求不应发到传输层"
    );

    let single = client.get_device("001122-ABC").unwrap();
    assert!(single.is_some());
    let last = calls.lock().unwrap().last().cloned().unwrap();
    assert!(last.contains("query="));
    assert!(
        last.contains("%24eq"),
        "query 里的 $eq 应被 URL 编码: {last}"
    );
    assert!(last.contains("limit=1"));
}

#[test]
fn tr069_client_reports_http_errors() {
    let client =
        GenieAcsClient::with_transport("http://acs.local:7557", |_, _| (500, b"boom".to_vec()));
    let err = client.list_devices(10).unwrap_err();
    assert!(matches!(err, AdapterError::ConnectionFailed(_)), "{err:?}");
}

#[test]
fn walk_value_handles_wrapped_and_raw() {
    let doc = json!({"Device": {"DeviceInfo": {"ModelName": {"_value": "HG8145V5"}, "X": "raw"}}});
    assert_eq!(
        walk_value(&doc, &["Device", "DeviceInfo", "ModelName"]).unwrap(),
        &Value::String("HG8145V5".into())
    );
    assert_eq!(
        walk_value(&doc, &["Device", "DeviceInfo", "X"]).unwrap(),
        "raw"
    );
    assert!(walk_value(&doc, &["Device", "Nope"]).is_none());
}
