# nmap — ForgePilot 集成

- 上游仓库：https://github.com/nmap/nmap
- 许可证：NPSL-0.95
- 层：networking ｜ 接入方式：subprocess ｜ 成熟度：stable
- 能力：device-discovery, port-scan, os-fingerprint

## 说明

E 层设备发现：只以子进程读取输出。许可证为 Nmap Public Source License v0.95（非标准 GPL），不得复制其代码/数据文件。

## 连接到

- `workflows/maintenance/ops-maintenance.workflow.yaml`
- `workflows/configuration/device-config.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
