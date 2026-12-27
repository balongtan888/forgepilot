#!/usr/bin/env bash
# 验证 ForgePilot 安装是否可用（Rust 工具链，只读）
set -euo pipefail
# 若 cargo 不在 PATH 但已装在默认位置，则自动补 PATH
if ! command -v cargo >/dev/null 2>&1 && [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

echo "== verify-install =="
cargo build --quiet --locked
cargo run --quiet --locked -- doctor
cargo run --quiet --locked -- validate
cargo test --quiet --locked
echo "== verify-install OK =="
