# 路由器自动化案例（OpenWrt）

演示一条完整的**只读 + 可确认**的固件升级流程：

1. `detect`：根据 SSH banner / HTTP 标题识别设备；
2. `identify`：解析 `/etc/openwrt_release` 与 `/tmp/sysinfo/model`；
3. `compatibility_check`：比对型号与目标版本；
4. `plan("firmware.upgrade")`：生成七步计划（备份 → 校验 → 上传 → sysupgrade → 重启 → 验证），其中 `sysupgrade` 为 L3 需人工确认；
5. `apply`（dry-run）：未授权直接 `NotAuthorized`；dry-run 只返回计划；
6. 用**假 SSH transport** 模拟真实执行与 `verify`（不会触达真实设备）；
7. 全过程写审计日志 `var/audit/audit.jsonl`。

## 运行

```bash
cargo run --example router-automation
```

## 文件

| 文件 | 说明 |
| --- | --- |
| `main.rs` | 可运行的 Rust 演示（`cargo run --example router-automation`） |
| `inventory.example.yaml` | 目标清单示例（RFC 5737 文档地址） |
| `sample_output.txt` | 一次运行的输出快照 |

## 真实设备上要换的东西

- 把 `with_transport(...)` 的闭包换成真实 SSH 会话（Rust：russh / ssh2；或可选 Netmiko subprocess 桥接）读文件 / 执行 `sysupgrade`；
- 把 `password_ref` 指向你的环境变量（不要把密码写进文件）；
- 把 `authorized` 交给你的 `ConsentGuard`，由操作者确认；
- 固件必须来自官方并校验 SHA256。
