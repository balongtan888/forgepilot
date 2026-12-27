//! 设备画像（Profile）：声明式描述一个设备族/型号。
//! 画像文件位于 adapters/<family>/profiles/<id>.yaml。

use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct MatchRule {
    #[serde(rename = "type")]
    pub kind: String,
    pub pattern: String,
    #[serde(default)]
    pub weight: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct FirmwareProfile {
    pub source: String,
    pub verify: String,
    pub allowed_targets: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub vendor: String,
    pub family: String,
    pub display_name: String,
    pub models: Vec<String>,
    pub hardware_versions: Vec<String>,
    #[serde(rename = "match")]
    pub match_rules: Vec<MatchRule>,
    pub connection_methods: Vec<String>,
    pub capabilities: Vec<String>,
    pub firmware: FirmwareProfile,
    pub rollback_supported: bool,
    pub operations: HashMap<String, Vec<String>>,
    pub notes: String,
    pub legal_notes: String,
}

/// 在 adapters/*/profiles/<profile_id>.yaml 中查找并加载设备画像。
pub fn load_profile(profile_id: &str) -> Option<Profile> {
    let path = find_profile_path(profile_id)?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_yaml::from_str(&text).ok()
}

pub fn find_profile_path(profile_id: &str) -> Option<PathBuf> {
    if profile_id.is_empty() {
        return None;
    }
    let root = crate::repo_root().join("adapters");
    let rd = std::fs::read_dir(&root).ok()?;
    let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    dirs.sort();
    for dir in dirs {
        let p = dir.join("profiles").join(format!("{profile_id}.yaml"));
        if p.is_file() {
            return Some(p);
        }
    }
    None
}
