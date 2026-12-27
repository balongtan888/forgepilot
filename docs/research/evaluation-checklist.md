# 开源项目评估清单（模板）

> 用于评估任何准备接入 ForgePilot 的候选开源项目。每一项都必须用证据回答，不能凭项目名称或描述判断。
> 证据来源：README、LICENSE 原文、官方文档、源码目录结构、release 记录。

## 1. 基础信息

| 字段 | 填写要求 |
| --- | --- |
| 项目名称 | 仓库 `owner/repo` |
| GitHub 地址 | `https://github.com/owner/repo` |
| 开源许可证 | SPDX 标识；无法识别时写「许可证原文结论」；注明是否有子目录例外（如双许可、FSL） |
| 开发语言 | 仓库主语言 + 关键技术栈 |
| 项目活跃程度 | ★ 数、最近 `pushed_at`、最新 release、open issues 趋势；是否 archived |
| 核心功能 | 一句话（≤40 字） |
| 是否支持本地运行 | 是否有本地模式 / 自托管；是否强制云 |
| 是否依赖商业 API | 模型 API？托管云？付费 license？ |
| 是否支持二次开发 | 插件 / SDK / MCP / CLI / API 的扩展点 |
| 是否可以直接集成 | CLI 子进程 / MCP / HTTP API / Rust crate / 容器 |
| 是否有成熟 SDK | 语言与入口（cargo crate / npm / Go module / REST） |
| 是否存在功能重复 | 与本仓库其他候选的关系（重复→只留一个主选） |
| 与本项目的适配方式 | 落在 `integrations/<层>/<name>/` 的哪一项 |

## 2. 准入判定

满足以下全部条件才可「入选」：

1. **许可证合规**：MIT / Apache-2.0 / BSD / LGPL / GPL / MPL 等 OSI 许可证，或 CC0；不等于「没有许可证」。
2. **可本地运行**：不强制依赖商业云（可选云服务可接受）。
3. **活跃**：近 12 个月有代码推送，或处于稳定维护状态。
4. **可集成**：提供 CLI / API / SDK / MCP 至少一种稳定接口。
5. **无合规红线**：不含破解、提权、绕过认证、规避风控等功能。
6. **不重复**：同功能只保留一个主选 + 一个备选。

任一条件不满足 → 标记「不采用」并写明原因。

## 3. 集成决策记录（每接入一个项目填写一条）

```yaml
project: owner/repo
license: MIT
layer: computer-use            # ai-agent | computer-use | browser | firmware | networking | development | mcp
integration_mode: mcp           # mcp | cli | subprocess | http-api | deploy
local_only: true
commercial_api_required: false
why_this_project: "为什么选它（对比了谁）"
why_not_reuse_fully: "哪些部分现有项目覆盖不了，需要 ForgePilot 补"
connected_to: ["integrations/computer-use/cua", "workflows/computer-use"]
tests: "tests/manifests.rs::all_manifests_pass_validation"
owner: "TBD"
reviewed_at: "2026-12-27"
```

## 4. 自研模块的准入（每次新增自己代码时必须先回答）

1. 为什么现有开源项目不能解决？（列出尝试过的 2 个以上候选及失败原因）
2. 为什么需要自己开发？（缺口是什么）
3. 与哪些开源项目连接？
4. 如何测试？（对应 `tests/` 用例）
5. 如何扩展？（新增设备/厂商时改哪里）