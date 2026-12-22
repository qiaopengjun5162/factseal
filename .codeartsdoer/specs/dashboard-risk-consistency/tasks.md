# 发布看板风险状态一致性实现任务清单

> 上游：`.codeartsdoer/specs/dashboard-risk-consistency/spec.md`（EARS 需求）、`.codeartsdoer/specs/dashboard-risk-consistency/design.md`（增量设计，代码行号基于 `main@9481bec`）。
> 范围：仅改「风险状态表达」与「看板呈现」——`crates/xtask/src/release_assess.rs` 的 `risks` 产出、`web/progress.html` 风险区块渲染。**不动** `decide_status`/`all_pass`/`compute_*` 判定语义、`checks` 结果与退出码（spec §1.4、§5.4）。
> 关键现状：`run()` 中 `RR-P0-CI-001`（`release_assess.rs:1202`）、`RR-P0-DEPLOY-001`（`:1203`）、`RR-P0-AUDIT-001`（`:1204`）无条件 push、恒以「P0 阻断」出现；`RR-P0-TRIAL-CLOSURE-001`（`:1187-1189`）仅在 `trial_evidence_state != pass` 时 push；当前 `web/release-assessment.json` 恰为 4 条风险、无 `status` 字段、`schema_version="1"`。
> 进度事实源：每个子任务的 `[x]/[ ]`，勾选 = 该任务「Done」已满足；发布就绪度与任务进度分别报告，不合并百分比。
> 依赖图：组 1 →（组 2、组 3 可并行）→ 组 4 → 组 5 → 组 6。
> 经验复用：状态取值以「单一事实源」为中心（评估器 `RiskStatus` 与看板 `STATUS_META` 用同一字符串约定），来源 `2026-12-20-progress-metric-single-source-of-truth`；判定/映射一律 fail-closed、未知即保守 `open`，且枚举判定用**精确成员判定**、禁止子串 `contains`，来源 `2026-12-19-pre-execution-gate-fail-closed-design`、`2026-12-20-detection-logic-fail-open-pitfalls`。

## 1. 固化风险状态契约与兼容边界（release_assess.rs 类型层）

- [ ] **1.1 新增 `RiskStatus` 枚举与序列化常量**｜依赖：无｜文件：`crates/xtask/src/release_assess.rs`（`ResultState` 枚举 `:12-18` 旁）｜验证：单测断言三值序列化。新增 `enum RiskStatus { Open, Closed, PendingExternal }` 与 `as_str()`，分别序列化为 `open`/`closed`/`pending_external`，作为状态字符串**唯一真源**（与看板映射共用约定）。Done：枚举存在且 `as_str()` 输出三值精确匹配；无第二处硬编码同名状态字符串。风险：评估器与看板各写一套状态字符串导致渲染错乱。
- [ ] **1.2 新增 `consistency_violations` 纯函数**｜依赖：无｜文件：`release_assess.rs`（独立函数区）｜验证：正负例单测（见 5.2）。新增 `fn consistency_violations(status: &str, risks: &[Value]) -> Vec<String>`：当 `status=="released"` 且某 risk `status=="open"` 且 `impact_scope` 含「生产服务」或「外部合规结论」时返回该 `risk_id`，否则空；**无副作用、不参与 `decide_status`、不影响退出码/输出**。Done：函数确定、纯函数；`released` + 生产/外部 open → 返回非空；仅个人试用 open → 返回空。风险：把校验误接入判定路径改变 released。
- [ ] **1.3 `schema_version` `1`→`2` 并记录只增字段边界**｜依赖：1.1｜文件：`release_assess.rs:9`（`SCHEMA_VERSION`）｜验证：读旧/新快照对比。将 `SCHEMA_VERSION` 改为 `"2"`，仅在 `risks[]` 追加 `status`/`status_reason`/`external_dependency`/`satisfied_by`，不改 `risk_id`/`level`/`owner`/`close_condition`/`impact_scope`/`evidence` 语义，不动顶层 `status`/`checks`/`released` 口径。Done：常量升为 `"2"`；旧字段语义零改动已记录（注释）；旧消费者忽略新字段仍可用。风险：升版破坏 `progress.html:77` 的 `==="1"` 判断（由 3.2 把关）。

## 2. 评估器风险状态产出（release_assess.rs 风险构造）

- [ ] **2.1 CI/DEPLOY/AUDIT 固定 P0 组状态随判据变化**｜依赖：1.1｜文件：`release_assess.rs:1202-1204`｜验证：pass→非 open、fail/unknown→open 的单测（5.1）。三条 P0 由「无条件 push 固定语义」改为「始终 push + 按对应 check 计算状态字段」：`RR-P0-CI-001` 依 `ci-branch-protection`（pass→`closed`、`external_dependency=false`、`satisfied_by="ci-branch-protection"`；非 pass→`open`）；`RR-P0-DEPLOY-001` 依 `deployer-signoff`、`RR-P0-AUDIT-001` 依 `third-party-assessment`（pass→`pending_external`、`external_dependency=true`、`satisfied_by=对应 check_id`；非 pass→`open`）。条目集合不变。Done：`released` 时 CI=`closed`、DEPLOY/AUDIT=`pending_external`（**禁标 closed**）；任一 check 非 pass 时对应 `open`；每条带非空 `status_reason`。风险：DEPLOY/AUDIT 因占位直接标 `closed`，抹除外部依赖诚实标注。
- [ ] **2.2 TRIAL-CLOSURE 真开放语义与影响范围**｜依赖：1.1｜文件：`release_assess.rs:1187-1189`｜验证：试用证据缺失/齐全两样例（5.1）。`RR-P0-TRIAL-CLOSURE-001` 补 `status`（`trial_evidence_state==pass`→`closed`，否则 `open`）、`status_reason`、`external_dependency=false`；`impact_scope=["个人试用"]` 保持不变；触发条件不变。Done：状态随 `trial_evidence_state` 变化；`impact_scope` 仅含「个人试用」、不含「生产服务」。风险：误标为生产阻断或误标关闭。
- [ ] **2.3 条件/环境型风险补 `status`/`status_reason`**｜依赖：1.1｜文件：`release_assess.rs`：`RR-P0-BIND-001` `:1178-1180`、`RR-P0-WORKTREE-001` `:1181-1183`、`RR-P0-LOCAL-DEMO-001` `:1184-1186`、`RR-P1-RELEASE-AUTOMATION-001` `:1199-1201`｜验证：单测断言字段齐全。上述条件 push 的风险补充 `status="open"`、`status_reason`（说明触发条件）、`external_dependency=false`；触发条件与条目集合不变。Done：每条含非空 `status_reason` 且 `status="open"`。风险：新风险缺状态导致看板降级误显示。
- [ ] **2.4 business 六类风险补状态字段（保持 pass→不登记）**｜依赖：1.1｜文件：`release_assess.rs:434-455`（`business_risks`）｜验证：`business_risks_cover_injection_samples`（`:1769-1817`）保持通过 + 新断言含 `status_reason`（5.3）。在登记分支（非 pass）内补 `status="open"`、`status_reason`（引用触发 gate 与当前状态）、`external_dependency=false`；**维持 `pass→不登记` 的既有条目集合**（`BUSINESS_RISK_DEFS` 表驱动，`:377-432`）。Done：全 pass 时 `business_risks` 仍为空；触发项均含 `status="open"` 与非空 `status_reason`。风险：改动条目集合破坏既有测试锚点。
- [ ] **2.5 判定内核零改动确认**｜依赖：2.1–2.4｜文件：`release_assess.rs:49-68`（`decide_status`）、`:39-47`（`all_pass`）、`:1257-1306`、`:1307-1332`（checks/一致性）、退出码路径｜验证：改动前后 `status`/`checks`/退出码一致（5.3、6.4）。确认只新增/填充 `risks` 字段，未改 `decide_status`/`all_pass`/`compute_*`/`checks` 结果/退出码。Done：代码评审确认判定路径无 diff；同仓库状态下 released 与 checks 结果不变，仅 `risks[].status` 等新字段变化。风险：为让看板「好看」而放宽门禁。

## 3. 看板风险区块渲染（web/progress.html + 可测纯模块）

- [ ] **3.1 抽取并新增看板纯逻辑模块 `web/progress_risk.mjs`**｜依赖：1.1｜文件：新建 `web/progress_risk.mjs`，`web/progress.html` 以 `<script type="module">` 引入；复用 `progress.html:69` 的 `esc()`（模块内提供等价转义）｜验证：`web.test.mjs` 直接 import 单测（5.4）。导出 `STATUS_META`（`open`/`closed`/`pending_external`/`unknown` → `{label,cls}`，文案「仍开放/已关闭/外部待取得/状态未知（保守开放）」）、`classifyStatus(raw)`（缺/非法→`unknown`）、`groupRisks(risks)`（open 置顶，其后 pending_external、closed，单次线性遍历 O(N)）、`consistencyViolations(released, risks)`、`riskBlockTitle(released, risks)`。同源、无外链，保持 CSP 不变（spec §4.3、§4.4）。Done：模块导出上述契约；`progress.html` 成功加载模块且渲染不变空白；无新增外部请求。风险：状态字符串与评估器漂移；引入外链破坏 CSP。
- [ ] **3.2 schema 版本连锁兼容（`progress.html:77` 最高优先级）**｜依赖：1.3、3.1｜文件：`web/progress.html:77`（`readinessSupported`）｜验证：`readiness.schema_version="1"`/`"2"` 两场景首屏均显示 released。将版本判断由 `schema_version==="1"` 改为兼容 `"1"` 与 `"2"`（如白名单集合判定，禁子串），并同步 `:82`、`:85` 的 `readinessSupported` 消费逻辑。Done：`progress.json.readiness.schema_version="2"` 时首屏正常显示 `released=y`、不出现「未核实（版本不支持）」。风险：升 `2` 未改前端 → released 被误显示未核实。
- [ ] **3.3 风险区块 DOM 渲染重写（分组+徽标+影响范围+关闭条件）**｜依赖：3.1｜文件：`web/progress.html:130-138`（`loadAssessment` 风险渲染段）｜验证：混合数据顺序与徽标检查（5.4 + 人工）。用 `groupRisks` 分组排序后渲染：每条展示状态徽标（`STATUS_META`）、`impact_scope` 标签、`owner`、`close_condition`；`open` 项明确「须解除/阻断」，`closed`/`pending_external` 不出现「须解除/阻断」措辞；所有字段经转义。Done：存在 1 open + 3 pending_external 时 open 置顶、其余在后；每条可见徽标+影响范围+关闭条件；无未转义拼接（XSS）。风险：已关闭项与开放项混杂致误读。
- [ ] **3.4 动态自洽标题**｜依赖：3.1、3.3｜文件：`web/progress.html:63`（`<h2>` 静态标题）+ `renderRisks` 前置 JS 生成标题｜验证：四场景（5.4 + 人工）。用 `riskBlockTitle` 依据 `released` 与 open 项影响范围生成标题：`released=true` 且 open 仅非生产 →「已达成 released；下列开放项仅影响 X，不阻断生产发布」；`released=true` 无 open →「全部已满足，不阻断」；`released=false` →「未达成 released，下列 N 项须解除」；`released` 缺失 →「发布结论未核实」。Done：`released=true` 时标题不再出现「P0 阻断须解除才可发布」；四场景标题均与结论自洽。风险：静态标题与 released 矛盾（原始诉求）。
- [ ] **3.5 fail-closed 降级呈现**｜依赖：3.3｜文件：`web/progress.html`（风险渲染 + `:139-141` 的 catch）｜验证：缺 status/非法 status/加载失败三场景（5.4）。`status` 缺失或非枚举 → `unknown` 徽标「状态未知（保守开放）」、归入 open 组顶部、提示「请重新运行 release-assess 以获取风险状态」；`release-assessment.json` 加载失败 → `assess-head` 明确「加载 release-assessment.json 失败…（先运行 release-assess）」，风险区块不为空白、不给臆测结论。Done：旧快照不显示任何「已关闭」；非法值显示「状态未知」；加载失败有明确提示。风险：旧/坏数据被误显示为已关闭或不阻断。

## 4. 一致性不变量校验（released × 风险列表，验收核心）

- [ ] **4.1 看板接入 `consistencyViolations` 并顶部告警**｜依赖：3.1、3.3｜文件：`web/progress.html`（风险区块顶部插入告警容器）+ `progress_risk.mjs` | 验证：注入「released=true + 生产/外部 open」→ 出现红色告警（5.4）。渲染时调用 `consistencyViolations(released, risks)`；`ok=false` 时在风险区块顶部渲染红色「快照不一致，禁止据此宣称已发布」（`released` 取 `progress.json.released` 与 `release-assessment.status` 交叉校验）。Done：违反不变量时出现显式不一致告警，不静默；无违反时不显示。风险：矛盾数据被静默展示为一致。
- [ ] **4.2 个人试用 open 不误报**｜依赖：4.1｜文件：`progress_risk.mjs` + `progress.html` 渲染｜验证：`released=true` + `RR-P0-TRIAL-CLOSURE-001=open`（仅个人试用）→ 不报不一致。校验规则中「仅个人试用」的 open 不计入违反；该行标注「仅影响个人试用，不阻断生产发布」。Done：TRIAL open 场景 `consistencyViolations` 返回空、无红色告警、显式标注不阻断。风险：把非生产 open 误报为快照不一致。
- [ ] **4.3 「须解除必真开放、已满足必标关闭」机器可判定**｜依赖：4.1｜文件：`progress_risk.mjs`（`groupRisks` 措辞规则）+ 单测｜验证：`released=true` + 3 条 pending_external → 无「须解除」标注（5.4）。确保「须解除/阻断」措辞仅出现在 `status=open` 项；`closed`/`pending_external` 一律标不阻断；`RR-P0-CI-001` pass 时显示「已关闭/不阻断」。Done：构造数据下无任何须解除误标；单测断言通过。风险：已满足项残留阻断措辞造成误导。

## 5. 测试与回归（接入既有 gates）

- [ ] **5.1 评估器状态映射单测**｜依赖：1.1、2.1、2.2｜文件：`release_assess.rs` `mod tests`（`:1769` 附近）｜验证：`cargo test -p factseal-xtask`。新增用例：`ci-branch-protection`/`deployer-signoff`/`third-party-assessment`/`trial_evidence_state` 的 pass/fail 四态 → 期望 `closed|open`、`pending_external|open`、`pending_external|open`、`closed|open`；**精确枚举成员判定**，禁止子串 `contains`。Done：新增用例全绿且断言精确。风险：逻辑回归无守护。
- [ ] **5.2 `consistency_violations` 正负例单测**｜依赖：1.2｜文件：`release_assess.rs` `mod tests`｜验证：`cargo test -p factseal-xtask`。正例：`released` + 生产/外部 open → 非空且含对应 `risk_id`；负例：`released` + 仅个人试用 open → 空；非 `released` → 空。Done：正负例均通过。风险：不变量判定错误。
- [ ] **5.3 兼容/降级/既有锚点回归**｜依赖：2.4、1.3｜文件：`release_assess.rs` `mod tests`｜验证：`cargo test -p factseal-xtask`。断言：`business_risks_cover_injection_samples`（`:1769-1817`）保持通过（条目集合不变）；触发项含非空 `status_reason`；旧字段（无新字段）快照解析不报错；`status`/`released` 结果与改动前一致。Done：既有测试全绿 + 新断言通过。风险：破坏既有测试锚点。
- [ ] **5.4 看板渲染单测与静态断言**｜依赖：3.x、4.x｜文件：`web/web.test.mjs`（新增读 `progress.html` 与 import `progress_risk.mjs`）｜验证：`node --test web/web.test.mjs`。用例：两种 `released` 快照渲染（released=true 非生产 open / released=false 生产 open 须解除）、旧 schema（无 status）全按 unknown、非法枚举 `status="widget"`→unknown、加载失败提示；静态断言 `progress.html` 含 `STATUS_META`、`esc(`、`快照不一致`、`仅影响个人试用`、无外部连接。Done：全部用例通过；断言覆盖 spec §2.5 测试矩阵。风险：前端渲染破坏门禁或文案不自洽。

## 6. 生成物刷新、门禁与重签（零退步交付）

- [ ] **6.1 重生成 `web/release-assessment.json` 并核对 4 条状态**｜依赖：2.1–2.4、5.1｜文件：`web/release-assessment.json`｜验证：命令输出 + 机读核对。`cargo build -p factseal-xtask` 后跑 `cargo run -p factseal-xtask -- release-assess --scope production`（及 `--offline` 场景），核对 `schema_version="2"`、`status=released`、CI=`closed`、DEPLOY/AUDIT=`pending_external`、TRIAL=`open`（仅个人试用），无「生产/外部范围 open」。Done：生成物字段与状态如实、外部依赖标注保留、`consistency_violations` 为空。风险：真实快照仍现 released 与生产 open 并存。
- [ ] **6.2 重生成 `web/progress.json` 并确认 released/schema**｜依赖：6.1｜文件：`web/progress.json`｜验证：`cargo run -p factseal-xtask -- progress`。确认 `released=true`、`readiness.status="released"`、`readiness.schema_version="2"`、`commit` 为当前提交。Done：产物一致，首屏 `released` 正常显示（配合 3.2）。风险：progress 透传 schema 失真。
- [ ] **6.3 因改 Rust 源码重签证明链**｜依赖：6.1、6.2｜文件：`proofs/`（receipt/provenance 等产物）｜验证：`just proof-honesty`/`proof-status` 通过（参照 `docs/TROUBLESHOOTING.md:20`）。按项目惯例执行 `./target/debug/factseal-xtask proof-receipt write`、`provenance write`、`evidence-receipt --write`、`kani-reach --write`、`proof-roadmap --write`、`proof-check --write-readme`；随后 `just evidence` 刷新 `evidence.json`。Done：证明链无 stale、`proof-honesty` 通过、`evidence.json` 与当前提交绑定。风险：改动 core/evidence 后证明链 stale 致门禁红。
- [ ] **6.4 全门禁与零退步回归**｜依赖：6.1–6.3、5.x｜文件：—｜验证：`just check`（`gates.toml` ci）、`cargo test -p factseal-xtask`（可含 `cargo nextest`）、`node web/pure_shell_check.mjs`、`node --test web/web.test.mjs`、`cargo fmt --all -- --check`。确认 `decide_status`/`checks`/退出码语义与改动前一致，仅新增风险状态字段与看板呈现变化。Done：全部门禁通过、无失败项；任何失败记录阻断与责任，不勾选本任务。风险：回归遗漏导致 fail-closed 门禁被削弱。
- [ ] **6.5 原子提交与 PR + gates 交付**｜依赖：6.4｜文件：—｜验证：`git status`/PR 检查项全绿。按项目约定以原子提交、经 PR（main 受保护）合并，PR 描述附「风险状态映射 + 看板渲染 + 不变量校验」范围与测试证据；不夹带无关改动。Done：PR 通过 gates、变更范围与设计一致。风险：直推 main 或夹带私货。

---

### 完成判据（整体验收）
- [ ] 全部 6 组子任务勾选；`web/release-assessment.json` 中 4 条风险状态为 CI=`closed`、DEPLOY/AUDIT=`pending_external`、TRIAL=`open`（仅个人试用），且 `consistency_violations` 为空。
- [ ] 看板 `progress.html` 在 `released=true` 下不再出现「P0 阻断须解除才可发布」，closed/pending_external 无「须解除」措辞，外部依赖显式标注，旧快照/加载失败按 fail-closed 降级。
- [ ] `just check`、`cargo test -p factseal-xtask`、`node --test web/web.test.mjs`、`node web/pure_shell_check.mjs` 全绿；证明链（proof-receipt/provenance/evidence）已重签、无 stale。
