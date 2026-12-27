# 光猫（ONT）自动化适配框架

GitHub 上没有成熟的跨厂商光猫管理框架（见 `docs/research/open-source-ecosystem-survey.md` 第 2.9 节），
这一块是 ForgePilot 必须自研的部分。框架严格限定在三条**合法接入路径**：

| 路径 | 实现 | 适用 |
| --- | --- | --- |
| Web 后台 | Playwright MCP / Computer Use（`OntAdapter::web_console_steps`） | 绝大多数宽带光猫 |
| TR-069 ACS | `tr069_acs::GenieAcsClient`（GenieACS NBI REST，只读） | 设备归属允许、有 ACS 权限 |
| 厂商开放 CLI | Netmiko / pyserial（可选 subprocess 桥接，仅当厂商明确开放并已授权） | 极少数型号 |

## 目录

```
src/adapters/ont/
├── mod.rs        # OntAdapter：计划模板（只读巡检 / Web 固件升级）
└── tr069_acs.rs  # GenieACS NBI 只读客户端
adapters/ont/profiles/   # huawei / zte / fiberhome / generic-ont 画像（YAML）
```

## 使用（Mock 演示）

```bash
cargo run --example ont-framework
```

## 安全边界

- 只使用操作者本人拥有的合法管理员凭据（`ctx.password_ref` 只存环境变量名）；
- 不做超级密码提取、不破解 telnet、不绕过运营商认证；
- `firmware.upgrade` 只在画像声明且 `compatibility_check` 通过后才生成计划；
- 升级步骤 `confirm_upgrade` 为 L3，必须人工确认。
