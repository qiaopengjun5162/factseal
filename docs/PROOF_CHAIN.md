# 证明链分层（PROOF_CHAIN）

借鉴 `aeyakovenno/svm-antt` 的「显式证明链 + 量化范围」纪律（只借方法论/结构，不引 AnTT/Rattle 工具链）。
本文记录 factseal 的验证链各层、证明方、**量化范围**（如实区分「对任意输入/全组合」与「有界/样例」）与所用公理，供人工与 `ProofReceipt.proof_chain[]` 双落。

<!-- proof-chain:begin -->
```json
{
  "chain": [
    {
      "layer": "L0",
      "name": "独立规格（Lean）",
      "covered_by": ["lean/GateSpec.lean", "lean/Parity.lean"],
      "quantification": { "scope": "forall_inputs", "detail": "规则逻辑对任意输入成立（Lean 定理 + 穷举对账佐证）" },
      "axioms": [],
      "per": "per_proof"
    },
    {
      "layer": "L1",
      "name": "穷举对账（Spec ↔ 实现 判定一致）",
      "covered_by": ["lean/parity_table.csv", "scripts/e2e_parity.js"],
      "quantification": { "scope": "exhaustive_domain", "detail": "decision_kind × op_type × 阈值边界 全组合逐点对账" },
      "axioms": [],
      "per": "per_build"
    },
    {
      "layer": "L2",
      "name": "决策内核 core::decide",
      "covered_by": ["crates/core", "crates/core/kani-list.json", "crates/core/tests/proofs_gate.rs"],
      "quantification": { "scope": "bounded_model", "detail": "Kani 有界模型检查（12 harness），非全称" },
      "axioms": [],
      "per": "per_build"
    },
    {
      "layer": "L3",
      "name": "门面 canonical_op / 封签",
      "covered_by": ["crates/core", "crates/evidence"],
      "quantification": { "scope": "forall_inputs", "detail": "canonical 序列化与 SHA-256 封签确定性、版本化" },
      "axioms": [],
      "per": "per_call"
    },
    {
      "layer": "L4",
      "name": "三端一致（CLI / MCP / Web-WASM / HTTP）",
      "covered_by": ["scripts/e2e_parity.js", "crates/cli/tests/golden_decisions.rs", "web/web.test.mjs"],
      "quantification": { "scope": "sampled", "detail": "golden 样例集 + 三端判定/封签逐字节比对（样例，非全称）" },
      "axioms": [],
      "per": "per_build"
    },
    {
      "layer": "L5",
      "name": "服务层（HTTP / PG / SQLite）",
      "covered_by": ["scripts/storage_parity.sh", "crates/service/tests/pg_it.rs"],
      "quantification": { "scope": "sampled", "detail": "双后端对账 + 端点零退步（样例）" },
      "axioms": [],
      "per": "per_call"
    }
  ],
  "trusted_base": [
    "Rust 编译器与工具链（rustc/cargo）",
    "Lean 4 内核与 Lake",
    "SHA-256 实现（evidence）",
    "sqlx/rusqlite 与 PostgreSQL/SQLite 引擎语义"
  ],
  "note": "量化范围如实标注：L0/L3 为对任意输入；L1 穷举有限域；L2 为 Kani 有界；L4/L5 为样例/golden。不得把有界/样例夸大为全称。"
}
```
<!-- proof-chain:end -->

## 使用

- 人工阅读：上表各层 `covered_by` 指向证据；`quantification.scope` 明确该层是**全称 / 穷举有限域 / 有界 / 样例**。
- 机读：`ProofReceipt.proof_chain[]` 采用同形状字段（12.7）；`proof-manifest.json` 登记允许公理/可信扩展（12.8）。
- 门禁：`scripts/proof_honesty.sh` 校验无 sorry/admit、无未登记公理、证据反注水、Lean 编译；`gates.toml` 的 `proof` 门在 CI 强制。
