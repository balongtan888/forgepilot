# 开源项目调查报告 — ForgePilot 生态调查

- 调查日期：2026-12-27（UTC）
- 数据来源：GitHub 仓库搜索（按 star 排序）+ 仓库元数据 + README / LICENSE 文件原文
- 覆盖范围：需求书「第三项工作」列出的 14 个类别
- 结论先行：**大部分能力已有成熟开源项目可直接复用；真正的空白只有两块 —— 跨厂商设备适配契约、以及光猫（ONT）类设备的统一管理框架。**
- 实现语言：本项目全程使用 **Rust**（`Cargo.toml` / `src/` / `tests/*.rs` / `examples/*/main.rs`），因此 MCP 基础从原先评估的 Python SDK 改为官方 Rust SDK `modelcontextprotocol/rust-sdk`（crate 名 `rmcp`，见 2.14）。

> 数据口径：★ 为检索当日快照，最近推送为仓库 `pushed_at`。许可证以仓库 LICENSE 文件与 GitHub 许可证识别为准，标「NOASSERTION」表示 GitHub 未能自动识别，需按仓库内许可证原文核对（本报告已在能确认时注明原文结论）。

---

## 1. 调查方法

1. 对每个类别使用 GitHub 仓库搜索（`search_repositories`，按 star 排序），关键词覆盖中英文；
2. 对每个候选记录：仓库地址、许可证、语言、★、fork、最近推送、topics、描述；
3. 对入选/备选项目逐一读取 README 与 LICENSE 原文（例如 `trycua/cua`、`OpenHands/OpenHands`、`openwrt/openwrt`、`pyserial`、`nmap`、`librenms`），确认许可证细节与集成方式；
4. 按 12 项统一字段评估（见 `evaluation-checklist.md`），给出「入选 / 备选 / 不采用」结论；
5. 明确列出**合规红线项目**（破解、提权、绕过认证、反检测类）——不进入技术组合。

每个类别的评估维度：

| 字段 | 含义 |
| --- | --- |
| GitHub 地址 | `https://github.com/<owner>/<repo>` |
| 开源许可证 | SPDX 标识或原文结论 |
| 开发语言 | 仓库主语言 |
| 项目活跃程度 | ★ / 最近推送 / 是否归档 |
| 核心功能 | 一句话说明它解决什么 |
| 是否支持本地运行 | 能否离线 / 自托管，是否强制云 |
| 是否依赖商业 API | 是否必须购买厂商云服务 / 模型 API |
| 是否支持二次开发 | 可扩展性（插件、SDK、MCP、CLI） |
| 是否可以直接集成 | ForgePilot 的接入方式（CLI / MCP / API / 子进程 / 库） |
| 是否有成熟 SDK | Python / TypeScript / REST / MCP 等 |
| 是否存在功能重复 | 与本项目其他候选的重复关系 |
| 与本项目的适配方式 | 落在哪一层、哪个目录 |

---

## 2. 分类调查结果

### 2.1 开源 Computer Use 项目（查询 3,902 条结果，审阅前 15）

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [trycua/cua](https://github.com/trycua/cua) | MIT（核心）/ 子目录 FSL-1.1-MIT、AGPL-3.0（见 README「Licensing」） | Rust / Python / TS | 37,201 | 2026-12-27 | Cua Driver：跨 macOS/Windows/Linux 的原生 GUI + 浏览器自动化，CLI + MCP + SDK；**入选 B 层主选** |
| [vercel-labs/agent-desktop](https://github.com/vercel-labs/agent-desktop) | Apache-2.0 | Rust | 29,638 | 2026-12-23 | 面向 AI Agent 的 computer use CLI（无障碍 API / 桌面自动化 / MCP）；**入选 B 层备选** |
| [NVIDIA/NOCA](https://github.com/NVIDIA/NOCA) | Apache-2.0 | Python | 13,534 | 2026-12-23 | NVIDIA Open Computer Agent：桌面 / 浏览器 / 终端的 computer-use agent + CLI；**备选** |
| [simular-ai/Agent-S](https://github.com/simular-ai/Agent-S) | Apache-2.0 | Swift / Python | 13,355 | 2026-12-26 | 开源 SOTA computer-use agent 框架（规划 + grounding + 记忆）；**参考实现** |
| [OthersideAI/self-operating-computer](https://github.com/OthersideAI/self-operating-computer) | MIT | Python | 10,336 | 2026-12-21 | 基于 pyautogui 的早期 CUA 实现，结构简单，适合教学/二次开发 |
| [microsoft/fara](https://github.com/microsoft/fara) | MIT | Python | 6,266 | 2026-09-22 | 微软 Fara 系列 computer-use 模型代码；模型权重另计许可，**不选为运行时** |
| [yuruotong1/autoMate](https://github.com/yuruotong1/autoMate) | MIT | Swift | 4,011 | 2026-12-27 | 本地自动化助手（OmniParser 路线） |
| [TurixAI/TuriX-CUA](https://github.com/TurixAI/TuriX-CUA) | MIT | Python | 3,180 | 2026-09-14 | 开源 CUA（Qwen3-VL 路线），带 MCP |
| [e2b-dev/open-computer-use](https://github.com/e2b-dev/open-computer-use) | Apache-2.0 | Python | 2,433 | 2026-10-23 | 依赖 E2B 云桌面的 computer use，**依赖商业云 → 备选** |
| [OpenHands/open-operator](https://github.com/OpenHands/open-operator) | MIT | — | 437 | 2026-07-26 | OpenHands 的 computer use 资料/代码集合 |
| [bytedance/UI-TARS-desktop](https://github.com/bytedance/UI-TARS-desktop) | Apache-2.0 | TypeScript | 39,597 | 2026-10-09 | UI-TARS 桌面端；**已归档**，仅作参考 |
| [CherryHQ/cherry-studio](https://github.com/CherryHQ/cherry-studio) | AGPL-3.0 | TypeScript | 54,855 | 2026-12-27 | 带 computer use 的 AI 工作台；AGPL 强传染性，**不直接并入** |

**分析**：Computer Use 层已经高度成熟且竞争充分（MIT/Apache-2.0 为主）。ForgePilot 只需要定义「统一能力接口」（观察 → 识别 → 定位 → 执行 → 验证 → 记录），底层通过 MCP/CLI 调 `cua` 或 `agent-desktop`，**完全不值得自研截图、OCR、键鼠注入**。

### 2.2 开源桌面自动化项目

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [asweigart/pyautogui](https://github.com/asweigart/pyautogui) | BSD-3-Clause | Python | 12,794 | 2024-08-20 | 跨平台鼠标/键盘/截图基础库；**入选：Windows/Linux 兜底执行器** |
| [pywinauto/pywinauto](https://github.com/pywinauto/pywinauto) | BSD-3-Clause | Python | 6,521 | 2026-11-08 | Windows 原生 GUI 自动化（Win32/UIA 控件树），**入选：Windows 固件升级工具、串口工具等传统桌面软件的主选** |
| [beuaaa/pywinauto_recorder](https://github.com/beuaaa/pywinauto_recorder) | MIT | Python | 200 | 2026-12-25 | pywinauto 录制回放工具（操作录制→脚本） |
| [dcl632/windows-gui-mcp](https://github.com/dcl632/windows-gui-mcp) | MIT | Python | 8 | 2026-06-05 | pywinauto 封装的 Windows GUI MCP server（可作参考实现） |
| [walkzzz/pywinauto-mcp](https://github.com/walkzzz/pywinauto-mcp) | MIT | Python | 1 | 2026-09-09 | 同类 MCP 封装（社区小项目，仅参考） |
| [robiot/xclicker](https://github.com/robiot/xclicker) | GPL-3.0 | C | 652 | 2026-08-23 | Linux X11 连点器，非通用自动化，不采用 |

**分析**：Windows 上传统桌面软件（厂商固件升级工具多数是 Win32/Qt 程序）优先用 `pywinauto` 的控件树而不是纯截图点击；`cua` 提供统一的跨平台抽象。二者关系：`cua` 主、`pywinauto` 作为 Windows 结构化控件操作的增强。

### 2.3 开源浏览器自动化项目（查询 3,779 条结果）

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [microsoft/playwright](https://github.com/microsoft/playwright) | Apache-2.0 | TypeScript | 103,584 | 2026-12-26 | 浏览器自动化事实标准；**入选：底层引擎** |
| [microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp) | Apache-2.0 | TypeScript | 41,518 | 2026-12-26 | 官方 Playwright MCP server（`npx @playwright/mcp`）；**入选：Agent 接入浏览器后台的首选** |
| [browser-use/browser-use](https://github.com/browser-use/browser-use) | MIT | Python | 124,482 | 2026-12-26 | 自然语言浏览器 Agent（CDP + Playwright）；**入选：任务级浏览器操作** |
| [vercel-labs/agent-browser](https://github.com/vercel-labs/agent-browser) | Apache-2.0 | Rust | 56,897 | 2026-12-26 | 面向 Agent 的浏览器自动化 CLI；**备选** |
| [jackwener/OpenCLI](https://github.com/jackwener/OpenCLI) | Apache-2.0 | JavaScript | 33,856 | 2026-12-23 | 170+ 站点适配器的浏览器 CLI；站点适配思路可借鉴 |
| [nanobrowser/nanobrowser](https://github.com/nanobrowser/nanobrowser) | Apache-2.0 | TypeScript | 14,671 | 2026-12-04 | Chrome 扩展型浏览器 Agent |
| [hangwin/mcp-chrome](https://github.com/hangwin/mcp-chrome) | MIT | TypeScript | 12,601 | 2026-01-06 | Chrome 扩展 MCP server（复用登录态） |
| [Tencent/BrowserSkill](https://github.com/Tencent/BrowserSkill) | MIT | TypeScript | 11,255 | 2026-12-24 | 复用真实已登录浏览器（CLI + 扩展） |
| [ntegals/openbrowser](https://github.com/ntegals/openbrowser) | MIT | TypeScript | 9,618 | 2026-04-02 | 浏览器 Agent 工具包 |
| [browseros-ai/BrowserOS](https://github.com/browseros-ai/BrowserOS) | AGPL-3.0 | Rust | 14,832 | 2026-12-27 | Agent 浏览器，AGPL，不并入 |
| [jo-inc/camofox-browser](https://github.com/jo-inc/camofox-browser) | MIT | JavaScript | 12,853 | 2026-12-27 | 反检测/绕过 Cloudflare 的隐形浏览器，**合规红线：不采用** |

**分析**：光猫/路由器管理后台是典型「需要登录态的 Web 后台」场景，`playwright-mcp` + `browser-use` 已覆盖；不需要为每个厂商写爬虫。**不使用任何反检测/绕过类工具**。

### 2.4 开源 AI Agent 项目（查询 2,357 条结果）

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [OpenHands/OpenHands](https://github.com/OpenHands/OpenHands) | MIT | TypeScript / Python | 96,475 | 2026-12-27 | OpenHands Agent Canvas：自托管编码 Agent 控制中心，支持 ACP 多 Agent 后端、任意 LLM；**入选 A 层主选** |
| [OpenHands/software-agent-sdk](https://github.com/OpenHands/software-agent-sdk) | MIT | Python | 1,561 | 2026-12-27 | OpenHands Agent Server / SDK（REST API）；**入选：程序化调用的入口** |
| [OpenHands/OpenHands-CLI](https://github.com/OpenHands/OpenHands-CLI) | MIT | Python | 285 | 2026-10-22 | 轻量 OpenHands CLI |
| [crewAIInc/crewAI](https://github.com/crewAIInc/crewAI) | MIT | Python | 62,302 | 2026-12-27 | 角色扮演多 Agent 编排框架；**备选（轻量编排）** |
| [aaif-goose/goose](https://github.com/aaif-goose/goose) | Apache-2.0 | Rust | 58,272 | 2026-12-25 | 可扩展的本地 AI Agent（install/execute/edit/test，MCP）；**入选：本地执行型 Agent** |
| [agent0ai/agent-zero](https://github.com/agent0ai/agent-zero) | 自定义（NOASSERTION） | Python | 20,241 | 2026-12-26 | 自托管 Agent 框架，许可证需逐条读，暂不用 |
| [elizaOS/eliza](https://github.com/elizaOS/eliza) | MIT | TypeScript | 20,014 | 2026-12-26 | 多平台 Agent OS，偏社交/加密场景，不选 |
| [TransformerOptimus/SuperAGI](https://github.com/TransformerOptimus/SuperAGI) | MIT | Python | 17,761 | 2025-01-22 | 已停更近 2 年，不选 |
| [future-agi/omega](https://github.com/future-agi/omega) | Apache-2.0 | TypeScript | 6,498 | 2026-12-27 | 新框架，活跃但生态较新，观察 |
| [agentuniverse-ai/agentUniverse](https://github.com/agentuniverse-ai/agentUniverse) | Apache-2.0 | Python | 2,444 | 2026-10-25 | 多 Agent 框架，备选 |

**分析**：A 层选择 OpenHands 作为主控（MIT，自托管，模型无关），Goose 作为本地/终端型备选；不锁定单一模型供应商 —— 所有 Agent 都支持 OpenAI 兼容接口（`configs/models.example.yaml`）。

### 2.5 开源 AI 编程项目（查询 108,497 条结果，噪声较大，改用 `in:name` 精确定位）

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [anomalyco/opencode](https://github.com/anomalyco/opencode) | MIT | Rust | 236,780 | 2026-12-27 | 开源编码 Agent（终端优先）；**入选：AI 编程工作流主 CLI** |
| [cline/cline](https://github.com/cline/cline) | Apache-2.0 | TypeScript | 72,392 | 2026-12-23 | IDE 内自主编码 Agent（SDK/扩展/CLI） |
| [Aider-AI/aider](https://github.com/Aider-AI/aider) | Apache-2.0 | Python | 50,621 | 2026-05-22 | 终端 AI 结对编程；**入选：补丁式小步修改** |
| [aaif-goose/goose](https://github.com/aaif-goose/goose) | Apache-2.0 | Rust | 58,272 | 2026-12-25 | 可执行/编辑/测试的本地 Agent |
| [SWE-agent/SWE-agent](https://github.com/SWE-agent/SWE-agent) | MIT | Python | 21,045 | 2026-12-21 | 学术级 SWE-bench Agent，适合自动修 Issue |
| [SWE-agent/mini-swe-agent](https://github.com/SWE-agent/mini-swe-agent) | MIT | Python | 10,943 | 2026-12-21 | 100 行极简 Agent（SWE-bench >74%）；**入选：轻量自动化修复** |
| [earendil-works/pi](https://github.com/earendil-works/pi) | MIT | TypeScript | 129,936 | 2026-12-26 | 统一 LLM API + agent loop + 编码 CLI |
| [OpenHands/OpenHands](https://github.com/OpenHands/OpenHands) | MIT | TypeScript / Python | 96,475 | 2026-12-27 | Agent Canvas 也可驱动 Claude Code/Codex/Gemini/OpenCode 等 ACP Agent |

**分析**：AI 编程工作流采用「OpenHands/OpenCode 主控 + Aider 小步修改 + mini-swe-agent 自动修复 + 统一测试门禁（pytest）」的组合，全部支持任意 OpenAI 兼容模型，符合「不锁定某一家 AI 厂商」。

### 2.6 开源软件构建工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [platformio/platformio-core](https://github.com/platformio/platformio-core) | Apache-2.0 | Python | 9,735 | 2026-12-24 | 嵌入式构建/固件/烧录/单元测试平台；**入选：固件构建与烧录统一入口** |
| [Kitware/CMake](https://github.com/Kitware/CMake) | BSD-3-Clause | C | 8,203 | 2026-12-27 | 跨平台构建系统；**入选：通用 C/C++ 构建** |
| [buildroot/buildroot](https://github.com/buildroot/buildroot) | 混合（GPL-2.0 为主，GitHub 未识别） | Makefile | 3,735 | 2026-12-26 | 嵌入式 Linux 构建；OpenWrt 的替代路线/参考 |
| [openwrt/openwrt](https://github.com/openwrt/openwrt) | GPL-2.0（README 原文） | C | 29,917 | 2026-12-27 | OpenWrt 构建系统（`make menuconfig` → 交叉编译固件）；**入选：路由器固件构建** |

**分析**：AI 编程工作流需要「编译 → 测试 → 修复」闭环；构建工具以 CLI 方式被 Agent 调用即可，不需要写适配器。

### 2.7 开源固件管理工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [openwrt/firmware-selector-openwrt-org](https://github.com/openwrt/firmware-selector-openwrt-org) | CC0-1.0 | JavaScript | 167 | 2026-12-14 | OpenWrt 官方 Firmware Selector（型号→固件、在线定制构建）；**入选 F 层主选** |
| [fwupd/fwupd](https://github.com/fwupd/fwupd) | LGPL-2.1 | C | 4,273 | 2026-12-25 | Linux 设备固件更新守护进程（LVFS）；**入选：通用固件更新** |
| [ReFirmLabs/binwalk](https://github.com/ReFirmLabs/binwalk) | MIT | Rust | 14,852 | 2026-08-11 | 固件镜像识别/解包/签名扫描；**入选：固件识别与校验** |
| [espressif/esptool](https://github.com/espressif/esptool) | GPL-2.0 | Python | 6,612 | 2026-12-24 | Espressif 芯片串口烧录工具；**入选：ESP 类设备烧录** |
| [espressif/esptool-js](https://github.com/espressif/esptool-js) | Apache-2.0 | TypeScript | 578 | 2026-12-24 | esptool 的 WebSerial 版本 |
| [immortalwrt/immortalwrt](https://github.com/immortalwrt/immortalwrt) | 继承 OpenWrt GPL-2.0 体系（GitHub 未识别） | C | 12,205 | 2026-12-24 | OpenWrt 国内变体；备选 |
| [wukongdaily/ImmortalWrt-ImageBuilder](https://github.com/wukongdaily/ImmortalWrt-ImageBuilder) | GPL-3.0 | Shell | 2,780 | 2026-12-27 | 云端 ImageBuilder 工作流（GitHub Actions） |
| [openwrt/openwrt](https://github.com/openwrt/openwrt) | GPL-2.0 | C | 29,917 | 2026-12-27 | ImageBuilder / 自编译固件来源 |
| [RainbowCloudLabs/omcipcap](https://github.com/RainbowCloudLabs/omcipcap) | MIT | Python | 11 | 2026-10-17 | GPON/XGS-PON OMCI 报文语义分析（ITU-T G.988）；**入选：光猫 OMCI 诊断参考** |
| [22p/openforge](https://github.com/22p/openforge) | MIT | Go | 3 | 2026-10-04 | 自托管 ASU 构建服务器（含 firmware selector）；可选参考 |

**分析**：固件下载/构建以 OpenWrt Firmware Selector + ImageBuilder 为主；通用 Linux 设备用 fwupd；固件文件分析用 binwalk；MCU 用 esptool。**不做固件托管镜像站**，只引用官方下载源并校验哈希。

### 2.8 开源路由器刷机工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [openwrt/openwrt](https://github.com/openwrt/openwrt) | GPL-2.0 | C | 29,917 | 2026-12-27 | 主流开源路由器固件（sysupgrade 流程） |
| [openwrt/luci](https://github.com/openwrt/luci) | Apache-2.0 | JavaScript | 8,108 | 2026-12-26 | OpenWrt Web 管理界面（LUCI=LuCI） |
| [Asuswrt-Merlin/asuswrt-merlin.ng](https://github.com/Asuswrt-Merlin/asuswrt-merlin.ng) | 混合许可（GitHub 未识别，含厂商专有组件） | C | 6,344 | 2026-12-25 | 华硕路由器第三方固件；适配时只走官方 Web 升级流程 |
| [immortalwrt/immortalwrt](https://github.com/immortalwrt/immortalwrt) | 继承 GPL-2.0 体系 | C | 12,205 | 2026-12-24 | OpenWrt 变体 |
| [P3TERX/Actions-OpenWrt](https://github.com/P3TERX/Actions-OpenWrt) | MIT | Shell | 7,588 | 2024-03-02 | GitHub Actions 云编译模板（已归档） |
| [bigbugcc/OpenWrts](https://github.com/bigbugcc/OpenWrts) | MIT | JavaScript | 777 | 2026-12-06 | OpenWrt 固件下载索引 |
| [freifunk-gluon/gluon](https://github.com/freifunk-gluon/gluon) | 混合（NOASSERTION） | Lua | 624 | 2026-12-27 | 基于 OpenWrt 的 mesh 固件框架 |
| [acecilia/OpenWRTInvasion](https://github.com/acecilia/OpenWRTInvasion) | 无许可证 | Lua | 1,838 | 2023-12-10 | 小米路由器 root Shell 漏洞利用工具，**合规红线：不采用、不集成、不引用** |

**分析**：刷机本身没有「通用开源工具」——每家的刷写入口不同（Web 升级页、TFTP 恢复、sysupgrade、串口/ Breed）。ForgePilot 的应对方式：**声明式设备画像（profile）+ 工作流模板**，刷写动作按「官方支持的方式」执行：OpenWrt 用 sysupgrade / factory 镜像，华硕用官方 Web 升级，小米用官方解锁后刷写，不碰漏洞与提权。

### 2.9 开源光猫（ONT）管理工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [genieacs/genieacs](https://github.com/genieacs/genieacs) | AGPL-3.0 | TypeScript | 844 | 2026-11-18 | TR-069/CWMP Auto Configuration Server（ACS）；**入选：唯一成熟的开源 ONT 集中管理路线** |
| [GeiserX/genieacs-container](https://github.com/GeiserX/genieacs-container) | GPL-3.0 | Shell | 138 | 2026-12-25 | GenieACS 的 Helm/容器部署 |
| [genieacs/genieacs-gui](https://github.com/genieacs/genieacs-gui) | MIT | Ruby | 124 | 2022-06-01 | GenieACS 旧版 GUI |
| [RainbowCloudLabs/omcipcap](https://github.com/RainbowCloudLabs/omcipcap) | MIT | Python | 11 | 2026-10-17 | OMCI 协议语义分析框架 |
| [saquili/open-dfp-34x-2c](https://github.com/saquili/open-dfp-34x-2c) | GPL-2.0 | C | 9 | 2026-12-26 | ODI DFP-34X-2C GPON SFP 棒开源固件（含自有 OMCI 栈） |
| [0xRadikal/pppoe-vlan-gpon-diagnostics](https://github.com/0xRadikal/pppoe-vlan-gpon-diagnostics) | MIT | PowerShell | 2 | 2026-08-26 | GPON PPPoE 报文级诊断工具 |
| [max-enk/Zyxel-PMG3000-D20B-Firmware-Patch](https://github.com/max-enk/Zyxel-PMG3000-D20B-Firmware-Patch) | 无 | Python | 1 | 2026-10-22 | 单一型号固件补丁，参考 |
| [yashau/ymod-dfp34x](https://github.com/yashau/ymod-dfp34x) | MIT | C | 1 | 2026-12-27 | DFP-34X-2IY3 自定义固件，参考 |
| [liweisi07/ont-super-password](https://github.com/liweisi07/ont-super-password) | 无许可证 | Python | 3 | 2026-12-02 | 提取光猫超级密码/telnet 密码，**合规红线：不采用** |

**结论（重要）**：GitHub 上**没有**成熟的、跨厂商的「光猫管理框架」。原因是：

1. 光猫（ONT）的配置面大多在运营商 ACS（TR-069）之下，本地开放给用户的管理入口受限；
2. 厂商 Web 后台私有化，固件闭源，没有统一 API；
3. 涉及运营商认证，任何「破解/提权/提取超级密码」路径都触碰合规红线。

因此 **光猫自动化适配框架是 ForgePilot 必须自己写的部分**，实现路线限定为三条合法路径：
- **TR-069 ACS 路线**：GenieACS 的北向接口（NBI REST API）做只读/受控查询（若设备归属允许）；
- **Web 后台路线**：用合法管理员凭据，经 Playwright MCP / Computer Use 操作厂商 Web 管理页面（自动填充、升级、重启、状态读取）；
- **CLI/串口路线**：厂商明确开放了 SSH/Telnet/串口时，经 Netmiko/pyserial 做只读探测与配置（仅限已授权设备）。

### 2.10 开源硬件识别工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [nmap/nmap](https://github.com/nmap/nmap) | **Nmap Public Source License v0.95（NPSL，不是标准 GPL）** | C | 14,378 | 2026-12-27 | 网络发现/端口/服务/OS 指纹；**入选：设备发现**（注意许可证，仅以子进程方式调用，不复制代码） |
| [lyonel/lshw](https://github.com/lyonel/lshw) | GPL-2.0 | C++ | 335 | 2026-10-28 | Linux 本机硬件清单（HardWare LiSter） |
| [open-mpi/hwloc](https://github.com/open-mpi/hwloc) | GitHub 未识别（BSD 风格，需查 LICENSE） | C | 759 | 2026-12-21 | 本机拓扑/硬件位置信息 |
| [gregkh/usbutils](https://github.com/gregkh/usbutils) | 仓库未标注 | C | 469 | 2026-12-01 | `lsusb` 等 USB 工具 |
| [fwupd/fwupd](https://github.com/fwupd/fwupd) | LGPL-2.1 | C | 4,273 | 2026-12-25 | 设备枚举（`fwupdmgr get-devices`）也可作设备识别来源 |

**分析**：硬件识别分三类：网络侧（nmap/SNMP）、本机侧（lshw/lsblk/lsusb/udev）、厂商侧（Web 后台 / Computer Use 读取型号页）。优先子进程调用系统工具，不重复实现。

### 2.11 开源网络设备运维工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [ansible/ansible](https://github.com/ansible/ansible) | GPL-3.0 | Python | 72,157 | 2026-12-23 | 无代理 IT 自动化（含网络模块）；**入选：批量配置/定时任务** |
| [ktbyers/netmiko](https://github.com/ktbyers/netmiko) | MIT | Python | 4,356 | 2026-12-08 | 多厂商 SSH 库（华为/中兴/思科/华为/H3C 等 `device_type`）；**入选：设备 CLI 操作核心** |
| [nornir-automation/nornir](https://github.com/nornir-automation/nornir) | Apache-2.0 | Python | 1,647 | 2026-12-23 | 纯 Python 多线程网络自动化框架（inventory + 插件）；**入选：批量编排** |
| [NornFlow/nornflow](https://github.com/NornFlow/nornflow) | MIT | Python | 48 | 2026-07-26 | 基于 Nornir 的工作流编排 |
| [network-unit-testing-system/nuts](https://github.com/network-unit-testing-system/nuts) | MIT | Python | 180 | 2026-08-05 | 用 pytest+nornir 做网络状态断言测试 |
| [ansible/awx](https://github.com/ansible/awx) | NOASSERTION | Python | 15,697 | 2026-12-24 | Ansible Web UI/REST API（AWX） |
| [nautobot/nautobot-app-nornir](https://github.com/nautobot/nautobot-app-nornir) | NOASSERTION | Python | 28 | 2026-12-14 | Nautobot 的 Nornir 插件（CMDB 联动） |

**分析**：设备运维以 **Netmiko（单机/会话）+ Nornir（批量）+ Ansible（配置管理与定时）+ nuts（断言测试）** 为组合。SNMP 侧走 `snmp_exporter` 或 pysnmp（备选）。

### 2.12 开源 SSH、串口、TFTP 工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [paramiko/paramiko](https://github.com/paramiko/paramiko) | LGPL-2.1 | Python | 9,929 | 2026-12-07 | Python SSHv2 协议库（Netmiko 的底层） |
| [ronf/asyncssh](https://github.com/ronf/asyncssh) | EPL-2.0 | Python | 1,779 | 2026-12-27 | asyncio SSH 客户端/服务端 |
| [pyserial/pyserial](https://github.com/pyserial/pyserial) | **BSD-3-Clause**（LICENSE.txt 原文确认） | Python | 3,611 | 2026-05-19 | 串口通信库；**入选：串口操作核心** |
| [PJO2/tftpd64](https://github.com/PJO2/tftpd64) | GPL-2.0 | C | 885 | 2025-10-21 | Windows 平台最常用的 TFTP/DHCP/DNS 服务套件；**入选：Windows 路由器救砖 TFTP 服务** |
| [msoulier/tftpy](https://github.com/msoulier/tftpy) | MIT | Python | 197 | 2026-09-20 | 纯 Python TFTP 库（客户端+服务端）；**入选：跨平台 TFTP 实现** |
| [pin/tftp](https://github.com/pin/tftp) | MIT | Go | 330 | 2026-07-03 | Go TFTP 服务端/客户端库 |

**分析**：SSH 协议层不复用自研，直接 Paramiko/AsyncSSH + Netmiko；串口用 pyserial；TFTP 用 tftpy（跨平台）或 tftpd64（Windows 成品）。OpenSSH、curl、socat 等系统工具按需调用。

### 2.13 开源设备监控与诊断工具

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [librenms/librenms](https://github.com/librenms/librenms) | **GPL-3.0**（LICENSE.txt 原文确认，含第三方例外） | PHP | 5,095 | 2026-12-27 | 社区网络监控系统（SNMP/自动发现/告警）；**入选：可选集中监控** |
| [zabbix/zabbix](https://github.com/zabbix/zabbix) | AGPL-3.0 | Go Template / C | 6,729 | 2026-12-26 | 企业级监控（agent + SNMP）；备选 |
| [ntop/ntopng](https://github.com/ntop/ntopng) | GPL-3.0 | Lua / C++ | 8,436 | 2026-12-24 | 流量监控（NetFlow/sFlow/eBPF） |
| [prometheus/snmp_exporter](https://github.com/prometheus/snmp_exporter) | Apache-2.0 | Go | 2,214 | 2026-12-16 | Prometheus 的 SNMP 采集器；**入选：轻量指标采集** |
| [inexio/thola](https://github.com/inexio/thola) | BSD-2-Clause | Go | 299 | 2025-12-16 | SNMP 设备识别与监控（输出兼容 Nagios/Icinga/Zabbix）；**入选：SNMP 设备识别** |
| [networkupstools/nut](https://github.com/networkupstools/nut) | NOASSERTION | C | 4,568 | — | UPS 监控（网络设备供电诊断外围） |
| [netxms/netxms](https://github.com/netxms/netxms) | NOASSERTION | C++ | 443 | — | 基础设施监控（备选） |

**分析**：诊断动作（ping/traceroute/speedtest/packet capture）可直接用系统工具；集中监控选 LibreNMS（GPL-3.0）或 Prometheus + snmp_exporter（Apache-2.0）。GPL/AGPL 软件只作为独立部署的服务运行，不并入本项目代码。

### 2.14 开源 MCP 工具和插件

| 项目 | 许可证 | 语言 | ★ | 最近推送 | 核心功能与结论 |
| --- | --- | --- | ---: | --- | --- |
| [modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk) | Apache-2.0（LICENSE 为 MIT→Apache-2.0 过渡；docs CC-BY-4.0） | Rust | 4,281 | 2026-12-24 | 官方 MCP Rust SDK（crate 名 `rmcp`）；**入选：自研 MCP Server 的基础（全 Rust 技术栈）** |
| [modelcontextprotocol/python-sdk](https://github.com/modelcontextprotocol/python-sdk) | MIT | Python | 25,273 | 2026-12-23 | 官方 MCP Python SDK；**参考**：协议语义与工具注册写法（本项目不使用 python-lib 接入） |
| [modelcontextprotocol/typescript-sdk](https://github.com/modelcontextprotocol/typescript-sdk) | GitHub 未识别 | TypeScript | 14,003 | 2026-12-24 | 官方 MCP TS SDK |
| [modelcontextprotocol/registry](https://github.com/modelcontextprotocol/registry) | NOASSERTION | Go | 7,606 | 2026-12-27 | MCP 官方注册表服务 |
| [microsoft/playwright-mcp](https://github.com/microsoft/playwright-mcp) | Apache-2.0 | TypeScript | 41,518 | 2026-12-26 | 浏览器 MCP（见 2.3） |
| [hangwin/mcp-chrome](https://github.com/hangwin/mcp-chrome) | MIT | TypeScript | 12,601 | 2026-01-06 | Chrome 扩展 MCP |
| [getsentry/MobileBuildMCP](https://github.com/getsentry/MobileBuildMCP) | MIT | TypeScript | 6,694 | 2026-12-23 | iOS/macOS 构建 MCP（参考写法） |
| [executeautomation/mcp-playwright](https://github.com/executeautomation/mcp-playwright) | MIT | TypeScript | 5,686 | 2025-12-13 | 社区 Playwright MCP |
| [ntunes/netmiko-mcp-server](https://github.com/ntunes/netmiko-mcp-server) | 未标注 | Python | 6 | 2026-01-21 | Netmiko 的 MCP 封装（**参考实现**：设备 CLI 工具的 MCP 暴露） |
| [dcl632/windows-gui-mcp](https://github.com/dcl632/windows-gui-mcp) | MIT | Python | 8 | 2026-06-05 | pywinauto MCP（参考） |

**分析**：ForgePilot 自己的适配器层应以 **MCP Server** 形式暴露给任意 Agent（OpenHands / Goose / Claude Code 等），官方 Python SDK（MIT）即可。MCP 生态里还缺少面向「硬件设备适配」的标准 server，这正好是 ForgePilot 的增量。

---

## 3. 空白与必须自研的部分

| 需求 | 现成开源能否解决 | 结论 |
| --- | --- | --- |
| 统一 Computer Use 能力接口（观察/识别/定位/执行/验证/记录） | 各有实现（cua/agent-desktop/NOCA），接口不统一 | **自研薄适配层**（`docs/computer-use/capability-interface.md`） |
| 跨厂商设备适配契约（识别→型号→固件→能力→兼容性→错误→测试） | 无 | **自研（Rust）**（`src/core/`、`docs/hardware/adapter-spec.md`） |
| 光猫（ONT）统一适配框架 | 无成熟框架（仅有 GenieACS 与零散分析工具） | **自研（Rust）**（`src/adapters/ont/`） |
| 固件升级前兼容性检查与刷后验证编排 | 片段有，端到端无 | **自研工作流**（`workflows/firmware/`） |
| 授权确认 + 审计日志 | 无 | **自研（Rust）**（`src/core/consent.rs`、`audit.rs`） |
| AI Agent、桌面/浏览器控制、SSH/串口/TFTP、固件下载/构建 | 有成熟项目 | **复用，不自研** |

---

## 4. 合规红线（明确不采用）

| 项目 | 原因 |
| --- | --- |
| `acecilia/OpenWRTInvasion` | 小米路由器 root Shell 漏洞利用 |
| `liweisi07/ont-super-password` | 提取光猫超级密码 / telnet 密码 |
| `jo-inc/camofox-browser` | 反检测 / 绕过 Cloudflare 等风控 |
| `samugit83/redamon` 等攻击性安全框架 | 与设备运维无关，且有法律风险 |
| 任何「破解固件」「去校验补丁」类工具 | 违反「不得绕过设备访问控制或厂商安全保护」 |

> 说明：`Asuswrt-Merlin` 等第三方固件本身不是破解工具，但涉及厂商专有代码与保修条款，ForgePilot 只把「官方 Web 升级」纳入自动化流程。

---

## 5. 许可证要点速览

- **MIT / Apache-2.0 / BSD**：cua（核心）、agent-desktop、NOCA、Agent-S、OpenHands、OpenCode、Playwright、playwright-mcp、browser-use、OpenWrt Firmware Selector（CC0）、binwalk、esptool、Netmiko、Nornir、pyserial、tftpy、snmp_exporter、thola、MCP SDK —— 可安全作为依赖/子进程集成。
- **LGPL-2.1**：fwupd、Paramiko —— 动态链接/子进程调用无碍，不静态改码。
- **GPL-2.0**：OpenWrt、esptool、lshw、tftpd64 —— 只以**独立进程/独立部署**方式使用，不把其代码并入 Apache-2.0 仓库。
- **GPL-3.0**：Ansible、LibreNMS —— 同上，独立部署。
- **AGPL-3.0**：GenieACS、Zabbix、ntopng —— 若对外提供网络服务需注意 AGPL 条款；ForgePilot 仅通过其 REST 接口调用，不修改其代码、不与之链接。
- **特殊许可证**：
  - `nmap` → **NPSL v0.95**（Nmap Public Source License），不是标准 GPL；不得把 nmap 代码/数据文件并入，只以子进程读取输出；
  - `trycua/cua` → 核心 MIT，但 `Cua Spaces` 为 **FSL-1.1-MIT（Source Available）**，`cua-som` 为 AGPL-3.0 —— 只使用 MIT 部分（Cua Driver / SDK）；
  - `Asuswrt-Merlin`、`immortalwrt`、`buildroot` → 混合许可，集成前逐项核对。

完整清单与义务见根目录 [`THIRD_PARTY_LICENSES.md`](../../THIRD_PARTY_LICENSES.md)。

---

## 6. 结论：推荐的开源技术组合

| 层 | 主选 | 备选 |
| --- | --- | --- |
| A. AI Agent | OpenHands（Agent Canvas + software-agent-sdk） | Goose、CrewAI |
| B. Computer Use | cua (Cua Driver) + pywinauto（Windows 控件树） | agent-desktop、NOCA、Agent-S |
| C. 浏览器自动化 | Playwright MCP + browser-use | agent-browser |
| D. AI 编程 | OpenCode + Aider + mini-swe-agent | Cline、OpenHands-CLI |
| E. 硬件操作 | Netmiko + Nornir + pyserial + tftpy + Ansible | asyncssh、pin/tftp、tftpd64 |
| F. 固件管理 | OpenWrt Firmware Selector + ImageBuilder + fwupd + binwalk + esptool | PlatformIO、ImmortalWrt、esptool-js |
| G. 监控诊断 | snmp_exporter + thola | LibreNMS、Zabbix、ntopng |
| H. MCP | modelcontextprotocol/rust-sdk（rmcp）、playwright-mcp、mcp-chrome | modelcontextprotocol/python-sdk（参考）、netmiko-mcp-server、windows-gui-mcp |

详见 [`docs/architecture/tech-stack.md`](../architecture/tech-stack.md)。