# esptool — ForgePilot 集成

- 上游仓库：https://github.com/espressif/esptool
- 许可证：GPL-2.0
- 层：firmware ｜ 接入方式：cli ｜ 成熟度：stable
- 能力：serial-flashing, esp32, esp8266

## 说明

F 层 MCU 烧录：Espressif 芯片串口烧录（GPL-2.0，独立进程调用）。

## 连接到

- `workflows/firmware/firmware-upgrade.workflow.yaml`
- `workflows/flashing/flash-router.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
