# FactSeal Guard

> Guide: [Quickstart](QUICKSTART.md) · [Product & roles](docs/PRODUCT.md) · [FAQ](docs/FAQ.md) · [Privacy](docs/PRIVACY.md) · [Experiences](docs/EXPERIENCE.md)

> Languages: **English** · [简体中文](README.zh-CN.md)

A **formally-verified compliance / safety gate** placed in front of every sensitive AI action — violations are blocked on the spot, compliant actions pass, and the whole process is auditable and reproducible. The **decision core has zero dependencies**; the service layer carries authentication, persistent audit, HTTP and ops.

## Architecture (zero-dep core · service may use deps · pure-shell frontend)
```
core (core/evidence, zero-dep): decision gate + guard(cmd/flow/file) + policy + canonical seal + audit chain + anchoring
service: auth (ReBAC / simple-zanzibar + Capability) · audit store (PostgreSQL; SQLite optional local) · HTTP server (axum) · one-click install · Ed25519 signing · observability
interfaces: CLI · MCP (5 tools) · Web (Rust→WASM, pure-shell frontend that only calls)
```
`just check-arch` enforces the boundaries: zero-dep core / web-wasm only depends on wasm-bindgen / core never depends on the service layer.

## Capabilities (by phase)
- **P0 decision**: `decide` / `receipt [--json]` (mechanically-verified / assumptions / out-of-scope + seal) / `guard-cmd` (semantic parse, command chains) / `guard-flow` (data-exfiltration flow) / `guard-file` (sensitive paths) / `decide-policy` (policy.toml) / `seal` / `verify` / `demo`
- **MCP**: `factseal mcp` with 5 tools (gate_decide / guard_cmd / flow / file / gate_receipt); `integrate` prints client config
- **Web**: `web/` three screens + local Rust→WASM decision + receipt card (copy JSON) + evidence badge (pure shell; all logic in Rust/WASM)
- **P1 service**: multi-tenant auth (ReBAC + Capability) · persistent audit (PostgreSQL; SQLite optional local) · policy/config/observability skeleton
- **P2 integration**: axum HTTP/OpenAPI server (authoritative decision) · one-click install · SDK
- **P4 security**: audit-chain **anchoring** · Ed25519 **evidence signing** · command **anti-bypass** (base64/xxd/eval) · WASM integrity hash
- **P5 deploy**: `factseal-server` binary · Dockerfile · health checks
- **P3 CI**: `.github/workflows/ci.yml` runs the gates on every push/PR; `just ci` mirrors it locally

## Three-layer verification net
Tests (`nextest`, incl. reference-model differential and evidence-chain property tests) · Kani (`scripts/kani.sh`, 12 isolated harnesses archived in `proofs/kani_results.tsv`) · Lean (`lean/GateSpec` general theorems + `Parity` 80-combination exhaustive parity (incl. negative amounts); `lake build` / `lake exe parity`).
Plus an **anti-honesty-gap gate** `just proof-honesty`: promise ↔ evidence ↔ source three-way cross-check (`proofs/promises.tsv` + `proofs/ledger.tsv`); a "proven" claim without real evidence fails the gate.

<!-- proofs:begin (generated from proofs/promises.tsv + proofs/ledger.tsv by factseal-xtask proof-check --write-readme; do not edit by hand) -->
## 用户承诺与证明台账（自动生成 · `just proof-honesty` 机器核对）

| ID | 用户承诺 | 层级 | 状态 | 证据 |
|---|---|---|---|---|
| P1 | 退款金额超过单笔上限必被拦截（任意上限值；Kani 有界 + Lean 全称 + 参考模型差分） | kernel | PROVED | K02, L01, L08, T01, T05, T12 |
| P2 | 退款金额不超过上限（非负）必放行（Kani + Lean + 参考模型） | kernel | PROVED | K03, L02, L09, T01 |
| P3 | 导出目标含 PII 必被拦截（非负金额；负金额由 P6 覆盖） | kernel | PROVED | K04, L03, L10, T01 |
| P4 | 导出目标不含 PII 必放行（非负金额） | kernel | PROVED | K05, L04, T01 |
| P5 | 未授权操作类型必转人工复核（fail-closed，绝不默认放行） | kernel | PROVED | K06, L05, L11, T01, T03 |
| P6 | 负金额（畸形输入）绝不默认放行，一律转人工复核 | kernel | PROVED | K10, L18, T01, T04 |
| P7 | 授权白名单内 db_delete / device_cmd 判定为放行（非负金额） | kernel | PROVED | K07, K08, L06, L07, T01 |
| P8 | 基础/带符号判定内核 total：任意输入不 panic，结论必属 0/1/2 | kernel | PROVED | K01, K09, K11, T01 |
| P9 | Lean 独立规格（不引用 Rust）与 Rust 实现 80 组合穷举对账一致 + 参考模型差分一致 | spec | TESTED | P01, T01, T02, G08 |
| P10 | 操作类型字符串解析/序列化往返稳定，未知值归 other | kernel | PROVED | K12, T11 |
| P11 | 判定与封签在 CLI 路径 golden 零退步 | system | TESTED | G01 |
| P12 | CLI / MCP / Web(WASM) 三端同判定、同封签（逐字节一致） | system | TESTED | G02 |
| P13 | 危险命令护栏：命令链最坏胜出、包装识别、pipe-to-shell/解码绕过拦截（规则层） | system | TESTED | G03, G08, T14, T15 |
| P14 | 跨工具数据外泄流「先读敏感再外发」必拦截（规则层） | system | TESTED | G03, T13 |
| P15 | 敏感路径写入/删除必拦截（规则层） | system | TESTED | G03, T16 |
| P16 | 封签可复算且篡改可检出；审计链任意环被改/被删必检出 | system | TESTED | T07, T08, T09 |
| P17 | 封签算法版本未识别必拒绝返回 Err（不静默退回 v1） | system | TESTED | T10 |
| P18 | 声明式策略白名单（2^5 全子集）与上限判定符合参考模型 | system | TESTED | T03 |
| P19 | 规范封签字节对判定字段单射、与 channel 无关、可确定性复算 | system | TESTED | T06, T17 |
| P20 | 诚实边界：链内自洽不防整段截尾（防删尾靠 receipt 锚点/外部锚定） | system | TESTED | T08 |
| P21 | 命令/数据流/文件护栏为规则/模式匹配层，不构成形式化保证 | rule | HEURISTIC | G03, T14 |
| P22 | 前端纯壳（业务逻辑全在 Rust/WASM）+ 核心零依赖架构边界 | system | TESTED | G04, G05, G06 |
| P23 | SQLite/PostgreSQL 双存储后端审计链/策略语义一致 | system | TESTED | G07 |
| P24 | 判定内核函数契约：decide_code/decide_with_cap_code 返回值恒∈{0,1,2}（Kani function contracts） | kernel | PROVED | K13, K14 |
| P25 | 策略激活三层门禁：无 proof_ref/未绑定 receipt 不得 active（Kani 安全性质） | kernel | PROVED | K15, K16, K17 |
| P26 | 三态合并：Block 支配、其次 Review、否则 Allow（Kani） | kernel | PROVED | K18 |
| P27 | base64/hex 输出长度 checked 计算不溢出（Kani） | kernel | PROVED | K19, K20 |
| P28 | Capability 细粒度授权：主体×对象×读·建议·改分权、约束交集（多授权不并集提权）；credential 模式缺配置拒启 | system | TESTED | T18 |

- 账本合计：承诺 28 条（PROVED 13 / TESTED 14 / HEURISTIC 1 / ASSUMED 0）；证据 59 条（Kani 20 / Lean 12 / parity 1 / test 18 / gate 8）。
- 诚实边界：`PROVED` 只表示「规则定好后实现忠实、执行无漏、代码健壮」（Kani 有界模型检查 + Lean 独立规格 + 穷举对账），**不证规则本身合法**；`HEURISTIC` 为规则/模式匹配层，不构成形式化保证。详见 `docs/PROMISES.md`。
<!-- proofs:end -->

> The ledger above is auto-generated by `./target/debug/factseal-xtask proof-check --write-readme` from `proofs/promises.tsv` + `proofs/ledger.tsv` (kept in Chinese by the generator; see `docs/PROMISES.md` for details).

## Differentiation
Peers (cc-safety-net / avakill / laya-guard / invariant) are "rule / ML interception"; factseal = rule interception **+ formal proof + reproducible receipt + three-interface identical seal + evidence gate + authoritative server + signing / anchoring**.

External corroboration (Rust Foundation roundtable: **memory safe ≠ secure**, **Rust only gives a safety floor**, **AI-generated code needs formal verification**) — see `docs/EXTERNAL_EVIDENCE.md`.

## Quick start
> Full onboarding (who → entry → command → effect) is in [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md).
```bash
cargo build --offline
cargo nextest run --offline               # or: just ci
./target/debug/factseal demo
cd web && python3 -m http.server 8765     # open http://127.0.0.1:8765
# server
cargo run -p factseal-service --bin factseal-server   # :8099
```

## Quality gates
`gates.toml` / `just evidence` → `evidence.json` (tests · golden · lean-parity · three-way-e2e · guard-e2e · web-test · pure-shell · check-arch · storage-parity · proof-honesty).

## Honest boundaries / threat model
See `docs/THREAT_MODEL.md` (TCB, never fail open, four boundary classes) and `docs/DEV_PRINCIPLES.md` (reuse-first, pure-shell). The core only proves "once rules are fixed, the implementation is faithful, execution is complete, code is sound" — it does **not** prove the rules themselves are lawful; single-machine seals prevent tampering but not forgery (production uses service-layer signing + external anchoring).

## Reusable skills (distilled from this project)
Path: `.codeartsdoer/skills/<name>/` (all pass `quick_validate`).

| Skill | Purpose |
|---|---|
| `single-source-gate` | Single source of truth for gates (gates.toml→gates.py): same in 3 places, coverage negative checks, gates.lock fingerprint |
| `ops-change-safety` | State-changing ops safety chain: manifest/preflight/DRY/read-back/certify-strict/monitor-canary (fail-closed) |
| `proof-honesty` | Proof-engineering honesty gate: Expected/UNVERIFIED, gaps, no sorry/axioms, `#print axioms`, receipt/provenance binding |
| `pure-shell-frontend` | Pure-shell frontend: CSP/SRI + no-business-algorithm static assertions (CI can go red) |

## Documentation
Full docs live in [`docs/`](docs/): user guide, deploy & deploy-spec, proof chain, formal guarantees, threat model, honesty matrix, requirements coverage, security review reports, etc.

## Author
Paxon Qiao (Qiao Pengjun) · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · Repository: [factseal](https://github.com/qiaopengjun5162/factseal)
