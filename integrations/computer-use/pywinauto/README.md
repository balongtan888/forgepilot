# pywinauto — ForgePilot 集成

- 上游仓库：https://github.com/pywinauto/pywinauto
- 许可证：BSD-3-Clause
- 层：computer-use ｜ 接入方式：subprocess ｜ 成熟度：stable
- 能力：windows-ui-automation, uia, win32-controls

## 说明

B 层 Windows 增强：通过 UIA/Win32 控件树操作厂商固件升级工具、串口工具、SSH 工具，稳定性优于纯截图。Rust 侧以受控子进程桥接（可选），也可改用 Rust 原生 Windows UI Automation 绑定替代。

## 连接到

- `workflows/computer-use/computer-use.workflow.yaml`

## 外部依赖（可选桥接）

ForgePilot 本体为 Rust；pywinauto 仅作为可选的 Windows 外部桥接工具，由受控子进程调用：

```powershell
pip install pywinauto  # 仅 Windows，可选
```

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
