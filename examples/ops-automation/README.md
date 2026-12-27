# 自动运维案例（离线模拟）

对应工作流：`workflows/maintenance/ops-maintenance.workflow.yaml`

## 运行

```bash
cargo run --example ops-automation
```

流程：读取 `configs/devices.example.yaml` →（模拟）探活/采集 → 诊断 → 生成**纯文本**巡检报告 → 写入 `var/reports/`。

真实环境替换点：
- 探活用 `ping` 或 `nmap -sn`（仅限已授权网段）；
- 状态采集用 SSH（Rust：russh/ssh2，或可选 Netmiko subprocess 桥接）/ snmp_exporter / thola；
- 处置动作（重启、升级固件）走对应工作流且必须人工确认。
