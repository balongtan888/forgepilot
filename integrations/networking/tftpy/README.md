# tftpy — ForgePilot 集成

- 上游仓库：https://github.com/msoulier/tftpy
- 许可证：MIT
- 层：networking ｜ 接入方式：subprocess ｜ 成熟度：stable
- 能力：tftp-client, tftp-server

## 说明

E 层跨平台 TFTP 库：固件传输/救砖场景。Rust 侧以受控子进程桥接（可选），也可改用 Rust TFTP crate 替代。

## 连接到

- `workflows/flashing/flash-router.workflow.yaml`
- `workflows/firmware/firmware-upgrade.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
