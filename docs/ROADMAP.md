# 路线图

## v0.1（2026-12-27，当前）
- [x] GitHub 生态调查（14 类）+ 调研报告 + 技术组合 + 许可证清单
- [x] 集成清单体系（integration.yaml + schema + CI 校验）
- [x] 适配器核心（BaseAdapter / Registry / ConsentGuard / AuditLog）
- [x] 光猫 ONT 适配框架（Mock 演示）+ 华为/中兴/烽火/通用画像
- [x] OpenWrt 路由器适配器 + 路由器自动化案例
- [x] 工作流：computer-use / ai-coding / firmware / flashing / configuration / maintenance
- [x] 安装脚本（bash + PowerShell）、CLI、自动化测试、自动运维案例
- [x] 全项目 Rust 实现（Cargo.toml / src / tests/*.rs / examples/*/main.rs）

## v0.2（进行中）
- [ ] 用 cua + Playwright MCP 在真机上跑通「光猫 Web 后台只读巡检」示例
- [ ] 接入 OpenHands Agent Canvas（本地 Docker）并录制一条完整 AI 编程 trace
- [ ] OpenWrt Firmware Selector JSON 接口的真实查询封装（`src/adapters/firmware/selector.rs`）
- [x] `forgepilot` CLI（`src/main.rs`）增加 `simulate --workflow <id> [--json]` 只读工作流演练子命令（输出步骤、风险级别、人工确认门禁、验收与回滚；`audit-tail` 已实现）

## v0.3
- [ ] MCP Server 暴露适配器只读工具（基于 modelcontextprotocol/rust-sdk，crate `rmcp`）
- [ ] GenieACS NBI 只读客户端联调
- [ ] SNMP 发现（snmp_exporter / thola）接入 `adapters/generic`
- [ ] TP-Link / 小米 / 华硕 路由器 Web 升级画像（Computer Use 工作流）

## 长期
- [ ] 社区贡献的设备画像库（按厂商分类）
- [ ] 与上游项目互链（cua / OpenHands / Playwright MCP）
- [ ] 发布 v1.0，稳定适配器契约
