# Computer Use 工作流

文件：`computer-use.workflow.yaml`

九步闭环：观察屏幕 → 识别软件 → 理解界面 → 定位目标 → 安全预检 → 风险确认 → 执行 → 验证 → 记录。
失败时回到「理解界面」重新分析；每一步写入 `var/audit/computer-use.jsonl`。

- 能力接口：`docs/computer-use/capability-interface.md`
- 安全模型：`docs/computer-use/safety-model.md`
- 后端：`integrations/computer-use/cua`（主）、`agent-desktop`、`pywinauto`、`integrations/browser/playwright-mcp`
- 示例：`examples/computer-use/`
