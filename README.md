# ForgePilot

[![CI](https://github.com/balongtan888/forgepilot/actions/workflows/ci.yml/badge.svg)](https://github.com/balongtan888/forgepilot/actions/workflows/ci.yml)
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)

**开源 AI 硬件自动化与 Computer Use 技术集成项目** — 让 AI 能用开源工具完成编程、操作桌面软件与浏览器、识别硬件、匹配与刷写固件、配置和运维网络设备。

ForgePilot 不是一套从零开发的大型商业软件，也不重复造轮子。它是一层**开源的集成工程**：用统一的集成清单（Integration Manifest）、设备适配器（Adapter）和自动化工作流（Workflow），把 GitHub 上成熟的开源项目连接成一个可本地运行、不锁定 AI 厂商、跨厂商硬件的自动化体系。

- **实现语言：Rust**（库 `src/lib.rs`、CLI `src/main.rs`、测试 `tests/*.rs`、示例 `examples/*/main.rs`，`Cargo.toml` 统一管理）
- 许可证（本项目自有代码与文档）：[MIT + NO CLAUDE License（MITNC-1.0）](LICENSE)（源码可用协议，非 OSI 标准开源，非 Non-Commercial）
- 第三方项目许可证与义务：[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)
- 生态调研：[docs/research/open-source-ecosystem-survey.md](docs/research/open-source-ecosystem-survey.md)
- 技术组合：[docs/architecture/tech-stack.md](docs/architecture/tech-stack.md)

---

## 设计原则

1. 优先搜索和使用 GitHub 上成熟的开源项目。
2. 优先使用 MIT、Apache-2.0、BSD、GPL 等符合项目需求的开源技术。
3. 通过 API、SDK、CLI、MCP、插件、配置文件和自动化脚本连接已有项目。
4. 只有缺少现成能力时才开发自己的代码。
5. 保留所有上游项目的许可证和版权声明。
6. 不强制依赖商业云服务。
7. 支持本地运行和自主部署。
8. 支持不同 AI 模型供应商（统一走 OpenAI 兼容接口与 MCP）。
9. 支持不同厂商硬件和图形软件。
10. 最终形成可供社区使用和持续扩展的 GitHub 项目。

## 六层技术架构

| 层 | 组成 | 代表开源项目 | 本仓库落点 |
| --- | --- | --- | --- |
| A. AI Agent 层 | 自主编程、任务规划、代码修改、终端执行、工具调用、自动测试 | OpenHands、Goose、OpenCode、Cline、Aider | `integrations/ai-agents/`、`workflows/development/` |
| B. Computer Use 层 | 截图、屏幕识别、鼠标键盘、窗口管理、图形软件与后台操作 | cua (Cua Driver)、agent-desktop、pywinauto、NOCA | `integrations/computer-use/`、`workflows/computer-use/` |
| C. 浏览器自动化层 | 浏览器管理后台操作、页面理解、登录态复用 | Playwright MCP、browser-use、agent-browser | `integrations/browser/` |
| D. 软件开发层 | 代码 Agent、Git、编译工具链、测试工具 | OpenHands、OpenCode、Aider、CMake、PlatformIO | `workflows/development/` |
| E. 硬件操作层 | SSH、串口、USB、SNMP、TFTP、TR-069 设备发现与状态检测 | Netmiko、Nornir、Ansible、pyserial、tftpy、SNMP Exporter | `integrations/networking/`、`adapters/` |
| F. 固件与运维层 | 固件识别、下载、构建、校验、升级、验证；批量配置、监控、诊断 | OpenWrt Firmware Selector、fwupd、binwalk、esptool、GenieACS、LibreNMS | `integrations/firmware/`、`workflows/firmware/`、`workflows/maintenance/` |

数据流：

```
用户任务
   │
   ▼
[A] AI Agent（OpenHands 等，任意 OpenAI 兼容模型）
   │  规划 / 写代码 / 调工具
   ▼
[B/C] Computer Use & 浏览器自动化（cua / agent-desktop / Playwright MCP）
   │  观察屏幕 → 识别软件 → 操作 → 验证
   ▼
[E] 硬件操作（Netmiko / Nornir / pyserial / TFTP / SNMP / GenieACS）
   │  识别 → 能力探测 → 兼容性检查
   ▼
[F] 固件管理（Firmware Selector / fwupd / binwalk / esptool）
   │  匹配 → 校验 → 刷写 → 刷后验证
   ▼
[适配器层] adapters/ —— 统一契约 + 授权确认 + 审计日志 + 可回滚
```

## 仓库结构

```
forgepilot/
├── README.md  LICENSE  NOTICE  CONTRIBUTING.md  SECURITY.md  THIRD_PARTY_LICENSES.md
├── docs/                 # 调研报告、架构、安装、Computer Use、硬件、固件、集成规范、许可证策略
├── integrations/         # 每个外部开源项目一份 integration.yaml 清单（+ 集成说明）
├── adapters/             # 统一设备适配器框架（core）、光猫 ONT 框架、路由器/交换机/通用适配器与设备画像
├── workflows/            # 工作流定义：computer-use / development / firmware / flashing / configuration / maintenance
├── Cargo.toml            # Rust 包定义（库 forgepilot + CLI forgepilot）
├── src/                  # 全部自研代码（Rust）：core 契约、adapters 适配器、validate 校验、main.rs CLI
├── scripts/              # 安装/验证脚本（bash / PowerShell）
├── tests/                # Rust 自动化测试（清单校验、适配器、工作流、许可证一致性、CLI）
├── examples/             # Rust 示例：路由器自动化、光猫框架演示、自动运维案例 + Computer Use 示例
├── configs/              # 示例配置（模型、设备清单、策略）
└── .github/              # CI、Issue 模板、PR 模板
```

## 快速开始

```bash
git clone https://github.com/balongtan888/forgepilot.git
cd forgepilot

# 1) 先做环境体检（不修改任何文件，检查 Rust 工具链）
bash scripts/install/install.sh --dry-run

# 2) 构建（cargo 拉取 crates 并编译库 / CLI / 测试 / 示例；不安装商业云服务）
bash scripts/install/install.sh --profile core

# 3) 查看集成清单与适配器
cargo run --quiet -- doctor
cargo run --quiet -- list

# 3b) 只读演练一条工作流（输出步骤 / 风险 / 人工确认门禁，不执行任何真实操作）
cargo run --quiet -- simulate --workflow device-config-standard

# 4) 运行自动化测试
cargo test --locked

# 5) 运行示例（路由器自动化 / 光猫框架 / 自动运维）
cargo run --example router-automation
cargo run --example ont-framework
cargo run --example ops-automation
```

Windows（PowerShell 一键运行，先切换工作目录）：

```powershell
cd <你的 forgepilot 目录>; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -DryRun
```

## 交付物对照

| # | 交付物 | 位置 |
| --- | --- | --- |
| 1 | GitHub 项目仓库 | https://github.com/balongtan888/forgepilot |
| 2 | 开源项目调查报告 | `docs/research/open-source-ecosystem-survey.md` |
| 3 | 开源技术组合清单 | `docs/architecture/tech-stack.md` |
| 4 | 第三方许可证清单 | `THIRD_PARTY_LICENSES.md` |
| 5 | 可运行的安装脚本 | `scripts/install/install.sh`、`scripts/install/install.ps1` |
| 6 | 各项目集成配置 | `integrations/**/integration.yaml` |
| 7 | Computer Use 工作流 | `workflows/computer-use/` |
| 8 | AI 编程工作流 | `workflows/development/` |
| 9 | 硬件适配器规范 | `docs/hardware/adapter-spec.md`、`adapters/` |
| 10 | 固件管理工作流 | `workflows/firmware/` |
| 11 | 路由器自动化案例 | `examples/router-automation/` |
| 12 | 光猫自动化适配框架 | `adapters/ont/`、`examples/ont-framework/` |
| 13 | 自动运维案例 | `examples/ops-automation/`、`workflows/maintenance/` |
| 14 | 自动化测试 | `tests/` |
| 15 | 完整开发文档 | `docs/` |

## 安全与合规边界

- 只对**有合法授权**的设备操作；适配器默认 `dry_run=true`，未显式授权与人工确认时不会下发任何变更。
- 不绕过运营商认证、设备访问控制或厂商安全保护；不包含破解、超级密码提取、漏洞利用类流程。
- 不引入盗版固件或来源不明的二进制；固件来源只允许官方/可校验渠道，并保留哈希校验。
- 任何刷写类动作都要求：兼容性检查 → 备份 → 哈希校验 → 人工确认 → 刷写 → 刷后验证 → 失败回滚路径。
- 详见 `docs/policies/safety-and-legal.md` 与 `SECURITY.md`。

## 许可证

- 本项目自有代码与文档：**MIT + NO CLAUDE License（MITNC-1.0）**（`LICENSE`）—— MIT 风格授权，明确排除 Anthropic / Claude 及相关主体；属于源码可用（Source Available）协议，**不是 OSI 标准开源许可证**，也**不是 Non-Commercial 非商业协议**（普通开发者、企业、创业公司均可商用、修改、再分发）。
- 所有被集成的第三方项目保留各自许可证，本项目不复制其源码、不改写其许可证，清单见 `THIRD_PARTY_LICENSES.md`。
- 许可证选型与第三方合规策略见 `docs/policies/license-policy.md`。