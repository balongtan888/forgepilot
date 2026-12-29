//! 许可证一致性：清单里的每个上游项目都必须在 THIRD_PARTY_LICENSES.md 有记录。

use forgepilot::{repo_root, validate};
use serde_json::Value;

fn third_party_text() -> String {
    std::fs::read_to_string(repo_root().join("THIRD_PARTY_LICENSES.md")).unwrap()
}

#[test]
fn every_manifest_url_and_license_mentioned() {
    let text = third_party_text();
    for p in validate::integration_manifest_paths(&repo_root()) {
        let v: Value = serde_yaml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let url = v["url"].as_str().unwrap();
        assert!(
            text.contains(url),
            "{}: URL {url} 未出现在 THIRD_PARTY_LICENSES.md",
            p.display()
        );
        let spdx = v["license_spdx"].as_str().unwrap();
        assert!(
            text.contains(spdx),
            "{}: 许可证 {spdx} 未出现在 THIRD_PARTY_LICENSES.md",
            p.display()
        );
    }
}

#[test]
fn own_license_is_mitnc_1_0_and_notice_exists() {
    let lic = std::fs::read_to_string(repo_root().join("LICENSE")).unwrap();
    assert!(lic.contains("MIT + NO CLAUDE License (MITNC-1.0)"));
    assert!(lic.contains("SPDX-License-Identifier: LicenseRef-MITNC-1.0"));
    let notice = std::fs::read_to_string(repo_root().join("NOTICE")).unwrap();
    assert!(notice.contains("ForgePilot"));
    let cargo = std::fs::read_to_string(repo_root().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("license-file = \"LICENSE\""));
}

#[test]
fn third_party_doc_has_no_python_test_dependencies() {
    let text = third_party_text();
    assert!(!text.contains("pytest"));
    assert!(!text.contains("PyYAML"));
    assert!(!text.contains("jsonschema"));
    assert!(!text.contains("python-lib` |"));
    assert!(text.contains("rmcp"));
    assert!(text.contains("cargo test"));
}

#[test]
fn banned_projects_not_in_license_list() {
    let text = third_party_text().to_lowercase();
    for banned in [
        "camoufox",
        "camofox",
        "openwrtinvasion",
        "ont-super-password",
    ] {
        assert!(
            !text.contains(banned),
            "禁用项目不应出现在许可证清单: {banned}"
        );
    }
}

#[test]
fn license_policy_mentions_source_available_not_mit_nc() {
    let policy =
        std::fs::read_to_string(repo_root().join("docs/policies/license-policy.md")).unwrap();
    assert!(policy.contains("PolyForm Noncommercial 1.0.0"));
    assert!(policy.contains("Source Available"));
    // 文档只把 MIT-NC 当作「不存在的许可证」来提醒，不会作为推荐项
    assert!(policy.contains("没有这种许可证"));
}
