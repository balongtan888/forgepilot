# netmiko — ForgePilot 集成

- 上游仓库：https://github.com/ktbyers/netmiko
- 许可证：MIT
- 层：networking ｜ 接入方式：subprocess ｜ 成熟度：stable
- 能力：ssh-cli, multi-vendor, device-session

## 说明

E 层主选：多厂商 SSH 会话库（`device_type` 选择驱动），设备 CLI 操作核心。Rust 侧以受控子进程桥接（可选），也可改用 russh/ssh2 等 Rust crate 替代。

## 连接到

- `workflows/configuration/device-config.workflow.yaml`
- `workflows/firmware/firmware-upgrade.workflow.yaml`
- `workflows/maintenance/ops-maintenance.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
