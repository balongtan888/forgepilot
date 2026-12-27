# pyserial — ForgePilot 集成

- 上游仓库：https://github.com/pyserial/pyserial
- 许可证：BSD-3-Clause
- 层：networking ｜ 接入方式：subprocess ｜ 成熟度：stable
- 能力：serial, uart

## 说明

E 层串口通信库（LICENSE.txt 原文确认 BSD-3-Clause）。Rust 侧以受控子进程桥接（可选），也可改用 serialport crate 替代。

## 连接到

- `workflows/flashing/flash-router.workflow.yaml`
- `workflows/firmware/firmware-upgrade.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
