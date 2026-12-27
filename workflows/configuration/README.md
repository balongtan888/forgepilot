# 设备配置工作流

文件：`device-config.workflow.yaml`

读配置 → 生成差异 → 校验 → 人工确认 → 下发（Netmiko / Nornir / Ansible）→ 回读验证 → 失败回滚（恢复快照）。
