# 开源技术组合清单（ForgePilot Tech Stack）

> 版本：v0.1（2026-12-27）
> 配套：`docs/research/open-source-ecosystem-survey.md`（调研与证据）、`THIRD_PARTY_LICENSES.md`（许可证与义务）。
> 实现语言：**Rust**（`Cargo.toml` / `src/` / `tests/*.rs` / `examples/`）。下表的「接入方式」描述上游项目自身形态，ForgePilot 侧统一按 `integration_mode`（`mcp` / `cli` / `subprocess` / `http-api` / `deploy`）接入，不再使用 `python-lib`。

## 1. 组合总览

| 层 | 角色 | 主选 | 许可证 | 接入方式 | 集成清单 |
| --- | --- | --- | --- | --- | --- |
| A. AI Agent | 自主编程 / 任务规划 / 终端执行 / 工具调用 | [OpenHands](https://github.com/OpenHands/OpenHands) | MIT | 自托管服务 + REST API（software-agent-sdk） | `integrations/ai-agents/openhands/` |
| A. AI Agent（备选） | 本地执行型 Agent | [Goose](https://github.com/aaif-goose/goose) | Apache-2.0 | CLI + MCP | `integrations/ai-agents/goose/` |
| B. Computer Use | 桌面截图 / 识别 / 鼠标键盘 / 窗口 | [cua (Cua Driver)](https://github.com/trycua/cua) | MIT（核心） | CLI + MCP | `integrations/computer-use/cua/` |
| B. Computer Use（Windows 增强） | Windows 传统桌面软件控件级操作 | [pywinauto](https://github.com/pywinauto/pywinauto) | BSD-3-Clause | subprocess 受控桥接（可选，Rust 侧可换原生 UIA 绑定） | `integrations/computer-use/pywinauto/` |
| B. Computer Use（备选） | 无障碍 API 路线的桌面 CLI | [agent-desktop](https://github.com/vercel-labs/agent-desktop) | Apache-2.0 | CLI + MCP | `integrations/computer-use/agent-desktop/` |
| C. 浏览器自动化 | 管理后台 / 登录态 / 页面理解 | [Playwright MCP](https://github.com/microsoft/playwright-mcp) | Apache-2.0 | MCP（`npx @playwright/mcp@latest`） | `integrations/browser/playwright-mcp/` |
| C. 浏览器自动化（任务级） | 自然语言浏览器 Agent | [browser-use](https://github.com/browser-use/browser-use) | MIT | CLI（Rust 侧经 CLI 调用） | `integrations/browser/browser-use/` |
| D. AI 编程 | 代码生成 / 修改 / 终端 / 测试 | [OpenCode](https://github.com/anomalyco/opencode) | MIT | CLI | `integrations/ai-agents/opencode/` |
| D. AI 编程（小步补丁） | 仓库内精确修改 | [Aider](https://github.com/Aider-AI/aider) | Apache-2.0 | CLI | `integrations/ai-agents/aider/` |
| D. AI 编程（自动修复） | Issue → Patch 闭环 | [mini-swe-agent](https://github.com/SWE-agent/mini-swe-agent) | MIT | CLI | `integrations/ai-agents/mini-swe-agent/` |
| D. 构建工具 | 通用构建 | [CMake](https://github.com/Kitware/CMake) | BSD-3-Clause | CLI | `integrations/development/cmake/` |
| E. 硬件操作 | 多厂商 SSH 会话 | [Netmiko](https://github.com/ktbyers/netmiko) | MIT | subprocess 桥接（可选；Rust 原生替代 russh/ssh2） | `integrations/networking/netmiko/` |
| E. 硬件操作（批量） | Inventory + 插件化编排 | [Nornir](https://github.com/nornir-automation/nornir) | Apache-2.0 | subprocess 桥接（可选） | `integrations/networking/nornir/` |
| E. 硬件操作（配置管理） | 无代理批量配置 / 定时任务 | [Ansible](https://github.com/ansible/ansible) | GPL-3.0 | CLI（独立进程） | `integrations/networking/ansible/` |
| E. 串口 | 串口通信 | [pyserial](https://github.com/pyserial/pyserial) | BSD-3-Clause | subprocess 桥接（可选；Rust 原生替代 serialport） | `integrations/networking/pyserial/` |
| E. TFTP | 跨平台 TFTP 客户端/服务端 | [tftpy](https://github.com/msoulier/tftpy) | MIT | subprocess 桥接（可选） | `integrations/networking/tftpy/` |
| E. TFTP（Windows 成品） | Windows 救砖 TFTP 服务 | [tftpd64](https://github.com/PJO2/tftpd64) | GPL-2.0 | 独立进程 | `integrations/networking/tftpd64/` |
| E. 光猫集中管理 | TR-069 ACS（NBI REST API） | [GenieACS](https://github.com/genieacs/genieacs) | AGPL-3.0 | 独立部署服务 + REST API | `integrations/networking/genieacs/` |
| F. 固件管理 | 型号→固件匹配 / 在线构建 | [OpenWrt Firmware Selector](https://github.com/openwrt/firmware-selector-openwrt-org) + ImageBuilder | CC0-1.0 / GPL-2.0 | HTTP API + CLI | `integrations/firmware/openwrt-firmware-selector/` |
| F. 固件管理（通用 Linux） | 设备固件更新（LVFS） | [fwupd](https://github.com/fwupd/fwupd) | LGPL-2.1 | CLI（`fwupdmgr`） | `integrations/firmware/fwupd/` |
| F. 固件分析 | 镜像识别 / 解包 / 签名 | [binwalk](https://github.com/ReFirmLabs/binwalk) | MIT | CLI | `integrations/firmware/binwalk/` |
| F. 固件烧录（MCU） | ESP32/ESP8266 串口烧录 | [esptool](https://github.com/espressif/esptool) | GPL-2.0 | CLI | `integrations/firmware/esptool/` |
| F. 固件构建（MCU） | 嵌入式构建/烧录/测试 | [PlatformIO Core](https://github.com/platformio/platformio-core) | Apache-2.0 | CLI | `integrations/firmware/platformio-core/` |
| G. 监控诊断 | SNMP 指标采集 | [snmp_exporter](https://github.com/prometheus/snmp_exporter) | Apache-2.0 | 独立服务 | `integrations/networking/snmp-exporter/` |
| G. 监控诊断 | SNMP 设备识别 | [thola](https://github.com/inexio/thola) | BSD-2-Clause | CLI | `integrations/networking/thola/` |
| G. 监控诊断（可选） | 集中网络监控 | [LibreNMS](https://github.com/librenms/librenms) | GPL-3.0 | 独立部署 | `integrations/networking/librenms/` |
| H. MCP | 自研 MCP Server 基础 | [MCP Rust SDK (rmcp)](https://github.com/modelcontextprotocol/rust-sdk) | Apache-2.0 | Rust crate（`rmcp`） | `integrations/ai-agents/rmcp/` |

## 2. 分层职责与连接方式

### A. AI Agent 层
- **职责**：接收自然语言任务 → 规划 → 调工具（MCP/CLI）→ 执行终端命令 → 修改代码 → 自动测试。
- **主选 OpenHands**：MIT；自托管；支持任意 LLM（OpenAI 兼容端点）；Agent Canvas 可驱动 OpenHands、Claude Code、Codex、Gemini、OpenCode 等 ACP Agent；`software-agent-sdk` 提供 REST API 供程序化调用。
- **备选 Goose**（Apache-2.0，Rust，本地执行 + MCP）。
- **模型无关**：统一通过 `configs/models.example.yaml` 配置 OpenAI 兼容端点（本地 Ollama / vLLM / 任意云 API 均可替换）。

### B. Computer Use 层
- **职责**：观察屏幕 → 识别当前软件 → 理解界面 → 定位目标 → 鼠标/键盘 → 验证 → 失败重分析 → 记录 → 必要时请求人工确认。
- **主选 cua（Cua Driver）**：MIT 核心；跨 macOS / Windows / Linux；CLI + MCP + SDK；支持后台投递（不抢鼠标焦点）。
- **Windows 增强 pywinauto**：通过 UIA/Win32 控件树操作厂商固件升级工具、串口工具、SSH 工具，比纯截图更稳。
- **备选 agent-desktop**（Apache-2.0，无障碍 API 路线）。
- **统一接口**：见 `docs/computer-use/capability-interface.md`。

### C. 浏览器自动化层
- **Playwright MCP**：Agent 直接通过 MCP 操作浏览器（导航、点击、填表、截图、读取可访问性树），可复用已登录的持久化上下文。
- **browser-use**：自然语言任务级浏览（"打开光猫后台，读取 WAN 状态"）。
- 禁止使用反检测 / 绕过风控类工具（见 `docs/policies/safety-and-legal.md`）。

### D. AI 编程层
- **OpenCode / Aider / mini-swe-agent**：覆盖「大改 / 小补丁 / Issue 修复」三种粒度；均 CLI，可被 Agent 调用。
- **构建与测试**：CMake（通用）、PlatformIO（嵌入式）、`cargo test`（Rust 内置测试，测试门禁）。
- 工作流：`workflows/development/ai-coding.workflow.yaml`。

### E. 硬件操作层
- **Netmiko**：多厂商（华为、中兴、思科、H3C、TP-Link 等）SSH CLI 会话；`device_type` 选择驱动。Rust 侧可选 subprocess 桥接，原生替代为 russh/ssh2。
- **Nornir**：inventory（`configs/devices.example.yaml`）+ 并发任务 + 结果聚合（Rust 侧可选 subprocess 桥接，批量编排优先用 Rust 并发实现）。
- **Ansible**：批量配置、定时任务、幂等 playbook（独立进程，不链接）。
- **pyserial**：串口控制台（光猫/路由器 Console）；Rust 原生替代 serialport crate。
- **tftpy / tftpd64**：TFTP 固件传输（救砖场景）；Rust 侧以 subprocess 调用，或改用 Rust TFTP crate。
- **GenieACS**：TR-069 ACS 的 NBI API（`/devices`、`/tasks`），只读查询优先。
- **SNMP**：snmp_exporter / thola。

### F. 固件管理层
- **识别**：设备画像（`adapters/<family>/profiles/`）→ 型号 → 固件元数据。
- **匹配**：OpenWrt Firmware Selector（`firmware-selector.openwrt.org` 的 JSON 接口 / `firmware-selector-openwrt-org` 仓库）；厂商官方下载页（人工可核验）。
- **构建**：OpenWrt ImageBuilder / PlatformIO / CMake。
- **校验**：SHA256 哈希 + binwalk 识别（镜像格式/签名）+ 版本号比对。
- **升级**：OpenWrt sysupgrade；fwupd；厂商 Web 升级（Computer Use / Playwright）。
- **刷后验证**：重新读取版本、回连检查、服务连通性、回滚标记。
- 工作流：`workflows/firmware/firmware-upgrade.workflow.yaml`。

### G. 监控诊断层
- snmp_exporter（指标）+ thola（识别）+ LibreNMS（可选集中看板）；系统工具 ping / traceroute / tcpdump 按需调用。

### H. MCP 层
- 用官方 MCP Rust SDK（[rmcp](https://github.com/modelcontextprotocol/rust-sdk)）把 `adapters/` 暴露成 MCP Server：`device.list`、`device.identify`、`firmware.match`、`firmware.verify`、`device.health` 等只读工具先行；写操作（配置/刷写）必须经过授权确认。（调研阶段评估的 Python SDK 仅作协议参考，不进入实现。）

## 3. 自研模块清单（及「为什么必须自研」）

| 模块 | 位置 | 为什么现有开源不能解决 | 与谁连接 | 如何测试 | 如何扩展 |
| --- | --- | --- | --- | --- | --- |
| 适配器核心契约 | `src/core/` | 各工具接口互不统一，没有跨厂商「识别→能力→兼容性→执行→验证」的统一抽象 | Netmiko/Nornir/Computer Use/固件工具 | `tests/adapters.rs` | 新增 `impl BaseAdapter` 并注册到 `AdapterRegistry` |
| 授权与审计 | `src/core/consent.rs`、`audit.rs` | 开源工具普遍没有「显式授权 + 人工确认 + 审计日志」 | 所有写操作 | `tests/adapters.rs` | 在 `AuditLog` 中追加事件类型 |
| 光猫适配框架 | `src/adapters/ont/`、`adapters/ont/profiles/` | GitHub 无成熟跨厂商 ONT 框架（见调研 2.9） | GenieACS、Playwright MCP、Netmiko、pyserial | `tests/ont_framework.rs` | 新增 `adapters/ont/profiles/*.yaml` |
| 设备画像 | `adapters/<family>/profiles/` | 没有统一的设备画像格式 | 适配器、工作流 | `tests/manifests.rs` / `cargo run -- validate` | 新增 YAML 文件 |
| 工作流定义 | `workflows/` | 各工具工作流分散，无统一描述 | 全部层 | `tests/workflows.rs` | 新增 `*.workflow.yaml` |
| 集成清单 | `integrations/` | 缺少「许可证 + 接入方式 + 责任人」登记 | — | `tests/manifests.rs` | 新增 `integration.yaml` |
| 安装脚本 | `scripts/install/` | 各项目安装方式不一 | — | 本地 `--dry-run` 验证 | 在脚本中新增步骤 |
| 命令行入口 | `src/main.rs`（Rust CLI） | 需要统一体检/列表/校验入口 | 全部 | `tests/cli.rs` | 新增子命令 |

## 4. 版本与更新策略

- 集成清单记录 `min_version` 与 `source_url`，不锁死具体 commit；每季度复核一次上游许可证与活跃度。
- 依赖许可证变化（如某个项目换许可）时，`THIRD_PARTY_LICENSES.md` 必须同步更新，CI 的许可证一致性测试会检查。
- 任何新引入项目先写 `integration.yaml`，再写接入代码。

## 5. 明确不采用

- 破解/提权/绕过认证类：`OpenWRTInvasion`、`ont-super-password` 等；
- 反检测/绕过风控类：`camofox-browser` 等；
- 已归档且无替代的项目（`UI-TARS-desktop`、`Actions-OpenWrt`）仅作参考；
- 强传染性许可证且无隔离必要的大体量项目（AGPL 的 Cherry Studio 等）不作为依赖。