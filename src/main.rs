//! forgepilot CLI（Rust）：
//!   forgepilot doctor | list [--type all|integrations|adapters|workflows] | validate | audit-tail [-n N] | help

use forgepilot::core::audit::AuditLog;
use forgepilot::core::registry::AdapterRegistry;
use forgepilot::validate;
use serde_json::Value;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "doctor" => cmd_doctor(),
        "list" => cmd_list(&args[1..]),
        "validate" => cmd_validate(),
        "audit-tail" => cmd_audit_tail(&args[1..]),
        "help" | "-h" | "--help" => {
            print_help();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("未知命令: {other}");
            print_help();
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!("ForgePilot CLI（Rust 版）");
    println!();
    println!("用法: forgepilot <command> [options]");
    println!();
    println!("命令:");
    println!("  doctor                 检查运行环境（仓库目录 / 清单数量 / 适配器注册）");
    println!("  list [--type T]        列出 integrations / adapters / workflows（默认 all）");
    println!("  validate               校验 integrations / profiles / workflows 清单");
    println!("  audit-tail [-n N]      查看最近 N 条审计日志（默认 10）");
    println!("  help                   显示本帮助");
}

fn option_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn cmd_doctor() -> ExitCode {
    let root = forgepilot::repo_root();
    println!("ForgePilot doctor");
    println!("------------------------------------------------------------");
    println!("[OK] 仓库根目录: {}", root.display());

    let mut all_ok = true;
    for dir in ["docs", "integrations", "adapters", "workflows", "configs", "examples"] {
        if root.join(dir).is_dir() {
            println!("[OK] 目录 {dir}/ 存在");
        } else {
            println!("[ERR] 目录 {dir}/ 缺失");
            all_ok = false;
        }
    }
    let n_int = validate::integration_manifest_paths(&root).len();
    let n_prof = validate::profile_paths(&root).len();
    let n_wf = validate::workflow_paths(&root).len();
    println!("[OK] 集成清单 {n_int} 份 | 工作流 {n_wf} 条 | 设备画像 {n_prof} 份");
    if n_int == 0 || n_wf == 0 || n_prof == 0 {
        all_ok = false;
    }

    let reg = AdapterRegistry::with_builtins();
    let names = reg.names();
    println!("[OK] 已注册适配器 {} 个: {}", names.len(), names.join(", "));

    if all_ok && !names.is_empty() {
        println!("结论: 环境就绪");
        ExitCode::SUCCESS
    } else {
        println!("结论: 环境不完整，请检查以上 [ERR] 项");
        ExitCode::from(1)
    }
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_yaml::from_str::<Value>(&text).ok()
}

fn cmd_list(args: &[String]) -> ExitCode {
    let kind = option_value(args, "--type").unwrap_or("all");
    match kind {
        "all" => {
            print_integrations();
            print_adapters();
            print_workflows();
        }
        "integrations" => print_integrations(),
        "adapters" => print_adapters(),
        "workflows" => print_workflows(),
        other => {
            eprintln!("未知类型: {other}（可选 all / integrations / adapters / workflows）");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn print_integrations() {
    let root = forgepilot::repo_root();
    let paths = validate::integration_manifest_paths(&root);
    println!("integrations（{} 份）", paths.len());
    for p in paths {
        let Some(v) = read_json(&p) else { continue };
        let g = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        println!(
            "  [{}] {}  license={}  mode={}  maturity={}",
            g("layer"),
            g("project"),
            g("license_spdx"),
            g("integration_mode"),
            g("maturity")
        );
    }
}

fn print_adapters() {
    let reg = AdapterRegistry::with_builtins();
    let infos = reg.list();
    println!("adapters（{} 个）", infos.len());
    for a in infos {
        println!(
            "  {}  family={}  profile={}  caps=[{}]",
            a.name,
            a.family,
            a.profile,
            a.capabilities.join(", ")
        );
    }
}

fn print_workflows() {
    let root = forgepilot::repo_root();
    let paths = validate::workflow_paths(&root);
    println!("workflows（{} 条）", paths.len());
    for p in paths {
        let Some(v) = read_json(&p) else { continue };
        let g = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let steps = v.get("steps").and_then(Value::as_array).map(|a| a.len()).unwrap_or(0);
        println!("  [{}] {} — {}（{} steps）", g("stage"), g("id"), g("name"), steps);
    }
}

fn cmd_validate() -> ExitCode {
    let root = forgepilot::repo_root();
    let n_int = validate::integration_manifest_paths(&root).len();
    let n_prof = validate::profile_paths(&root).len();
    let n_wf = validate::workflow_paths(&root).len();
    println!("校验 integrations / profiles / workflows ...");
    println!("集成清单: {n_int} 份");
    println!("设备画像: {n_prof} 份");
    println!("工作流: {n_wf} 条");
    let errs = validate::validate_all();
    if errs.is_empty() {
        println!("[OK] 全部通过");
        println!("结论: 全部通过（0 个问题）");
        ExitCode::SUCCESS
    } else {
        for e in &errs {
            println!("[ERR] {e}");
        }
        println!("结论: 发现 {} 个问题", errs.len());
        ExitCode::from(1)
    }
}

fn cmd_audit_tail(args: &[String]) -> ExitCode {
    let n: usize = option_value(args, "-n").and_then(|s| s.parse().ok()).unwrap_or(10);
    let log = AuditLog::from_env();
    let items = log.tail(n);
    if items.is_empty() {
        println!("（审计日志为空或不存在: {}）", log.path.display());
        return ExitCode::SUCCESS;
    }
    for it in items {
        println!("{it}");
    }
    ExitCode::SUCCESS
}
