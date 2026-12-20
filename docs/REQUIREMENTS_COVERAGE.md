# 需求覆盖对照表（REQUIREMENTS COVERAGE · 20.4）

把规格章程（spec 六条红线 + Key Requirements）与实现/证据固化对照，供审计逐项核对。权威任务清单见 `.codeartsdoer/specs/compliance_gate/tasks.md`；进度看板 `web/progress.json`。

| 需求（章程） | 实现 | 证据 |
|---|---|---|
| R1 纯函数判定内核 + 穷举/Lean/Kani 等价 | `crates/core`、`lean/GateSpec.lean` | `rule_parity.rs`、Kani 14 harness、`proof_honesty` |
| R2 全链封签 + 追加式审计链 + 版本化 | `crates/evidence`、`store.rs` | `chain::verify`、golden、pg_it |
| R3 门面收到操作 → 返回封签/收据 | `cli`/`mcp`/`web-wasm`/`service` | `e2e_parity.js`、golden、`web.test.mjs` |
| R4 执行前 hooks 强制（CLI/MCP/HTTP），fail-closed | `cli`/`service`/`guard_*` | `guard_e2e.sh`、fault drill |
| R5 策略草稿→证明→发布→强制生效+回滚 | `storage` policy、HTTP、config | 单测 `policy_versions_rollback`、`config_version_rollback` |
| R6 审计可检索 + assemble + 脱敏导出 | `audit_handler`、`redact`/`media` | 单测、pg_it |
| R7 诚实边界 | `docs/FORMAL_GUARANTEES.md`/`HONESTY_MATRIX.md`/`PROOF_CHAIN.md` | `proof_check` / `gaps.json` |
| 红线① core/evidence 零依赖、断网 build | 无第三方依赖 | `check_arch.sh`、`cargo build --offline` |
| 红线② 三端同判定同封签 | 单核多 target | `e2e_parity.js` |
| 红线③ canonical 唯一权威+版本化+零 panic | `core::canonical_op`/`seal` | Kani、属性测试、PO 清单 |
| 红线④ 前端纯壳 | `web`/`www` | `pure_shell_check.mjs`（CSP/SRI/无业务算法） |
| 红线⑤ 钩子强制 + fail-closed | guard 全入口 | `guard_e2e.sh`、`18.4` 演练 |
| 红线⑥ 诚实边界 | 文档 + 门禁 | `proof_check`/`coverage_check` |

> 维护：新增能力须同时补「实现 + 证据 + 本表行」，否则视为需求未闭环。机器校验由 `gates.py ci`（含 proof/coverage 门）兜底。
