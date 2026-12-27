# 目录结构与职责

```
forgepilot/
├── Cargo.toml / Cargo.lock        # Rust 包定义（库 forgepilot + CLI）
├── README.md / LICENSE / NOTICE / CONTRIBUTING.md / SECURITY.md / THIRD_PARTY_LICENSES.md
├── src/                           # 全部自研代码（Rust）
│   ├── lib.rs                     # 库入口：core / adapters / validate
│   ├── main.rs                    # CLI：doctor / list / validate / audit-tail
│   ├── validate.rs                # integrations / profiles / workflows 清单校验
│   ├── core/                      # BaseAdapter trait、Registry、ConsentGuard、AuditLog、models、errors、profile
│   └── adapters/
│       ├── ont/                   # 光猫（ONT）适配框架 + tr069_acs 只读客户端
│       ├── routers/               # 路由器适配器（OpenWrt）
│       ├── switches/              # 交换机通用适配器（占位）
│       └── generic/               # 通用设备适配器
├── tests/                         # Rust 集成测试（cargo test）
│   ├── manifests.rs               # 32 份集成清单校验
│   ├── license_consistency.rs     # 清单 ↔ THIRD_PARTY_LICENSES.md 一致性
│   ├── adapters.rs                # 适配器契约 / 授权确认 / 审计脱敏
│   ├── ont_framework.rs           # 光猫框架 + TR-069 只读客户端
│   ├── workflows.rs               # 6 条工作流校验
│   └── cli.rs                     # CLI 子命令
├── examples/                      # Rust 示例（cargo run --example <name>）
│   ├── router-automation/main.rs  # 路由器自动化案例（OpenWrt，mock transport）
│   ├── ont-framework/main.rs      # 光猫适配框架演示（Mock 设备）
│   ├── ops-automation/main.rs     # 自动运维案例（离线巡检 + 文本报告）
│   └── computer-use/              # Computer Use 工作流示例（JSON trace）
├── adapters/                      # 设备画像（YAML 数据）+ 各 family 的 README
│   ├── ont/profiles/*.yaml        # 华为 / 中兴 / 烽火 / 通用光猫画像
│   ├── routers/profiles/*.yaml    # OpenWrt / TP-Link / 小米 / 华为 / 华硕画像
│   ├── switches/profiles/*.yaml
│   ├── generic/profiles/*.yaml
│   └── profiles/profile.schema.json
├── integrations/                  # 集成清单：每个外部项目一个目录
│   ├── _schema/                   # integration.schema.json
│   ├── ai-agents/                 # openhands, goose, opencode, aider, cline, mini-swe-agent, rmcp
│   ├── computer-use/              # cua, pywinauto, agent-desktop, noca
│   ├── browser/                   # playwright-mcp, browser-use, agent-browser
│   ├── firmware/                  # openwrt-firmware-selector, fwupd, binwalk, esptool, platformio-core, openwrt
│   ├── networking/                # netmiko, nornir, ansible, genieacs, tftpy, tftpd64, pyserial, snmp-exporter, thola, librenms, nmap
│   └── development/               # cmake
├── workflows/                     # 工作流定义（YAML）+ 每类 README
│   ├── _schema/                   # workflow.schema.json
│   ├── computer-use/              # Computer Use 工作流
│   ├── development/               # AI 编程工作流
│   ├── firmware/                  # 固件管理工作流
│   ├── flashing/                  # 刷机工作流
│   ├── configuration/             # 设备配置工作流
│   └── maintenance/               # 自动运维工作流
├── scripts/
│   ├── install/                   # install.sh / install.ps1 / verify-install.sh / verify-install.ps1
│   └── tests/run_tests.sh         # cargo run -- validate + cargo test
├── docs/
│   ├── architecture/              # 架构总览、技术组合、目录说明
│   ├── research/                  # 开源生态调研报告 + 评估清单
│   ├── installation/              # Linux / Windows 安装说明
│   ├── computer-use/              # Computer Use 能力接口与安全模型
│   ├── hardware/                  # 适配器规范、设备支持矩阵
│   ├── firmware/                  # 固件管理工作流说明
│   ├── integrations/              # 集成模型规范
│   └── policies/                  # 许可证策略、安全与合规
├── configs/                       # 示例配置：模型端点、设备清单、策略
└── .github/                       # CI、Issue 模板、PR 模板
```

## 命名与放置规则

| 类型 | 放置位置 | 命名 |
| --- | --- | --- |
| 外部项目集成 | `integrations/<layer>/<project>/` | `integration.yaml` + `README.md` |
| 设备适配器代码 | `src/adapters/<family>/` | `snake_case.rs`（`impl BaseAdapter`） |
| 核心契约 | `src/core/` | `snake_case.rs` |
| 设备画像 | `adapters/<family>/profiles/`（共享 schema：`adapters/profiles/profile.schema.json`） | `<vendor>[-<model>].yaml` |
| 工作流 | `workflows/<stage>/` | `<name>.workflow.yaml` |
| 测试 | `tests/` | `<topic>.rs` |
| 示例 | `examples/<name>/main.rs` | `cargo run --example <name>` |
| 运行时数据 | `var/`（gitignore） | `audit/audit.jsonl`、`reports/`、`logs/` |
