//! 清单一致性测试：32 份 integration.yaml 的必填字段、枚举、forges_links 路径等。

use forgepilot::{repo_root, validate};
use serde_json::Value;

fn load(path: &std::path::Path) -> Value {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("读取 {:?} 失败: {e}", path));
    serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("解析 {:?} 失败: {e}", path))
}

#[test]
fn there_are_32_integration_manifests() {
    let paths = validate::integration_manifest_paths(&repo_root());
    assert_eq!(paths.len(), 32, "期望 32 份集成清单，实际 {}", paths.len());
}

#[test]
fn all_manifests_pass_validation() {
    let root = repo_root();
    for p in validate::integration_manifest_paths(&root) {
        let errs = validate::validate_integration(&p);
        assert!(
            errs.is_empty(),
            "{} 校验失败:\n{}",
            p.display(),
            errs.join("\n")
        );
    }
}

#[test]
fn manifests_use_only_rust_allowed_integration_modes() {
    for p in validate::integration_manifest_paths(&repo_root()) {
        let v = load(&p);
        let mode = v["integration_mode"].as_str().unwrap_or("");
        assert!(
            validate::INTEGRATION_MODES.contains(&mode),
            "{}: integration_mode={mode:?} 不在枚举内 {:?}",
            p.display(),
            validate::INTEGRATION_MODES
        );
        assert_ne!(
            mode,
            "python-lib",
            "{}: 全 Rust 项目不再允许 python-lib",
            p.display()
        );
    }
}

#[test]
fn layer_matches_directory() {
    let root = repo_root();
    let expected: &[(&str, &[&str])] = &[
        ("ai-agents", &["ai-agent", "mcp"]),
        ("computer-use", &["computer-use"]),
        ("browser", &["browser"]),
        ("firmware", &["firmware"]),
        ("networking", &["networking"]),
        ("development", &["development"]),
    ];
    for p in validate::integration_manifest_paths(&root) {
        let v = load(&p);
        let layer_dir = p
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap();
        let layer = v["layer"].as_str().unwrap();
        let allowed = expected
            .iter()
            .find(|(d, _)| *d == layer_dir)
            .map(|(_, l)| *l)
            .unwrap();
        assert!(
            allowed.contains(&layer),
            "{}: layer={layer} 与目录 {layer_dir} 不匹配",
            p.display()
        );
        assert_eq!(
            v["project"].as_str().unwrap(),
            p.parent().unwrap().file_name().unwrap().to_str().unwrap()
        );
    }
}

#[test]
fn forges_links_exist_on_disk() {
    let root = repo_root();
    for p in validate::integration_manifest_paths(&root) {
        let v = load(&p);
        for link in v["forges_links"].as_array().unwrap() {
            let rel = link.as_str().unwrap();
            assert!(
                root.join(rel).exists(),
                "{}: forges_links 路径不存在 {rel}",
                p.display()
            );
        }
    }
}

#[test]
fn rmcp_manifest_replaces_python_sdk() {
    let p = repo_root().join("integrations/ai-agents/rmcp/integration.yaml");
    assert!(p.is_file(), "rmcp 集成清单必须存在");
    let v = load(&p);
    assert_eq!(v["repo"], "modelcontextprotocol/rust-sdk");
    assert_eq!(v["language"], "Rust");
    assert_eq!(v["integration_mode"], "mcp");
    assert_eq!(v["license_spdx"], "Apache-2.0");
    assert!(!repo_root()
        .join("integrations/ai-agents/mcp-python-sdk")
        .exists());
}

#[test]
fn schema_files_are_valid_and_enums_consistent() {
    let root = repo_root();
    let int_schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("integrations/_schema/integration.schema.json"))
            .unwrap(),
    )
    .unwrap();
    let modes: Vec<&str> = int_schema["properties"]["integration_mode"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(!modes.contains(&"python-lib"));
    assert_eq!(modes, validate::INTEGRATION_MODES);

    let wf_schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("workflows/_schema/workflow.schema.json")).unwrap(),
    )
    .unwrap();
    let stages: Vec<&str> = wf_schema["properties"]["stage"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(stages, validate::WORKFLOW_STAGES);

    let prof_schema: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("adapters/profiles/profile.schema.json")).unwrap(),
    )
    .unwrap();
    let fams: Vec<&str> = prof_schema["properties"]["family"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(fams, validate::PROFILE_FAMILIES);
}
