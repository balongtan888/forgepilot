# 许可证策略

## 1. 本项目许可

- **自有代码与文档**：Apache License 2.0（`LICENSE`，`NOTICE`）。
- **第三方项目**：各自保留原许可证；本项目不复制其源码、不改写其许可证、不把它们「统一改成」本项目的许可证。
- 清单：`THIRD_PARTY_LICENSES.md`。

## 2. 为什么是 Apache-2.0

| 候选 | 结论 | 理由 |
| --- | --- | --- |
| Apache-2.0 | **采用** | 标准 OSI 开源许可证；含专利授权条款；与 MIT/BSD 项目兼容；适合社区协作 |
| MIT | 可接受 | 更简单但没有明确专利条款 |
| GPL-3.0 | 不采用 | 会对希望使用本项目的企业造成传导顾虑，且与已集成的 GPL 工具（独立进程调用）不需要同许可 |
| PolyForm Noncommercial 1.0.0 | **备选方案（Source Available）** | 若项目方决定限制商业使用，见第 4 节 |

## 3. 许可边界（不污染原则）

- 只通过 `mcp` / `cli` / `subprocess` / `http-api` / `deploy` 使用 GPL/AGPL 工具 → 属于「聚合」，不触发 copyleft 传染；
- 全仓库为 **Rust** 实现，不采用 `python-lib`（pip 依赖 + import）方式；确需复用 Python 生态工具（pyserial BSD-3、pywinauto BSD-3、netmiko MIT、nornir Apache-2.0）时统一走 `cli` / `subprocess` 受控子进程桥接，或改用 Rust 原生 crate；
- 不把 GPL/AGPL 项目代码粘贴进本仓库；
- 特殊许可证（nmap 的 NPSL、cua 的 FSL 子目录）单独标注，只以子进程/受限方式使用。

## 4. 如果项目方希望限制商业使用：PolyForm Noncommercial 1.0.0

**必须明确区分「标准开源许可证」与「Source Available 非商业协议」：**

| 维度 | 标准开源（Apache-2.0 等） | Source Available（PolyForm Noncommercial 1.0.0） |
| --- | --- | --- |
| 是否 OSI 认证开源 | 是 | **否** |
| 商业使用 | 允许 | **禁止**（除个人非商业用途） |
| 修改/分发 | 允许（保留声明） | 允许非商业用途，需保留声明 |
| 适用场景 | 希望社区商用、生态扩散 | 防止别人拿去做商业产品/托管服务 |
| GitHub 许可证识别 | 可识别 | 需在 LICENSE 写全文并在 README 说明 |

**做法（若决定采用）**：
1. 把根目录 `LICENSE` 全文替换为 PolyForm Noncommercial 1.0.0 文本（https://polyformproject.org/licenses/noncommercial/1.0.0/）；
2. 在 `README.md` 与 `NOTICE` 中写明「本项目自有代码采用 PolyForm Noncommercial 1.0.0（Source Available，非 OSI 开源许可证）」；
3. 保留 `THIRD_PARTY_LICENSES.md` 中每个第三方项目的原许可证不变（第三方部分仍按各自许可证）；
4. **绝不能**把整个仓库标成 `MIT-NC` —— 没有这种许可证，也不存在「MIT + 非商业」这一 SPDX 标识。

> 当前仓库默认采用 Apache-2.0。切换许可属于项目所有者的决定，需同步更新 `README.md`、`NOTICE`、本文件。

## 5. 第三方许可变更的应对

- 上游换许可证时：`tests/license_consistency.rs` 会对比清单与 `THIRD_PARTY_LICENSES.md`；维护者季度复核一次上游 LICENSE。
- 若新许可不可接受 → 在 `integrations/` 中标记 `maturity: deprecated` 并寻找备选（每个层已有备选，见 `docs/architecture/tech-stack.md`）。
