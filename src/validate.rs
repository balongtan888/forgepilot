//! 清单校验：integrations / device profiles / workflows。
//!
//! 校验规则（与 schema 文件对齐，见各目录 _schema/*.json）：
//! - integration：必填字段、枚举、project==目录名、layer 与目录层一致、forges_links 路径存在；
//! - profile：必填字段、文件名==id、family 枚举、match 规则/连接方式/能力非空；
//! - workflow：stage==目录名、L3/L4 步骤必须 requires_confirmation=true、related_integrations 存在。

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const INTEGRATION_LAYERS: &[&str] = &[
    "ai-agent",
    "computer-use",
    "browser",
    "firmware",
    "networking",
    "development",
    "mcp",
];
pub const INTEGRATION_MODES: &[&str] = &["mcp", "cli", "subprocess", "http-api", "deploy"];
pub const MATURITY: &[&str] = &["stable", "beta", "experimental", "deprecated"];
pub const PROFILE_FAMILIES: &[&str] = &["ont", "router", "switch", "generic"];
pub const MATCH_TYPES: &[&str] = &[
    "http_title_regex",
    "ssh_banner_regex",
    "snmp_sysdescr_regex",
    "mdns_regex",
    "mac_oui_regex",
    "html_text_regex",
];
pub const CONNECTION_METHODS: &[&str] = &[
    "ssh", "telnet", "serial", "http", "https", "tr069", "tftp", "snmp", "usb",
];
pub const WORKFLOW_STAGES: &[&str] = &[
    "computer-use",
    "development",
    "firmware",
    "flashing",
    "configuration",
    "maintenance",
];
pub const FORBIDDEN_CAPABILITY_TERMS: &[&str] =
    &["bypass", "exploit", "privilege-escalation", "crack"];

const INTEGRATION_REQUIRED: &[&str] = &[
    "schema_version",
    "project",
    "repo",
    "url",
    "layer",
    "license_spdx",
    "language",
    "stars_snapshot",
    "last_pushed",
    "integration_mode",
    "local_only",
    "commercial_api_required",
    "maturity",
    "capabilities",
    "forges_links",
    "notes",
];
const INTEGRATION_ALLOWED: &[&str] = &[
    "schema_version",
    "project",
    "repo",
    "url",
    "layer",
    "license_spdx",
    "license_file",
    "language",
    "stars_snapshot",
    "last_pushed",
    "integration_mode",
    "local_only",
    "commercial_api_required",
    "maturity",
    "capabilities",
    "forges_links",
    "install",
    "config_refs",
    "notes",
];
const PROFILE_REQUIRED: &[&str] = &[
    "id",
    "vendor",
    "family",
    "display_name",
    "match",
    "connection_methods",
    "capabilities",
];
const WORKFLOW_REQUIRED: &[&str] = &[
    "schema_version",
    "id",
    "name",
    "stage",
    "description",
    "trigger",
    "steps",
    "verification",
];
const WORKFLOW_ALLOWED: &[&str] = &[
    "schema_version",
    "id",
    "name",
    "stage",
    "description",
    "trigger",
    "inputs",
    "steps",
    "verification",
    "rollback",
    "related_integrations",
];
const STEP_REQUIRED: &[&str] = &["id", "action", "description"];
const STEP_ALLOWED: &[&str] = &[
    "id",
    "action",
    "description",
    "tool",
    "risk",
    "requires_confirmation",
    "on_failure",
];

fn sorted_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

pub fn integration_manifest_paths(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for layer_dir in sorted_dirs(&root.join("integrations")) {
        let Some(name) = layer_dir.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if name.starts_with('_') {
            continue;
        }
        for proj_dir in sorted_dirs(&layer_dir) {
            let p = proj_dir.join("integration.yaml");
            if p.is_file() {
                out.push(p);
            }
        }
    }
    out
}

pub fn profile_paths(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for fam_dir in sorted_dirs(&root.join("adapters")) {
        let profiles = fam_dir.join("profiles");
        if !profiles.is_dir() {
            continue;
        }
        let mut files: Vec<PathBuf> = fs::read_dir(&profiles)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("yaml"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        out.extend(files);
    }
    out
}

pub fn workflow_paths(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for stage_dir in sorted_dirs(&root.join("workflows")) {
        let Some(name) = stage_dir.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if name.starts_with('_') {
            continue;
        }
        let mut files: Vec<PathBuf> = fs::read_dir(&stage_dir)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .map(|n| n.ends_with(".workflow.yaml"))
                            .unwrap_or(false)
                    })
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        out.extend(files);
    }
    out
}

fn load_yaml(path: &Path) -> std::result::Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读取失败 {}: {e}", path.display()))?;
    serde_yaml::from_str::<Value>(&text)
        .map_err(|e| format!("YAML 解析失败 {}: {e}", path.display()))
}

fn id_ok(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn repo_ok(s: &str) -> bool {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() != 2 || parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..") {
        return false;
    }
    parts.iter().all(|p| {
        p.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    })
}

/// Manifest path references must stay inside the repository: relative,
/// slash-separated, without `..` or a Windows drive/root prefix.
fn relative_repo_path_ok(s: &str) -> bool {
    if s.is_empty() || s.contains('\\') || s.chars().any(char::is_control) {
        return false;
    }
    let path = Path::new(s);
    let mut has_normal = false;
    for c in path.components() {
        match c {
            std::path::Component::Normal(_) => has_normal = true,
            std::path::Component::CurDir => {}
            _ => return false,
        }
    }
    has_normal
}

fn date_ok(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let year = (b[0] - b'0') as u32 * 1000
        + (b[1] - b'0') as u32 * 100
        + (b[2] - b'0') as u32 * 10
        + (b[3] - b'0') as u32;
    let month = (b[5] - b'0') as u32 * 10 + (b[6] - b'0') as u32;
    let day = (b[8] - b'0') as u32 * 10 + (b[9] - b'0') as u32;
    if year == 0 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day)
}

fn str_field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn rel_root_for(path: &Path) -> PathBuf {
    // path = <root>/integrations/<layer>/<project>/integration.yaml → root 向上 4 层
    let mut root = path.to_path_buf();
    for _ in 0..4 {
        root.pop();
    }
    root
}

/// A manifest reference must exist and resolve inside the repository root.
/// `Path::exists` follows symlinks, so a link inside the repo pointing at an
/// arbitrary host file would otherwise pass validation and leak file existence.
fn repo_path_exists_inside(root: &Path, rel: &str) -> bool {
    let Ok(root_canon) = fs::canonicalize(root) else {
        return false;
    };
    let Ok(candidate) = fs::canonicalize(root.join(rel)) else {
        return false;
    };
    candidate.starts_with(root_canon) && candidate.is_file()
}

/// Discovered manifest files themselves must resolve inside the repository.
/// `sorted_dirs` / `is_file` follow symlinks, so a link inside `adapters/`,
/// `workflows/` or `integrations/` pointing at a host file outside the repo
/// would otherwise be read and validated as if it were a repository manifest.
fn manifest_escapes_root(path: &Path, root: &Path) -> bool {
    match (fs::canonicalize(root), fs::canonicalize(path)) {
        (Ok(root_canon), Ok(path_canon)) => !path_canon.starts_with(root_canon),
        _ => false,
    }
}

pub fn validate_integration(path: &Path) -> Vec<String> {
    let mut errs = Vec::new();
    let root = rel_root_for(path);
    let rel = path
        .strip_prefix(&root)
        .unwrap_or(path)
        .display()
        .to_string();
    if manifest_escapes_root(path, &root) {
        return vec![format!("{rel}: 清单文件解析到仓库外")];
    }
    let v = match load_yaml(path) {
        Ok(v) => v,
        Err(e) => return vec![e],
    };
    let Some(obj) = v.as_object() else {
        return vec![format!("{rel}: 顶层必须是映射")];
    };
    let dir_name = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let layer_dir = path
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("");

    for k in INTEGRATION_REQUIRED {
        if !obj.contains_key(*k) {
            errs.push(format!("{rel}: 缺少必填字段 {k}"));
        }
    }
    for k in obj.keys() {
        if !INTEGRATION_ALLOWED.contains(&k.as_str()) {
            errs.push(format!("{rel}: 未知字段 {k}（additionalProperties=false）"));
        }
    }
    if obj.get("schema_version").and_then(Value::as_u64) != Some(1) {
        errs.push(format!("{rel}: schema_version 必须为 1"));
    }
    if str_field(&v, "project") != Some(dir_name) {
        errs.push(format!("{rel}: project 必须等于目录名 {dir_name:?}"));
    }
    if !str_field(&v, "project").map(id_ok).unwrap_or(false) {
        errs.push(format!("{rel}: project 不符合 ^[a-z0-9][a-z0-9-]*$"));
    }
    if !str_field(&v, "repo").map(repo_ok).unwrap_or(false) {
        errs.push(format!("{rel}: repo 必须形如 owner/name"));
    }
    let url_ok = match (str_field(&v, "repo"), str_field(&v, "url")) {
        (Some(repo), Some(url)) if repo_ok(repo) => url == format!("https://github.com/{repo}"),
        _ => false,
    };
    if !url_ok {
        errs.push(format!(
            "{rel}: url 必须与 repo 一致（https://github.com/<owner>/<name>）"
        ));
    }
    let layer = str_field(&v, "layer").unwrap_or("");
    if !INTEGRATION_LAYERS.contains(&layer) {
        errs.push(format!("{rel}: layer={layer:?} 不在枚举内"));
    }
    let allowed_layers: &[&str] = match layer_dir {
        "ai-agents" => &["ai-agent", "mcp"],
        "computer-use" => &["computer-use"],
        "browser" => &["browser"],
        "firmware" => &["firmware"],
        "networking" => &["networking"],
        "development" => &["development"],
        other => {
            errs.push(format!("{rel}: 未知的 layer 目录 {other:?}"));
            &[]
        }
    };
    if !layer.is_empty() && !allowed_layers.contains(&layer) {
        errs.push(format!(
            "{rel}: layer={layer:?} 与目录 {layer_dir:?} 不匹配（允许: {allowed_layers:?}）"
        ));
    }
    if str_field(&v, "license_spdx")
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
    {
        errs.push(format!("{rel}: license_spdx 不能为空"));
    }
    if str_field(&v, "language")
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
    {
        errs.push(format!("{rel}: language 不能为空"));
    }
    match v.get("stars_snapshot").and_then(Value::as_u64) {
        Some(_) => {}
        None => errs.push(format!("{rel}: stars_snapshot 必须是非负整数")),
    }
    if !str_field(&v, "last_pushed").map(date_ok).unwrap_or(false) {
        errs.push(format!("{rel}: last_pushed 必须形如 YYYY-MM-DD"));
    }
    let mode = str_field(&v, "integration_mode").unwrap_or("");
    if !INTEGRATION_MODES.contains(&mode) {
        errs.push(format!(
            "{rel}: integration_mode={mode:?} 不在枚举内 {INTEGRATION_MODES:?}"
        ));
    }
    for b in ["local_only", "commercial_api_required"] {
        if !v.get(b).map(Value::is_boolean).unwrap_or(false) {
            errs.push(format!("{rel}: {b} 必须是布尔值"));
        }
    }
    let maturity = str_field(&v, "maturity").unwrap_or("");
    if !MATURITY.contains(&maturity) {
        errs.push(format!("{rel}: maturity={maturity:?} 不在枚举内"));
    }
    match v.get("capabilities").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            for c in arr {
                match c.as_str() {
                    Some(s) if !s.trim().is_empty() => {
                        let lower = s.to_lowercase();
                        if FORBIDDEN_CAPABILITY_TERMS.iter().any(|t| lower.contains(t)) {
                            errs.push(format!("{rel}: capabilities 含有禁止的能力词 {s:?}"));
                        }
                    }
                    _ => errs.push(format!("{rel}: capabilities 元素必须是非空字符串")),
                }
            }
        }
        _ => errs.push(format!("{rel}: capabilities 必须是非空数组")),
    }
    match v.get("forges_links").and_then(Value::as_array) {
        Some(arr) => {
            for l in arr {
                match l.as_str() {
                    Some(s) if !relative_repo_path_ok(s) => {
                        errs.push(format!("{rel}: forges_links 必须是仓库内相对路径: {s}"))
                    }
                    Some(s) if !repo_path_exists_inside(&root, s) => {
                        errs.push(format!("{rel}: forges_links 路径不存在或解析到仓库外: {s}"))
                    }
                    Some(_) => {}
                    None => errs.push(format!("{rel}: forges_links 元素必须是字符串")),
                }
            }
        }
        None => errs.push(format!("{rel}: forges_links 必须是数组")),
    }
    if str_field(&v, "notes")
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
    {
        errs.push(format!("{rel}: notes 不能为空"));
    }
    if let Some(refs) = v.get("config_refs") {
        match refs.as_array() {
            Some(arr) => {
                for r in arr {
                    match r.as_str() {
                        Some(s) if !relative_repo_path_ok(s) => {
                            errs.push(format!("{rel}: config_refs 必须是仓库内相对路径: {s}"))
                        }
                        Some(s) if !repo_path_exists_inside(&root, s) => {
                            errs.push(format!("{rel}: config_refs 路径不存在或解析到仓库外: {s}"));
                        }
                        Some(_) => {}
                        None => errs.push(format!("{rel}: config_refs 元素必须是字符串")),
                    }
                }
            }
            None => errs.push(format!("{rel}: config_refs 必须是数组")),
        }
    }
    errs
}

pub fn validate_profile(path: &Path) -> Vec<String> {
    let root = path.ancestors().nth(4).unwrap_or_else(|| Path::new("."));
    validate_profile_in(path, root)
}

fn validate_profile_in(path: &Path, root: &Path) -> Vec<String> {
    let mut errs = Vec::new();
    let rel = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string();
    if manifest_escapes_root(path, root) {
        return vec![format!("{rel}: 清单文件解析到仓库外")];
    }
    let v = match load_yaml(path) {
        Ok(v) => v,
        Err(e) => return vec![e],
    };
    let Some(obj) = v.as_object() else {
        return vec![format!("{rel}: 顶层必须是映射")];
    };
    for k in PROFILE_REQUIRED {
        if !obj.contains_key(*k) {
            errs.push(format!("{rel}: 缺少必填字段 {k}"));
        }
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if str_field(&v, "id") != Some(stem) {
        errs.push(format!("{rel}: id 必须等于文件名 {stem:?}"));
    }
    let family = str_field(&v, "family").unwrap_or("");
    if !PROFILE_FAMILIES.contains(&family) {
        errs.push(format!("{rel}: family={family:?} 不在枚举内"));
    }
    for s in ["vendor", "display_name"] {
        if str_field(&v, s)
            .map(|x| x.trim().is_empty())
            .unwrap_or(true)
        {
            errs.push(format!("{rel}: {s} 不能为空"));
        }
    }
    match v.get("match").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            for rule in arr {
                let t = str_field(rule, "type").unwrap_or("");
                let p = str_field(rule, "pattern").unwrap_or("");
                if !MATCH_TYPES.contains(&t) {
                    errs.push(format!("{rel}: match.type={t:?} 不在枚举内"));
                }
                if p.trim().is_empty() {
                    errs.push(format!("{rel}: match.pattern 不能为空"));
                } else if MATCH_TYPES.contains(&t) {
                    // Match rules are regexes compiled with `(?i)` by the
                    // adapter. Reject invalid patterns at validation time
                    // instead of letting detection silently never match.
                    if let Err(e) = regex::Regex::new(&format!("(?i){p}")) {
                        errs.push(format!(
                            "{rel}: match.pattern 不是合法正则表达式 {p:?}: {e}"
                        ));
                    }
                }
                if let Some(weight) = rule.get("weight").filter(|w| !w.is_null()) {
                    match weight.as_f64() {
                        Some(w) if w.is_finite() && (0.0..=1.0).contains(&w) => {}
                        _ => errs.push(format!("{rel}: match.weight 必须是 0 到 1 之间的有限数字")),
                    }
                }
            }
        }
        _ => errs.push(format!("{rel}: match 必须是非空数组")),
    }
    match v.get("connection_methods").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            for m in arr {
                let s = m.as_str().unwrap_or("");
                if !CONNECTION_METHODS.contains(&s) {
                    errs.push(format!("{rel}: connection_methods 含未知值 {s:?}"));
                }
            }
        }
        _ => errs.push(format!("{rel}: connection_methods 必须是非空数组")),
    }
    match v.get("capabilities").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            for c in arr {
                if c.as_str().map(|s| s.trim().is_empty()).unwrap_or(true) {
                    errs.push(format!("{rel}: capabilities 元素必须是非空字符串"));
                }
            }
        }
        _ => errs.push(format!("{rel}: capabilities 必须是非空数组")),
    }
    errs
}

pub fn validate_workflow(path: &Path) -> Vec<String> {
    let root = path.ancestors().nth(3).unwrap_or_else(|| Path::new("."));
    validate_workflow_in(path, root)
}

fn validate_workflow_in(path: &Path, root: &Path) -> Vec<String> {
    let mut errs = Vec::new();
    let rel = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string();
    if manifest_escapes_root(path, root) {
        return vec![format!("{rel}: 清单文件解析到仓库外")];
    }
    let v = match load_yaml(path) {
        Ok(v) => v,
        Err(e) => return vec![e],
    };
    let Some(obj) = v.as_object() else {
        return vec![format!("{rel}: 顶层必须是映射")];
    };
    let stage_dir = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("");

    for k in WORKFLOW_REQUIRED {
        if !obj.contains_key(*k) {
            errs.push(format!("{rel}: 缺少必填字段 {k}"));
        }
    }
    for k in obj.keys() {
        if !WORKFLOW_ALLOWED.contains(&k.as_str()) {
            errs.push(format!("{rel}: 未知字段 {k}（additionalProperties=false）"));
        }
    }
    if obj.get("schema_version").and_then(Value::as_u64) != Some(1) {
        errs.push(format!("{rel}: schema_version 必须为 1"));
    }
    if !str_field(&v, "id").map(id_ok).unwrap_or(false) {
        errs.push(format!("{rel}: id 不符合 ^[a-z0-9][a-z0-9-]*$"));
    }
    let stage = str_field(&v, "stage").unwrap_or("");
    if !WORKFLOW_STAGES.contains(&stage) {
        errs.push(format!("{rel}: stage={stage:?} 不在枚举内"));
    }
    if stage != stage_dir {
        errs.push(format!(
            "{rel}: stage={stage:?} 必须等于目录名 {stage_dir:?}"
        ));
    }
    for s in ["name", "description", "trigger"] {
        if str_field(&v, s)
            .map(|x| x.trim().is_empty())
            .unwrap_or(true)
        {
            errs.push(format!("{rel}: {s} 不能为空"));
        }
    }
    if let Some(inputs) = v.get("inputs") {
        match inputs.as_array() {
            Some(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    if item.as_str().map(|s| s.trim().is_empty()).unwrap_or(true) {
                        errs.push(format!("{rel}: inputs[{i}] 必须是非空字符串"));
                    }
                }
            }
            None => errs.push(format!("{rel}: inputs 必须是字符串数组")),
        }
    }

    let mut ids: Vec<String> = Vec::new();
    match v.get("steps").and_then(Value::as_array) {
        Some(steps) if !steps.is_empty() => {
            for (i, step) in steps.iter().enumerate() {
                let Some(sobj) = step.as_object() else {
                    errs.push(format!("{rel}: steps[{i}] 必须是映射"));
                    continue;
                };
                for k in STEP_REQUIRED {
                    if !sobj.contains_key(*k) {
                        errs.push(format!("{rel}: steps[{i}] 缺少必填字段 {k}"));
                    } else if str_field(step, k)
                        .map(|s| s.trim().is_empty())
                        .unwrap_or(true)
                    {
                        errs.push(format!("{rel}: steps[{i}].{k} 必须是非空字符串"));
                    }
                }
                for k in sobj.keys() {
                    if !STEP_ALLOWED.contains(&k.as_str()) {
                        errs.push(format!("{rel}: steps[{i}] 未知字段 {k}"));
                    }
                }
                let sid = str_field(step, "id").map(str::trim).unwrap_or("");
                if !sid.is_empty() {
                    if ids.iter().any(|x| x == sid) {
                        errs.push(format!("{rel}: steps 里 id 重复: {sid}"));
                    }
                    ids.push(sid.to_string());
                }
                for k in ["tool", "on_failure"] {
                    if let Some(value) = sobj.get(k) {
                        if value.as_str().map(|s| s.trim().is_empty()).unwrap_or(true) {
                            errs.push(format!("{rel}: steps[{i}].{k} 必须是非空字符串"));
                        }
                    }
                }
                let risk = match sobj.get("risk") {
                    None => "",
                    Some(value) => match value.as_str() {
                        Some(r) if RiskStr::parse(r).is_some() => r,
                        Some(r) => {
                            errs.push(format!("{rel}: steps[{i}].risk={r:?} 不在枚举内"));
                            ""
                        }
                        None => {
                            errs.push(format!("{rel}: steps[{i}].risk 必须是字符串枚举"));
                            ""
                        }
                    },
                };
                if let Some(value) = sobj.get("requires_confirmation") {
                    if !value.is_boolean() {
                        errs.push(format!(
                            "{rel}: steps[{i}].requires_confirmation 必须是布尔值"
                        ));
                    }
                }
                if (risk == "L3_commit" || risk == "L4_destructive")
                    && step.get("requires_confirmation").and_then(Value::as_bool) != Some(true)
                {
                    errs.push(format!(
                        "{rel}: steps[{i}]（id={sid}）风险 {risk} 必须设置 requires_confirmation: true"
                    ));
                }
            }
        }
        _ => errs.push(format!("{rel}: steps 必须是非空数组")),
    }
    match v.get("verification").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            if arr
                .iter()
                .any(|x| x.as_str().map(|s| s.trim().is_empty()).unwrap_or(true))
            {
                errs.push(format!("{rel}: verification 元素必须是非空字符串"));
            }
        }
        _ => errs.push(format!("{rel}: verification 必须是非空数组")),
    }
    match v.get("rollback").and_then(Value::as_array) {
        Some(arr) if !arr.is_empty() => {
            if arr
                .iter()
                .any(|x| x.as_str().map(|s| s.trim().is_empty()).unwrap_or(true))
            {
                errs.push(format!("{rel}: rollback 元素必须是非空字符串"));
            }
        }
        _ => errs.push(format!(
            "{rel}: rollback 必须是非空数组（失败时必须可回滚）"
        )),
    }
    if let Some(value) = v.get("related_integrations") {
        match value.as_array() {
            Some(arr) => {
                for r in arr {
                    let Some(s) = r.as_str() else {
                        errs.push(format!("{rel}: related_integrations 元素必须是字符串"));
                        continue;
                    };
                    let valid_ref = s
                        .split_once('/')
                        .is_some_and(|(layer, id)| id_ok(layer) && id_ok(id));
                    if !valid_ref {
                        errs.push(format!(
                            "{rel}: related_integrations 必须是合法的 <layer>/<id> 集成引用（小写字母、数字、连字符）: {s:?}"
                        ));
                        continue;
                    }
                    let target = format!("integrations/{s}/integration.yaml");
                    if !repo_path_exists_inside(root, &target) {
                        errs.push(format!(
                            "{rel}: related_integrations 引用不存在或解析到仓库外: {s}"
                        ));
                    }
                }
            }
            None => errs.push(format!("{rel}: related_integrations 必须是数组")),
        }
    }
    errs
}

struct RiskStr;
impl RiskStr {
    fn parse(s: &str) -> Option<()> {
        match s {
            "L0_read" | "L1_navigate" | "L2_input" | "L3_commit" | "L4_destructive" => Some(()),
            _ => None,
        }
    }
}

pub fn validate_all() -> Vec<String> {
    let root = crate::repo_root();
    validate_in(&root)
}

pub fn validate_in(root: &std::path::Path) -> Vec<String> {
    let mut errs = Vec::new();
    for p in integration_manifest_paths(root) {
        errs.extend(
            validate_integration(&p)
                .into_iter()
                .map(|e| format!("[integration] {e}")),
        );
    }
    for p in profile_paths(root) {
        errs.extend(
            validate_profile_in(&p, root)
                .into_iter()
                .map(|e| format!("[profile] {e}")),
        );
    }
    for p in workflow_paths(root) {
        errs.extend(
            validate_workflow_in(&p, root)
                .into_iter()
                .map(|e| format!("[workflow] {e}")),
        );
    }
    errs
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn id_and_date_rules() {
        assert!(id_ok("openwrt-router"));
        assert!(!id_ok("Openwrt"));
        assert!(repo_ok("owner/name"));
        assert!(!repo_ok("owner/name/extra"));
        assert!(!repo_ok("../evil"));
        assert!(!repo_ok("./demo"));
        assert!(!repo_ok("owner/.."));
        assert!(!repo_ok("owner/."));
        assert!(date_ok("2026-12-27"));
        assert!(date_ok("2024-02-29"));
        assert!(!date_ok("2026-02-29"));
        assert!(!date_ok("2026-04-31"));
        assert!(!date_ok("2026-13-01"));
        assert!(!date_ok("0000-01-01"));
        assert!(!date_ok("2026/12/27"));
    }
}

#[cfg(test)]
mod root_scope_tests {
    use super::*;

    #[test]
    fn manifest_paths_cannot_escape_the_repository() {
        let root =
            std::env::temp_dir().join(format!("forgepilot-validate-escape-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let outside = root
            .parent()
            .unwrap()
            .join(format!("forgepilot-secret-{}.txt", std::process::id()));
        fs::write(&outside, "secret").unwrap();
        let manifest = root.join("integrations/networking/demo/integration.yaml");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(
            &manifest,
            "schema_version: 1\nproject: demo\nrepo: owner/demo\nurl: https://github.com/owner/demo\nlayer: networking\nlicense_spdx: MIT\nlanguage: Rust\nstars_snapshot: 1\nlast_pushed: 2026-12-27\nintegration_mode: cli\nlocal_only: true\ncommercial_api_required: false\nmaturity: stable\ncapabilities: [status]\nforges_links: [../forgepilot-secret.txt]\nconfig_refs: [/etc/hosts]\nnotes: demo\n",
        )
        .unwrap();
        let errs = validate_integration(&manifest);
        assert!(
            errs.iter()
                .any(|e| e.contains("forges_links 必须是仓库内相对路径")),
            "{errs:?}"
        );
        assert!(
            errs.iter()
                .any(|e| e.contains("config_refs 必须是仓库内相对路径")),
            "{errs:?}"
        );
        assert!(relative_repo_path_ok("configs/demo.yaml"));
        assert!(!relative_repo_path_ok(""));
        assert!(!relative_repo_path_ok("/etc/hosts"));
        assert!(!relative_repo_path_ok("configs/../../Cargo.toml"));
        assert!(!relative_repo_path_ok("configs\\demo.yaml"));
        assert!(!relative_repo_path_ok("."));
        assert!(!relative_repo_path_ok("./"));
        assert!(!relative_repo_path_ok("./."));
        assert!(relative_repo_path_ok("./configs/demo.yaml"));
        let _ = fs::remove_file(&outside);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn manifest_refs_must_point_to_files_not_directories() {
        let root =
            std::env::temp_dir().join(format!("forgepilot-validate-dirref-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let manifest = root.join("integrations/networking/demo/integration.yaml");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("docs/guide.md"), "ok").unwrap();
        fs::write(
            &manifest,
            "schema_version: 1\nproject: demo\nrepo: owner/demo\nurl: https://github.com/owner/demo\nlayer: networking\nlicense_spdx: MIT\nlanguage: Rust\nstars_snapshot: 1\nlast_pushed: 2026-12-27\nintegration_mode: cli\nlocal_only: true\ncommercial_api_required: false\nmaturity: stable\ncapabilities: [status]\nforges_links: [docs, docs/guide.md]\nconfig_refs: [docs]\nnotes: demo\n",
        )
        .unwrap();
        let errs = validate_integration(&manifest);
        assert!(
            errs.iter()
                .any(|e| e.contains("forges_links") && e.contains("docs") && !e.contains("guide.md")),
            "directory reference must be rejected: {errs:?}"
        );
        assert!(
            errs.iter().any(|e| e.contains("config_refs") && e.contains("docs")),
            "directory config_ref must be rejected: {errs:?}"
        );
        assert!(
            !errs.iter().any(|e| e.contains("docs/guide.md")),
            "regular file reference must stay valid: {errs:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn manifest_url_must_match_repo_and_dot_repo_segments_are_rejected() {
        let root =
            std::env::temp_dir().join(format!("forgepilot-validate-urlrepo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let manifest = root.join("integrations/networking/demo/integration.yaml");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        let base = "schema_version: 1\nproject: demo\nrepo: {repo}\nurl: {url}\nlayer: networking\nlicense_spdx: MIT\nlanguage: Rust\nstars_snapshot: 1\nlast_pushed: 2026-12-27\nintegration_mode: cli\nlocal_only: true\ncommercial_api_required: false\nmaturity: stable\ncapabilities: [status]\nforges_links: []\nnotes: demo\n";
        fs::write(
            &manifest,
            base.replace("{repo}", "owner/demo")
                .replace("{url}", "https://github.com/other/demo"),
        )
        .unwrap();
        let errs = validate_integration(&manifest);
        assert!(
            errs.iter().any(|e| e.contains("url 必须与 repo 一致")),
            "mismatched url must be rejected: {errs:?}"
        );

        fs::write(
            &manifest,
            base.replace("{repo}", "../escape")
                .replace("{url}", "https://github.com/../escape"),
        )
        .unwrap();
        let errs = validate_integration(&manifest);
        assert!(
            errs.iter().any(|e| e.contains("repo 必须形如 owner/name")),
            "dot-segment repo must be rejected: {errs:?}"
        );
        assert!(
            errs.iter().any(|e| e.contains("url 必须与 repo 一致")),
            "dot-segment repo URL must be rejected too: {errs:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_profile_regex_is_rejected() {
        let root =
            std::env::temp_dir().join(format!("forgepilot-validate-regex-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let profile = root.join("adapters/router/profiles/bad-regex.yaml");
        fs::create_dir_all(profile.parent().unwrap()).unwrap();
        fs::write(
            &profile,
            "id: bad-regex\nvendor: Acme\nfamily: router\ndisplay_name: Bad\nmatch:\n  - type: http_title_regex\n    pattern: \"[unclosed\"\nconnection_methods: [https]\ncapabilities: [status]\n",
        )
        .unwrap();
        let errs = validate_in(&root);
        assert!(
            errs.iter()
                .any(|e| e.contains("match.pattern") && e.contains("不是合法正则表达式")),
            "invalid regex must fail validation: {errs:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_weight_and_traversal_related_integration_are_rejected() {
        let root =
            std::env::temp_dir().join(format!("forgepilot-validate-weight-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let profile = root.join("adapters/router/profiles/demo.yaml");
        let workflow = root.join("workflows/configuration/demo.workflow.yaml");
        let escaped = root.join("escape/integration.yaml");
        fs::create_dir_all(profile.parent().unwrap()).unwrap();
        fs::create_dir_all(workflow.parent().unwrap()).unwrap();
        fs::create_dir_all(escaped.parent().unwrap()).unwrap();
        fs::write(
            &profile,
            "id: demo\nvendor: Acme\nfamily: router\ndisplay_name: Demo\nmatch:\n  - type: http_title_regex\n    pattern: Demo\n    weight: 1.5\nconnection_methods: [https]\ncapabilities: [status]\n",
        )
        .unwrap();
        fs::write(
            &workflow,
            "schema_version: 1\nid: demo-flow\nname: Demo\nstage: configuration\ndescription: Demo\ntrigger: manual\nsteps:\n  - id: s1\n    action: read\n    description: read only\nverification: [ok]\nrollback: [none]\nrelated_integrations: [../escape]\n",
        )
        .unwrap();
        fs::write(&escaped, "schema_version: 1\n").unwrap();
        let errs = validate_in(&root);
        assert!(
            errs.iter().any(|e| e.contains("match.weight")),
            "out-of-range weight must fail validation: {errs:?}"
        );
        assert!(
            errs.iter()
                .any(|e| e.contains("related_integrations") && e.contains("集成引用")),
            "path traversal reference must fail validation: {errs:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn malformed_workflow_field_types_are_rejected() {
        let root = std::env::temp_dir().join(format!(
            "forgepilot-validate-step-types-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let workflow = root.join("workflows/configuration/demo.workflow.yaml");
        fs::create_dir_all(workflow.parent().unwrap()).unwrap();
        fs::write(
            &workflow,
            "schema_version: 1\nid: demo-flow\nname: Demo\nstage: configuration\ndescription: Demo\ntrigger: manual\ninputs: [null]\nsteps:\n  - id: \"\"\n    action: 123\n    description: read only\n    tool: 5\n    risk: null\n    requires_confirmation: \"yes\"\n    on_failure: []\nverification: [ok]\nrollback: [null]\nrelated_integrations: networking/demo\n",
        )
        .unwrap();
        let errs = validate_in(&root);
        for needle in [
            "inputs[0] 必须是非空字符串",
            "steps[0].id 必须是非空字符串",
            "steps[0].action 必须是非空字符串",
            "steps[0].tool 必须是非空字符串",
            "steps[0].risk 必须是字符串枚举",
            "steps[0].requires_confirmation 必须是布尔值",
            "steps[0].on_failure 必须是非空字符串",
            "rollback 元素必须是非空字符串",
            "related_integrations 必须是数组",
        ] {
            assert!(
                errs.iter().any(|e| e.contains(needle)),
                "missing {needle:?} in {errs:?}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_manifest_ref_outside_repo_is_rejected() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!(
            "forgepilot-validate-symlink-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let outside = root.parent().unwrap().join(format!(
            "forgepilot-symlink-secret-{}.txt",
            std::process::id()
        ));
        fs::write(&outside, "secret").unwrap();
        let manifest = root.join("integrations/networking/demo/integration.yaml");
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("real.txt"), "ok").unwrap();
        symlink(&outside, root.join("docs/secret.txt")).unwrap();
        symlink("../real.txt", root.join("docs/ok.txt")).unwrap();
        fs::write(
            &manifest,
            "schema_version: 1\nproject: demo\nrepo: owner/demo\nurl: https://github.com/owner/demo\nlayer: networking\nlicense_spdx: MIT\nlanguage: Rust\nstars_snapshot: 1\nlast_pushed: 2026-12-27\nintegration_mode: cli\nlocal_only: true\ncommercial_api_required: false\nmaturity: stable\ncapabilities: [status]\nforges_links: [docs/ok.txt, docs/secret.txt]\nconfig_refs: [docs/secret.txt]\nnotes: demo\n",
        )
        .unwrap();
        let errs = validate_integration(&manifest);
        assert!(
            errs.iter()
                .any(|e| e.contains("forges_links") && e.contains("docs/secret.txt")),
            "escape symlink must be rejected: {errs:?}"
        );
        assert!(
            errs.iter()
                .any(|e| e.contains("config_refs") && e.contains("docs/secret.txt")),
            "escape symlink config ref must be rejected: {errs:?}"
        );
        assert!(
            !errs.iter().any(|e| e.contains("docs/ok.txt")),
            "in-repo symlink must remain valid: {errs:?}"
        );
        let _ = fs::remove_file(&outside);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn related_integration_symlink_outside_repo_is_rejected() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!(
            "forgepilot-validate-related-symlink-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let outside = root
            .parent()
            .unwrap()
            .join(format!("forgepilot-related-secret-{}", std::process::id()));
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("integration.yaml"), "schema_version: 1\n").unwrap();
        let workflow = root.join("workflows/configuration/demo.workflow.yaml");
        fs::create_dir_all(workflow.parent().unwrap()).unwrap();
        let link_parent = root.join("integrations/networking");
        fs::create_dir_all(&link_parent).unwrap();
        symlink(&outside, link_parent.join("evil")).unwrap();
        fs::write(
            &workflow,
            "schema_version: 1\nid: demo-flow\nname: Demo\nstage: configuration\ndescription: Demo\ntrigger: manual\nsteps:\n  - id: s1\n    action: read\n    description: read only\nverification: [ok]\nrollback: [none]\nrelated_integrations: [networking/evil]\n",
        )
        .unwrap();
        let errs = validate_workflow(&workflow);
        assert!(
            errs.iter()
                .any(|e| e.contains("related_integrations") && e.contains("解析到仓库外")),
            "symlink escaping repo must be rejected: {errs:?}"
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_manifest_files_outside_repo_are_rejected() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!(
            "forgepilot-validate-manifest-symlink-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let outside = root.parent().unwrap().join(format!(
            "forgepilot-manifest-outside-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(outside.join("profiles")).unwrap();
        fs::create_dir_all(outside.join("configuration")).unwrap();
        fs::create_dir_all(outside.join("networking")).unwrap();
        let profile_out = outside.join("profiles/leak.yaml");
        let workflow_out = outside.join("configuration/leak.workflow.yaml");
        let integration_out = outside.join("networking/integration.yaml");
        fs::write(
            &profile_out,
            "id: leak\nvendor: Acme\nfamily: router\ndisplay_name: Leak\nmatch:\n  - type: http_title_regex\n    pattern: Leak\nconnection_methods: [https]\ncapabilities: [status]\n",
        )
        .unwrap();
        fs::write(
            &workflow_out,
            "schema_version: 1\nid: leak-flow\nname: Leak\nstage: configuration\ndescription: Leak\ntrigger: manual\nsteps:\n  - id: s1\n    action: read\n    description: read only\nverification: [ok]\nrollback: [none]\n",
        )
        .unwrap();
        fs::write(
            &integration_out,
            "schema_version: 1\nproject: leak\nrepo: owner/leak\nurl: https://github.com/owner/leak\nlayer: networking\nlicense_spdx: MIT\nlanguage: Rust\nstars_snapshot: 1\nlast_pushed: 2026-12-27\nintegration_mode: cli\nlocal_only: true\ncommercial_api_required: false\nmaturity: stable\ncapabilities: [status]\nforges_links: [notes.md]\nnotes: leak\n",
        )
        .unwrap();

        let profile_link = root.join("adapters/router/profiles/leak.yaml");
        let workflow_link = root.join("workflows/configuration/leak.workflow.yaml");
        let integration_link = root.join("integrations/networking/leak/integration.yaml");
        fs::create_dir_all(profile_link.parent().unwrap()).unwrap();
        fs::create_dir_all(workflow_link.parent().unwrap()).unwrap();
        fs::create_dir_all(integration_link.parent().unwrap()).unwrap();
        symlink(&profile_out, &profile_link).unwrap();
        symlink(&workflow_out, &workflow_link).unwrap();
        symlink(&integration_out, &integration_link).unwrap();

        let errs = validate_in(&root);
        for kind in ["profile", "workflow", "integration"] {
            assert!(
                errs.iter()
                    .any(|e| e.starts_with(&format!("[{kind}]")) && e.contains("解析到仓库外")),
                "{kind} symlink to outside file must be rejected: {errs:?}"
            );
        }
        assert!(
            !errs.iter().any(|e| e.contains("leak-flow") || e.contains("project: leak")),
            "outside manifest contents must not be parsed: {errs:?}"
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn validate_in_uses_supplied_root_for_profiles_and_workflows() {
        let root = std::env::temp_dir().join(format!("forgepilot-validate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let profile = root.join("adapters/router/profiles/demo.yaml");
        let workflow = root.join("workflows/configuration/demo.workflow.yaml");
        fs::create_dir_all(profile.parent().unwrap()).unwrap();
        fs::create_dir_all(workflow.parent().unwrap()).unwrap();
        fs::write(
            &profile,
            "id: demo\nvendor: Acme\nfamily: router\ndisplay_name: Demo\nmatch:\n  - type: http_title_regex\n    pattern: Demo\nconnection_methods: [https]\ncapabilities: [status]\n",
        )
        .unwrap();
        fs::write(
            &workflow,
            "schema_version: 1\nid: demo-flow\nname: Demo\nstage: configuration\ndescription: Demo\ntrigger: manual\nsteps:\n  - id: s1\n    action: read\n    description: read only\nverification: [ok]\nrollback: [none]\n",
        )
        .unwrap();
        let errs = validate_in(&root);
        assert!(errs.is_empty(), "unexpected validation errors: {errs:?}");
        let _ = fs::remove_dir_all(&root);
    }
}
