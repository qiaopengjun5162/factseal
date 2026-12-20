# 鉴真 · 合规闸门（FactSeal Guard）

> 指南：[快速开始](QUICKSTART.md) · [产品与角色](docs/PRODUCT.md) · [FAQ](docs/FAQ.md) · [隐私](docs/PRIVACY.md) · [工程经验](docs/EXPERIENCE.md)

> 语言 / Languages: [English](README.md) · **简体中文**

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
测试(`nextest`，含参考模型差分对账与证据链属性测试) · Kani(`scripts/kani.sh` 逐条隔离运行 12 条 harness，结果留档 `proofs/kani_results.tsv`) · Lean(`lean/GateSpec` 一般定理 + `Parity` 80 组合穷举对账，`lake build`/`lake exe parity`)。
另设**反注水门禁** `just proof-honesty`：承诺 ↔ 证据 ↔ 源码三方核对（`proofs/promises.tsv` + `proofs/ledger.tsv`），没有真实证据的「已证明」过不了门禁。

> 完整的用户承诺与证明台账（27 条承诺 / 57 条证据，自动生成）见默认英文版 [`README.md`](README.md) 的「用户承诺与证明台账」小节，以及 [`docs/PROMISES.md`](docs/PROMISES.md)。该台账由脚本从 `proofs/*.tsv` 生成，此处不重复以免双份维护。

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

## 文档
完整文档见 [`docs/`](docs/)：用户指南、部署与部署规格、证明链、形式化保证、威胁模型、诚实矩阵、需求覆盖、安全审查报告等。

## 可复用 Skill（从本工程提炼）
路径：`.codeartsdoer/skills/<name>/`（均经 `quick_validate` 校验）。

| Skill | 用途 |
|---|---|
| `single-source-gate` | 门禁单一事实源（gates.toml→gates.py），三处同源、coverage 负向对账、gates.lock 指纹锁 |
| `ops-change-safety` | 改状态运维安全链：manifest/preflight/DRY/读回/certify-strict/monitor-canary（fail-closed） |
| `proof-honesty` | 证明工程化诚实门禁：Expected/UNVERIFIED、gaps、无 sorry/公理、`#print axioms`、收据/provenance 绑定 |
| `pure-shell-frontend` | 前端纯壳：CSP/SRI + 无业务算法静态断言（CI 能红） |

## 作者
乔鹏军（Paxon Qiao） · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · 仓库: [factseal](https://github.com/qiaopengjun5162/factseal)
