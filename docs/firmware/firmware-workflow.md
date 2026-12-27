# 固件管理工作流

> 对应需求书「四-E 固件管理层」：固件识别 → 固件下载 → 固件构建 → 兼容性判断 → 固件校验 → 固件升级 → 刷机后验证。
> 工作流文件：`workflows/firmware/firmware-upgrade.workflow.yaml`；刷机步骤：`workflows/flashing/flash-router.workflow.yaml`。

## 0. 铁律

1. **不得假设所有厂商的固件格式和刷写方式相同** —— 每个厂商/型号一份画像（`adapters/<family>/profiles/*.yaml`）。
2. 固件只来自官方或可校验渠道；下载后必须 SHA256 校验。
3. 不匹配就停：`compatibility_check` 不通过 → 终止，并给出原因。
4. 刷写前必须有：备份（配置/分区）→ 哈希校验 → 人工确认。
5. 刷后必须验证；失败进入回滚路径。
6. 不绕过签名校验，不刷破解固件。

## 1. 七阶段流程

| 阶段 | 输入 | 开源工具 | 输出 | 失败分支 |
| --- | --- | --- | --- | --- |
| 1 识别 | 设备地址/凭据引用 | 适配器 + Netmiko（`cat /etc/openwrt_release`） / SNMP / Web 后台 | `DeviceIdentity`（厂商、型号、硬件版本、当前固件版本） | 识别失败 → 转通用探测或人工 |
| 2 兼容性判断 | `DeviceIdentity` | 设备画像 + 兼容矩阵 | `Compatible / Incompatible(原因)` | 不兼容 → 终止 |
| 3 固件匹配/下载 | 型号 + 目标版本 | OpenWrt Firmware Selector / 厂商官方下载页 | 固件 URL + 元数据（版本、哈希、大小） | 无匹配 → 终止 |
| 4 构建（可选） | 型号 target + 包列表 | OpenWrt ImageBuilder / PlatformIO / CMake | 自定义固件镜像 | 构建失败 → 保留日志 |
| 5 校验 | 固件文件 | binwalk + SHA256 + 版本比对 | `VerifyResult(ok, sha256, format)` | 校验失败 → 终止 |
| 6 升级 | 校验通过的镜像 | sysupgrade（OpenWrt）/ fwupd / 厂商 Web 升级（Computer Use） | 执行结果 + 设备重启 | 中断 → 进入恢复流程（TFTP/串口） |
| 7 刷后验证 | 设备 | 适配器 `verify()` + `health()` | 版本号、服务、连通性 | 验证失败 → 回滚 |

## 2. 分厂商策略

| 厂商/类型 | 固件格式 | 刷写入口 | 校验方式 | 回滚 |
| --- | --- | --- | --- | --- |
| OpenWrt 路由器 | `.bin` sysupgrade / factory | SSH `sysupgrade` 或 LuCI | SHA256 + binwalk 识别 | 备份配置；失败用 TFTP/串口恢复 |
| 华硕（原厂/Merlin） | `.trx`/`.w` | 官方 Web 升级 | 官方校验 + 哈希 | 官方恢复模式 |
| TP-Link/小米/华为 消费级 | 厂商 `.bin` | 官方 Web 升级页（Playwright / Computer Use） | 官方页面提示 + 哈希 | 官方恢复 |
| ESP32/ESP8266 | `.bin` | `esptool write_flash`（串口） | esptool 校验 | 重新烧录 |
| Linux 通用设备 | `.cab`/`.fw` | `fwupdmgr update` | LVFS 校验 | `fwupdmgr downgrade`（若支持） |
| 光猫（ONT） | 厂商镜像 | 厂商 Web 后台升级（需授权管理员凭据） | 厂商校验 | 厂商双分区/回退（若支持） |

## 3. 状态机

```
DISCOVERED → IDENTIFIED → COMPATIBLE → FIRMWARE_READY → VERIFIED
          → CONSENT_PENDING → FLASHING → REBOOTING → VERIFYING
          → SUCCESS
          ↘ FAILED → ROLLBACK → ROLLED_BACK
```

每个状态迁移写审计日志（`var/audit/audit.jsonl`）。

## 4. 工具落地位置

- 固件匹配：`integrations/firmware/openwrt-firmware-selector/integration.yaml`
- 固件升级（Linux 本机）：`integrations/firmware/fwupd/integration.yaml`
- 固件分析：`integrations/firmware/binwalk/integration.yaml`
- MCU 烧录：`integrations/firmware/esptool/integration.yaml`
- 构建：`integrations/firmware/platformio-core/integration.yaml`、`integrations/development/cmake/integration.yaml`
- 传输：`integrations/networking/tftpy/integration.yaml`、`tftpd64`

## 5. 测试要求

- `tests/workflows.rs` 校验工作流 schema 与步骤引用；
- 刷写类工作流的所有 `requires_confirmation: true` 步骤不得被跳过；
- 每个固件工作流必须有 `verification` 与 `rollback` 字段。
