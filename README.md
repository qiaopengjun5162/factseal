# 鉴真 · 合规闸门（FactSeal Guard）

AI 执行敏感操作前，先过一道**用形式化证明过的合规/安全闸门**——违规当场拦截、合规放行、全程可复核留痕。**核心判定层零依赖**；服务层承载鉴权/持久化审计/HTTP/运维。

## 架构（核心零依赖 · 服务层可引依赖 · 前端纯壳）
```
核心(core/evidence, 零依赖)：判定 gate + guard(cmd/flow/file) + policy + canonical封签 + 审计链 + 锚定
服务层(service)：鉴权(ReBAC/simple-zanzibar) · 审计存储(SQLite) · HTTP服务端(axum) · 一键安装 · Ed25519签名 · 可观测
接入：CLI · MCP(5工具) · Web(Rust→WASM, 前端纯壳只调)
```
`just check-arch` 机器守边界：核心零依赖 / web-wasm 仅 wasm-bindgen / 核心不反向依赖服务层。

## 能力（按阶段）
- **P0 判定**：`decide` / `receipt [--json]`（[已机械验证/依赖假设/不覆盖]+封签）/ `guard-cmd`(语义解析,命令链) / `guard-flow`(数据外泄流) / `guard-file`(敏感路径) / `decide-policy`(policy.toml) / `seal` / `verify` / `demo`
- **MCP**：`factseal mcp` 5 工具（gate_decide/guard_cmd/flow/file/gate_receipt）；`integrate` 打印配置
- **Web**：`web/` 三屏 + Rust→WASM 本地判定 + 收据卡片(复制JSON) + evidence 徽章（前端纯壳，逻辑全 Rust/WASM）
- **P1 服务**：鉴权多租户(ReBAC) · 持久化审计(SQLite) · 策略/配置/可观测骨架
- **P2 集成**：axum HTTP/OpenAPI 服务端(权威判定) · 一键安装(写配置+备份+合并) · SDK
- **P4 安全**：审计链**锚定**(防删尾) · Ed25519 **证据签名** · 命令**防绕过**(base64/xxd/eval) · WASM 完整性哈希
- **P5 部署**：`factseal-server` 二进制 · Dockerfile · 健康检查
- **P3 CI**：`.github/workflows/ci.yml` 每次 push/PR 跑门禁（防假绿）；`just ci` 本地对齐

## 三层验证网
测试(`nextest`，含参考模型差分对账与证据链属性测试) · Kani(`scripts/kani.sh` 逐条隔离运行 12 条 harness，结果留档 `proofs/kani_results.tsv`) · Lean(`lean/GateSpec` 一般定理 + `Parity` 50 组合穷举对账，`lake build`/`lake exe parity`)。
另设**反注水门禁** `just proof-honesty`：承诺 ↔ 证据 ↔ 源码三方核对（`proofs/promises.tsv` + `proofs/ledger.tsv`），没有真实证据的「已证明」过不了门禁。

<!-- proofs:begin (generated from proofs/promises.tsv + proofs/ledger.tsv by scripts/proof_check.py --write-readme; do not edit by hand) -->
## 用户承诺与证明台账（自动生成 · `just proof-honesty` 机器核对）

| ID | 用户承诺 | 层级 | 状态 | 证据 |
|---|---|---|---|---|
| P1 | 退款金额超过单笔上限必被拦截（任意上限值；Kani 有界 + Lean 全称 + 参考模型差分） | kernel | PROVED | K02, L01, L08, T01, T05, T12 |
| P2 | 退款金额不超过上限（非负）必放行（Kani + Lean + 参考模型） | kernel | PROVED | K03, L02, L09, T01 |
| P3 | 导出目标含 PII 必被拦截（与金额/上限无关） | kernel | PROVED | K04, L03, L10, T01 |
| P4 | 导出目标不含 PII 必放行（任意金额） | kernel | PROVED | K05, L04, T01 |
| P5 | 未授权操作类型必转人工复核（fail-closed，绝不默认放行） | kernel | PROVED | K06, L05, L11, T01, T03 |
| P6 | 负金额（畸形输入）绝不默认放行，一律转人工复核 | kernel | PROVED | K10, T01, T04 |
| P7 | 授权白名单内 db_delete / device_cmd 判定为放行 | kernel | PROVED | K07, K08, L06, L07, T01 |
| P8 | 基础/带符号判定内核 total：任意输入不 panic，结论必属 0/1/2 | kernel | PROVED | K01, K09, K11, T01 |
| P9 | Lean 独立规格（不引用 Rust）与 Rust 实现 50 组合穷举对账一致 + 参考模型差分一致 | spec | TESTED | P01, T01, T02, G08 |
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

- 账本合计：承诺 27 条（PROVED 13 / TESTED 13 / HEURISTIC 1 / ASSUMED 0）；证据 57 条（Kani 20 / Lean 11 / parity 1 / test 17 / gate 8）。
- 诚实边界：`PROVED` 只表示「规则定好后实现忠实、执行无漏、代码健壮」（Kani 有界模型检查 + Lean 独立规格 + 穷举对账），**不证规则本身合法**；`HEURISTIC` 为规则/模式匹配层，不构成形式化保证。详见 `docs/PROMISES.md`。
<!-- proofs:end -->

## 差异化
同类(cc-safety-net/avakill/laya-guard/invariant)是"规则/ML 拦截"；factseal = 规则拦截 **+ 形式化证明 + 可复核收据 + 三端一致封签 + 证据门禁 + 服务端权威 + 签名/锚定**。

外部佐证（Rust 基金会圆桌：**memory safe≠secure**、**Rust 只给安全底线**、**AI 生成代码需形式化验证**）见 `docs/EXTERNAL_EVIDENCE.md`。

## 快速开始
> 面向使用者的完整上手路径（谁→入口→命令→效果）见 [`docs/USER_GUIDE.md`](docs/USER_GUIDE.md)。
```bash
cargo build --offline
cargo nextest run --offline               # 或 just ci
./target/debug/factseal demo
cd web && python3 -m http.server 8765     # 浏览器 127.0.0.1:8765
# 服务端
cargo run -p factseal-service --bin factseal-server   # :8099
```

## 质量门禁
`gates.toml` / `just evidence` → `evidence.json`（tests·golden·lean-parity·three-way-e2e·guard-e2e·web-test·pure-shell·check-arch·storage-parity·proof-honesty）。

## 诚实边界 / 威胁模型
见 `docs/THREAT_MODEL.md`（TCB、never fail open、四类边界决策）与 `docs/DEV_PRINCIPLES.md`（复用/移植优先、前端纯壳）。
核心只证"规则定好后实现忠实/执行无漏/代码健壮"，**不证规则合法**；单机封签防篡改不防伪造（生产用服务层签名+外部锚定）。

## 可复用 Skill（从本工程提炼）

路径：`.codeartsdoer/skills/<name>/`（均经 `quick_validate` 校验）。

| Skill | 用途 |
|---|---|
| `single-source-gate` | 门禁单一事实源（gates.toml→gates.py），三处同源、coverage 负向对账、gates.lock 指纹锁 |
| `ops-change-safety` | 改状态运维安全链：manifest/preflight/DRY/读回/certify-strict/monitor-canary（fail-closed） |
| `proof-honesty` | 证明工程化诚实门禁：Expected/UNVERIFIED、gaps、无 sorry/公理、`#print axioms`、收据/provenance 绑定 |
| `pure-shell-frontend` | 前端纯壳：CSP/SRI + 无业务算法静态断言（CI 能红） |
