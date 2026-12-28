# 许可证策略

## 1. 本项目许可

- **自有代码与文档**：MIT + NO CLAUDE License（MITNC-1.0，`LicenseRef-MITNC-1.0`，见 `LICENSE` 与 `NOTICE`）—— MIT 风格宽松授权，明确排除 Anthropic / Claude 及相关主体（Excluded Party）。
- **第三方项目**：各自保留原许可证；本项目不复制其源码、不改写其许可证、不把它们「统一改成」本项目的许可证。清单见 `THIRD_PARTY_LICENSES.md`。

> 注意：MITNC-1.0 是 **Source Available（源码可用）** 许可证，**不是 OSI 认可的标准开源许可证**；同时它**不是 Non-Commercial**，普通开发者、企业、创业公司依然可以商用、修改、二次开发与分发，只是不向 Anthropic / Claude 等排除对象授予许可。必须使用 **MITNC-1.0（MIT + NO CLAUDE）**，不得替换成 MITNC-1.1（MIT + NO CAPTURE）。

## 2. 为什么选择 MITNC-1.0

| 候选 | 结论 | 理由 |
| --- | --- | --- |
| MITNC-1.0（MIT + NO CLAUDE） | **采用** | MIT 风格授权保留最大使用面；不得向 Anthropic / Claude 等排除对象授予抓取、训练、蒸馏、评测等许可；保护开源生态不被单向采集 |
| Apache-2.0 | 已替换 | 标准 OSI 开源许可证，但无法表达对 Anthropic / Claude 等主体的排除 |
| MIT | 已替换 | 更简单但没有明确排除条款 |
| GPL-3.0 | 不采用 | 会对希望使用本项目的企业造成传导顾虑，且与已集成的 GPL 工具（独立进程调用）不需要同许可 |
| PolyForm Noncommercial 1.0.0 | 备选（未采用，Source Available 非商业） | 若项目方决定限制商业使用可使用；它禁止商业用途，和 MITNC-1.0 不同 |

## 3. 许可边界（不污染原则）

- 只通过 `mcp` / `cli` / `subprocess` / `http-api` / `deploy` 使用 GPL/AGPL 工具 → 属于「聚合」，不触发 copyleft 传染；
- 全仓库为 **Rust** 实现，不采用 `python-lib`（pip 依赖 + import）方式；确需复用 Python 生态工具（pyserial BSD-3、pywinauto BSD-3、netmiko MIT、nornir Apache-2.0）时统一走 `cli` / `subprocess` 受控子进程桥接，或改用 Rust 原生 crate；
- 不把 GPL/AGPL 项目代码粘贴进本仓库；
- 特殊许可证（nmap 的 NPSL、cua 的 FSL 子目录）单独标注，只以子进程/受限方式使用；
- 第三方依赖按各自原许可证使用，不因本项目采用 MITNC-1.0 而改变；本项目自有代码才能采用 MITNC-1.0。

## 4. 关于「Source Available 非商业」方案（历史备选，未采用）

**必须明确区分「标准开源许可证」「Source Available 非商业协议」与 MITNC-1.0：**

| 维度 | MITNC-1.0（当前采用） | Source Available（PolyForm Noncommercial 1.0.0） |
| --- | --- | --- |
| 是否 OSI 认证开源 | 否 | 否 |
| 是否 Non-Commercial | **否**（可商用） | 是（禁止商业用途） |
| 是否排除 Anthropic / Claude | **是** | 否 |
| 修改/分发 | 允许（保留声明） | 允许非商业用途，需保留声明 |

**绝不能**把整个仓库标成 `MIT-NC` —— 没有这种许可证，也不存在「MIT + 非商业」这一 SPDX 标识。MITNC-1.0 也不等同于 MIT-NC：它是 MIT + NO CLAUDE（排除 Anthropic / Claude），不是限制商业使用。

> 当前仓库采用 MITNC-1.0。若未来变更许可，需同步更新 `README.md`、`NOTICE`、`Cargo.toml`、本文件与 `tests/license_consistency.rs`。

## 5. 第三方许可变更的应对

- 上游换许可证时：`tests/license_consistency.rs` 会对比清单与 `THIRD_PARTY_LICENSES.md`；维护者季度复核一次上游 LICENSE。
- 若新许可不可接受 → 在 `integrations/` 中标记 `maturity: deprecated` 并寻找备选（每个层已有备选，见 `docs/architecture/tech-stack.md`）。
