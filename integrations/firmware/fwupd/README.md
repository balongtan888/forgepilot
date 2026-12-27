# fwupd — ForgePilot 集成

- 上游仓库：https://github.com/fwupd/fwupd
- 许可证：LGPL-2.1
- 层：firmware ｜ 接入方式：cli ｜ 成熟度：stable
- 能力：firmware-update, device-enumeration, lvfs

## 说明

F 层通用 Linux 设备固件更新（LVFS），CLI 独立进程调用。

## 连接到

- `workflows/firmware/firmware-upgrade.workflow.yaml`

## 参考命令

```bash
fwupdmgr get-devices
fwupdmgr update
```

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
