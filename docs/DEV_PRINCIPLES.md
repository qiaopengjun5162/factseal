# 开发原则：复用 / 移植优先（贯穿本项目）

> 加快进度的核心：**不重复造轮子**。开发任何子系统前，先扫「本人项目 + GitHub 同类/优秀项目 + CodeArts 实践」，能直接复制粘贴就搬，需适配就适配，逐条判定采纳/适配/拒绝并写理由；落地后验证零退步，并标注来源。

## 一、固定红线（移植不得破坏）
1. **核心 crate 零外部依赖、断网可 build、可编 WASM**（生产依赖只能进服务层）。
2. **三端（CLI/MCP/Web）同判定同封签**。
3. **canonical 封签唯一权威、版本化；生产代码零 panic/unwrap**。
4. **诚实边界**：只证"规则定好后实现忠实/执行无漏/代码健壮"，不证规则合法。
> 若某移植与红线冲突 → 拒绝，或改造后放到服务层。

## 二、复用来源清单（持续补充）
- **本人项目**：
  - `assay`：Lean 独立规格 + 穷举对账（FiresSpec/Parity）；封签算法版本号 + 复核。
  - `yucun`：哈希链结构验证（审计链）；可自验时间线。
  - `roselet`：Rust↔前端集成 / WASM 加载封装 / justfile 工程化 / wasm-pack 用法。
  - `chime`：严格 lint（unwrap/expect/panic）、rust-toolchain 锁、golden 两段式回归门禁。
  - `moonpub`：门禁+证据体系（gates/evidence）、gitleaks、pre-commit、cargo-deny、typos。
- **GitHub 同类/优秀项目**：
  - `kenryu42/cc-safety-net`：命令**语义解析**（识破 sudo/env/bash -c）。
  - `log-bell/avakill`：YAML policy、规则库分类、`setup` 一键装 agent。
  - `scs0209/laya-guard`：命令链拆分最坏胜出、`--files` 敏感路径、离线 fallback。
  - `invariantlabs-ai/invariant`：跨工具**数据流**规则。
  - `google/anneal`：**receipt（证明/假设/不覆盖）**、TCB/never fail open、spec-authoring/trust-review/boundary-audit 方法论（已裁剪进 skill）。
- **CodeArts/工程实践**：skill 化（rust-verified-gate）、evidence 门禁、justfile 任务入口。

## 三、标准动作（每次引入）
1. **Read 源**：完整读目标源码/文档，确认真实实现（别凭记忆）。
2. **盘可迁移点**：列清单（功能/模块/配置/命令/数据结构）。
3. **逐条判定**：采纳 / 适配后采纳 / 拒绝，**写理由**（尤其触红线时）。
4. **落地**：能复制粘贴就复制粘贴；需改造则最小改动适配。
5. **验证**：`cargo build` + `nextest` + `just evidence`（全部门禁，见 `gates.toml`）零退步；形式化相关跑 Lean/Kani（`just kani`、`just proof-honesty`）。
6. **标注来源**：commit message / 文档注明"借鉴 X"，保留溯源。

## 四、任务拆解的硬性要求
`spec-task-agent` 生成的 `tasks.md` 中，**每个任务须标注可复用/可移植来源**（对应上面清单），并优先"复用现有资产"而非新写。无来源的任务需写"为何必须新写"。

## 五、前端原则：纯壳 + 全 Rust/WASM（用户强约束）
- 前端（Web）**只做 UI 与调用**，不承载任何业务逻辑。
- **所有逻辑**（判定、canonical 编码、SHA-256 封签、审计链、策略解析、guard 检测、收据 JSON 生成等）必须在 **Rust**，编成 **WASM** 供前端调用。
- JS 只负责 DOM 渲染与调用 WASM；**禁止在 JS 里重写业务算法**（如自拼 canonical、用 WebCrypto 自行算封签、在 JS 里维护审计链逻辑）。
- 三端（CLI/MCP/Web）由**同一份 Rust 代码多 target 编译**保证判定与封签一致。
- 尽量全部用 Rust实现（含前端逻辑）；WASM 为唯一逻辑载体。
- **`tyrchen/simple-zanzibar`（Rust, crates.io 0.2.1）**：本地 in-memory Zanzibar ReBAC 授权引擎（schema DSL / 关系元组 / check·expand·lookup / 一致性 token / 快照）。→ **P1 鉴权/多租户直接作为服务层依赖**（允许依赖；不破核心零依赖）。
- **`qintopia-agent-studio/qintopia-agent-os`（TS monorepo）**：agent profile(allowed skills / forbidden actions)、registry(agents/skills/mcp/workflows/deploy 的 yaml 索引)、MCP adapters、workflows、deploy(smoke/rollback)。→ **P2/P4 借鉴治理结构**（不搬 TS 代码）。其"branch + Conventional Commits + PR + Release Please"协作模型与本项目 CONTRIBUTING 一致。
- **`aeyakovenko/percolator`（Rust/Solana 风险引擎）**：Kani 证明工程化标杆——`[workspace.metadata.kani]` 配置、`kani-list.json` 清单、逐 harness 隔离 runner + 结果 TSV、分解证明 + 诚实 INTRACTABLE-TIER 标注、property/fuzz 兜底、参考模型差分对账（`reference_model_conformance`）、独立 `spec.md`(source of truth)。→ **已移植**：`crates/core/tests/proofs_gate.rs`（12 条 harness）、`crates/core/kani-list.json`、`scripts/kani.sh`、`proofs/kani_results.tsv`、`crates/core/tests/reference_model.rs`（见 `docs/KANI.md`）。
- **`aeyakovenko/percolator-antt`（AnTT 形式化模型）**：User Promises（把结论写成全称命题）+ 反注水门禁 `slop_check.py`（前提必须可分类、不得引用不存在的定理）+ 非空洞见证 + STEP/TRACE 分层诚实标注。→ **已移植**：`proofs/promises.tsv` + `proofs/ledger.tsv` + `docs/PROMISES.md` + `./target/debug/factseal-xtask proof-check`（`just proof-honesty`，含 7 个变异体自测）；Lean 侧补 7 条一般定理 + 4 条非空洞见证。
