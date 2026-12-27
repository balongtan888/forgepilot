# AI 编程工作流

文件：`ai-coding.workflow.yaml`

流程：读需求 → 探索仓库 → 计划 → 实现（OpenCode / Aider / mini-swe-agent）→ 构建（CMake / PlatformIO）→ 测试（cargo test）→ 修复 → 审查 diff → 提交 → 记录。

要点：
- 大改用 OpenCode，小步补丁用 Aider，Issue 自动修复用 mini-swe-agent；
- 模型统一走 OpenAI 兼容端点（`configs/models.example.yaml`），不锁定厂商；
- 提交前必须过测试门禁；禁止引入许可证不兼容或未登记的第三方代码。
