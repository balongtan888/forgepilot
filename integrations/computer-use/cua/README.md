# cua — ForgePilot 集成

- 上游仓库：https://github.com/trycua/cua
- 许可证：MIT
- 层：computer-use ｜ 接入方式：mcp ｜ 成熟度：stable
- 能力：screenshot, mouse-keyboard, window-management, cross-platform, mcp-server, cli

## 说明

B 层主选。Cua Driver：跨 macOS/Windows/Linux 原生 GUI + 浏览器自动化，CLI/MCP/SDK。注意：核心 MIT，但 Cua Spaces 为 FSL-1.1-MIT（Source Available）、cua-som 为 AGPL-3.0 —— 只使用 MIT 部分。

## 连接到

- `workflows/computer-use/computer-use.workflow.yaml`

## 参考命令

```bash
macOS/Linux: /bin/bash -c "$(curl -fsSL https://cua.ai/driver/install.sh)"
Windows: irm https://cua.ai/driver/install.ps1 | iex
```

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
