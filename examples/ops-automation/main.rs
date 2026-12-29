//! 自动运维案例（离线模拟）—— 全 Rust。
//! 运行：cargo run --example ops-automation
//! 流程：读取 configs/devices.example.yaml →（模拟）探活/采集 → 诊断 → 纯文本巡检报告 → 写入 var/reports/。

use forgepilot::core::audit::now_iso8601;
use serde_json::{json, Value};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = forgepilot::repo_root();
    let inventory_path = root.join("configs/devices.example.yaml");
    let inv_text = std::fs::read_to_string(&inventory_path)?;
    let inv: Value = serde_yaml::from_str(&inv_text)?;
    let devices = inv["devices"].as_array().cloned().unwrap_or_default();

    // 模拟探活/采集结果（真实环境：ping / nmap -sn + Netmiko/SNMP，仅限已授权网段）
    let probes = json!({
        "router-openwrt-1": {"reachable": true, "cpu_pct": 12, "mem_pct": 41, "uptime_hours": 360, "firmware": "24.10.0"},
        "ont-huawei-1": {"reachable": true, "optical_rx_dbm": -21.4, "firmware": "V5R020C00S100", "wan_ok": true},
        "switch-1": {"reachable": true, "port_up": 8, "port_total": 8},
        "server-1": {"reachable": false}
    });

    let mut lines: Vec<String> = Vec::new();
    lines.push("ForgePilot 自动运维巡检报告".to_string());
    lines.push(format!("生成时间: {}", now_iso8601()));
    lines.push(format!("设备总数: {}", devices.len()));
    lines.push("------------------------------------------------------------".to_string());

    let mut ok_count = 0usize;
    let mut warn_count = 0usize;
    let mut crit_count = 0usize;

    for dev in &devices {
        let id = dev["id"].as_str().unwrap_or("?");
        let family = dev["family"].as_str().unwrap_or("?");
        let adapter = dev["adapter"].as_str().unwrap_or("?");
        let host = dev["host"].as_str().unwrap_or("?");
        let authorized = dev["authorized"].as_bool().unwrap_or(false);
        let Some(p) = probes.get(id) else {
            lines.push(format!(
                "[WARN] {id} ({family} / {adapter}, {host}): 无探测数据"
            ));
            warn_count += 1;
            continue;
        };
        let reachable = p["reachable"].as_bool().unwrap_or(false);
        if !reachable {
            lines.push(format!(
                "[CRIT] {id} ({family} / {adapter}, {host}): 不可达 —— 建议人工检查供电/链路（authorized={authorized}，不自动处置）"
            ));
            crit_count += 1;
            continue;
        }
        let mut findings: Vec<String> = Vec::new();
        let mut is_warn = false;
        if let Some(cpu) = p["cpu_pct"].as_f64() {
            findings.push(format!("cpu={cpu}%"));
            if cpu > 85.0 {
                is_warn = true;
            }
        }
        if let Some(mem) = p["mem_pct"].as_f64() {
            findings.push(format!("mem={mem}%"));
            if mem > 90.0 {
                is_warn = true;
            }
        }
        if let Some(rx) = p["optical_rx_dbm"].as_f64() {
            findings.push(format!("光功率={rx}dBm"));
            if rx < -27.0 {
                is_warn = true;
                findings.push("光功率偏低（<-27dBm）".to_string());
            }
        }
        if let Some(wan) = p["wan_ok"].as_bool() {
            findings.push(format!("wan_ok={wan}"));
            if !wan {
                is_warn = true;
            }
        }
        if let (Some(up), Some(total)) = (p["port_up"].as_u64(), p["port_total"].as_u64()) {
            findings.push(format!("端口 up {up}/{total}"));
            if up < total {
                is_warn = true;
            }
        }
        if let Some(fw) = p["firmware"].as_str() {
            findings.push(format!("固件={fw}"));
        }
        if let Some(uptime) = p["uptime_hours"].as_u64() {
            findings.push(format!("uptime={uptime}h"));
        }
        if is_warn {
            warn_count += 1;
            lines.push(format!(
                "[WARN] {id} ({family} / {adapter}, {host}): {}",
                findings.join(", ")
            ));
        } else {
            ok_count += 1;
            lines.push(format!(
                "[OK] {id} ({family} / {adapter}, {host}): {}",
                findings.join(", ")
            ));
        }
    }

    lines.push("------------------------------------------------------------".to_string());
    lines.push(format!(
        "汇总: OK={ok_count}  WARN={warn_count}  CRIT={crit_count}"
    ));
    lines.push("处置原则: 仅巡检与建议；重启/升级等写操作必须走对应工作流并人工确认（L3），未授权设备（authorized=false）不执行任何变更。".to_string());

    let report = lines.join("\n");
    println!("{report}");

    let dir = match std::env::var("FORGEPILOT_REPORT_DIR") {
        Ok(d) if !d.trim().is_empty() => PathBuf::from(d),
        _ => root.join("var/reports"),
    };
    std::fs::create_dir_all(&dir)?;
    let date = now_iso8601()
        .chars()
        .take(10)
        .collect::<String>()
        .replace('-', "");
    let out_path = dir.join(format!("ops-maintenance-{date}.txt"));
    std::fs::write(&out_path, format!("{report}\n"))?;
    println!("\n报告已写入: {}", out_path.display());

    println!("== demo OK ==");
    Ok(())
}
