//! 适配器核心契约测试：注册表、识别、兼容性、plan/apply 授权与确认流程、审计脱敏。

use forgepilot::adapters::generic::GenericDeviceAdapter;
use forgepilot::adapters::routers::openwrt::{
    parse_openwrt_release, parse_sysinfo_model, OpenWrtRouterAdapter,
};
use forgepilot::adapters::switches::GenericSwitchAdapter;
use forgepilot::core::registry::AdapterRegistry;
use forgepilot::core::{
    AdapterError, AuditLog, BaseAdapter, ConsentGuard, DeviceContext, DeviceIdentity, RiskLevel,
};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, Once};

fn init_audit_off() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::env::set_var("FORGEPILOT_AUDIT_LOG", "off"));
}

fn ctx_with(observed: Value, signals: Value, dry_run: bool) -> DeviceContext {
    DeviceContext {
        host: "192.0.2.10".to_string(),
        port: Some(22),
        username: Some("root".to_string()),
        password_ref: Some("env:FORGEPILOT_TEST_PASSWORD".to_string()),
        dry_run,
        extra: json!({"observed": observed, "signals": signals}),
    }
}

fn temp_audit_path(tag: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "forgepilot_test_{tag}_{}.jsonl",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&p);
    p
}

const OPENWRT_RELEASE: &str =
    "DISTRIB_ID='OpenWrt'\nDISTRIB_RELEASE='24.10.0'\nDISTRIB_REVISION='r12345'\nDISTRIB_DESCRIPTION='OpenWrt 24.10.0'\n";

#[test]
fn registry_lists_builtin_adapters() {
    init_audit_off();
    let reg = AdapterRegistry::with_builtins();
    let names = reg.names();
    for expected in [
        "openwrt-router",
        "huawei-ont",
        "zte-ont",
        "fiberhome-ont",
        "generic-web-ont",
        "generic-switch",
        "generic-device",
    ] {
        assert!(
            names.contains(&expected.to_string()),
            "缺少内置适配器 {expected}"
        );
    }
    assert_eq!(names.len(), 7);
    assert!(reg.get("openwrt-router").is_some());
    assert!(reg.get("no-such-adapter").is_none());
    let infos = reg.list();
    assert!(infos
        .iter()
        .any(|i| i.name == "openwrt-router" && i.family == "router"));
    assert!(infos
        .iter()
        .any(|i| i.name == "huawei-ont" && i.family == "ont"));
}

#[test]
fn openwrt_detect_and_identify() {
    init_audit_off();
    let adapter = OpenWrtRouterAdapter::new();
    let ctx = ctx_with(
        json!({
            "openwrt_release": OPENWRT_RELEASE,
            "sysinfo_model": "Xiaomi Mi Router 4A Gigabit Edition\n",
            "firmware": {"current_version": "23.05.5", "target_version": "24.10.0", "sha256": "abc"}
        }),
        json!({"http_title": "OpenWrt - LuCI"}),
        true,
    );
    assert!(adapter.detect(&ctx));
    let id = adapter.identify(&ctx).unwrap();
    assert_eq!(id.vendor, "openwrt");
    assert_eq!(id.model, "Xiaomi Mi Router 4A Gigabit Edition");
    assert_eq!(id.firmware_version.as_deref(), Some("24.10.0 (r12345)"));
    assert!(id.evidence.iter().any(|e| e.contains("http_title")));
    assert!(id.evidence.iter().any(|e| e.contains("DISTRIB_ID=OpenWrt")));
    assert_eq!(adapter.family(), "router");
    assert_eq!(adapter.profile_id(), "openwrt-generic");
    assert!(adapter
        .capabilities()
        .contains(&"firmware.upgrade".to_string()));

    let fw = adapter.firmware_info(&ctx);
    assert_eq!(fw.current_version.as_deref(), Some("23.05.5"));
    assert_eq!(fw.target_version.as_deref(), Some("24.10.0"));

    let empty = DeviceContext::new("192.0.2.10");
    assert!(!adapter.detect(&empty));
    assert!(matches!(
        adapter.identify(&empty),
        Err(AdapterError::ConnectionFailed(_))
    ));
}

#[test]
fn parse_helpers_work() {
    let map = parse_openwrt_release(OPENWRT_RELEASE);
    assert_eq!(map.get("DISTRIB_ID").map(String::as_str), Some("OpenWrt"));
    assert_eq!(
        map.get("DISTRIB_RELEASE").map(String::as_str),
        Some("24.10.0")
    );
    assert_eq!(
        map.get("DISTRIB_REVISION").map(String::as_str),
        Some("r12345")
    );
    let map2 = parse_openwrt_release("DISTRIB_RELEASE=\"24.10.0\"\n# comment\nBAD LINE\n");
    assert_eq!(
        map2.get("DISTRIB_RELEASE").map(String::as_str),
        Some("24.10.0")
    );
    assert_eq!(map2.len(), 1);
    assert_eq!(parse_sysinfo_model("\n  Xiaomi 4A \n"), "Xiaomi 4A");
    assert_eq!(parse_sysinfo_model(""), "");
}

#[test]
fn compatibility_check_accepts_openwrt_and_rejects_other_vendor() {
    init_audit_off();
    let adapter = OpenWrtRouterAdapter::new();
    let id = DeviceIdentity {
        vendor: "openwrt".into(),
        model: "Xiaomi Mi Router 4A Gigabit Edition".into(),
        ..Default::default()
    };
    let res = adapter.compatibility_check(&id, Some("24.10.0"));
    assert!(res.ok, "{:?}", res.reasons);
    let bad = DeviceIdentity {
        vendor: "tplink".into(),
        ..id.clone()
    };
    let res2 = adapter.compatibility_check(&bad, None);
    assert!(!res2.ok);
    assert!(res2.reasons.iter().any(|r| r.contains("不是 openwrt")));
}

#[test]
fn firmware_upgrade_plan_has_confirmation_step() {
    init_audit_off();
    let adapter = OpenWrtRouterAdapter::new();
    let ctx = ctx_with(json!({}), json!({}), true);
    let plan = adapter.plan("firmware.upgrade", &ctx).unwrap();
    assert_eq!(plan.adapter, "openwrt-router");
    assert_eq!(plan.operation, "firmware.upgrade");
    assert_eq!(plan.device, "192.0.2.10");
    assert!(plan.dry_run);
    assert!(plan.requires_confirmation());

    let names: Vec<&str> = plan.steps.iter().map(|s| s.name.as_str()).collect();
    for want in [
        "preflight",
        "backup_config",
        "verify_image_sha256",
        "upload_image",
        "sysupgrade",
        "wait_reboot",
        "verify_version",
    ] {
        assert!(names.contains(&want), "缺少步骤 {want}: {names:?}");
    }
    let sys = plan.steps.iter().find(|s| s.name == "sysupgrade").unwrap();
    assert_eq!(sys.risk, RiskLevel::L3Commit);
    assert!(sys.requires_confirmation);
    assert_eq!(plan.confirmation_steps(), vec!["sysupgrade"]);

    assert!(matches!(
        adapter.plan("bogus.operation", &ctx),
        Err(AdapterError::UnsupportedCapability(_))
    ));
}

#[test]
fn apply_requires_authorization() {
    init_audit_off();
    let adapter = OpenWrtRouterAdapter::new();
    let ctx = ctx_with(json!({}), json!({}), true);
    let plan = adapter.plan("firmware.upgrade", &ctx).unwrap();
    let guard = ConsentGuard::denied();
    let err = adapter.apply(&plan, &ctx, &guard).unwrap_err();
    assert!(matches!(err, AdapterError::NotAuthorized(_)), "{err:?}");
}

#[test]
fn apply_dry_run_short_circuits_without_confirmation() {
    init_audit_off();
    let adapter = OpenWrtRouterAdapter::new();
    let ctx = ctx_with(json!({}), json!({}), true);
    let plan = adapter.plan("firmware.upgrade", &ctx).unwrap();
    let guard = ConsentGuard::new(true, "tester", |_| panic!("dry-run 不应请求确认"));
    let res = adapter.apply(&plan, &ctx, &guard).unwrap();
    assert!(res.ok);
    assert!(res.detail.contains("dry-run"));
    assert!(res.verified.is_none());
    let hist = guard.history();
    assert!(hist.iter().any(|h| h.starts_with("authorize:")));
    assert!(!hist.iter().any(|h| h.starts_with("confirm:")));
}

#[test]
fn real_apply_requires_confirmation_and_runs_transport() {
    init_audit_off();
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let c = calls.clone();
    let adapter = OpenWrtRouterAdapter::new().with_transport(move |cmd| {
        c.lock().unwrap().push(cmd.to_string());
        if cmd.starts_with("sysupgrade -b") {
            Ok("backup written".to_string())
        } else if cmd.starts_with("sysupgrade -v") {
            Ok("sysupgrade started".to_string())
        } else if cmd.contains("openwrt_release") {
            Ok(OPENWRT_RELEASE.to_string())
        } else {
            Ok("ok".to_string())
        }
    });
    let ctx = ctx_with(json!({}), json!({}), false);
    let plan = adapter.plan("firmware.upgrade", &ctx).unwrap();
    assert!(!plan.dry_run);

    // 无确认回调 → fail-closed
    let no_confirm = ConsentGuard::allowed_readonly();
    let err = adapter.apply(&plan, &ctx, &no_confirm).unwrap_err();
    assert!(
        matches!(err, AdapterError::ConfirmationDenied(_)),
        "{err:?}"
    );
    assert!(calls.lock().unwrap().is_empty());

    // 确认被拒绝
    let refuse = ConsentGuard::new(true, "tester", |_| false);
    assert!(matches!(
        adapter.apply(&plan, &ctx, &refuse).unwrap_err(),
        AdapterError::ConfirmationDenied(_)
    ));
    assert!(calls.lock().unwrap().is_empty());

    // 确认通过 → 执行
    let prompts = Arc::new(Mutex::new(Vec::<String>::new()));
    let pp = prompts.clone();
    let ok_guard = ConsentGuard::new(true, "tester", move |p| {
        pp.lock().unwrap().push(p.to_string());
        true
    });
    let res = adapter.apply(&plan, &ctx, &ok_guard).unwrap();
    assert!(res.ok);
    assert_eq!(res.data["backup"], "backup written");
    assert_eq!(res.data["sysupgrade"], "sysupgrade started");
    let executed = calls.lock().unwrap().clone();
    assert_eq!(executed.len(), 2);
    assert!(executed[0].starts_with("sysupgrade -b"));
    assert!(executed[1].starts_with("sysupgrade -v"));
    let p0 = prompts.lock().unwrap()[0].clone();
    assert!(p0.contains("sysupgrade"), "{p0}");

    let v = adapter.verify(&plan, &ctx).unwrap();
    assert!(v.ok);
    assert_eq!(v.verified, Some(true));
    assert!(v.detail.contains("24.10.0"), "{}", v.detail);
}

#[test]
fn verify_rejects_firmware_version_mismatch_against_target() {
    init_audit_off();
    let adapter = OpenWrtRouterAdapter::new().with_transport(|cmd| {
        if cmd.contains("openwrt_release") {
            Ok("DISTRIB_ID='OpenWrt'\nDISTRIB_RELEASE='23.05.5'\nDISTRIB_REVISION='r1'\n"
                .to_string())
        } else {
            Ok("ok".to_string())
        }
    });
    let ctx = DeviceContext {
        host: "192.0.2.10".to_string(),
        dry_run: false,
        extra: json!({"firmware": {"target_version": "24.10.0"}}),
        ..Default::default()
    };
    let plan = adapter.plan("firmware.upgrade", &ctx).unwrap();
    let err = adapter.verify(&plan, &ctx).unwrap_err();
    assert!(
        matches!(err, AdapterError::VerificationFailed(ref m) if m.contains("24.10.0") && m.contains("23.05.5")),
        "{err:?}"
    );

    let matching = DeviceContext {
        extra: json!({"firmware": {"target_version": "23.05.5"}}),
        ..ctx.clone()
    };
    let ok = adapter.verify(&plan, &matching).unwrap();
    assert!(ok.ok && ok.verified == Some(true));
    assert!(ok.detail.contains("23.05.5"));
}

#[test]
fn audit_log_redacts_sensitive_fields() {
    let path = temp_audit_path("redact");
    let log = AuditLog::with_path(&path);
    let rec = log.log(
        "test.event",
        json!({"password": "p@ss", "nested": {"api_token": "tok-123", "ok": 1}, "user": "alice"}),
    );
    assert_eq!(rec["password"], "***");
    assert_eq!(rec["nested"]["api_token"], "***");
    assert_eq!(rec["nested"]["ok"], 1);
    assert_eq!(rec["user"], "alice");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("p@ss"));
    assert!(!text.contains("tok-123"));
    assert!(text.contains("test.event"));
    let tail = log.tail(1);
    assert_eq!(tail.len(), 1);
    assert_eq!(tail[0]["event"], "test.event");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn consent_guard_records_history_and_fails_closed() {
    let g = ConsentGuard::new(true, "op", |p| p.contains("确认"));
    g.authorize("adapter", "op1", None).unwrap();
    assert!(g.request_confirmation("请确认").unwrap());
    assert!(matches!(
        g.request_confirmation("别的提示"),
        Err(AdapterError::ConfirmationDenied(_))
    ));
    assert_eq!(g.history().len(), 3);

    let denied = ConsentGuard::denied();
    assert!(matches!(
        denied.authorize("a", "b", None),
        Err(AdapterError::NotAuthorized(_))
    ));
    let ro = ConsentGuard::allowed_readonly();
    assert!(ro.authorize("a", "b", None).is_ok());
    assert!(matches!(
        ro.request_confirmation("x"),
        Err(AdapterError::ConfirmationDenied(_))
    ));
}

struct DummyAdapter {
    audit: AuditLog,
}

impl BaseAdapter for DummyAdapter {
    fn name(&self) -> &str {
        "dummy-test-adapter"
    }
    fn vendor(&self) -> &str {
        "test"
    }
    fn family(&self) -> &str {
        "generic"
    }
    fn audit(&self) -> &AuditLog {
        &self.audit
    }
    fn identify(&self, _ctx: &DeviceContext) -> forgepilot::core::Result<DeviceIdentity> {
        Ok(DeviceIdentity {
            vendor: "test".into(),
            model: "X1".into(),
            ..Default::default()
        })
    }
}

#[test]
fn custom_adapter_can_register_and_defaults_are_safe() {
    init_audit_off();
    let mut reg = AdapterRegistry::with_builtins();
    let before = reg.names().len();
    let audit = AuditLog {
        path: temp_audit_path("dummy"),
        disabled: true,
    };
    reg.register(Box::new(DummyAdapter { audit }));
    assert_eq!(reg.names().len(), before + 1);
    let a = reg.get("dummy-test-adapter").unwrap();
    let ctx = DeviceContext::new("192.0.2.1");
    let id = a.identify(&ctx).unwrap();
    assert_eq!(id.vendor, "test");
    // 默认不提供写计划 / 执行能力
    assert!(matches!(
        a.plan("firmware.upgrade", &ctx),
        Err(AdapterError::UnsupportedCapability(_))
    ));
    assert!(a.capabilities().is_empty());
    assert!(a.connection_methods().is_empty());
    assert_eq!(a.operation_flow("anything").len(), 7);
    let h = a.health(&ctx).unwrap();
    assert!(h.ok);
}

#[test]
fn placeholder_adapters_behave_as_documented() {
    init_audit_off();
    let sw = GenericSwitchAdapter::new();
    assert_eq!(sw.name(), "generic-switch");
    assert!(matches!(
        sw.identify(&DeviceContext::new("192.0.2.30")),
        Err(AdapterError::UnsupportedCapability(_))
    ));

    let dev = GenericDeviceAdapter::new();
    assert_eq!(dev.name(), "generic-device");
    let ctx = DeviceContext::new("192.0.2.40")
        .with_extra(json!({"observed": {"vendor": "dell", "model": "R740"}}));
    let id = dev.identify(&ctx).unwrap();
    assert_eq!(id.model, "R740");
    assert!(dev.identify(&DeviceContext::new("192.0.2.40")).is_err());
}
