# ForgePilot 安装验证（PowerShell，Rust 工具链，只读）
$Root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
Set-Location $Root
cargo build --quiet --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo run --quiet --locked -- doctor
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo run --quiet --locked -- validate
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --quiet --locked
