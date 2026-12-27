# 架构总览

## 1. 设计目标

让 AI 能利用开源工具完成：写代码 → 编译 → 测试 → 修错；通过 Computer Use 操作桌面软件；通过浏览器操作管理后台；识别硬件；匹配/校验/升级固件；自动配置、监控、诊断与维护设备。

**约束**：不重造轮子、不锁定 AI 厂商、不依赖商业云、保留许可证、只操作已授权设备。

## 2. 六层结构

```
┌──────────────────────────────────────────────────────────────┐
│ A. AI Agent 层    OpenHands / Goose / OpenCode / Aider        │
│    规划 · 代码 · 终端 · 工具调用 · 测试                        │
├──────────────────────────────────────────────────────────────┤
│ B. Computer Use 层   cua / agent-desktop / pywinauto          │
│    观察 → 识别 → 定位 → 执行 → 验证 → 记录                     │
├──────────────────────────────────────────────────────────────┤
│ C. 浏览器自动化层    Playwright MCP / browser-use             │
├──────────────────────────────────────────────────────────────┤
│ D. 软件开发层        Git / CMake / PlatformIO / cargo test    │
├──────────────────────────────────────────────────────────────┤
│ E. 硬件操作层        Netmiko / Nornir / Ansible / pyserial    │
│                      tftpy / GenieACS / SNMP                  │
├──────────────────────────────────────────────────────────────┤
│ F. 固件与运维层      Firmware Selector / fwupd / binwalk      │
│                      esptool / snmp_exporter / LibreNMS       │
├──────────────────────────────────────────────────────────────┤
│ ★ 适配器层 adapters/  统一契约 · 授权确认 · 审计 · 可回滚      │
└──────────────────────────────────────────────────────────────┘
```

## 3. 三个核心抽象

### 3.1 集成清单 Integration Manifest（`integrations/**/integration.yaml`）
描述「我们用哪个开源项目、什么许可证、怎么接、放在哪一层、谁来维护」。它是一份**可校验的数据**，由 `tests/manifests.rs` 与 `cargo run -- validate` 依据 `integrations/_schema/integration.schema.json` 验证。

### 3.2 设备适配器 Adapter（`src/core/` + `src/adapters/**`，Rust）
统一设备生命周期：

```
detect() → identify() → firmware_info() → capabilities()
        → compatibility_check() → plan() → apply() → verify() → health()
```

所有写操作经过 `ConsentGuard`（授权 + 人工确认）与 `AuditLog`。默认 `dry_run=true`，不会下发任何变更。

### 3.3 自动化工作流 Workflow（`workflows/**/*.workflow.yaml`）
把上面两者编排成可重复执行的步骤序列（例如：识别设备 → 匹配固件 → 校验 → 备份 → 升级 → 验证）。由 `workflows/_schema/workflow.schema.json` 校验。

## 4. 数据流（以「给一台 OpenWrt 路由器升级固件」为例）

1. **发现**：nmap/ARP 找设备 → `src/adapters/generic` 收集 MAC/厂商 OUI；
2. **识别**：`src/adapters/routers/openwrt.rs` 通过 SSH（可选 Netmiko 桥接 / russh）读 `/etc/openwrt_release`、`/tmp/sysinfo/model`；
3. **固件匹配**：OpenWrt Firmware Selector 查询对应 target 与版本；下载官方镜像；
4. **校验**：SHA256 + binwalk 确认镜像格式；
5. **计划与确认**：生成 plan（备份配置 → sysupgrade -n 或保留配置）→ `ConsentGuard.authorize()` → 人工 `confirm()`；
6. **执行**：SSH 下发 sysupgrade；设备重启；
7. **验证**：重连后比对版本号、服务状态、连通性；
8. **回滚**：若验证失败，使用备份配置/旧固件路径回滚；
9. **审计**：全程写入 `var/audit/audit.jsonl`。

## 5. 为什么这样分层

- 每层都可以被独立替换（例如把 cua 换成 agent-desktop，不影响 A/C/E/F 层）；
- 第三方工具只通过进程/API/MCP 连接，保持许可证边界清晰；
- 自研代码集中在「适配器 + 工作流 + 安装脚本」，且全部为 Rust（`src/` + `tests/*.rs` + `examples/*/main.rs`），最小化维护面。
