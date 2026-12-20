# Kani 证明工程化（移植 aeyakovenko/percolator + percolator-antt）

> percolator（Solana 永续风险引擎）把 Kani 证明当**工程资产**：独立 `spec.md` 为 source of truth、
> 按文件登记的 `kani-list.json` 清单、逐 harness 隔离 runner + 结果 TSV、分解证明并**诚实标注**
> 证不了的 intractable 段（靠 property/fuzz/差分测试兜底）。
> percolator-antt 则把结论写成**用户承诺（User Promises）**，用反注水脚本（`slop_check.py`）
> 卡住「不得偷换前提/不得引用不存在的定理」。
>
> 本项目吸收两者的**组织方式与门禁机制**，不搬业务代码。落地清单：
> `crates/core/tests/proofs_gate.rs` · `crates/core/kani-list.json` · `scripts/kani.sh` ·
> `proofs/kani_results.tsv` · `proofs/promises.tsv` · `proofs/ledger.tsv` · `./target/debug/factseal-xtask proof-check`。

## 1. 配置（`[workspace.metadata.kani]`）

根 `Cargo.toml` 用 workspace metadata 统一「以 tests 目标模式跑证明」与 unwind 上限（照 percolator）：

```toml
[workspace.metadata.kani]
flags = { tests = true }

[[workspace.metadata.kani.proof]]
harness = "proof_.*"
unwind = 2
```

判定内核的 Kani harness 已从 `gate.rs` 内联迁到独立测试资产 `crates/core/tests/proofs_gate.rs`
（`#![cfg(kani)]`，普通 `cargo test` 不计入），共 **12 条**：

| 承诺 | harness | 证什么 |
|---|---|---|
| 内核 total | `proof_decide_code_in_range` / `proof_decide_with_cap_code_in_range` | 任意 kind/金额/PII/cap 结论 ∈ {0,1,2}，不 panic |
| P1 退款超限必拦 | `proof_refund_over_cap_blocks` | `amount > cap` → 1（任意 cap，与 PII 无关） |
| P1 退款未超限放行 | `proof_refund_within_cap_allows` | `amount <= cap` → 0 |
| P2 含 PII 导出必拦 | `proof_pii_export_blocks` | 任意金额/cap → 1 |
| P2 无 PII 导出放行 | `proof_clean_export_allows` | 任意金额/cap → 0 |
| P3 未授权类型复核 | `proof_other_requires_review` | `Other` → 2 |
| 白名单类型放行 | `proof_db_delete_allows` / `proof_device_cmd_allows` | `DbDelete`/`DeviceCmd` → 0 |
| P4 负金额不默认放行 | `proof_negative_amount_never_allows` | `amount < 0` → 2（fail-closed） |
| 内核一致性 | `proof_cap_code_agrees_on_non_negative` | 非负金额时 `decide_with_cap_code == decide_code` |
| 类型往返 | `proof_opkind_roundtrip` | 5 个变体 `from_str(as_str(k)) == k`（逐变体断言，避免符号 `&str` 比较超预算） |

> 分层借鉴 percolator 的 `kernel_*` 约定：`decide_with_cap_code` 是不分配内存的纯内核
> （负金额 fail-closed 也收进内核），`decide_with_cap` 只做「code → 带理由的 `Decision`」翻译。
> 字符串/分配型函数（`canonical_op`、`format!`、`guard-*`）不进 Kani——视为 INTRACTABLE-TIER，
> 由参考模型差分/属性测试 + Lean 对账兜底。

## 2. 清单（`crates/core/kani-list.json`）

按 percolator 的做法登记「证明资产」：`kani-version` + 按文件列出的 harness 名。
`./target/debug/factseal-xtask proof-check` 强制**源码 ↔ 清单 ↔ 台账**三方一致：
源码里多一条/少一条 harness、清单写幽灵项，门禁直接红。

## 3. 逐条隔离 runner（`scripts/kani.sh`）

移植 percolator `isolated_runner.sh` / `contracts_runner.sh` 的组织：

1. 从 `crates/core/kani-list.json` 读 harness 列表（macOS 自带 bash 3.2 兼容，不用 `mapfile`）；
2. 先跑一次不计时的 `--only-codegen` 预热，冷编译不算进单条预算；
3. 每条 harness 单独 `cargo kani -p factseal-core --tests --harness <name>`，带超时预算
   （`KANI_BUDGET_S`，默认 300s；macOS 无 `timeout` 时用 perl `alarm` 兜底）；
4. 每条前后清理孤儿 `cbmc` / `kani-driver`（逃出 timeout 进程组的孤儿会污染下一条）；
5. 结果落 `proofs/kani_results.tsv`（`harness / status / wall_s / commit / kani_version`），
   已 PASS 的自动跳过，`--force` 重跑、`--harness NAME` 单条重验。

`CARGO_TARGET_DIR` 默认隔离在 `/tmp/factseal-kani`（规避沙箱写权限）。

## 4. 分解证明 + 诚实 intractable 标注

percolator 不做一个巨型「证明整个引擎」，而是分解为函数契约 / 归纳闭包 / 边界 witness，
并把 solver budget 超限的路径标 INTRACTABLE-TIER。本项目同样原则（见 `docs/PROMISES.md`）：

- **Kani 证（PROVED · kernel）**：纯判定内核的全称性质（上表 12 条）。
- **Lean 证（PROVED · spec/kernel）**：`lean/GateSpec.lean` 独立规格（不引 Rust）+ 7 条一般定理
  （`refund_over_cap_blocks` 等全称命题）+ 4 条非空洞见证（`demo_*`），并由 `Parity` 穷举 50 组合
  与 Rust 逐行对账（`rule_parity.rs`）。
- **参考模型差分（TESTED）**：`crates/core/tests/reference_model.rs` 用第二实现照规格重写，
  边界域穷举（400 组合）+ 固定种子 fuzz 30,000 次 + 策略白名单 2^5 全子集，兜住「没上 Kani 的语义漂移」。
- **证据链属性测试（TESTED）**：`crates/evidence/tests/properties.rs`（链篡改检测、SHA-256 向量、
  版本拒绝、截尾诚实边界）。
- **规则层（HEURISTIC）**：`cmdguard` / `flowguard` / 文件路径护栏是规则匹配，**不构成形式化保证**，
  在台账里明确标 `HEURISTIC`，不混进 `PROVED`。

## 5. 用户承诺 + 反注水门禁（percolator-antt `slop_check.py`）

- `proofs/promises.tsv`：每条承诺（P1–P23）有 `level`（kernel/spec/system/rule）、
  `status`（PROVED/TESTED/HEURISTIC/ASSUMED）与证据 ID 列表；
- `proofs/ledger.tsv`：每条证据指向真实源码符号（Kani harness / Lean theorem / 测试函数 / 门禁 / parity 表）；
- `./target/debug/factseal-xtask proof-check`（`just proof-honesty`）强制：
  1. 每条证据在源码真实存在（Kani harness 名、Lean 定理名、测试 `fn` 名、门禁名、parity 行数）；
  2. `PROVED` 必须至少挂一条 Kani 或 Lean 证据（只有测试/gate 证据不算）；
  3. 源码里每个 `#[kani::proof]` 必须在清单与台账登记，且有 `proofs/kani_results.tsv` 的 PASS 记录；
  4. Lean 文件出现 `sorry`/`admit` 直接红；
  5. 无孤儿证据（每条账本行都被至少一条承诺引用）；
  6. README 的证明状态块由台账生成（`--write-readme`），过期/手改即红；
  7. 每个承诺 ID 必须出现在 `docs/PROMISES.md`；
  8. `--selftest` 内置 7 个变异体（假 PROVED、幽灵 harness、孤儿 harness、过期 README、parity 行数不符、
     `sorry`、承诺漏文档），任何一个拦不住就失败——防「门禁本身是摆设」。

## 6. 规格独立（source of truth）

`lean/GateSpec.lean` 是 normative 判定规格（只写 Bool/代数语义、不引用 Rust），
`lean/Parity.lean` 枚举事实域全组合生成 `lean/parity_table.csv`（50 行数据），
`crates/core/tests/rule_parity.rs` 逐行用 Rust 重算比对。规格用模式匹配按 `OpType` 分派，
方便一般定理直接化简；语义与原 `if` 链逐例等价（改后 parity 表逐字节未变）。

## 7. 进 CI

- `.github/workflows/ci.yml` 已跑 `proof-honesty`（快；校验承诺/台账/清单/结果记录/README 块一致）；
- 全量 `scripts/kani.sh`（本机 12 条共约 10 秒 + 首次 codegen；CI 冷缓存另计）与 Lean
  `lake build + lake exe parity` 作为独立 slow job 的候选，按 percolator 思路先观察再设 required；
- 本地一键：`just proof-honesty`、`just proof-selftest`、`just kani`、`just evidence`。

> 诚实边界：Kani 是**有界**模型检查；「证不了」的部分（分配/IO/DB/HTTP/跨端/规则层）显式声明并用
> 参考模型、属性测试、Lean 对账、golden、e2e 兜底——与 percolator 的诚实标注、percolator-antt 的
> 前提反注水一致。`PROVED` 仍不证明规则本身合法（见 `docs/THREAT_MODEL.md`）。
