# Changelog

## [0.18.0] - 2027-01-02

### Added
- GenieACS 客户端新增 `find_by_serial(serial)`：对序列号做首尾空白裁剪并拒绝空值，按 `Device.DeviceInfo.SerialNumber._value` 查询后返回首个设备文档；新增回归测试。
- 新增 `list_summarized(limit)`：将 `limit` 夹紧到 1..=1000 后拉取设备并统一映射为摘要数组，便于上游直接消费规范化结果；新增回归测试。

## [0.17.0] - 2027-01-01

### Fixed
- 清单 `repo` 校验拒绝 `.`、`..` 路径段（如 `../escape`、`owner/..`、`./demo`），修复非法仓库字段通过 `owner/name` 校验的问题；`url` 必须与 `https://github.com/{repo}` 完全一致，不再接受仅以 github.com 开头但指向其他仓库的地址；扩展校验回归测试。

## [0.16.0] - 2026-12-30

### Fixed
- GenieACS HTTP 客户端仅把 2xx 视为成功，3xx 重定向/304 不再被当作空列表成功返回；内置 HTTP/1.0 响应解析严格要求状态码存在且在 100–599 范围内，不再把畸形状态行默认为 0 后误判成功；新增重定向/未修改与畸形状态行回归测试。

## [0.15.0] - 2026-12-30

### Fixed
- OpenWrt `verify` 在注入传输时校验 `/etc/openwrt_release` 的 `DISTRIB_RELEASE` 与上下文目标固件版本一致，版本不符返回 `VerificationFailed`，不再把升级失败或回滚到旧版本误报为验证通过；新增版本不匹配/匹配回归测试。
- 清单校验要求 `forges_links`/`config_refs` 的相对路径至少包含一个正常路径组件，拒绝 `.`/`./` 这类当前目录写法；存在性检查新增 `is_file()`，目录不再被当作合法文件引用；新增目录引用回归测试。

## [0.14.0] - 2026-12-29

### Fixed
- TR-069/GenieACS 客户端加固：查询参数名与值均进行百分号编码，拒绝含空白或控制字符的主机以及含 CR/LF/NUL 的路径；HTTP 连接与读写设置超时，并限制响应体最大 8 MiB，超限立即中止读取，避免查询注入、连接悬挂和恶意 ACS 拖垮进程；新增查询编码与本地 HTTP 有界读取回归测试。

## [0.13.0] - 2026-12-29

### Fixed
- 校验阶段拒绝通过符号链接指向仓库外部的集成、设备画像与工作流清单文件，避免校验器读取并解析仓库外宿主文件；新增三类清单符号链接越界回归测试。

## [0.12.0] - 2026-12-29

### Fixed
- `related_integrations` 引用校验改为规范化路径并限制在仓库根目录内，拒绝通过符号链接指向仓库外的集成配置；新增 Unix 符号链接越界回归测试。
- 审计日志先写入经脱敏处理的调用方字段，再写入保留字段 `ts` 与 `event`，防止调用方伪造审计时间或事件名；新增保留字段防覆盖回归测试。

## [0.11.0] - 2026-12-29

### Fixed
- 工作流校验补齐字段类型与空值检查：`inputs` 必须是字符串数组，步骤 `id`/`action`/`description` 必须是非空字符串，`tool`/`on_failure` 非空字符串，`risk` 必须为合法枚举字符串，`requires_confirmation` 必须为布尔值，`rollback` 元素必须非空，`related_integrations` 非数组时报错；新增畸形工作流回归测试。
- `forges_links` 与 `config_refs` 改为规范化后校验路径仍位于仓库根目录内，阻止仓库内符号链接指向外部文件绕过存在性检查；新增符号链接越界回归测试。

## [0.10.0] - 2026-12-29

### Fixed
- 设备画像校验新增 `match.weight` 范围检查：权重必须是 0 到 1 之间的有限数字，越界或非数字值直接报错，不再让不符合 schema 的画像通过校验。
- 工作流 `related_integrations` 引用改为校验 `<layer>/<id>` 双段 slug（小写字母、数字、连字符），在保留 `层/集成` 合法引用的同时拒绝 `../escape` 等路径穿越写法；新增校验回归测试。

## [0.9.0] - 2026-12-29

### Fixed
- 校验阶段编译 `http_*_regex` 匹配规则（与适配器一致使用 `(?i)`），非法正则现在直接报错，不再通过校验后在设备识别阶段静默失配；新增非法正则回归测试。

## [0.8.0] - 2026-12-29

### Fixed
- 清单校验拒绝 `forges_links` / `config_refs` 的绝对路径、`..` 穿越、反斜杠及控制字符，要求仓库内相对路径；`config_refs` 非数组或元素非字符串从静默忽略改为明确报错；新增路径逃逸回归测试。

## [0.7.0] - 2026-12-29

### Fixed
- `find_profile_path` 校验 `profile_id` 必须为纯小写 slug（字母/数字/连字符），拒绝 `/`、`\`、`..`、空串等输入，修复外部 profile id 可能逃逸 `adapters/*/profiles/` 的路径穿越问题；补充回归测试。

## [0.6.0] - 2026-12-29

### Fixed
- `date_ok` 改为校验真实日历日期（含闰年），拒绝 `2026-02-29`、`2026-04-31`、`2026-13-01`、`0000-01-01` 等格式合法但语义非法的日期；补充边界回归测试。

## [0.5.0] - 2026-12-29

### Changed
- `is_sensitive_key` 改为 ASCII 大小写无关的字节窗口匹配，脱敏审计字段时不再为每个 key 分配小写字符串。
- `AuditLog::tail` 改为收集尾部分块后一次性拼接，避免大日志跨多个 8KB 分块时反复前置复制导致的二次复杂度。

### Added
- 新增审计日志跨多分块读取与脱敏 key 大小写匹配回归测试。

## [0.4.0] - 2026-12-29

### Changed
- `redact` 改为克隆后原地脱敏，避免重建整棵 Map 树；`is_sensitive_key` 只用 ASCII 小写判断。
- 画像正则缓存改为 `RwLock` 读多写少，缓存键改用原始 pattern，命中路径不再分配 `(?i)` 前缀字符串。
- `glob_match` 增加 `*` 与无通配符快路径；兼容性检查不再克隆 models 向量。

### Fixed
- `AuditLog::tail` 在分块边界处丢弃半行，避免大日志尾部读取时损坏最旧一条记录。

## [0.3.0] - 2026-12-28

### Fixed
- `validate_in` 现在对 profile/workflow 也使用传入的根目录，修复临时根目录/测试隔离校验误报。

### Changed
- 设备画像正则按 pattern 缓存，避免每次匹配重复编译正则。
- `audit-tail` 改为从日志文件尾部按块读取，内存占用不随历史日志增长。
- 清理 clippy 告警（`RiskLevel` 默认派生、确认回调类型别名）。


## v0.2.0 — 2026-12-28

- 新增 `forgepilot simulate --workflow <id> [--json]`：只读演练工作流，输出步骤顺序、风险级别、工具、人工确认门禁、验收项与回滚路径；未知工作流与缺参数返回非零退出码，附 CLI 集成测试。
- 统一工程化：新增功能建议模板、Issue 配置、PR 模板与 Dependabot 配置，README 增加 CI / 许可 / Rust 徽章，版本升级到 0.2.0。
- 许可协议由 Apache-2.0 统一改为 **MIT + NO CLAUDE License（MITNC-1.0）**（源码可用协议，非 OSI 标准开源，非 Non-Commercial，排除 Anthropic / Claude 及相关主体）；`Cargo.toml` 改为 `license-file = "LICENSE"`，同步更新 `NOTICE`、README、CONTRIBUTING、许可证策略文档与 `tests/license_consistency.rs`。

## v0.1.0 — 2026-12-27

- 完成 GitHub 开源生态调查（14 类）并形成调研报告与技术组合清单
- 建立仓库目录结构：docs / integrations / adapters / workflows / scripts / tests / examples / configs / .github
- 新增 25+ 份集成清单（integration.yaml）、适配器核心框架、光猫 ONT 适配框架、路由器 OpenWrt 适配器
- 新增 5 类工作流定义（computer-use / ai-coding / firmware / flashing / maintenance）
- 新增可运行安装脚本（bash + PowerShell，支持 --dry-run）
- 新增自动化测试与 4 个可运行示例
- **全项目改为 Rust 实现**：`Cargo.toml` / `src/`（core + adapters + validate + CLI）/ `tests/*.rs`（45 个测试）/ `examples/*/main.rs`（3 个可运行示例）；集成清单移除 `python-lib` 接入方式（7 份改为 `cli` / `subprocess`），MCP 基础改为官方 Rust SDK `rmcp`；安装/验证/CI 全部改为 cargo
