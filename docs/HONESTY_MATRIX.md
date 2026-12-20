# 能力 / 诚实边界矩阵（HONESTY MATRIX · 20.3）

本表把 factseal 的每项能力与其**证据层级**、**形式化保证强度**、**诚实边界**摊开。纪律：`PROVED/PASS` 绝不冒充；`sampled/gapped` 不夸大为全称（见 `docs/PROOF_CHAIN.md`、`proofs/gaps.json`）。

| 能力 | 证据（层级） | 保证强度 | 诚实边界（不保证什么） |
|---|---|---|---|
| 判定内核 `core::decide` | Kani 有界(14 harness) + Lean 全称定理 + 穷举对账 | L2 有界 + L0/L1 全称/穷举 | 有界非全称；不证规则本身合法 |
| 判定三端一致（CLI/MCP/WASM/HTTP） | golden + `e2e_parity.js` | L4 **样例**（sampled） | 样例未覆盖输入无跨端证据 |
| canonical + 封签 | `core::canonical_op` + `evidence::seal` + 版本化 | L3 全称（确定性） | 不证哈希算法无碰撞 |
| 审计链一致性 | 追加式链 + `evidence::chain::verify` | L3 全称（结构） | 不证存储引擎语义 |
| 强制闸门（执行前钩子 fail-closed） | CLI/MCP guard + `guard_e2e` | TESTED（system） | 依赖客户端正确挂钩子 |
| 策略版本化/审计/回滚 | `storage` policy 表 + HTTP | TESTED | 不证策略内容合法性 |
| 配置中心版本化/审计/回滚 | `config` 表 + HTTP + 审计留痕 | TESTED | 同 |
| 服务可靠性（限流/超时/熔断/探针） | `resilience.rs` + `server.rs` + fault drill | TESTED（实测） | 非形式化；依赖部署配置 |
| 存储双后端（SQLite/PG）；双后端对账 | `pg_it` + `storage_parity` | L5 **样例**（sampled） | PG 特有时序/锁未建模 |
| 危险命令护栏（规则/数据化） | `cmdguard` + `rules-data` + guard-e2e | HEURISTIC（rule） | **不构成形式化保证**；可被新变体绕过 |
| PII 脱敏 / URL 去敏 / 媒体去元数据 | `core::redact`/`media` + 单测 | TESTED | 不证覆盖所有编码/格式 |
| 证明工程（无洞/无未登记公理/绑定/stale） | `proof_honesty`(12 步) + `ProofReceipt` + manifest | 工程纪律 | 依赖 trusted base（见 §6） |

**trusted base**：Rust 工具链、Lean4 内核/Lake、SHA-256 实现、sqlx/rusqlite 与 DB 引擎语义。

**总结**：形式化只保证「实现忠实（对规格）、执行无漏（强制闸门）、代码健壮（无 panic/溢出）」；**不保证「规则本身合法」**。证明通过 ≠ 合规无疑。
