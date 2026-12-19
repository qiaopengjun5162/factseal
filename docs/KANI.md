# Kani 证明工程化（借鉴 aeyakovenko/percolator）

> percolator（Solana 永续风险引擎）是"把 Kani 证明当工程资产"的标杆：548+ Kani 证明 + 函数契约 + 归纳闭包、`kani-list.json` 清单、独立 `spec.md` 为 source of truth、并**诚实标注**"证不了的 intractable 段"靠 property/fuzz 兜底。本项目吸收其**组织方式**，不搬代码。

## 1. 配置（Cargo.toml metadata）
percolator 用 `[workspace.metadata.kani]` 统一 harness 选择/unwind：
```toml
[workspace.metadata.kani]
flags = { tests = true }
unstable = { stubbing = true }
[[workspace.metadata.kani.proof]]
harness = ".*"
unwind = 70
```
本项目目前 harness 内联在 `crates/core/src/gate.rs` 的 `#[cfg(kani)]`（`decide_code_is_total_and_in_range`、`refund_over_cap_always_blocks`），由 `scripts/kani.sh` 统一跑（隔离 `CARGO_TARGET_DIR=/tmp/factseal-kani` 规避沙箱）。

## 2. 清单（kani-list.json）
percolator 维护 `kani-list.json`（按文件列 harness 名 + kani 版本），便于"证明资产"版本化/评审。本项目可照此维护 `crates/core/kani-list.json`（后续把每个 harness 登记，作为"证了什么"的清单，喂给 receipt 的"已机械验证"栏）。

## 3. 分解证明 + 诚实 intractable 标注
percolator **不做一个巨型"证明整个引擎"**，而是分解为：函数契约 / 归纳闭包 / 边界 witness；对 solver budget 超限的路径（交易成交、整账户刷新）**明确标 INTRACTABLE-TIER**，用分解 + 运行时/差分/property/fuzz 测试兜底。
本项目同样原则：
- **Kani 证**：`decide_code` 的 total（任意输入不 panic、结论 ∈ {0,1,2}）、"退款超额必拦"（有界）。
- **Kani 证不了的**（大性质/组合/IO/DB/HTTP/多步工作流）：交给 **property 测试 + golden + Lean 对账 + e2e** —— 并在 `THREAT_MODEL.md`/receipt 的"不覆盖/有界"栏如实标注，不宣称全证。

## 4. 规格独立（source of truth）
percolator 的 `spec.md` 是 normative、独立于实现、冻结版本。本项目对应 `lean/GateSpec.lean`（独立规格，不引用 Rust）+ `docs/spec.md`。沿用其"规格独立、版本化、公开可审"的做法。

## 5. 进 CI（P0 待办）
按 percolator 思路把证明纳入 CI（本项目的"CI 跑全量证明"）：
- 用 `model-checking/kani-github-action`，或 `cargo install --locked kani-verifier && cargo kani setup` 后跑 `scripts/kani.sh`；
- 作为**独立 job**（slow），先不设为 required（避免拖慢每次 PR），跑通后再纳入 required checks。
- Lean 对账同理：独立 job 跑 `cd lean && lake build && lake exe parity` + `cargo test --test rule_parity`。

> 诚实边界：Kani 是**有界**模型检查；"证不了"的部分必须显式声明并用测试/对账兜底——这正是本项目 `THREAT_MODEL.md` 与 receipt 三栏的做法，与 percolator 的诚实标注一致。
