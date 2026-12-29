//! CLI 集成测试：doctor / list / validate / audit-tail / help。

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_forgepilot")
}

#[test]
fn cli_doctor_reports_ready() {
    let out = Command::new(bin()).arg("doctor").output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{s}");
    assert!(s.contains("环境就绪"), "{s}");
    assert!(s.contains("openwrt-router"), "{s}");
    assert!(s.contains("集成清单 32 份"), "{s}");
}

#[test]
fn cli_list_integrations_adapters_workflows() {
    let out = Command::new(bin())
        .args(["list", "--type", "integrations"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("integrations（32 份）"), "{s}");
    assert!(
        s.contains("openhands") && s.contains("cua") && s.contains("rmcp"),
        "{s}"
    );
    assert!(!s.contains("python-lib"), "{s}");
    assert!(!s.contains("mcp-python-sdk"), "{s}");

    let out = Command::new(bin())
        .args(["list", "--type", "adapters"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("openwrt-router") && s.contains("huawei-ont"),
        "{s}"
    );
    assert!(s.contains("adapters（7 个）"), "{s}");

    let out = Command::new(bin())
        .args(["list", "--type", "workflows"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("workflows（6 条）"), "{s}");
    assert!(s.contains("firmware-upgrade-standard"), "{s}");

    let out = Command::new(bin()).arg("list").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains("integrations（") && s.contains("adapters（") && s.contains("workflows（"),
        "{s}"
    );

    let out = Command::new(bin())
        .args(["list", "--type", "bogus"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn cli_validate_passes() {
    let out = Command::new(bin()).arg("validate").output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{s}");
    assert!(s.contains("全部通过"), "{s}");
    assert!(s.contains("集成清单: 32 份"), "{s}");
    assert!(s.contains("工作流: 6 条"), "{s}");
    assert!(s.contains("设备画像: 9 份"), "{s}");
}

#[test]
fn cli_audit_tail_reads_env_override() {
    let mut p = std::env::temp_dir();
    p.push(format!("forgepilot_cli_audit_{}.jsonl", std::process::id()));
    std::fs::write(
        &p,
        "{\"ts\":\"2026-12-27T00:00:00Z\",\"event\":\"test.a\"}\n{\"ts\":\"2026-12-27T00:00:01Z\",\"event\":\"test.b\"}\n",
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["audit-tail", "-n", "1"])
        .env("FORGEPILOT_AUDIT_LOG", &p)
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("test.b"), "{s}");
    assert!(!s.contains("test.a"), "{s}");
    let _ = std::fs::remove_file(&p);

    let out = Command::new(bin())
        .arg("audit-tail")
        .env("FORGEPILOT_AUDIT_LOG", "off")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("审计日志为空"));
}

#[test]
fn cli_help_and_unknown_command() {
    let out = Command::new(bin()).arg("help").output().unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("audit-tail") && s.contains("validate"), "{s}");
    assert!(s.contains("simulate --workflow"), "{s}");

    let out = Command::new(bin()).arg("no-such-command").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("未知命令"));
}

#[test]
fn cli_simulate_workflow_prints_plan_without_side_effects() {
    let out = Command::new(bin())
        .args(["simulate", "--workflow", "device-config-standard"])
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{s}");
    assert!(s.contains("工作流模拟"), "{s}");
    assert!(s.contains("device-config-standard"), "{s}");
    assert!(s.contains("需人工确认"), "{s}");
    assert!(s.contains("模拟完成（0 个真实操作）"), "{s}");

    let out = Command::new(bin())
        .args(["simulate", "--workflow", "device-config-standard", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["simulated"], true);
    assert_eq!(v["workflow"]["id"], "device-config-standard");
    assert!(v["steps"]
        .as_array()
        .map(|a| !a.is_empty())
        .unwrap_or(false));
}

#[test]
fn cli_simulate_unknown_workflow_fails() {
    let out = Command::new(bin())
        .args(["simulate", "--workflow", "no-such-workflow"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("未找到工作流"));

    let out = Command::new(bin()).arg("simulate").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
