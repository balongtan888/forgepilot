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

fn valid_profile_id(profile_id: &str) -> bool {
    let mut chars = profile_id.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn find_profile_path(profile_id: &str) -> Option<PathBuf> {
    // Profile ids are used as file names; reject separators and `..` so a
    // caller-supplied id can never escape adapters/*/profiles/.
    if !valid_profile_id(profile_id) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_id_must_be_a_plain_slug() {
        assert!(valid_profile_id("huawei-ont"));
        assert!(valid_profile_id("generic-2"));
        for bad in [
            "",
            "..",
            "../router/profiles/openwrt-generic",
            "router/openwrt-generic",
            "router\\openwrt-generic",
            "Huawei",
            "-leading",
            "with space",
            "profile.yaml",
        ] {
            assert!(
                !valid_profile_id(bad),
                "accepted unsafe profile id: {bad:?}"
            );
            assert_eq!(find_profile_path(bad), None);
        }
    }
}
