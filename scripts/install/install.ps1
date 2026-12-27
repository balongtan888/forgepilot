<#
ForgePilot installer (Windows PowerShell) —— 全 Rust 项目，仅需 Rust 工具链
用法（一键运行，已含 cd）：
  cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -DryRun
  cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -Profile core
  cd "$HOME\forgepilot"; powershell -ExecutionPolicy Bypass -File .\scripts\install\install.ps1 -Profile full
#>
param(
    [switch]$DryRun,
    [ValidateSet("core", "full")][string]$Profile = "core",
    [switch]$Yes
)

$ErrorActionPreference = "Stop"
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Write-Host "== ForgePilot install (PowerShell) =="
Write-Host "仓库根目录: $Root"
Write-Host "profile=$Profile dry_run=$DryRun"

function Invoke-Step {
    param([string]$Description, [scriptblock]$Block)
    if ($DryRun) { Write-Host "[dry-run] $Description" }
    else { Write-Host "+ $Description"; & $Block }
}

# 1) Rust 工具链
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) { throw "找不到 cargo，请先安装 Rust 工具链（https://rustup.rs/）并重开终端" }
Write-Host "[OK] $(& cargo --version) / $(& rustc --version)"

# 2) 仓库结构
foreach ($d in @("docs","integrations","adapters","workflows","tests","scripts","examples","configs","src")) {
    if (-not (Test-Path (Join-Path $Root $d))) { throw "缺少目录 $d" }
}
Write-Host "[OK] 目录结构完整"

# 3) 构建（cargo 自动拉取 crates 并编译库 / CLI / 测试 / 示例）
Set-Location $Root
Invoke-Step "cargo build --locked" { & cargo build --locked }

# 4) doctor
if (-not $DryRun) { & cargo run --quiet --locked -- doctor } else { Write-Host "[dry-run] cargo run --quiet -- doctor" }

Write-Host ""
Write-Host "下一步（一行复制，已含 cd）:"
Write-Host "  cd `"$Root`"; cargo run --quiet -- validate"
Write-Host "  cd `"$Root`"; cargo test --locked"
Write-Host "== 完成 (dry_run=$DryRun) =="
