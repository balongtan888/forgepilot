# 集成清单模型（integration.yaml）

`integrations/<layer>/<project>/integration.yaml` 是 ForgePilot 与外部开源项目之间的**唯一登记处**。
它既是文档，也是可被 CI 校验的数据（schema：`integrations/_schema/integration.schema.json`）。

## 字段

```yaml
schema_version: 1
project: OpenHands                # 名称（与目录名一致）
repo: OpenHands/OpenHands         # GitHub owner/repo
url: https://github.com/OpenHands/OpenHands
layer: ai-agent                   # ai-agent | computer-use | browser | firmware | networking | development | mcp
license_spdx: MIT                 # SPDX 标识；无法确认时填 "NOASSERTION" 并在 notes 说明
license_file: https://github.com/OpenHands/OpenHands/blob/main/LICENSE
language: TypeScript
stars_snapshot: 96475             # 2026-12-27 快照，供活跃度参考
last_pushed: "2026-12-27"
integration_mode: http-api        # mcp | cli | subprocess | http-api | deploy
local_only: true
commercial_api_required: false
maturity: stable                  # stable | beta | experimental
capabilities: [planning, coding, terminal, tool-calling]
forges_links:                     # 与哪些 ForgePilot 模块相连
  - workflows/development/ai-coding.workflow.yaml
install:                          # 参考安装命令（仅文档用途）
  - "见上游 README"
config_refs:
  - configs/models.example.yaml
notes: |
  自托管控制中心；支持任意 OpenAI 兼容 LLM；可通过 software-agent-sdk 的 REST API 程序化驱动。
```

## 规则

1. `project` 必须与所在目录名一致；`layer` 必须与所在层目录一致。
2. `license_spdx` 必须是 SPDX 标识或 `NOASSERTION`；`NOASSERTION` 必须写 `notes` 说明原文结论。
3. 不允许出现「破解 / 提权 / 绕过认证 / 反检测」能力描述（`tests/manifests.rs` 含关键词黑名单检查）。
4. 新增项目必须同时在 `THIRD_PARTY_LICENSES.md` 的清单表中出现（`tests/license_consistency.rs` 校验）。
5. `forges_links` 里的路径必须真实存在（CI 校验）。
6. 本项目为全 Rust 实现：`integration_mode` 只允许 `mcp` / `cli` / `subprocess` / `http-api` / `deploy`，不得使用 `python-lib`（需要复用 Python 生态工具时走受控子进程）。
