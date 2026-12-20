# 鉴真 · 合规闸门 —— 产品可用性、用户反馈与经验沉淀 编码任务清单（tasks.md）

> 上游：`.codeartsdoer/specs/product_experience/spec.md`（20 条需求：P0 8 / P1 7 / P2 5；§8 九问已按推荐定稿）+ `design.md`（592 行，A–G 全覆盖 + M-01~M-14 映射）+ `.codeartsdoer/specs/compliance_gate/{spec,design,tasks}.md`（既有红线与编号风格，继承）。
> 设计取舍：**Q1–Q5 全部按推荐 A**（xtask `experience-index`；`docs/FAQ.md` 与 TROUBLESHOOTING 分工；诊断按钮内联 `web/index.html`；`ux_accept.sh` 不进必过门禁；专用简化视图留 P2）。
> 命题：AI + 安全可信；题眼：从事后补救到事中拦截。
> 本文件**只做任务规划**，不含任何代码实现，也不执行任务。

---

## 0. 使用说明

### 0.1 优先级图例（本主题内部，≠ compliance_gate 的 P0–P5 工程阶段）

- **P0（核心可用性闭环 · 必做）**：消除「新人看不到效果 / 遇到问题无解 / 反馈无门 / 经验流失」——经验库与索引、FAQ/隐私/产品矩阵、Issue 模板与应用内诊断、双轨上手与示例。
- **P1（可用性与运营闭环增强）**：前端引导区/状态板/三态可视化、示例同源与经验关联、反馈闭环细化、`www/` legacy 收敛与纯壳断言。
- **P2（体验增强 · 长期）**：动效/无障碍/移动端/双语、非技术专用视图（仅预留）。
- **贯穿·收尾（G 可度量验收）**：`ux_accept.sh` + 文档收尾，覆盖 M-01~M-14。

### 0.2 编号与格式约定（沿用 `compliance_gate/tasks.md` 可解析风格）

- 三层结构：① **阶段** `## N. 【P0/P1/P2/贯穿】…`（可被 `progress` 解析并聚合，本文件的 4 个阶段即 P0 / P1 / P2 / 贯穿·收尾）；② 阶段内的 **任务组** `### 组 N · 名称`；③ **子任务** `- [ ] **PE-N.M 名称**（优先级）｜需求：…｜验收：…｜文件：…｜依赖：…｜预估：S/M/L：做什么。Done：可勾选判据。`
- **完成度单一事实源**：子任务 `- [ ]`→`- [x]` 即「该任务 Done 满足」；`just progress` 按 `##` 阶段聚合 `done/total/pct`（经验 2026-12-20-progress-metric-single-source-of-truth），本文件聚合结果应为 **P0 16 / P1 11 / P2 3 / 贯穿 3**。
- **progress 解析范围说明（诚实）**：现有 `xtask progress` **固定解析** `.codeartsdoer/specs/compliance_gate/tasks.md`；本文件采用**同构格式**以便将来把解析路径扩展到此 feature，但**本次不修改** progress 解析范围（非本主题范围）。可手工 `grep -cE '^- \[x\]' tasks.md` 核对。
- 全部文件路径以仓库根 `~/Code/Rust/factseal` 为基准。

### 0.3 全局红线校验（每条任务验收须自检，任一破坏即本任务不通过）

1. **不新增后端服务 / 零遥测**：不改 `crates/service`、不加采集、不加外部 `fetch`/埋点（经验 2026-12-20-... 与 spec R-PE-P1-06 一致）。
2. **纯壳**：一切判定/封签/审计链/canonical 只在 Rust/WASM/服务端；JS 只读/渲染/复制，禁止 `crypto.subtle`、手拼 `factseal-gate/v1|`、`prevSeal`。
3. **CSP/SRI 不退化**：不引入外部 `connect-src`/未签名脚本；`web/pure_shell_check.mjs` 保持并加强断言。
4. **证明/证据/门禁资产不破坏**：不改 `core/evidence/lean/kani`；`just evidence` 相关门禁不因本主题回退。
5. **门禁单一事实源不漂移**：`gates.toml` 为唯一来源；若新增门禁须经 `gates --freeze` 并走 CODEOWNERS（本次 `ux-accept` 默认**不进**必过门禁）。
6. **诚实分栏**：文案不把「启发式」说成「已证明」、不把「证明通过」说成「合规无疑」（引 `docs/HONESTY_MATRIX.md`）。

### 0.4 依赖 / 并行总图（详见 §7）

```
P0（可三线并行）
  组1 经验库+xtask索引 ─┐
  组2 FAQ/隐私/产品矩阵 ─┼─(均独立)─→ 组4 双轨上手+示例（引用组1/2/3产出）
  组3 Issue模板+诊断+CONTRIBUTING ─┘
P1（前端线串行：均改 web/index.html，单文件顺序落地）
  组5 引导区→状态板 → 组6 三态可视化+web.test断言 → 组7 示例同源/经验关联 → 组8 反馈闭环/隐私一致 → 组9 www legacy+pure_shell_check+下线引用
P2
  组10 动效/无障碍/双语
贯穿·收尾
  组11 ux_accept.sh + Justfile目标 + CHANGELOG/验收说明（依赖全部前序完成）
```

> **关键串行点**：① `xtask` 变更（PE-1.1）后须 `cargo build -p factseal-xtask` 并**重签 evidence**（`factseal-xtask evidence-receipt --write` / `proof-check`），否则证据可能 stale；② `Justfile` 被多个任务改（PE-1.4/4.4/11.2），须顺序合入；③ `web/index.html` 被组3.2/5/6/7.1/8.1/10 顺序改，纯壳断言（PE-6.2/9.2）须在后。
> **可并行**：组1、组2、组3 相互独立，可并行；组4 内 PE-4.4（Justfile doctor）与文档可并行；P2 组10 与 P1 前端可部分并行（但同改 index.html 时串行）。

---

## 1. 阶段/组映射与任务数

| 组 | 优先级 | 名称 | 主要需求 | 主要验收 | 任务数 |
|---|---|---|---|---|---|
| 1 | P0 | 经验库与 xtask 索引 | P0-07/08, P1-04, P2-03 | M-07/08 | 4 |
| 2 | P0 | FAQ / 隐私 / 产品矩阵 | P0-01, P0-04, P1-06, P2-04 | M-12/13 | 4 |
| 3 | P0 | Issue 模板 + 应用内诊断 + CONTRIBUTING | P0-05/06, P1-05 | M-04/05/06 | 3 |
| 4 | P0 | 双轨上手 + 示例策略 | P0-02/03, P1-03 | M-01/02/03/10 | 5 |
| 5 | P1 | 引导区 + 状态板/状态机 | P1-01 | M-05 | 2 |
| 6 | P1 | 三态可视化 + 纯壳断言 | P1-02 | M-09/11 | 2 |
| 7 | P1 | 示例同源 + 经验关联 | P1-03, P1-04 | M-07/08/10 | 2 |
| 8 | P1 | 反馈闭环细化 + 隐私一致 | P0-06, P1-05/06 | M-11/13 | 2 |
| 9 | P1 | www legacy + pure_shell_check + 下线引用 | P1-07 | M-12 | 3 |
| 10 | P2 | 动效/无障碍/移动端/双语 | P2-01/05 | M-09 | 3 |
| 11 | 贯穿 | UX 验收脚本 + 文档收尾 | G 贯穿 | M-01~14 | 3 |
| **合计** | — | — | 20 需求全覆盖 | M-01~14 | **33** |

> 计数：**P0 = 16（组 1–4）· P1 = 11（组 5–9）· P2 = 3（组 10）· 贯穿·收尾 = 3（组 11）· 总计 = 33**。

---

## 2. 【P0】核心可用性闭环

### 组 1 · 经验库与 xtask 索引（可并行 · 文档/工具类）

- [x] **PE-1.1 新增 `factseal-xtask experience-index` 子命令**（P0）｜需求：R-PE-P0-07/P0-08/P1-04｜验收：M-07/M-08｜文件：`crates/xtask/src/main.rs`、`docs/EXPERIENCE.md`｜依赖：无｜预估：M：在 xtask 增 `experience-index [--write|--check] [--root <p>]`：扫描 `.codeartsdoer/experience-reuse/experiences/**/*.md` 的 frontmatter（手写最小子集解析），`--write` 生成 `docs/EXPERIENCE.md`（分类分组+标题链接+关键词索引+条目总数/分类计数），`--check` 与现有文件比对不一致非零退出。**复用既有 xtask 工具链，不引第三方依赖**。Done：`--write` 生成成功；`--check` 对一致文件退出 0、对人为改计数退出非 0；`cargo build -p factseal-xtask` 通过。
- [x] **PE-1.2 生成 `docs/EXPERIENCE.md` 面向人索引**（P0）｜需求：R-PE-P0-07/P0-08｜验收：M-07/M-08｜文件：`docs/EXPERIENCE.md`｜依赖：PE-1.1｜预估：S：由 PE-1.1 `--write` 产出，并补「关键词→条目」反查、常见报错（`sqlx libsqlite3`/`WASM i64 BigInt`/`fail-closed`）→ 经验小表、维护清单、条目模板小节；末尾标注「条目总数/分类计数」与「手工改动须重跑 --write 核对」。Done：索引计数=实际文件数；抽查条目含问题/根因/方案/验证四要素。
- [x] **PE-1.3 经验条目模板 + 可选字段扩展（向后兼容）**（P0）｜需求：R-PE-P0-08/P1-04｜验收：M-08｜文件：`.codeartsdoer/experience-reuse/experiences/.template.md`（模板）、`docs/EXPERIENCE.md`（模板说明）｜依赖：PE-1.1｜预估：S：新增条目模板（标题/分类/日期/`Scenario`/`Key Signals`/`Essence`/`Approach`+验证）；在 frontmatter 规范说明可选 `related_commits`/`related_files`/`verification`（仅增不改，旧条目合法）。Done：新条目按模板可被 `--check` 识别；旧条目无需改动仍通过。
- [x] **PE-1.4 经验维护机制（PR 模板栏 + Justfile 目标）**（P0）｜需求：R-PE-P2-03/P0-07｜验收：M-07｜文件：`.github/pull_request_template.md`（新增/改）、`Justfile`｜依赖：PE-1.1、PE-1.2｜预估：S：PR 模板加「是否有可沉淀经验（链到 docs/EXPERIENCE.md）」（不阻塞）；`Justfile` 增 `experience-index` 目标（`cargo run -q -p factseal-xtask -- experience-index --write`）。Done：新开 PR 可见该栏；`just experience-index` 可重生成索引。

> **组 1 串行提醒**：PE-1.1 改动 xtask 后，执行 `cargo build -p factseal-xtask` 并**重签 evidence**（见 §7 关键串行点），确认 `just check` 不因 xtask 变更 stale。

### 组 2 · FAQ / 隐私 / 产品矩阵（文档类 · 可并行）

- [x] **PE-2.1 新建 `docs/FAQ.md`（使用者问答，与 TROUBLESHOOTING 分工）**（P0）｜需求：R-PE-P0-04/P1-05｜验收：M-12（人工去重核对）｜文件：`docs/FAQ.md`｜依赖：无（引用 PE-2.3 矩阵、`docs/TROUBLESHOOTING.md` 深链）｜预估：S：按角色/场景组织（上手/判定理解/反馈/隐私）；每条「问题+简短答案+如需深入→链接 TS/USER_GUIDE 锚点（不复制正文）」；顶部声明与 TROUBLESHOOTING 分工 + 归属判定规则（技术排障→TS；理解/流程/隐私→FAQ；工程取舍→EXPERIENCE）。Done：同一问题正文只出现一处（其余为链）；分类导航齐全。
- [x] **PE-2.2 新建 `docs/PRIVACY.md`（默认零遥测、完全不采集）**（P0）｜需求：R-PE-P1-06/P2-04(否决)｜验收：M-13/M-11｜文件：`docs/PRIVACY.md`｜依赖：无｜预估：S：明示「默认零遥测、完全不采集任何使用数据；无 opt-in、无聚合、无远端发送」；列「不采集」清单（真实 PII/凭据/业务明文/原始操作明细/可反查标识/判定计数等）；记录「R-PE-P2-04 opt-in 聚合已否决·不实现」；「未来若需采集须先评审改本策略」。Done：含显式「不采集」清单章节（M-13 grep 命中）；无采纳任何采集表述。
- [x] **PE-2.3 新建 `docs/PRODUCT.md`（用户分层单一事实源）**（P0）｜需求：R-PE-P0-01｜验收：矩阵完整性（人工）｜文件：`docs/PRODUCT.md`｜依赖：无｜预估：S：A1-A3（技术）/B1-B2（非技术）× 首选入口 × 首个效果 × 可完成任务 × 不适用场景；声明「本表为单一事实源，README/UER_GUIDE/FAQ/Web 引导只引用不复制」。Done：五角色三列（入口/可做/不适用）非空；被 PE-4.2/4.5/2.1 引用。
- [x] **PE-2.4 `TROUBLESHOOTING` 与 FAQ 去重核校**（P0）｜需求：R-PE-P0-04｜验收：M-12（人工）｜文件：`docs/TROUBLESHOOTING.md`、`docs/FAQ.md`｜依赖：PE-2.1｜预估：S：核对 FAQ 深链锚点均存在；确保 TROUBLESHOOTING 仍是技术排障唯一权威、无正文重复；如有前提过期条目标「待核对」。Done：无冲突/无死链；重复正文为 0。

### 组 3 · Issue 模板 + 应用内诊断 + CONTRIBUTING（可并行）

- [x] **PE-3.1 创建 GitHub Issue Forms 三模板 + config.yml**（P0）｜需求：R-PE-P0-05｜验收：M-04｜文件：`.github/ISSUE_TEMPLATE/{bug,feature,question}.yml`、`.github/ISSUE_TEMPLATE/config.yml`｜依赖：无｜预估：S：`bug`（现象/期望/复现/环境/渠道/日志脱敏/脱敏确认 checkbox）、`feature`（场景/期望/绕行/影响角色）、`question`（摘要/分类/详情/链 FAQ+TS）；三模板顶部硬提示「勿贴密钥/凭据/PII，敏感必脱敏」；`config.yml` 关 blank issue、给 FAQ/PRIVACY 链接。Done：`ls .github/ISSUE_TEMPLATE/*.yml | wc -l ≥ 3`；三模板均含脱敏确认项。
- [x] **PE-3.2 `web/index.html` 增「复制诊断信息」按钮（纯壳·本地生成·不上传）**（P0）｜需求：R-PE-P0-06｜验收：M-05/M-06｜文件：`web/index.html`｜依赖：无（前端）｜预估：M：新增按钮与只读诊断块（`version/commit/channel/page/backend_mode/wasm_state/server_state/last_error/last_verdict/last_seal_prefix(取 WASM 已算值)/gates/generated_at`），**脱敏、无 PII/凭据/明文请求/完整对象**；仅显示可复制文本 + 跳 Issue/mailto；降级态仍可用；**不判定、不算封签、不上传**。Done：诊断块 ≤2 点击可达；静态扫描无敏感字段；无后台发送；降级态可用。
- [x] **PE-3.3 更新 `CONTRIBUTING.md`（反馈渠道+处理流程+不承诺 SLA+归属规则）**（P0）｜需求：R-PE-P1-05/P0-05/Q9｜验收：人工｜文件：`CONTRIBUTING.md`｜依赖：PE-3.1、PE-2.1｜预估：S：反馈主渠道 GitHub Issues（mailto 占位待补）、处理流程（受理→分类→回复/转经验/转 FAQ/记录已知限制）、**不承诺硬 SLA 仅公开流程**、脱敏要求、FAQ/经验归属规则。Done：含「不承诺硬 SLA」与处理流程；与模板/FAQ 口径一致。

### 组 4 · 双轨上手 + 示例策略（文档为主）

- [x] **PE-4.1 新增 `examples/policy.toml`（示例策略，与真实判定同源）**（P0）｜需求：R-PE-P1-03｜验收：M-10｜文件：`examples/policy.toml`｜依赖：无｜预估：S：含 `[gate] refund_cap_cents/allowed_ops`、`[cmdguard] cmd_enabled/cmd_extra_deny`；示例数据虚构（如 EXAM-0001）；供 CLI `decide-policy` 与 Web 策略台共用。Done：`factseal decide-policy --policy examples/policy.toml ...` 可用；改阈值结论随之变化（非硬编码）。
- [x] **PE-4.2 改写 `QUICKSTART.md` 双轨 5 分钟路径**（P0）｜需求：R-PE-P0-02/P0-03｜验收：M-01/M-02/M-03｜文件：`QUICKSTART.md`｜依赖：PE-4.1、PE-2.3、PE-3.2（Web 自动演示已存在）｜预估：S：技术轨（`just doctor`→`cargo build`→`just demo` 看 BLOCK+ALLOW+审计链）；非技术轨（`just web-serve`→打开→自动演示→首张红卡）；给前置检查命令与报错提示；链 PRODUCT/EXPERIENCE/FAQ。Done：两轨互不依赖；按文档可复现首个 BLOCK。
- [x] **PE-4.3 改写 `docs/USER_GUIDE.md` 双轨 + 前置检查**（P0）｜需求：R-PE-P0-02｜验收：M-01/M-02｜文件：`docs/USER_GUIDE.md`｜依赖：PE-4.2｜预估：S：与 QUICKSTART 同步双轨，补「先跑 `just doctor`」与前置单列（M-01/M-02 计时前置），引矩阵/FAQ/隐私。Done：与 QUICKSTART 无矛盾；含前置检查步骤。
- [x] **PE-4.4 扩展 `Justfile` 的 `doctor`（前置一键检查）**（P0）｜需求：R-PE-P0-02(c)｜验收：M-01/M-02 前置｜文件：`Justfile`｜依赖：无｜预估：M：保留原 hooksPath/gates 检查，增检查 `cargo/node/python3` 是否存在、`web/pkg/*.wasm`、`web/integrity.json`，缺失打印修复提示。Done：缺任一依赖时 `just doctor` 明确报出并给修复命令；齐全时通过。
- [x] **PE-4.5 更新 `README.md` / `README.zh-CN.md`（入口/矩阵/链接/下线 www）**（P0）｜需求：R-PE-P0-01/P0-02/P1-07｜验收：M-12｜文件：`README.md`、`README.zh-CN.md`｜依赖：PE-2.1/2.2/2.3、PE-4.2｜预估：S：首屏指向 PRODUCT 矩阵、双轨入口、EXPERIENCE/FAQ/PRIVACY 链接；**移除/改写指向 `www/` 的入口引用**（保留 legacy 说明）。Done：README 无 `www/` 入口引用（除 legacy 注释）；链接可达。

> **组 2/3/4 可并行**：三组相互独立（文档 vs 模板 vs 文档），组 4 引用组 2/3 产出后定稿即可。
---

## 3. 【P1】可用性与运营闭环增强（前端线串行）

> 说明：组 5–9 中多项修改同一文件 `web/index.html`，须按编号顺序落地（同一单文件），且纯壳断言（PE-6.2 / PE-9.2）在 UI 改动之后。

### 组 5 · 引导区 + 状态板/状态机（纯壳）

- [x] **PE-5.1 `web/index.html` 首屏「引导区」（这是什么/我该点哪/会看到什么）**（P1）｜需求：R-PE-P1-01｜验收：M-05（入口可达）｜文件：`web/index.html`｜依赖：无（与 PE-3.2 同文件协同）｜预估：M：加可收起引导层（`localStorage` 记忆已读，无存储降级每次显示、不报错），指向主操作「选场景→过闸门」与「▶ 自动演示」；纯静态文案+DOM，无业务算法。Done：首屏可见引导与主操作入口；可收起；无存储时不报错。
- [x] **PE-5.2 状态板与三态状态机（WASM loading/ready/failed；服务 off/on/unreachable）**（P1）｜需求：R-PE-P1-01、L3｜验收：降级态「已禁止操作」人工核对｜文件：`web/index.html`｜依赖：PE-5.1｜预估：M：把 `wasmChip/evChip/srvChip` 增强为状态板；**Failed/Degraded 显示「已禁止操作(fail-closed)」且反馈入口仍可用**；服务端模式标识清楚。Done：三态状态可区分；WASM 失败绝不显示放行；降级态反馈按钮可用。

### 组 6 · 三态可视化 + 纯壳断言（纯壳）

- [x] **PE-6.1 三态可视化增强（颜色+图标+文字三重冗余 + 命中原因 + 收据摘录）**（P1）｜需求：R-PE-P1-02、L1/L5｜验收：M-09｜文件：`web/index.html`｜依赖：PE-5.2｜预估：M：色盲友好（不只靠颜色）；非放行展示命中规则号+原因、放行说明「未命中」；可展开收据摘录+封签前缀+复制；文案纪律：REVIEW 不写成放行/拦截、启发式不写成「形式化证明阻挡」。Done：去色后仍可区分三态；非放行均有原因；文案无曲解。
- [x] **PE-6.2 `web/web.test.mjs` 纯壳断言加强（诊断/三态渲染不得含算法）**（P1）｜需求：R-PE-P1-02、L6｜验收：M-11｜文件：`web/web.test.mjs`｜依赖：PE-3.2、PE-6.1｜预估：S：断言页面/诊断逻辑不含 `crypto.subtle`、手拼 `factseal-gate/v1|`、`prevSeal`；WASM 导出面仍在。Done：故意加回 `crypto.subtle` → 测试必红。

### 组 7 · 示例同源 + 经验关联

- [x] **PE-7.1 Web 策略台/示例场景与 `examples/policy.toml` 同源、数据虚构化**（P1）｜需求：R-PE-P1-03｜验收：M-10｜文件：`web/index.html`、`examples/policy.toml`｜依赖：PE-4.1、PE-6.1｜预估：S：`policyIn` 预填与 `examples/policy.toml` 同源文案；示例场景与真实判定同源（调同一 WASM）；示例数据虚构。Done：改示例阈值 → Web 结论随之变；示例结论=真实结论。
- [x] **PE-7.2 经验关联（related_commits/related_files + 报错反查表）**（P1）｜需求：R-PE-P1-04｜验收：M-07/M-08｜文件：`docs/EXPERIENCE.md`｜依赖：PE-1.2、PE-1.3｜预估：S：索引展示条目到代码/提交引用；补「常见报错→经验」反查小表；说明如何用关键词检索。Done：抽查条目可见关联引用；反查表可用。

### 组 8 · 反馈闭环细化 + 隐私一致性

- [x] **PE-8.1 `mailto` 占位落地（地址标 TBD，不硬编码失效地址）**（P1）｜需求：R-PE-P0-06/P1-05(Q5)｜验收：人工｜文件：`docs/FAQ.md`、`CONTRIBUTING.md`、`web/index.html`｜依赖：PE-3.2、PE-3.3、PE-2.1｜预估：S：FAQ/CONTRIBUTING/诊断块提供「可选邮箱反馈」占位，地址 `TBD` 明示。Done：三处口径一致；无失效硬编码地址。
- [x] **PE-8.2 隐私策略与实现一致性核对（无外发/不采集清单一致）**（P1）｜需求：R-PE-P1-06｜验收：M-11/M-13｜文件：`docs/PRIVACY.md`、`web/index.html`｜依赖：PE-2.2、PE-3.2｜预估：S：核对诊断块字段 ⊆ PRIVACY「不采集」边界；确认 `web` 无外部 `fetch`/埋点（与 CSP 一致）。Done：一致性成立；无采集差异。

### 组 9 · www legacy + pure_shell_check + 下线引用

- [x] **PE-9.1 `www/index.html` 标 legacy（保留文件、非入口）**（P1）｜需求：R-PE-P1-07(Q2=A)｜验收：M-12｜文件：`www/index.html`｜依赖：无｜预估：S：顶部加显式横幅/注释「legacy，非入口、不再维护；主入口为 `web/`（`just web-serve`）」。Done：www 顶栏可见 legacy 声明。
- [x] **PE-9.2 调整 `web/pure_shell_check.mjs`（www 退出主入口校验 + 加强 web 断言）**（P1）｜需求：R-PE-P1-07、L6｜验收：M-12/M-11｜文件：`web/pure_shell_check.mjs`｜依赖：PE-3.2、PE-6.1、PE-9.1｜预估：M：移除/退化为「www 若存在须含 legacy 标记」软检查；保留并加强 `web/index.html` 断言（诊断/三态无算法、无外部 `connect-src`/埋点）。Done：脚本通过且能红（故意加算法→失败）。
- [x] **PE-9.3 下线 `www/` 全部入口引用（DEMO_SCRIPT/README/USER_GUIDE/Justfile/scripts）**（P1）｜需求：R-PE-P1-07｜验收：M-12｜文件：`docs/DEMO_SCRIPT.md`、`README.md`、`README.zh-CN.md`、`docs/USER_GUIDE.md`、`Justfile`、`scripts/*`（如需）｜依赖：PE-9.1、PE-4.5｜预估：S：`--directory www` 改 `web`；核 `Justfile web-serve` 指向 `web`；grep 清除入口引用。Done：`grep -r "directory www\|www/index.html" README* docs Justfile scripts` 除 legacy 说明外为空。

---

## 4. 【P2】体验增强（长期）

### 组 10 · 动效/无障碍/移动端/双语（纯壳）

- [x] **PE-10.1 可选动效（纯 CSS 过渡 + prefers-reduced-motion 回退）**（P2）｜需求：R-PE-P2-01｜验收：M-09（功能不依赖动效）｜文件：`web/index.html`｜依赖：PE-5.2、PE-6.1｜预估：S：复用现有 `@keyframes`；`prefers-reduced-motion` 回退无动效；关闭动效功能完整；不引框架、不拉外部视频。Done：减少动效偏好下无动画且功能可用。
- [x] **PE-10.2 无障碍与移动端（键盘可达/aria-label/对比度/窄屏）**（P2）｜需求：R-PE-P2-05｜验收：人工键盘走查｜文件：`web/index.html`｜依赖：PE-10.1｜预估：S：关键流程可纯键盘完成；按钮有 `aria-label`；对比度达标；窄屏可用。Done：键盘可完成「选场景→过闸门→看结论」。
- [x] **PE-10.3 引导/FAQ 中英双语一致（英文可分批但入口/命令/结论等价）**（P2）｜需求：R-PE-P2-05(Q8)｜验收：人工等价核对｜文件：`web/index.html`、`docs/FAQ.md`、`docs/PRODUCT.md`｜依赖：PE-5.1、PE-2.1、PE-2.3｜预估：M：关键引导与入口提供中英；英文与中文在入口/命令/结论等价。Done：抽取中英对应项无信息缺失/矛盾。

---

## 5. 【贯穿·收尾】UX 验收脚本 + 文档收尾

### 组 11 · UX 验收与收尾（依赖全部前序）

- [x] **PE-11.1 新增 `scripts/ux_accept.sh`（汇总可自动化/半自动验收，独立可跑·不进必过门禁）**（贯穿）｜需求：G 贯穿（R-PE-P0-05/06/07/08、P1-06/07 等）｜验收：M-03/04/06/07/11/12/13｜文件：`scripts/ux_accept.sh`｜依赖：PE-1.1、PE-2.2、PE-3.1、PE-9.2/9.3｜预估：M：只做可自动化/半自动项（`just demo` 含 BLOCK、`ls ISSUE_TEMPLATE/*.yml≥3`、`experience-index --check`、`grep` 无 www 入口、`PRIVACY.md` 含「不采集」、诊断静态扫描无敏感/无外发），输出 PASS/FAIL，非零退出即失败；**不做判定/封签，复用 demo/xtask 输出**。Done：全绿退出 0；人为破坏任一 → 非零。
- [x] **PE-11.2 `Justfile` 增 `ux-accept` 目标（`bash scripts/ux_accept.sh`）**（贯穿）｜需求：G｜验收：可执行｜文件：`Justfile`｜依赖：PE-11.1｜预估：S：新增 `ux-accept:` 目标；**不并入 `gates.toml` 必过门禁（Q4=A）**。Done：`just ux-accept` 可跑；`just check`/CI 不因其变更。
- [x] **PE-11.3 文档收尾（CHANGELOG + 验收说明 + M-01/M-02 计时模板）**（贯穿）｜需求：G（M-01/02/14 人工项）｜验收：M-01/M-02/M-14｜文件：`CHANGELOG.md`、`docs/EXPERIENCE.md`（或验收说明）｜依赖：PE-11.1｜预估：S：CHANGELOG 记录本主题新增/变更；给「5 分钟上手计时记录表」（前置单列）与 M-14 抽样评审清单（引 HONESTY_MATRIX）；标注「本主题不新增后端/零遥测/纯壳不退化」。Done：CHANGELOG 有条目；计时模板与抽样清单可用。

---

## 6. 需求 → 任务 → 验收 覆盖矩阵（确保 20 需求 + M-01~M-14 全覆盖）

| 需求 | 承接任务 | 验收 |
|---|---|---|
| R-PE-P0-01 用户矩阵 | PE-2.3、PE-4.5 | 矩阵完整/引用 |
| R-PE-P0-02 双轨 5 分钟 | PE-4.2、PE-4.3、PE-4.4 | M-01、M-02 |
| R-PE-P0-03 一键 demo/首 BLOCK | PE-4.2 | M-03 |
| R-PE-P0-04 统一 FAQ | PE-2.1、PE-2.4 | 去重核对（M-12） |
| R-PE-P0-05 Issue 三模板 | PE-3.1、PE-3.3 | M-04 |
| R-PE-P0-06 应用内反馈+诊断 | PE-3.2、PE-8.1 | M-05、M-06 |
| R-PE-P0-07 经验库+索引 | PE-1.1、PE-1.4、PE-7.2 | M-07、M-08 |
| R-PE-P0-08 经验字段规范 | PE-1.2、PE-1.3 | M-08 |
| R-PE-P1-01 首页引导/状态 | PE-5.1、PE-5.2 | M-05 |
| R-PE-P1-02 三态可视化 | PE-6.1、PE-6.2 | M-09、M-11 |
| R-PE-P1-03 示例策略/数据 | PE-4.1、PE-7.1 | M-10 |
| R-PE-P1-04 经验关联检索 | PE-1.2、PE-7.2 | M-07、M-08 |
| R-PE-P1-05 反馈闭环 | PE-3.3、PE-8.1 | 人工 |
| R-PE-P1-06 零遥测数据策略 | PE-2.2、PE-8.2 | M-11、M-13 |
| R-PE-P1-07 www/web 取舍 | PE-4.5、PE-9.1、PE-9.2、PE-9.3 | M-12 |
| R-PE-P2-01 动效/视频 | PE-10.1 | M-09 |
| R-PE-P2-02 非技术简化视图 | PE-11.1?（不，见下）→ 本次仅预留：在 PE-10.3/PE-2.3 记「P2 迭代」 | 人工（Q5=A 仅预留） |
| R-PE-P2-03 经验维护机制 | PE-1.4 | M-07 |
| R-PE-P2-04 opt-in 聚合 | **不实现**（PE-2.2 记录否决） | M-13 |
| R-PE-P2-05 多语言/无障碍/移动端 | PE-10.2、PE-10.3 | M-09/人工 |

> 更正：R-PE-P2-02（非技术专用简化视图）本次**仅预留**（Q5=A），落点并入 **PE-2.3（PRODUCT 标注「后续 P2」）** 与 PE-10.3 双语说明；不单列实现任务。

| 指标 | 承接任务 |
|---|---|
| M-01/M-02 | PE-4.2、PE-4.3、PE-4.4、PE-11.3（计时模板） |
| M-03 | PE-4.2、PE-11.1 |
| M-04 | PE-3.1、PE-11.1 |
| M-05/M-06 | PE-3.2、PE-11.1 |
| M-07/M-08 | PE-1.1、PE-1.2、PE-11.1 |
| M-09 | PE-6.1、PE-10.1 |
| M-10 | PE-4.1、PE-7.1 |
| M-11 | PE-6.2、PE-8.2、PE-11.1 |
| M-12 | PE-9.1、PE-9.2、PE-9.3、PE-11.1 |
| M-13 | PE-2.2、PE-8.2、PE-11.1 |
| M-14 | PE-6.1（文案纪律）、PE-11.3（抽样评审） |

---

## 7. 并行 / 串行 与关键路径

**可并行（互相不影响）**
- 组 1（经验库/xtask）、组 2（FAQ/隐私/矩阵）、组 3（模板/诊断/CONTRIBUTING）三条线可并行推进。
- 组 4 的 PE-4.4（Justfile doctor）与文档类任务可并行（注意 Justfile 单文件锁）。
- 组 10（P2）与组 5–9 不冲突部分可并行，但同改 `web/index.html` 时须串行。

**必须串行（顺序约束）**
1. **xtask 变更 → 重签 evidence**：PE-1.1 改 `crates/xtask` 后，`cargo build -p factseal-xtask` 且重签 `evidence-receipt`/`proof-check`，确认 `just check` 不 stale（经验 2026-12-20-...）。
2. **`web/index.html` 单文件顺序**：PE-3.2 → PE-5.1 → PE-5.2 → PE-6.1 → PE-7.1 → PE-8.1 → PE-10.x，每次改动后跑 `node web/web.test.mjs` 与 `node web/pure_shell_check.mjs`。
3. **纯壳断言在后**：PE-6.2/PE-9.2 依赖前述 UI 落地后才能加断言。
4. **`Justfile` 单文件**：PE-1.4 → PE-4.4 → PE-11.2 顺序合入。
5. **收尾最后**：PE-11.x 依赖全部前序完成。

**关键路径（决定本主题可交付）**
`PE-1.1（xtask）→ PE-1.2（索引）→ PE-2.2/3.1（隐私/模板）→ PE-3.2（诊断）→ PE-4.1/4.2（示例/上手）→ PE-5.1/5.2/6.1（引导/状态/可视化）→ PE-9.2（纯壳断言）→ PE-11.1（ux_accept）→ PE-11.3（收尾）`。

**红线贯穿**：任一任务完成时须过 §0.3 六条全局红线自检；`just check` / `just evidence`（不受本主题影响的门禁）须保持全绿。

---

## 8. 完成定义（DoD）总则

- 单条任务 Done = 该子任务「做什么」达成 + 对应「验收（M-xx 或人工）」可复现通过 + §0.3 红线自检无违反 + 相关 `node web/web.test.mjs`、`node web/pure_shell_check.mjs`、`just experience-index`（如涉）按需通过。
- 阶段 Done：**P0** 组 1–4 全绿（首 BLOCK 双轨可复现、Issue 三模板齐、经验索引不陈旧、FAQ/隐私/矩阵落地）；**P1** 组 5–9 全绿（引导/状态/可视化、`www` legacy 收敛、纯壳断言加强）；**P2** 组 10 全绿；**贯穿** PE-11 全绿（`just ux-accept` PASS）。
- 全程**零退步**：`just check` 既有门禁全绿；`core/evidence/lean/kani` 零改动；不新增后端、零遥测、纯壳、CSP/SRI 不退化。

---

> 说明：本 tasks.md 共 **33 条子任务**（P0=16 / P1=11 / P2=3 / 贯穿·收尾=3），覆盖 spec 20 条需求与 design §七全部「新增/修改」文件。**本文件仅为任务规划，不含实现代码，也不执行任何任务。**
