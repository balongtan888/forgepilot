# Computer Use 统一能力接口

ForgePilot 的 Computer Use 层不绑定某一个工具：`cua`（主选）、`agent-desktop`（备选）、`pywinauto`（Windows 控件树增强）都通过同一份能力契约接入。
契约由 9 个步骤组成，任何一步失败都要回到「观察 → 理解」重新分析，并记录过程。

## 1. 九步闭环

| # | 步骤 | 接口（概念） | 说明 |
| --- | --- | --- | --- |
| 1 | 观察屏幕 | `observe() → Screenshot + ScreenInfo` | 截屏 + 活动窗口标题/进程/分辨率；必要时读无障碍/控件树 |
| 2 | 识别当前软件 | `identify_app() → AppIdentity` | 进程名、窗口标题、版本；对照设备画像（`adapters/<family>/profiles/`）判断是哪家固件升级/串口/管理工具 |
| 3 | 理解界面 | `describe_ui() → UiGraph` | 控件树（UIA/Win32/AT-SPI）优先；无控件树时退化为视觉元素（OCR/VLM） |
| 4 | 找到操作目标 | `locate(target) → ElementRef` | 语义优先（名称/角色/文本），坐标兜底；带置信度 |
| 5 | 执行操作 | `act(action) → ActionResult` | click / type / key / scroll / drag / window / wait |
| 6 | 判断是否成功 | `verify(expectation) → bool` | 必须验证（窗口标题、文本、文件存在、状态变化），不假设成功 |
| 7 | 错误时重新分析 | `recover(error) → RecoveryPlan` | 最多 N 次重试；仍失败 → 上报 `OperatorAttention` |
| 8 | 记录操作过程 | `trace.append(Step)` | 全量步骤 → `var/audit/computer-use.jsonl`，含截图哈希 |
| 9 | 请求人工确认 | `request_confirmation(prompt)` | 风险动作（固件升级/刷写/重启/删除）前必须确认 |

## 2. 统一数据模型（Rust，见 `src/core/models.rs`）

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenInfo {       // 观察结果
    pub width: u32,
    pub height: u32,
    pub active_window: String,
    pub active_process: String,
    pub screenshot_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementRef {       // 目标元素
    pub name: String,
    pub role: String,
    pub rect: Option<[i32; 4]>,
    pub confidence: f32,
    pub source: String,       // uia | atspi | vision | ocr
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub ok: bool,
    pub detail: String,
    pub data: serde_json::Value,
    pub verified: Option<bool>,
}
```

> 说明：`ScreenInfo` / `ElementRef` 是 Computer Use 后端（cua / agent-desktop / Playwright MCP）返回的数据结构约定；ForgePilot 核心已实现的 `ActionResult` 在 `src/core/models.rs`。

## 3. 后端映射

| 能力 | cua (Cua Driver) | agent-desktop | pywinauto（Windows） |
| --- | --- | --- | --- |
| observe | 截图 + 屏幕信息 | 无障碍树/截图 | `Window.screenshot()` |
| identify_app | 窗口/进程信息 | 进程/窗口 | `Desktop(backend="uia")` 窗口列表 |
| locate | 视觉/可访问性 | 可访问性节点 | 控件树定位（推荐） |
| act | CLI/MCP 鼠标键盘 | CLI/MCP | UIA 方法 + 键鼠 |
| verify | 截图/状态比对 | 状态查询 | 控件文本/属性读取 |

- MCP 工具名（以各项目文档为准）：cua 暴露 `cua-driver` MCP server；Playwright MCP 暴露 `browser_*` 工具。
- 选择顺序：**控件树 > 无障碍 API > 截图 + 视觉**（确定性从高到低）。

## 4. 重点支持的桌面软件（首批）

- 固件升级工具（厂商升级器、TFTP 客户端、esptool/flasher 等）
- 路由器管理软件（华硕/TP-Link/小米/华为 官方工具）
- 光猫管理软件与 Web 后台
- 串口工具（PuTTY、SecureCRT、MobaXterm、串口助手）
- SSH 工具、网络检测软件、硬件配置工具
- 编译软件、IDE

## 5. 验收标准

- 每个工作流至少 N=1 条可复现的 trace（`examples/computer-use/`）；
- 每个「写」动作前有 `request_confirmation` 记录；
- 验证失败必须进入 `recover()`，不允许「假定成功」；
- 全流程不调用任何反检测/绕过类工具。
