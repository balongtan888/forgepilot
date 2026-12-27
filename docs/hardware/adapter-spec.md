# 硬件适配器规范（Hardware Adapter Specification）

> 对应需求书「五、跨厂商设备适配」的 9 项统一要求：设备识别、型号识别、固件信息、连接方式、支持功能、操作流程、兼容性检查、错误处理、测试案例。

## 1. 统一契约

每个适配器实现 `forgepilot::core::BaseAdapter` trait（`src/core/adapter.rs`），按需覆盖默认实现：

```rust
pub trait BaseAdapter {
    // 身份
    fn name(&self) -> &str;
    fn vendor(&self) -> &str;          // huawei / zte / fiberhome / tplink / xiaomi / asus / openwrt / generic
    fn family(&self) -> &str;          // ont / router / switch / generic
    fn profile_id(&self) -> &str;      // 对应 adapters/<family>/profiles/<id>.yaml
    fn profile(&self) -> Option<&Profile>;
    fn audit(&self) -> &AuditLog;

    // 九项契约
    fn detect(&self, ctx: &DeviceContext) -> bool;                                    // 1. 设备识别
    fn identify(&self, ctx: &DeviceContext) -> Result<DeviceIdentity>;                // 2. 型号识别
    fn firmware_info(&self, ctx: &DeviceContext) -> FirmwareInfo;                     // 3. 固件信息
    fn connection_methods(&self) -> Vec<String>;                                      // 4. 连接方式
    fn capabilities(&self) -> Vec<String>;                                            // 5. 支持功能
    fn operation_flow(&self, operation: &str) -> Vec<String>;                         // 6. 操作流程
    fn compatibility_check(&self, identity: &DeviceIdentity, target: Option<&str>) -> CompatibilityResult; // 7. 兼容性检查

    // 生命周期（默认实现已内置：authorize → dry-run 短路 → 风险确认 → execute → 审计）
    fn plan(&self, operation: &str, ctx: &DeviceContext) -> Result<Plan>;
    fn apply(&self, plan: &Plan, ctx: &DeviceContext, guard: &ConsentGuard) -> Result<ActionResult>;
    fn verify(&self, plan: &Plan, ctx: &DeviceContext) -> Result<ActionResult>;
    fn rollback(&self, plan: &Plan, ctx: &DeviceContext, guard: &ConsentGuard) -> Result<ActionResult>;
    fn health(&self, ctx: &DeviceContext) -> Result<HealthStatus>;
}
```

## 2. 九项必填

| 项 | 字段/方法 | 要求 |
| --- | --- | --- |
| 设备识别 | `detect()` | 基于 MAC OUI、HTTP 标题、SNMP sysDescr、SSH banner、mdns/upnp 等**可观测证据**，不得只凭 IP 段猜 |
| 型号识别 | `identify()` | 返回 `DeviceIdentity(vendor, model, hardware_version, firmware_version, serial, evidence[])` |
| 固件信息 | `firmware_info()` | 当前版本、构建日期/哈希、可升级版本（来自官方渠道） |
| 连接方式 | `connection_methods()` | 至少一种，声明是否需要认证、默认端口、是否加密 |
| 支持功能 | `capabilities()` | 枚举：`status.read`、`config.read`、`config.write`、`firmware.upgrade`、`reboot`、`backup` 等；**未验证的能力必须标 `experimental`** |
| 操作流程 | `operation_flow()` | 返回步骤列表；每步有预期结果与失败分支 |
| 兼容性检查 | `compatibility_check()` | 比对设备画像（型号/硬件版本/固件区间）与目标固件元数据；不匹配返回 `INCOMPATIBLE` 并给出原因 |
| 错误处理 | `src/core/errors.rs` 中的 `AdapterError` 枚举 | 分类：`NotAuthorized`、`ConnectionFailed`、`UnsupportedCapability`、`CompatibilityError`、`VerificationFailed`、`RollbackFailed` |
| 测试案例 | `tests/*.rs` + `examples/*/main.rs` | 每个适配器至少：1 个 detect/identify 测试（mock）、1 个兼容性测试、1 个 plan 快照测试 |

## 3. 设备画像（Profile，YAML）

声明式描述一个设备族/型号，适配器读取它来工作（`adapters/<family>/profiles/*.yaml`）：

```yaml
id: openwrt-generic
vendor: openwrt
family: router
display_name: OpenWrt 通用路由器
match:                       # 识别特征（任一命中 + 置信度）
  - type: ssh_banner_regex
    pattern: "OpenWrt"
    weight: 0.6
  - type: http_title_regex
    pattern: "LuCI"
    weight: 0.4
connection_methods: [ssh, http]
default_credentials_ref: env:FORGEPILOT_DEVICE_PASSWORD   # 只存引用，不存明文
capabilities:
  - status.read
  - config.read
  - config.write
  - firmware.upgrade
  - backup
  - reboot
firmware:
  source: https://firmware-selector.openwrt.org/
  verify: sha256
  workflow: workflows/firmware/firmware-upgrade.workflow.yaml
notes: |
  仅支持官方 OpenWrt 发行版；原厂固件需按厂商 profile 处理。
```

## 4. 适配器注册与发现

```rust
use forgepilot::core::registry::AdapterRegistry;

let mut registry = AdapterRegistry::with_builtins();   // 7 个内置适配器
registry.register(Box::new(MyVendorAdapter::new()));   // 自定义适配器：impl BaseAdapter
let adapter = registry.get("openwrt-router").expect("adapter not found");
```

`AdapterRegistry::list()` 会被 `forgepilot list --type adapters`（`cargo run -- list`）与测试读取。

## 5. 安全与授权（所有适配器强制）

```rust
let guard = ConsentGuard::new(true, "operator", |prompt| {
    eprintln!("请确认: {prompt}");
    true // 真实场景由操作者人工确认
});

let plan = adapter.plan("firmware.upgrade", &ctx)?;   // dry-run 计划，可打印
let result = adapter.apply(&plan, &ctx, &guard)?;       // 内部：authorize → dry-run 短路 → 需确认步骤 → execute → 审计
```

- 默认 `dry_run=true`：`apply()` 在 dry-run 下只返回计划，不执行、不请求确认。
- `ConsentGuard` 默认未授权（`ConsentGuard::denied()`）：任何写操作直接 `NotAuthorized`。
- 无确认回调（`ConsentGuard::allowed_readonly()`）时风险步骤 fail-closed：`ConfirmationDenied`。
- 禁止：绕过登录认证、提取超级密码、利用漏洞提权、规避厂商校验。

## 6. 新增一个适配器的步骤

1. 调查：在 `docs/research/` 记录该厂商设备的开源生态（有没有协议库/工具可复用）；
2. 画像：`adapters/<family>/profiles/<id>.yaml`（按 `adapters/profiles/profile.schema.json` 校验）；
3. 适配器：`src/adapters/<family>/<name>.rs` 实现 `impl BaseAdapter`，并在 `src/core/registry.rs` 的 `builtin_adapters()` 中注册；
4. 测试：`tests/adapters.rs` 增加 detect/identify/compatibility/plan 用例（用 Mock 设备）；
5. 文档：在 `docs/hardware/device-support-matrix.md` 更新支持级别；
6. 许可：如引入新第三方库，更新 `THIRD_PARTY_LICENSES.md`。
