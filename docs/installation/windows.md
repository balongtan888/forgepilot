# Windows 安装与验证（PowerShell）

> Windows 是 Computer Use 的主战场之一（厂商固件升级工具、串口工具、路由器/光猫管理软件多为 Win32/Qt 桌面程序）。
> 以下所有命令均为 **PowerShell 一键命令**，已包含切换工作目录的 `cd`，直接整行复制运行即可。

## 前置条件

- Windows 10/11 + PowerShell 5.1 或 PowerShell 7
- Rust 工具链：`winget install Rustlang.Rustup`，或从 https://rustup.rs/ 下载安装包（装完重开终端，`cargo --version` 可用）
- 可选：Visual Studio Build Tools（MSVC 链接器）、Node.js 20+（Playwright MCP）、Git for Windows

## 一键安装

```powershell
cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -DryRun
```

```powershell
cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -Profile core
```

```powershell
cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -Profile full
```

参数与 Linux 版一致：`-DryRun` / `-Profile core|full` / `-Yes`。

## 一键验证

```powershell
cd "$HOME\forgepilot"; cargo run --quiet --locked -- doctor
```

```powershell
cd "$HOME\forgepilot"; cargo test --locked
```

```powershell
cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\verify-install.ps1
```

## 可选：Windows 侧的外部工具

```powershell
cd "$HOME\forgepilot"; npx -y @playwright/mcp@latest --help
```

- **pywinauto**（可选外部桥接）：Windows 控件树级桌面自动化；Rust 侧通过 `subprocess` 受控调用（`python -m pip install pywinauto`），或改用 Rust 原生 Windows UI Automation 绑定。
- **tftpd64**（独立可执行文件）：路由器 TFTP 救砖服务，从 https://www.tftpd64.com 或 GitHub 仓库获取。
- **cua / agent-desktop**：按各自 README 的 PowerShell 安装命令安装。

## 说明

- 安装脚本只操作仓库内的 `target/` 与用户目录，不写系统目录、不设开机自启。
- 所有适配器默认 `dry_run=true`，在 Windows 上运行示例前同样需要显式授权。
