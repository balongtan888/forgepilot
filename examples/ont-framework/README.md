# 光猫自动化适配框架演示（Mock）

对应交付物「光猫自动化适配框架」：`adapters/ont/`。

## 运行

```bash
cargo run --example ont-framework
```

演示内容：
1. 华为光猫适配器 `huawei-ont`：detect（HTTP 标题/页面文本证据）→ identify → compatibility_check；
2. `status.read` 计划：Playwright MCP 打开 Web 后台 → 合法管理员凭据登录 → 读取状态 → 记录；
3. `firmware.upgrade` 计划：`confirm_upgrade` 为 L3 步骤，必须人工确认；
4. GenieACS NBI 只读客户端（假 transport）：`list_devices()` + `summarize()`。

## 文件

| 文件 | 说明 |
| --- | --- |
| `main.rs` | 可运行的 Rust 演示（内置离线 Mock 光猫的可观测信号 + observed 字段） |

## 边界

- 不包含任何破解/提权/超级密码提取逻辑；
- 仅使用操作者本人拥有的合法管理员凭据（`password_ref` 只存环境变量名）。
