# openhands — ForgePilot 集成

- 上游仓库：https://github.com/OpenHands/OpenHands
- 许可证：MIT
- 层：ai-agent ｜ 接入方式：http-api ｜ 成熟度：stable
- 能力：planning, coding, terminal, tool-calling, multi-agent

## 说明

A 层主选。OpenHands Agent Canvas：自托管编码 Agent 控制中心，支持任意 OpenAI 兼容 LLM，可通过 software-agent-sdk 的 Agent Server REST API 程序化驱动，可驱动 Claude Code/Codex/Gemini/OpenCode 等 ACP Agent。

## 连接到

- `workflows/development/ai-coding.workflow.yaml`
- `workflows/computer-use/computer-use.workflow.yaml`

## 参考命令

```bash
见 https://docs.openhands.dev （Agent Canvas 自托管 / Docker）
```

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
