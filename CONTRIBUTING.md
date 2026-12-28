# 贡献指南（Contributing to ForgePilot）

感谢参与 ForgePilot。本项目是「开源生态整合」项目，贡献的首要原则是：**先调查，再集成，最后才写新代码**。

## 贡献前必读

1. 先读 `docs/research/evaluation-checklist.md`：任何新接入的开源项目都必须填写评估清单，并新增/更新 `integrations/<层>/<name>/integration.yaml`。
2. 任何新增的自研模块必须在 PR 描述中回答 5 个问题（为什么现有开源不能解决 / 为什么自研 / 与谁连接 / 如何测试 / 如何扩展）。
3. 许可证：新增第三方项目必须同步更新 `THIRD_PARTY_LICENSES.md`；禁止引入破解、提权、绕过认证、反检测类项目。
4. 本项目自有代码使用 MIT + NO CLAUDE License（MITNC-1.0，源码可用协议，明确排除 Anthropic / Claude 及相关主体），提交即表示同意以该许可证发布。

## 目录约定

| 想做什么 | 改哪里 |
| --- | --- |
| 接入一个开源项目 | `integrations/<layer>/<name>/integration.yaml` + `README.md` |
| 新增设备适配器 | `src/adapters/<family>/`，实现 `impl BaseAdapter`，在 `src/core/registry.rs` 的 `builtin_adapters()` 注册 |
| 新增设备画像 | `adapters/<family>/profiles/<vendor>.yaml`（遵循 `adapters/profiles/profile.schema.json`） |
| 新增自动化流程 | `workflows/<stage>/*.workflow.yaml`（遵循 `workflows/_schema/workflow.schema.json`） |
| 新增测试 | `tests/*.rs` |
| 修改安装脚本 | `scripts/install/install.sh` 与 `install.ps1` 需同步 |

## 本地验证（提交前必须通过）

```bash
bash scripts/install/install.sh --dry-run
bash scripts/tests/run_tests.sh   # = cargo run -- validate + cargo test --locked
```

## 提交规范

- Commit message：`<type>(<scope>): <summary>`，type ∈ `feat|fix|docs|test|chore|refactor`。
- PR 模板：`.github/PULL_REQUEST_TEMPLATE.md`。
- 一次 PR 只做一件事；涉及多个新集成请拆分。

## 行为准则

- 尊重他人、聚焦技术。
- 只讨论**已授权设备**的自动化；不在 issue / PR 中请求或提供绕过认证的方法。
