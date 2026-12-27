# 自动运维工作流

文件：`ops-maintenance.workflow.yaml`

巡检→诊断→报告→告警→受控处置：读取 inventory → 探活（nmap/ping/SSH/SNMP）→ 采集指标 → 诊断 → 生成报告 → 告警 → （经确认）处置 → 记录。

示例：`examples/ops-automation/main.rs`（离线模拟，`cargo run --example ops-automation` 可直接运行）。
