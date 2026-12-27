# nornir — ForgePilot 集成

- 上游仓库：https://github.com/nornir-automation/nornir
- 许可证：Apache-2.0
- 层：networking ｜ 接入方式：subprocess ｜ 成熟度：stable
- 能力：inventory, parallel-tasks, network-automation

## 说明

E 层批量编排：inventory + 插件化多线程网络自动化框架。Rust 侧以受控子进程桥接（可选），批量编排优先用 Rust 原生并发实现。

## 连接到

- `workflows/maintenance/ops-maintenance.workflow.yaml`
- `workflows/configuration/device-config.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
