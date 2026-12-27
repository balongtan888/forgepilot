# 固件管理工作流

文件：`firmware-upgrade.workflow.yaml`

七阶段：识别 → 兼容性判断 → 固件匹配/下载 → （可选）构建 → 校验 → 升级 → 刷后验证；失败进入回滚。

- 详细说明：`docs/firmware/firmware-workflow.md`
- 集成：`integrations/firmware/*`（firmware selector、fwupd、binwalk、esptool、platformio-core、openwrt）
- 铁律：官方来源 + SHA256 + 人工确认 + 刷后验证 + 回滚路径
