# openwrt-firmware-selector — ForgePilot 集成

- 上游仓库：https://github.com/openwrt/firmware-selector-openwrt-org
- 许可证：CC0-1.0
- 层：firmware ｜ 接入方式：http-api ｜ 成熟度：stable
- 能力：firmware-match, firmware-download, image-builder

## 说明

F 层主选：OpenWrt 官方 Firmware Selector（型号→固件、在线定制构建）。同时可作 ImageBuilder 的入口。

## 连接到

- `workflows/firmware/firmware-upgrade.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
