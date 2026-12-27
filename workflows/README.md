# 工作流（Workflows）

每个 `*.workflow.yaml` 都按 `_schema/workflow.schema.json` 校验（`tests/workflows.rs`）。
工作流 = 把「开源工具 + 适配器 + 安全确认」编排成可重复执行的步骤序列。

| 阶段 | 文件 | 说明 |
| --- | --- | --- |
| computer-use | `computer-use/computer-use.workflow.yaml` | 桌面软件/浏览器操作的 9 步闭环 |
| development | `development/ai-coding.workflow.yaml` | AI 编程：需求→实现→构建→测试→修复→提交 |
| firmware | `firmware/firmware-upgrade.workflow.yaml` | 固件识别→匹配→校验→升级→验证→回滚 |
| flashing | `flashing/flash-router.workflow.yaml` | 路由器刷机（官方方式）+ 救砖恢复 |
| configuration | `configuration/device-config.workflow.yaml` | 配置变更（差异→确认→下发→验证） |
| maintenance | `maintenance/ops-maintenance.workflow.yaml` | 自动运维：巡检→诊断→报告→受控处置 |

## 约束

- 每个工作流至少有 `verification`（验证）与 `rollback`（回滚）；
- `risk: L3_commit` / `L4_destructive` 的步骤必须 `requires_confirmation: true`；
- `related_integrations` 中引用的集成必须存在于 `integrations/`；
- 修改工作流后运行 `cargo test --test workflows`（或 `cargo run -- validate`）。
