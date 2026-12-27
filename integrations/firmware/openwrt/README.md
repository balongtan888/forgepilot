# openwrt — ForgePilot 集成

- 上游仓库：https://github.com/openwrt/openwrt
- 许可证：GPL-2.0
- 层：firmware ｜ 接入方式：cli ｜ 成熟度：stable
- 能力：firmware-build, imagebuilder, sysupgrade

## 说明

F 层 OpenWrt 构建系统与 ImageBuilder（GPL-2.0，README 原文确认）。仅 CLI 调用，不并入代码。

## 连接到

- `workflows/firmware/firmware-upgrade.workflow.yaml`
- `workflows/flashing/flash-router.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
