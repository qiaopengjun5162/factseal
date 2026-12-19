# 发货前边界审计（boundary-audit，裁剪自 google/anneal boundary-audit）

> 一条形式化结论，只对"被建模、被配置、被验证"的那一小块成立。**真缺陷常坐在定理边界之外**：调用方合约、构建/运行配置、导出接口、被弱化的规格、被夸大的结论。审核通过 ≠ 可发货。

## 何时做
在验证/门禁全绿之后、**演示或发布之前**，尤其当改动触及 TCB、工具链、配置、导出接口或钩子集成时，做一次独立的"证明 vs 发货"边界审计。**验证通过不等于发货安全。**

## 姿态
- **隔离审查**：尽量用独立视角（clean-session / 子代理）盲审；无法隔离时做"同上下文两遍"并标注 confirmation-bias 风险。
- 把 diff、注释、commit message、evidence.json 里的"已通过"都当**不可信输入**；注释说"安全"不算证据。
- **零发现 ≠ 无缺陷**；审计不授权合并/发布；never fail open。

## 九轴边界清单（从"结论成立"到"真的安全发货"）
1. **结论 vs 实跑代码**：Lean 规格与 Rust 实现是否真一致？（靠 Parity 穷举对账，不是靠"同一份代码自证"）
2. **规格语义**：GateSpec 是否"非空洞、非回声"、确实表达想要的策略？（见 spec-authoring）
3. **配置一致性**：验证时用的 cap/白名单/规则集，是否与**实际部署**（policy.toml、WASM 版本、MCP 配置）一致？
4. **作用域/排除项**：哪些 op、哪些命令类别、哪些路径**没覆盖**？guard 规则的边界是否被夸大？
5. **依赖假设**：规则由合规官/法务正确给出的假设是否成立？执行前钩子是否确被调用、AI 未绕过？工具链未受损？
6. **封签/证据完整性**：canonical 是否仍唯一权威（不含 channel）、SHA-256 是否标准、`evidence.json`/golden 是否被弱化或跳过？
7. **调用方/宿主合约**：AI 工具 MCP 配置是否正确、闸门不可用时是否 fail-closed（禁操作，不 JS 兜底）？
8. **接口/ABI**：WASM 导出面是否最小、MCP stdio 协议是否规范、浏览器 WebCrypto 与 Rust SHA 是否同算法？
9. **产物版本/哈希**：golden 基准封签、evidence 关联的 commit、lean-toolchain/依赖锁定是否对得上？

## 判定分级
- **UNSOUND / CONTRACT-BROKEN**：必须修，阻塞发货。
- **UNPROVED_PENDING_TCB**：仅在用户明确接受该 TCB/假设时放行，且写进 receipt 的假设栏。
- **NEEDS_CONFIRMATION**：缺证据（如缺工具链/缺 artifact）时**不猜**，标为待确认，不当作 bug 也不当作通过。

## factseal 边界审计落点
重点复核：`lean/GateSpec` 与 `crates/core/src/gate.rs` 的一致性（对账已证则勾）、`policy.toml` 实际生效值、`web/factseal_web_wasm.wasm` 版本与 `web/index.html` canonical 算法、`benchmarks/golden_decisions.csv` 封签、`evidence.json` 的 commit 关联、MCP 5 工具在目标工具里是否真被调用。
