#!/usr/bin/env bash
# ForgePilot installer (Linux/macOS/WSL2) —— 全 Rust 项目，仅需 Rust 工具链
# 用法:
#   bash scripts/install/install.sh --dry-run
#   bash scripts/install/install.sh --profile core
#   bash scripts/install/install.sh --profile full
set -euo pipefail

DRY_RUN=0
PROFILE="core"
YES=0

# 若 cargo 不在 PATH 但已装在默认位置，则自动补 PATH
if ! command -v cargo >/dev/null 2>&1 && [[ -x "$HOME/.cargo/bin/cargo" ]]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

usage() {
  cat <<USAGE
ForgePilot installer（Rust）
  --dry-run            只打印将执行的步骤，不修改任何东西
  --profile core|full  core=cargo build（构建库、CLI、测试与示例）
                       full=core + 提示安装外部开源工具（不自动执行）
  --yes                非交互确认（CI）
  -h, --help           显示帮助
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run) DRY_RUN=1; shift ;;
    --profile) PROFILE="${2:-}"; shift 2 ;;
    --yes) YES=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "未知参数: $1"; usage; exit 2 ;;
  esac
done

if [[ "$PROFILE" != "core" && "$PROFILE" != "full" ]]; then
  echo "无效的 --profile: $PROFILE (可选 core|full)"; exit 2
fi

run() {
  if [[ $DRY_RUN -eq 1 ]]; then
    echo "[dry-run] $*"
  else
    echo "+ $*"
    "$@"
  fi
}

echo "== ForgePilot install =="
echo "仓库根目录: $ROOT"
echo "profile=$PROFILE dry_run=$DRY_RUN"
echo "-----------------------"

# 1) Rust 工具链检查
if ! command -v cargo >/dev/null 2>&1; then
  echo "[FAIL] 找不到 cargo，请先安装 Rust 工具链: https://rustup.rs/"; exit 1
fi
echo "[OK] $(cargo --version) / $(rustc --version)"

# 2) 仓库结构检查
for d in docs integrations adapters workflows tests scripts examples configs src; do
  if [[ ! -d "$ROOT/$d" ]]; then echo "[FAIL] 缺少目录 $d"; exit 1; fi
done
echo "[OK] 目录结构完整"

# 3) 构建（cargo 自动拉取 crates 并编译库 / CLI / 测试 / 示例）
if [[ $DRY_RUN -eq 1 ]]; then
  echo "[dry-run] cargo build --manifest-path $ROOT/Cargo.toml"
else
  (cd "$ROOT" && cargo build --locked)
fi

# 4) 环境体检
if [[ $DRY_RUN -eq 1 ]]; then
  echo "[dry-run] cargo run --quiet --manifest-path $ROOT/Cargo.toml -- doctor"
else
  (cd "$ROOT" && cargo run --quiet --locked -- doctor) || true
fi

# 5) 外部工具提示（不自动执行第三方安装脚本）
cat <<'HINTS'

== 外部开源工具（按需手动安装，详见 docs/installation/linux.md）==
  cua (Cua Driver)      : https://github.com/trycua/cua
  Playwright MCP        : npx @playwright/mcp@latest
  OpenHands             : https://github.com/OpenHands/OpenHands
  binwalk / fwupd       : 发行版包管理器或 cargo install binwalk
  tftpd64 (Windows)     : https://github.com/PJO2/tftpd64

下一步:
  bash scripts/install/verify-install.sh
  bash scripts/tests/run_tests.sh
HINTS
echo "== 完成 (dry_run=$DRY_RUN) =="
