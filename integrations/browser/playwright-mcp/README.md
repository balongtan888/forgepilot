# playwright-mcp — ForgePilot 集成

- 上游仓库：https://github.com/microsoft/playwright-mcp
- 许可证：Apache-2.0
- 层：browser ｜ 接入方式：mcp ｜ 成熟度：stable
- 能力：browser-automation, form-fill, accessibility-tree, screenshots

## 说明

C 层主选：官方 Playwright MCP server。光猫/路由器 Web 管理后台的首选通道（复用登录态、可读可访问性树）。

## 连接到

- `workflows/computer-use/computer-use.workflow.yaml`
- `workflows/configuration/device-config.workflow.yaml`

## 参考命令

```bash
npx @playwright/mcp@latest
```

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
