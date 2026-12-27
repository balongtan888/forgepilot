# Third-Party Licenses — 第三方许可证清单

> 本文件列出 ForgePilot 集成、调用或可选依赖的所有第三方开源项目及其许可证与义务。
> 维护规则：新增/移除 `integrations/**/integration.yaml` 时必须同步更新本文件（`tests/license_consistency.rs` 会校验）。
> 快照日期：2026-12-27。

## 0. 使用模式与边界

ForgePilot **不复制（vendor）任何第三方源码**，也不修改第三方许可证。所有第三方项目均以以下一种方式被「连接」：

| 模式 | 含义 | 是否构成衍生作品 |
| --- | --- | --- |
| `mcp` | 通过 Model Context Protocol 进程间通信调用 | 否（独立进程，聚合） |
| `cli` / `subprocess` | 以子进程方式调用其命令行 | 否（聚合） |
| `http-api` | 调用其公开 HTTP/REST 接口 | 否 |
| `deploy` | 独立部署的服务 | 否（未修改其代码） |

本项目自有代码与文档：**Apache-2.0**（见 `LICENSE`）。ForgePilot 全仓库（适配器、CLI、测试、示例）均为 **Rust** 实现，`python-lib`（pip 依赖 + import）**不是受支持的接入方式**；确需复用外部 Python 生态工具时，一律通过 `subprocess` / `cli` 受控子进程桥接，或改用 Rust 原生 crate 替代。

---

## 1. 已集成项目清单

| 项目 | GitHub | 许可证 | 接入方式 | 义务 / 备注 |
| --- | --- | --- | --- | --- |
| cua (Cua Driver) | https://github.com/trycua/cua | MIT（核心） / FSL-1.1-MIT（Cua Spaces） / AGPL-3.0（cua-som） | `mcp`、`cli` | 只使用 MIT 的 Cua Driver / SDK 部分（MIT 声明保留）；不得把 FSL / AGPL 子目录并入；如启用 `cua-som` 需单独评估 AGPL |
| pywinauto | https://github.com/pywinauto/pywinauto | BSD-3-Clause | `subprocess`（可选桥接） | 保留版权与许可声明；不得用作者名背书；Rust 侧经受控子进程调用 |
| agent-desktop | https://github.com/vercel-labs/agent-desktop | Apache-2.0 | `cli`、`mcp` | 保留 LICENSE/NOTICE；修改需声明 |
| OpenHands | https://github.com/OpenHands/OpenHands | MIT | `deploy`、`http-api` | 保留版权与许可声明 |
| OpenHands software-agent-sdk | https://github.com/OpenHands/software-agent-sdk | MIT | `subprocess`（可选） | 同上 |
| Goose | https://github.com/aaif-goose/goose | Apache-2.0 | `cli`、`mcp` | 保留 NOTICE |
| OpenCode | https://github.com/anomalyco/opencode | MIT | `cli` | 保留声明 |
| Aider | https://github.com/Aider-AI/aider | Apache-2.0 | `cli` | 保留 NOTICE |
| mini-swe-agent | https://github.com/SWE-agent/mini-swe-agent | MIT | `cli` | 保留声明 |
| Cline | https://github.com/cline/cline | Apache-2.0 | `cli`（可选） | 保留 NOTICE |
| NOCA | https://github.com/NVIDIA/NOCA | Apache-2.0 | `cli`（可选） | 保留 NOTICE |
| Playwright | https://github.com/microsoft/playwright | Apache-2.0 | 由 playwright-mcp 间接使用 | 保留 NOTICE |
| Playwright MCP | https://github.com/microsoft/playwright-mcp | Apache-2.0 | `mcp` | 保留 NOTICE |
| browser-use | https://github.com/browser-use/browser-use | MIT | `cli` | 保留声明；Rust 侧经 CLI 调用，不嵌入 Python 运行时 |
| agent-browser | https://github.com/vercel-labs/agent-browser | Apache-2.0 | `cli`（可选） | 保留 NOTICE |
| CMake | https://github.com/Kitware/CMake | BSD-3-Clause | `cli` | 保留版权声明 |
| PlatformIO Core | https://github.com/platformio/platformio-core | Apache-2.0 | `cli` | 保留 NOTICE |
| Netmiko | https://github.com/ktbyers/netmiko | MIT | `subprocess`（可选桥接） | 保留声明；Rust 侧可用 russh/ssh2 原生替代 |
| Nornir | https://github.com/nornir-automation/nornir | Apache-2.0 | `subprocess`（可选桥接） | 保留 NOTICE |
| Ansible | https://github.com/ansible/ansible | GPL-3.0 | `cli`（独立进程） | 不复制其代码、不链接；仅调用 |
| pyserial | https://github.com/pyserial/pyserial | BSD-3-Clause | `subprocess`（可选桥接） | 保留版权声明（LICENSE.txt 已核对）；Rust 侧可用 serialport crate 原生替代 |
| tftpy | https://github.com/msoulier/tftpy | MIT | `subprocess`（可选桥接） | 保留声明 |
| tftpd64 | https://github.com/PJO2/tftpd64 | GPL-2.0 | `subprocess`（独立进程） | 仅作为独立可执行文件调用 |
| GenieACS | https://github.com/genieacs/genieacs | AGPL-3.0 | `deploy`、`http-api` | 独立部署、不修改；若对外提供服务需遵守 AGPL 网络条款 |
| OpenWrt Firmware Selector | https://github.com/openwrt/firmware-selector-openwrt-org | CC0-1.0 | `http-api` | CC0 无义务，仍保留来源说明 |
| OpenWrt | https://github.com/openwrt/openwrt | GPL-2.0 | `cli`（ImageBuilder / sysupgrade） | 只调用其构建/固件工具，不并入代码；固件镜像按其 GPL-2.0 分发 |
| fwupd | https://github.com/fwupd/fwupd | LGPL-2.1 | `cli`（`fwupdmgr`） | 独立进程调用 |
| binwalk | https://github.com/ReFirmLabs/binwalk | MIT | `cli` | 保留声明 |
| esptool | https://github.com/espressif/esptool | GPL-2.0 | `cli`（独立进程） | 仅调用 |
| snmp_exporter | https://github.com/prometheus/snmp_exporter | Apache-2.0 | `deploy` | 保留 NOTICE |
| thola | https://github.com/inexio/thola | BSD-2-Clause | `cli` | 保留版权声明 |
| LibreNMS | https://github.com/librenms/librenms | GPL-3.0（含第三方例外，LICENSE.txt 原文确认） | `deploy`（可选） | 独立部署，不改代码 |
| MCP Rust SDK (rmcp) | https://github.com/modelcontextprotocol/rust-sdk | Apache-2.0（LICENSE 为 MIT→Apache-2.0 过渡；docs CC-BY-4.0） | `mcp` | 保留 LICENSE/NOTICE；crate 名 `rmcp`，ForgePilot 的 MCP Server 基础 |
| nmap | https://github.com/nmap/nmap | **NPSL v0.95**（Nmap Public Source License；清单记作 `NPSL-0.95`，非标准 GPL） | `subprocess`（只读输出） | 不复制其代码/数据文件；不以其为基础做衍生软件；对外提供服务时按 NPSL 第 6 条显示 Nmap 声明；Windows 官方包内 Npcap 另有许可 |
| lshw | https://github.com/lyonel/lshw | GPL-2.0 | `subprocess` | 仅调用 |
| ImmortalWrt | https://github.com/immortalwrt/immortalwrt | 继承 OpenWrt GPL-2.0 体系（GitHub 未识别） | `cli`（可选） | 使用前逐项核对其仓库许可证声明 |
| Asuswrt-Merlin | https://github.com/Asuswrt-Merlin/asuswrt-merlin.ng | 混合许可（含厂商专有组件，GitHub 未识别） | 不集成代码；仅将其设备纳入「官方 Web 升级」流程 | 不复制代码 |

## 2. 开发/测试依赖（Rust crates）

| Crate | 许可证 | 用途 |
| --- | --- | --- |
| serde | MIT OR Apache-2.0 | 数据模型序列化/反序列化 |
| serde_json | MIT OR Apache-2.0 | JSON 处理、审计日志 |
| serde_yaml | MIT OR Apache-2.0 | 读取 YAML 清单/画像/工作流 |
| regex | MIT OR Apache-2.0 | 画像 match 正则、校验规则 |

测试框架：Rust 内置 `cargo test`（`tests/*.rs` 集成测试 + `src/**` 单元测试）。

## 3. 许可证类型与义务速查

| 许可证 | 类别 | 主要义务 |
| --- | --- | --- |
| MIT / BSD-2 / BSD-3 / Apache-2.0 / CC0 | 宽松 | 保留版权与许可声明（Apache 还需保留 NOTICE、声明修改） |
| LGPL-2.1 / EPL-2.0 | 弱 copyleft | 允许动态链接/独立进程；修改其库代码需回馈修改 |
| GPL-2.0 / GPL-3.0 | 强 copyleft | 分发衍生作品需以同许可证提供源码；独立进程调用不触发 |
| AGPL-3.0 | 网络强 copyleft | 通过网络提供服务也可能触发源码提供义务；本仓库仅独立部署/调用 |
| NPSL v0.95（`NPSL-0.95`） | 自定义 | 见上；不得按 GPL 再分发，需保留 Nmap 声明 |
| FSL-1.1-MIT | Source Available | 非 OSI 开源；两年后转 MIT；不得用于竞品托管服务 |

## 4. 更新记录

| 日期 | 变更 |
| --- | --- |
| 2026-12-27 | 初版：基于 GitHub 生态调查（14 个类别）整理 |
| 2026-12-27 | 全项目改为 Rust：移除 `python-lib` 接入方式（7 份清单改 `cli`/`subprocess`）；MCP 集成改为官方 Rust SDK `rmcp`；开发/测试依赖改为 Rust crate |