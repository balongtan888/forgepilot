# rmcp — ForgePilot 集成

- 上游仓库：https://github.com/modelcontextprotocol/rust-sdk
- 许可证：Apache-2.0（LICENSE 为 MIT→Apache-2.0 过渡；文档 CC-BY-4.0）
- 层：mcp ｜ 接入方式：mcp ｜ 成熟度：stable
- 能力：mcp-server, mcp-client, tool-registry, async
- Crate：`rmcp`（Rust 官方 MCP SDK）

## 说明

H 层基础：官方 MCP Rust SDK（RMCP），用于把 adapters/ 暴露为 MCP Server（只读工具先行），与 ForgePilot 全 Rust 技术栈一致。原先评估的 Python SDK（modelcontextprotocol/python-sdk，MIT）仅作协议参考保留在调研报告里。

## 连接到

- `workflows/computer-use/computer-use.workflow.yaml`
- `workflows/configuration/device-config.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
