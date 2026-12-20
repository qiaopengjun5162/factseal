# 形式化保证（FORMAL_GUARANTEES）

本文汇总 factseal 的形式化保证口径（借鉴 `aeyakovenko/svm-antt` 的「证明链 + 量化范围 + 简化清单」纪律，只借方法论/结构，不引 AnTT/Rattle 工具链）。机读证明链见 `docs/PROOF_CHAIN.md`；收据见 `proofs/proof-receipt.json`；门禁见 `scripts/proof_honesty.sh`。

## 1. 证明链分层

| 层 | 名称 | 证据（covered_by） | 量化范围 | 类型 |
|---|---|---|---|---|
| L0 | 独立规格（Lean） | `lean/GateSpec.lean`、`lean/Parity.lean` | forall_inputs | 全称 |
| L1 | 穷举对账（Spec↔实现） | `lean/parity_table.csv`、`scripts/e2e_parity.js` | exhaustive_domain | 有限域穷举 |
| L2 | 决策内核 `core::decide` | `crates/core`、`kani-list.json`、`proofs_gate.rs` | bounded_model | Kani 有界 |
| L3 | 门面 canonical / 封签 | `crates/core`、`crates/evidence` | forall_inputs | 全称（确定性） |
| L4 | 三端一致（CLI/MCP/WASM/HTTP） | `e2e_parity.js`、`golden_decisions.rs`、`web.test.mjs` | sampled | 样例/golden |
| L5 | 服务层（HTTP/PG/SQLite） | `storage_parity.sh`、`pg_it.rs` | sampled | 样例 |

## 2. 量化范围分类（定义）

- `forall_inputs`：对任意输入成立的定理（如 Lean 规格、canonical/封签确定性）。
- `exhaustive_domain`：在**有限域**上穷举全部组合逐点验证（如 decision_kind×op_type×边界）。
- `bounded_model`：有界模型检查（Kani 固定界），**不等于全称**。
- `sampled`：golden/样例级（三端逐字节样例、双后端对账样例）。

> 纪律：**不把有界/样例夸大为全称**。对外表述须与上表一致。

## 3. 简化 / 未建模清单（基线 S1–S7）

- S1 单指令事务模型（one instruction per transaction）。
- S2 PDA 派生（SHA-256）未建模（PDA 以 CPI 签名列表代替）。
- S3 runtime 事后 rent / lamport-sum / compute-budget / executable 检查未建模。
- S4 SPL delegates 未建模。
- S5 Kani 为有界模型检查（非全称）。
- S6 L4/L5 为 golden/样例级验证（非穷举全称）。
- S7 SHA-256 实现与 DB 引擎语义作为 trusted base。

**版本增量**：后续如引入 CU 计量或新建模，须在本文与 `crates/xtask/src/main.rs::SIMPLIFICATIONS` 同步增补条目（同源维护）。

## 4. 停机性 / 资源

- 不引入 CU/gas 计量模型（与 Solana 领域不匹配）；停机性以 **Kani total（无 panic/无溢出）** + 服务端 **P99 基准**覆盖（见 §2.15 / 18.x）。

## 5. 保证边界（诚实边界）

- 只证**实现忠实（对规格）、执行无漏（强制闸门）、代码健壮（无 panic/溢出）**；不证「规则本身合法」。
- trusted base：Rust 工具链、Lean4 内核/Lake、SHA-256 实现、sqlx/rusqlite 与 DB 引擎语义。
