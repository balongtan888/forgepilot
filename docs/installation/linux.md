# Linux 安装与验证

## 前置条件

- Linux（Ubuntu 22.04+/Debian 12+/Fedora 等）或 WSL2
- Rust 工具链（≥ 1.75，`cargo` / `rustc` 在 PATH 中；未安装时用 https://rustup.rs/ 的 rustup 安装）
- bash、git
- 可选：Docker（运行 OpenHands 沙箱 / GenieACS / LibreNMS 等独立服务）
- 可选：Node.js ≥ 20（`npx @playwright/mcp` 需要）

## 一键构建（推荐）

```bash
git clone https://github.com/balongtan888/forgepilot.git
cd forgepilot
bash scripts/install/install.sh --dry-run        # 先看将要做哪些事，不改系统
bash scripts/install/install.sh --profile core   # cargo build 构建库 / CLI / 测试 / 示例并自检
```

参数：

| 参数 | 说明 |
| --- | --- |
| `--dry-run` | 只打印步骤，不执行任何修改 |
| `--profile core` | `cargo build --locked`：构建库、CLI、测试与示例（默认） |
| `--profile full` | core + 提示安装外部开源工具（不自动执行） |
| `--yes` | 非交互自动确认（CI 用） |

脚本做的事：

1. 检查 Rust 工具链（`cargo` / `rustc`）与目录结构；
2. `cargo build --locked` 拉取 crates（serde、serde_json、serde_yaml、regex）并编译；
3. 调用 `cargo run --quiet -- doctor` 体检；
4. 提示外部 CLI 的安装命令（不自动 `curl | bash` 执行第三方安装脚本）。

## 安装外部工具（按需，手动执行）

```bash
# Computer Use：cua（官方安装脚本，见其 README）
# https://github.com/trycua/cua
# 浏览器自动化：Playwright MCP
npx -y @playwright/mcp@latest --help

# 网络设备（可选：以 subprocess 桥接外部工具时才需要；Rust 原生替代见 tech-stack.md）
python3 -m pip install --user netmiko   # 或用 rust 侧 russh/ssh2 自行实现 SSH 会话

# 固件分析
cargo install binwalk        # 或发行版包管理器
# 固件更新（Linux 本机）
sudo apt install fwupd && fwupdmgr --version
```

## 验证

```bash
bash scripts/install/verify-install.sh
bash scripts/tests/run_tests.sh
cargo run --quiet -- doctor
cargo run --quiet -- list
```

## 卸载

删除 `target/`、`var/` 与 `~/.cargo/registry` 中的依赖缓存即可；本项目不写系统目录、不开机自启、不装系统服务。
