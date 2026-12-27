# 首批目标设备支持矩阵

> 状态说明：`框架就绪` = 适配器骨架+画像+测试已就位（Mock 验证）；`实验` = 需要真机联调；`规划中` = 仅有画像草案。
> 任何真机操作前都必须满足 `ConsentGuard`（授权 + 确认）。
> 严禁绕过运营商认证、设备访问控制或厂商安全保护。

## 光猫（ONT）

| 厂商 | 画像 | 合法接入路径 | 状态 | 说明 |
| --- | --- | --- | --- | --- |
| 华为 | `adapters/ont/profiles/huawei-ont.yaml` | Web 后台（Computer Use / Playwright）；明确开放的 SSH/串口 | 框架就绪（Mock） | 不包含任何超级密码/提权逻辑；仅使用管理员提供的合法凭据 |
| 中兴 | `adapters/ont/profiles/zte-ont.yaml` | Web 后台；TR-069（若归属允许） | 框架就绪（Mock） | 同上 |
| 烽火 | `adapters/ont/profiles/fiberhome-ont.yaml` | Web 后台 | 框架就绪（Mock） | 同上 |
| 其他常见光猫 | `adapters/ont/profiles/generic-ont.yaml` | Web 后台（Computer Use 通用流程） | 框架就绪 | 通用识别 + 人工确认式操作 |
| TR-069 ACS（GenieACS） | `src/adapters/ont/tr069_acs.rs` | NBI REST API（只读优先） | 适配器就绪（Mock/离线） | 需要设备归属于可用的 ACS，且操作者有权限 |

## 路由器

| 厂商 | 画像 | 接入路径 | 状态 | 说明 |
| --- | --- | --- | --- | --- |
| OpenWrt | `adapters/routers/profiles/openwrt-generic.yaml` | SSH（可选 Netmiko 桥接 / russh）+ sysupgrade + Firmware Selector | **已实现**（`src/adapters/routers/openwrt.rs`，样例 `examples/router-automation/`） | 官方 OpenWrt 发行版 |
| TP-Link（消费级） | `adapters/routers/profiles/tplink-consumer.yaml` | Web 后台（Playwright / Computer Use）+ 官方固件下载页 | 规划中 | 以官方 Web 升级流程为准 |
| 小米（miWiFi） | `adapters/routers/profiles/xiaomi-miwifi.yaml` | Web 后台 + 官方解锁流程（需用户自行完成） | 规划中 | 不含任何漏洞利用 |
| 华为路由器 | `adapters/routers/profiles/huawei-router.yaml` | Web 后台（HiLink/Web） | 规划中 | — |
| 华硕（ASUS / Merlin） | `adapters/routers/profiles/asuswrt.yaml` | Web 后台 + 官方升级；Merlin 用户按官方说明 | 规划中 | 不集成 Asuswrt-Merlin 代码 |
| 其他网络设备 | `src/adapters/generic/mod.rs` | nmap / SNMP / SSH 探测 | 框架就绪 | 兜底适配器 |

## 交换机

| 类型 | 画像 | 接入路径 | 状态 |
| --- | --- | --- | --- |
| 通用可管理交换机 | `src/adapters/switches/mod.rs` | SSH（Netmiko `device_type` 可配）/ SNMP | 框架就绪（Mock） |

## 升级路线

1. 先用 Mock 设备跑通全部测试与工作流；
2. 在**自有、授权**的 1 台设备上做只读探测（identify/health）；
3. 再在实验室环境验证 plan → apply（非破坏性动作，如重启）；
4. 最后才开放 firmware.upgrade 能力（人工确认 + 备份 + 验证 + 回滚）。
