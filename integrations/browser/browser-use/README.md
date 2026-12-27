# browser-use — ForgePilot 集成

- 上游仓库：https://github.com/browser-use/browser-use
- 许可证：MIT
- 层：browser ｜ 接入方式：cli ｜ 成熟度：stable
- 能力：browser-agent, nl-task, playwright, cdp

## 说明

C 层任务级浏览器 Agent：自然语言驱动（如“打开光猫后台读取 WAN 状态”）。Rust 侧经 CLI 调用（browser-use CLI），不嵌入 Python 运行时。

## 连接到

- `workflows/computer-use/computer-use.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
