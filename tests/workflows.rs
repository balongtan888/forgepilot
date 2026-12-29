//! 工作流清单测试：6 条工作流、stage==目录、L3/L4 必须人工确认、引用存在。

use forgepilot::{repo_root, validate};
use serde_json::Value;
use std::collections::HashSet;

fn load(path: &std::path::Path) -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn there_are_six_workflows() {
    let paths = validate::workflow_paths(&repo_root());
    assert_eq!(paths.len(), 6, "期望 6 条工作流，实际 {}", paths.len());
}

#[test]
fn all_workflows_pass_validation() {
    for p in validate::workflow_paths(&repo_root()) {
        let errs = validate::validate_workflow(&p);
        assert!(
            errs.is_empty(),
            "{} 校验失败:\n{}",
            p.display(),
            errs.join("\n")
        );
    }
}

#[test]
fn risky_steps_must_require_confirmation() {
    for p in validate::workflow_paths(&repo_root()) {
        let v = load(&p);
        let steps = v["steps"].as_array().unwrap();
        let mut found_risky = false;
        for s in steps {
            let risk = s["risk"].as_str().unwrap_or("L0_read");
            if risk == "L3_commit" || risk == "L4_destructive" {
                found_risky = true;
                assert_eq!(
                    s["requires_confirmation"],
                    Value::Bool(true),
                    "{}: 步骤 {} 风险 {risk} 必须 requires_confirmation: true",
                    p.display(),
                    s["id"]
                );
            }
        }
        assert!(
            found_risky,
            "{}: 至少应有一个 L3/L4 风险步骤并带确认",
            p.display()
        );
    }
}

#[test]
fn all_six_stages_are_covered() {
    let mut stages: HashSet<String> = HashSet::new();
    for p in validate::workflow_paths(&repo_root()) {
        let v = load(&p);
        let stage = v["stage"].as_str().unwrap().to_string();
        let dir = p
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert_eq!(stage, dir, "{}: stage 必须等于目录名", p.display());
        stages.insert(stage);
    }
    assert_eq!(stages.len(), 6);
    for s in validate::WORKFLOW_STAGES {
        assert!(stages.contains(*s), "缺少 stage: {s}");
    }
}

#[test]
fn workflows_have_verification_rollback_and_existing_related_integrations() {
    let root = repo_root();
    for p in validate::workflow_paths(&root) {
        let v = load(&p);
        assert!(
            !v["verification"].as_array().unwrap().is_empty(),
            "{}",
            p.display()
        );
        assert!(
            !v["rollback"].as_array().unwrap().is_empty(),
            "{}",
            p.display()
        );
        let related = v["related_integrations"].as_array().unwrap();
        assert!(
            !related.is_empty(),
            "{}: related_integrations 不能为空",
            p.display()
        );
        for r in related {
            let rel = r.as_str().unwrap();
            let target = root.join("integrations").join(rel).join("integration.yaml");
            assert!(
                target.is_file(),
                "{}: related_integrations 引用不存在 {rel}",
                p.display()
            );
        }
    }
}

#[test]
fn workflow_step_ids_are_unique() {
    for p in validate::workflow_paths(&repo_root()) {
        let v = load(&p);
        let mut seen = HashSet::new();
        for s in v["steps"].as_array().unwrap() {
            let id = s["id"].as_str().unwrap().to_string();
            assert!(
                seen.insert(id.clone()),
                "{}: 步骤 id 重复 {id}",
                p.display()
            );
        }
    }
}
