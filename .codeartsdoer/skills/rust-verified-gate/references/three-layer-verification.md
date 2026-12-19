# 三层验证网：测试 + Kani + Lean

> **测试保日常，Kani 补边界，Lean 钉关键命题。** 缺一层都有洞；有了形式化也不能省测试。

| 层 | 工具 | 证什么 | 不能证什么 |
|---|---|---|---|
| 测试 | cargo test / nextest | 具体场景、边界、组合、fail-closed、确定性 | 任意输入的普遍保证 |
| Kani | AWS Kani（有界模型检查） | Rust 代码对所有输入不 panic/不溢出/不越界、断言成立 | 有界之外；字符串/复杂结构的性质 |
| Lean | Lean 4（独立规格 + 穷举对账） | 规则集合逻辑性质、实现忠实于独立规格 | 规则本身是否符合现实（人定） |

## 一、测试
- 覆盖：阈值边界（=cap / cap±1）、异常/未知、三态优先级、确定性、channel 不影响判定。
- `cargo nextest run`（更快、清晰）或 `cargo test`。

## 二、Kani（运行时安全）
1. **不要在 Cargo.toml 加 `kani` 依赖**——`cargo kani` 会自动注入；加了会让普通 `cargo test --offline` 解析依赖失败。
2. 代码里：
```rust
#[cfg(kani)]
mod kani_proofs {
    use super::*;
    fn kind_from_u8(k: u8) -> OpKind { match k % 5 { 0=>OpKind::Refund,1=>OpKind::Export,2=>OpKind::DbDelete,3=>OpKind::DeviceCmd,_=>OpKind::Other } }

    #[kani::proof]
    fn decide_code_is_total_and_in_range() {
        let kk: u8 = kani::any();
        let amount: i64 = kani::any();
        let pii: bool = kani::any();
        let cap: i64 = kani::any();
        let code = decide_code(kind_from_u8(kk), amount, pii, cap);
        assert!(code <= 2);
    }
    #[kani::proof]
    fn refund_over_cap_always_blocks() {
        let amount: i64 = kani::any(); let cap: i64 = kani::any();
        kani::assume(amount > cap);
        assert_eq!(decide_code(OpKind::Refund, amount, false, cap), 1);
    }
}
```
3. 运行：`cd crates/core && CARGO_TARGET_DIR=/tmp/kani-target cargo kani`（**必须换 target 目录**，见 pitfalls）。
4. 判定：输出 `VERIFICATION: SUCCESSFUL`、`N of N failed` 为 0。
5. 本机无 Kani：离线存档结论 + 反例演示，不阻塞主流程。

## 三、Lean（独立规格 + 穷举对账）
要点：规格**独立于实现**（只写语义、不引用 Rust），再用**穷举全组合对账**证明"实现 == 规格"。这抓住"实现把 `>` 写成 `>=`"这种单测和 Kani 都可能漏的错。

- `lean/lean-toolchain`：锁版本（如 `leanprover/lean4:v4.27.0`，与既有资产一致、离线缓存）。
- `lean/lakefile.lean`：零依赖（不引 Mathlib/Batteries），`lean_lib` + `lean_exe parity`。
- `lean/GateSpec.lean`：独立 Bool 语义规格（`inductive Verdict/OpType`、`def decide`、若干 `by decide` 定理）。
- `lean/Parity.lean`：枚举操作域全组合，打印 CSV（`op_type,amount_cents,contains_pii,verdict`）。
- 生成表：`cd lean && lake build && lake exe parity > parity_table.csv`
- Rust 端 `tests/rule_parity.rs`：读表逐行用 `decide()` 重算比对，不一致即失败。
- 阈值双写（规格与实现各一份数字）由对账守一致（禁止规格引用实现常量）。

**判定标准**：`lake build` 通过 + 对账测试通过（如 50 组组合 Lean == Rust）。
