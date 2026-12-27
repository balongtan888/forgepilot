#!/usr/bin/env bash
# 运行 ForgePilot 全部 Rust 测试与清单校验
set -euo pipefail
# 若 cargo 不在 PATH 但已装在默认位置，则自动补 PATH
if ! command -v cargo >/dev/null 2>&1 && [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
cargo run --quiet --locked -- validate
cargo test --locked "$@"
