# 鉴真 · 合规闸门 —— 编码任务清单（tasks.md）

> 上游：`spec.md`（需求规格，803 行）+ `design.md`（技术设计，925 行）。
> 命题：AI + 安全可信；题眼：从事后补救到事中拦截。
> 验证选型：Lean 4（逻辑/规格层，主力）+ Kani（运行时安全层），两层互补、不重叠，均离线预跑。
> 交付形态：CLI + MCP（执行前钩子）+ Web 控制台（Rust→WASM 纯静态）三形态，同一份 Rust 判定核心多 target。

---

## 0. 使用说明

### 0.1 优先级图例（48h 黑客松切片）

- **P0 · 心跳（不可砍）**：构成「写规则 → 证明 → 挂执行前钩子 → 删库红拦 → 留痕可复核」最小闭环的必答项。
  - 硬约束：**「Lean 独立规格 + 穷举对账」与「执行前钩子强制拦截」绝不砍**。
- **P1 · 可信增强**：Kani harness、Web 拦截台、三端一致性 —— 可降级（Kani 用存档结论、Web 只留拦截台）。
- **P2 · 外延/打磨**：Web 策略台/审计台完整版、企业加演、发布门禁自动化、美化 —— 可砍。

### 0.2 任务编号与依赖约定

- 主任务连续编号 `1, 2, 3 ...`（用 `##`）；子任务 `组号.序号`（用 `- [ ]`，每项含优先级与 `验收：`）。
- 有前置依赖者在描述中以「在 … 之后」或任务编号显式标出。
- 所有涉及文件路径以仓库根 `~/Code/Rust/factseal` 为基准。

### 0.3 依赖图与关键路径

```
P0 关键路径（决定能否演示）：
1.1/1.2/1.3 → 2.x(parse+core) → 3.x(规则) → 4.x(证据包) → 5.x(CLI decide/demo)
                                          └→ 6.x(MCP hook-pre + gate exec)      ← 执行前钩子强制
                                          └→ 7.x(Lean GateSpec+Parity+对账)      ← 形式化证明
→ 11.1(演示脚本) → 11.2(同框联调) → 12.3(形式化红线验收)

P1 增强（可与 P0 并行/后置）：
8.x(Kani harness 离线存档) · 9.1/9.2/9.5/9.6(Web 拦截台) · 10.x(三端一致性)
P2 外延：9.3/9.4(策略台/审计台) · 3.3(发布门禁自动化)
```

- **不可并行**：2.x → 3.x → 4.x/5.x/6.x/7.x 依赖判定核心先落地。
- **可并行**：6.x（MCP）与 7.x（Lean）在 2.x/3.x/4.x 完成后可两条线并行；8.x/9.x/10.x 在 P0 主线跑通后并入。
- **关键路径**：`1.x → 2.x → 3.x → 4.x → 5.x/6.x/7.x → 11.x → 12.3`。任一点塌陷都会让「形式化」或「事中拦截」命题落点失守。

---

## 1. 项目基座与参考精读（P0/P1）

- [ ] **1.1 重构 Rust workspace 为多 crate 多 target 骨架**（P0）：按 `design.md §2.1.2` 新建 `crates/parse`、`crates/rules`、`crates/mcp-server`、`crates/wasm-web`，保留并改造 `crates/core`、`crates/evidence`、`crates/cli`；根 `Cargo.toml` 登记 `members` 与 `[workspace.dependencies]`，建立 native/wasm/shared 单向依赖。**验收**：`cargo metadata` 列出全部 crate；`cargo build -p factseal-core` 零外部依赖离线可成；依赖方向符合 `design.md` 依赖图（`core→parse`、`rules→core`、边缘 crate→core/rules/evidence）。

- [ ] **1.2 精读 anneal 的 `SpecPreflight.lean` 与 `Wp.lean`，确定借用边界**（P0）：clone/打开 `tyrchen/anneal`，精读 `theory/Anneal/Wp.lean`（最弱前置条件）、`trusted/audit/SpecPreflight.lean`（规格预检）、`tools/anneal-spec`、`correspondence/`，产出一页《借用边界说明》——WP 语义、规格预检、Rust↔Lean 对应哪些借来指导 `GateSpec` 性质表述，哪些不集成（不引完整框架、不引 Mathlib 重依赖）。**验收**：形成可落地借用清单；明确「只借概念与方法，不整仓移植」，且 `lean/lakefile.lean` 保持零依赖可断网 `lake build`。

- [ ] **1.3 精读 assay 的 `FiresSpec/Parity/ruleparity` 对账模板**（P0）：精读 `~/Code/Rust/assay/lean/FiresSpec.lean`、`Parity.lean`、`crates/gates/src/ruleparity.rs`，提炼「独立规格只写 Bool → Parity 打印全组合 CSV → Rust 逐行比对 + 形状校验 + `--selftest` 负向」完整范式，映射到本项目合规事实域。**验收**：产出对账范式映射表（assay 域→本项目域）；明确 `scripts/check-rule-parity` 三段式与 `--selftest` 负向自测要求。

- [ ] **1.4 精读其余参考仓库，标注各模块借用点**（P1）：逐个精读并记录借用点——`yucun`（`lean/` + 保管链 + 可自验时间线 → 存证/审计/复核参考）、`taiyin-guqin`（Rust WASM + Next.js → WASM 前端参考）、`moonpub`（纯 Rust CLI → CLI 骨架参考；发布/合规包/脱敏/门禁工程见 task 14.x）、`roselet`（Rust + Next.js 全栈 → Web 结构参考，仅借结构不引后端）、tyrchen `openfga-rs`/`simple-zanzibar`（策略/授权模型 → 操作类型授权建模）、`postgres-mcp`（MCP server → 执行前钩子形态）、`tyrchen/sbe`（内核沙箱的安全边界/失败处理/CLI 契约/供应链工程 → 见 task 13.x）、`rust-lib-template`（CI 模板）、`termstage`（浏览器终端/wasm 交互）、`better-qs`/`curl-parser`（Rust 解析器写法 → Kani 验解析的对象参考）。**验收**：形成《参考/移植清单》并逐条标注「借鉴什么 / 落在哪个任务 / 不移植什么」，供后续任务回查。

- [ ] **1.5 配置零外部依赖构建与网络规避双保险**（P0）：在 `.cargo/config.toml` 配置 rsproxy sparse 镜像；`parse/core/rules/evidence` 严格零第三方依赖（不引 `serde`/`serde_json`/`chrono`/`bigdecimal`）；准备 vendor 方案供赛前有网机器 `cargo vendor`。**验收**：`cargo build -p factseal-core -p factseal-evidence` 断网可成；仅 `wasm-web` 引 `wasm-bindgen`；`cargo build --offline` 路径凭 vendor 可通。

- [ ] **1.6 工具链就绪核查（lean/lake/wasm-pack 已有，Kani 走离线存档）**（P0）：核查 `lean`/`lake`/`wasm-pack`/`wasm32-unknown-unknown` 可用；Kani 未装则确立「离线预跑 + 存档 `out/kani-report.txt`」路径，并记录 rsproxy 安装命令。**验收**：`lake --version`、`wasm-pack --version`、`rustup target list --installed` 可记录；Kani 路径二选一（安装成功 / 离线存档方案就绪）明确写入构建说明。

---

## 2. 判定核心：操作请求解析 + 三态判定 + fail-closed（`parse` / `core`）

- [ ] **2.1 定义 `OperationRequest` 等强类型领域模型**（P0）：在 `crates/core`（或 `parse` 模型子模块）实现 `OperationRequest`（`request_id`/`agent_id`/`operation_type`/`target`/`amount: Option<AmountCents>`/`data_fields: Vec<DataField>`/`context`/`submitted_at`/`channel`/`hook_context`）、`Channel`、`Verdict{Allow,Review,Block}`、`RuleOutcome`、`Decision`，金额一律 `i64` 分、无浮点、无 `any`/动态类型。**验收**：字段对齐 `spec.md §6.1` 与 `design.md §2.3`；`cargo build -p factseal-core` 通过；内部契约无 `serde_json::Value`。

- [ ] **2.2 实现 `parse` 手写 mini-JSON 解析与字段校验**（P0）：在 `crates/parse` 实现 `parse_operation(&[u8]) -> Result<OperationRequest, ParseError>`——对象/数组/字符串/数字/布尔/null 受限子集、越界/缺字段返回 `Err` 而非 panic、`amount>=0`、`channel∈{cli,mcp,web}`、`channel=mcp→hook_context` 必填、切片访问全走 `get()`、长度计算用 `checked_*`/`saturating_*`。**验收**：畸形/缺字段/负金额/未知 channel 返回 `Err`（不 panic）；合法输入正确还原强类型；含边界输入单元测试。

- [ ] **2.3 实现 `merge_verdicts` 三态合并（拦截优先）**（P0）：在 `core` 实现 `merge_verdicts(&[RuleOutcome]) -> Verdict`，顺序 `Block > Review > Allow`（任一 Block 即 Block，否则任一 Review 即 Review，全 Allow 才 Allow），并保证「返回 Allow 当且仅当无任何 block 规则命中」以供 Lean 对账对齐。**验收**：allow+block→block、review+allow→review、全 allow→allow 用例通过；单调性（含 Block 必 Block）有单测。

- [ ] **2.4 实现 `decide` 主流程与 fail-closed 分派**（P0）：在 `core` 实现 `decide(&Policy, &OperationRequest) -> Decision`——逐条 `rule.eval` → `merge_verdicts` → 组装 `Decision`（`matched_rules` 非 allow 时非空）；无 active 策略 / 解析失败 / 异常时返回 `Block`（或 `Review`），**绝不返回 `Allow`**；纯函数、无 IO、无网络、无 unsafe。**验收**：策略缺失/异常路径返回 block/review 用例通过；同输入同输出有往返测试；`cargo test -p factseal-core` 全绿。

- [ ] **2.5 判定核心单元测试与穷举骨架**（P0）：写单测覆盖三态合并、fail-closed、三类规则触发/不触发、金额边界（`limit-1/limit/limit+1`）、字段非法拒绝；为后续 `check-rule-parity` 预留「给定事实组合可重算 verdict」的测试钩子。**验收**：单测覆盖上述场景且全通过；存在可被对账脚本调用的「纯事实组合 → verdict」入口。

---

## 3. 合规策略定义、版本与三类内置规则（`rules`）

- [ ] **3.1 定义 `Policy` / `PolicyVersion` / `Rule` 结构与版本化**（P0）：实现 `Policy{policy_id, versions}`、`PolicyVersion{version, rules, scope: Personal|Enterprise, status: Draft|Proven|Active|Retired, proof_ref: Option<ProofRef>}`、`Rule{rule_id, description, action: Verdict, source, auto_decidable}`；active 版本同一时刻唯一；`Policy::active_version() -> Option<&PolicyVersion>`。**验收**：字段对齐 `spec.md §6.2/§6.3` 与 `design.md §2.3`；两次发布生成可区分版本、生效版本唯一可查；空策略禁止生效。

- [ ] **3.2 实现三类内置规则**（P0）：实现 `rules::builtin(scope)` 三类 `Rule`——①金额阈值（`amount > limit` 拦截）；②敏感数据导出（`isDataExport && hasSensitive` 含即拦）；③操作类型授权（`operation_type ∉ agent 授权集合` 拦截）。个人/企业仅阈值与规则内容不同，引擎同一份。**验收**：退款上限 10000 时 50000→block、5000→allow；导出含身份证→block；未授权操作类型→block；个人删库/删目录外文件→block；同一模板个人 500 / 企业 10000 仅结论随阈值不同（`spec.md §5.1.1-5`）。

- [ ] **3.3 实现「证明为发布硬门槛」的 `proof_ref` 门禁**（P1）：实现发布门禁——`status=Active` 必须绑定 `proof_ref`（含 Lean 性质 + 穷举对账 + Kani 三层结论），缺任一层禁止进入生效判定路径并提示缺哪层。**验收**：尝试 active 一份缺任一层结论的策略被阻断并指出缺失层（`spec.md §5.2.1-9`）。

- [ ] **3.4 提供个人/企业样例策略与加载入口**（P0）：在 `samples/` 提供 `policy_personal.json`、`policy_enterprise.json`（含三类规则与阈值），实现 `rules::load_active(scope)`；load 不依赖网络，策略版本与 `proof_ref` 可读。**验收**：`load_active("personal")`/`load_active("enterprise")` 可加载并取到 active 版本；样例策略可驱动后续 CLI/MCP/Web 判定。

- [ ] **3.5 策略与规则单元测试**（P0）：覆盖版本化、空策略拒绝、三类规则边界、个人/企业同引擎差异、规则编号可回指。**验收**：`cargo test -p factseal-rules` 全绿；存在断言「判定结果可回指规则编号」的用例。

---

## 4. 证据包封签与追加式审计留痕（`evidence` 复用 + 扩展）

- [ ] **4.1 实现 `EvidencePackage` 与 `canonical_encode`**（P0）：定义 `EvidencePackage{record_id, request_digest, verdict, matched_rules, channel, created_at}`，实现固定字段序/编码的 `canonical_encode(&EvidencePackage) -> Vec<u8>`；`request_digest` 对敏感字段做掩码/摘要、不含明文 PII；与展示用 writer 共用同一字段序表。**验收**：同包每次 `canonical_encode` 字节序完全一致；PII 以摘要/掩码呈现；`spec.md §6.5` 字段齐备。

- [ ] **4.2 实现 `seal_package` / `verify_package`（复用 SHA-256）**（P0）：在 `crates/evidence` 现有零依赖 SHA-256 之上加 `seal_package(p)=seal(canonical_encode(p))`、`verify_package(p, seal)`；不改动原 SHA-256 实现与标准向量测试。**验收**：同包重算封签一致；改任一字段复核失败；`cargo test -p factseal-evidence` 原向量测试仍绿。

- [ ] **4.3 实现追加式 `AuditStore`（native 文件 / wasm 内存）**（P0）：实现 `AuditStore::append(record)`（仅追加不可覆盖删除）与 native 落盘（`std::fs` 追加日志）、wasm 内存表两套后端；每条记录带 `seal`。**验收**：追加后记录可读；正常流程无法覆盖删除；native 与 wasm 后端接口一致（`spec.md §5.4.1-5`）。

- [ ] **4.4 实现审计检索 `query(filter)`**（P1）：按时间/Agent/操作类型/判定结果检索（`verdict`/`channel` 过滤等），返回含封签的记录列表。**验收**：按「判定=拦截」筛选返回全部拦截记录；无匹配返回空集合并提示（`spec.md §5.4.3-2`）。

- [ ] **4.5 封签与篡改检测测试**（P0）：单测同记录重算封签一致、篡改金额后复核失败、跨端固定向量（native 与 WebCrypto 对同一规范字节同十六进制）。**验收**：篡改用例必红、重算用例必绿；存在一组跨端固定向量断言（供 10.x 复用）。

---

## 5. CLI 形态（`cli` 改造）

- [x] **5.1 实现 `decide` 子命令**（P0）：`factseal decide --policy <personal|enterprise> --request <json/文件>` 解析请求 → 加载 active 策略 → `core::decide` → 输出三态结论 + 命中规则 + 原因 + `policy_version` + `seal`。**验收**：删库请求打 `block`、项目内写入打 `allow`，均附 seal；5 万退款 block、5 千 allow（`design.md §2.10.2` 0–8h）。

- [x] **5.2 实现 `seal` / `verify` 子命令**（P0）：`factseal seal <evidence.json>` 输出封签；`factseal verify <evidence.json> <seal>` 复核并返回是否一致。**验收**：seal 后再 verify 通过；篡改后 verify 失败并指出不一致。

- [x] **5.3 实现 `demo` 一键复现子命令**（P0）：`factseal demo` 串起「加载 personal 策略 → 删库请求（期待 block）→ 写入请求（期待 allow）→ 校验封签」，输出固定预期结果。**验收**：`just demo` 一次跑出固定预期（block/allow + seal 校验通过），可重复（`spec.md §5.5.1-7`）。

- [x] **5.4 实现 `proof` 子命令展示离线证明结论**（P1）：`factseal proof` 读取离线证明存档（Lean 对账结果 + Kani 报告），打印 `Proof passed, no counterexample` 与对账摘要，**不实时运行 Lean/Kani**。**验收**：demo 中 terminal 可打出 `Proof passed, no counterexample`（`design.md §2.9.1` 步 2）。

---

## 6. MCP 闸门与执行前钩子强制拦截（`mcp-server`，native only，不可砍）

- [ ] **6.1 实现 MCP server 暴露 `gate.decide` 工具**（P0）：在 `crates/mcp-server` 以 MCP 协议（stdin/stdout 本地进程）暴露 `gate.decide`——入参 `operation` → `parse` → `core::decide` → 返回 `verdict/matched_rules/reason/policy_version/seal`；解析失败/无策略 fail-closed 为 block。**验收**：本地进程调用 `gate.decide` 对删库请求返回 `block` 且字段齐全；`crate-type=bin` 仅 native 编译（`design.md §2.5`）。

- [ ] **6.2 实现 `gate hook-pre` 执行前钩子命令**（P0）：`gate hook-pre` 从 stdin 读取宿主 `PreToolUse` 传入的「拟调用工具+参数」JSON → 翻译为 `OperationRequest{channel=mcp, hook_context}` → `core::decide`；`block/review` 以非零退出码 + 约定 stderr/JSON 返回原因，`allow` 签发 ticket。**验收**：模拟宿主调用 → `block` 时退出码非 0 且宿主可据此拒执；`allow` 时返回 ticket；体现「AI 未主动询问也被自动判定」（`spec.md §5.3.1-9`）。

- [ ] **6.3 实现 `gate exec` 受控执行器与一次性 allow ticket**（P0）：`gate exec --ticket <t> -- <命令>` 重算 `SHA256(key||payload)` 比对、校验 `request_id` 未用过（防重放）、未过期，全通过才 exec；**无 ticket / 校验失败 / 重放一律 fail-closed 拒绝**。**验收**：未挂 hook 直调无 ticket → 拒绝；持合法 ticket → 执行；重放同一 ticket → 拒绝（`spec.md §5.3.1-1/8`、`§5.3.3-6`）。

- [ ] **6.4 实现绕过检测与留痕告警**（P0）：未持 ticket 直接执行 / ticket 校验失败 / 重放 → 执行器拒绝并写一条「绕过风险」留痕 + 告警，绝不静默放行。**验收**：构造绕过场景 → 产生「绕过风险」留痕且可检索；无任何静默放行路径（`spec.md §4.3`、`§5.3.3-6`）。

- [ ] **6.5 挂载到 AI 工具执行前钩子并打通对比演示**（P0）：将 `gate hook-pre` 注册为 AI 工具 `PreToolUse` 钩子（Claude Code / Cursor 配置文件或命令），打通「未挂钩子 AI 径直删库 → 下游 fail-closed 拒绝」vs「挂钩子后同一操作被强制红拦」对比。**验收**：演示先展示无钩子越权被拒（记绕过风险），再展示挂钩子后删库红拦；钩子注册状态可见（`spec.md §5.5.1-1/2`）。

---

## 7. Lean 独立规格 + 穷举对账（逻辑/规格层，方案重心，不可砍）

- [ ] **7.1 编写 `lean/GateSpec.lean` 独立规格**（P0）：参照 assay `FiresSpec.lean` 编写 `GateSpec.lean`——定义 `Facts{amountOver, isDataExport, hasSensitive, opAuthorized}`、`ruleHits`、`verdictOf`（拦截优先），**只写 Bool 语义、不引用任何 Rust 符号、不引 Mathlib/Batteries/aesop**；阈值字面量刻意独立重写（不引用实现常量）。**验收**：`lake build` 零依赖可成；grep 确认规格不含任何 `factseal`/Rust 符号引用；文档注释说明「改动理由只能是规则该这样」。

- [ ] **7.2 在 Lean 中证明规则集合性质**（P0）：证明①确定性（`verdictOf` 对同一 `Facts` 唯一取值）；②互斥（不存在同请求既 allow 又 block）；③边界完备（金额阈值 `limit-1/limit/limit+1` 三见证点 `false/false/true`）；④**放行即合规**（`verdictOf f = Allow → 所有 block 规则不命中`）。**验收**：四条性质定理编译通过；人为加入互相矛盾规则 → 证明失败并给出冲突说明（`spec.md §4.6`、`§5.2.1-3`）。

- [ ] **7.3 编写 `lean/Parity.lean` 全组合对照表生成器**（P0）：参照 assay `Parity.lean`——枚举 `Facts` 全部 `2^4=16` 组合 × 3 规则 = 48 条主结论，另加阈值边界表（`limit-1/limit/limit+1`），打印稳定 CSV；**生成器只调用规格 `verdictOf`，绝不重写判定**。**验收**：`lake env lean --run Parity.lean` 打印含表头/48+ 行/分隔段的 CSV；列结构可供 Rust 逐行比。

- [ ] **7.4 实现 `scripts/check-rule-parity` 对账门禁**（P0）：参照 assay `crates/gates/src/ruleparity.rs` 实现三段式——`lake build` → 现算对照表 + **形状校验**（表头/行数/分隔行，防「规格少打段、Rust 拿空表还报一致」）→ `core` 在同一事实组合重算 `verdict` 逐行比；不一致即 bug 并**定位到具体输入组合**、阻断发布。**验收**：无偏差输出对账 `PASS 规格↔实现 逐条一致`；故意制造一处实现偏差 → 定位到具体组合并判失败（`spec.md §4.6-3`、`§5.2.1-4`）。

- [ ] **7.5 对账门禁负向自测 `--selftest`**（P0）：实现 `--selftest`——用 PATH 前置假 `lake`/注入偏差，证明门禁「制造偏差必红」；对照表不入库（唯一合法来源是规格现算）。**验收**：`--selftest` 造一处偏差 → 脚本报失败并定位，证明门禁真会红（`spec.md §5.2.3-2`）。

- [ ] **7.6 阈值边界段扩展与 `just proof` 串联**（P1）：补齐阈值边界表（多真实阈值 × 3 见证点），把 `lake build` + `check-rule-parity`（+ Kani 存档）串成 `just proof` 一键命令。**验收**：`just proof` 单命令产出 `Proof passed, no counterexample` + 对账 PASS（`design.md §2.9.1` 步 2）。

---

## 8. Kani 有界模型检查（运行时安全层，P1）

- [ ] **8.1 编写 `kani/parse_harness.rs`**（P1）：以 `parse::parse_operation` 为被测函数，输入 `[u8; N]`（有界）或 `Vec<u8>` + `assume(len<=N)`；断言必定返回 `Ok/Err` 不 panic、`Ok` 时字段不变量成立（channel 合法、amount≥0、mcp→hook_context、切片全走 `get()`）、无整数溢出（`checked_*`/`saturating_*`）。**验收**：`cargo kani` 对 parse harness 验证通过；注入一处 `[i]` 越界 → Kani 给具体反例并失败（`spec.md §5.2.1-5/6`）。

- [ ] **8.2 编写 `kani/amount_harness.rs`**（P1）：以金额阈值比较薄封装 `amount_cmp(cents,limit)` 与 `core::merge_verdicts` 为被测函数；断言比较不 panic 无溢出、三态分派总有确定返回且值域合法、含任一 Block 结果必为 Block（拦截优先单调性）。**验收**：`cargo kani` 对 amount harness 验证通过；注入溢出/越界 → 反例报失败。

- [ ] **8.3 离线预跑存档与负向反例演示**（P1）：若本机无 Kani，则在可达网络机器跑 `cargo kani`，把 `Proof passed, no counterexample` 与反例样例存进 `out/kani-report.txt` 随仓库提交；准备「注入 `[i]` 索引越界 → Kani 报具体反例」负向演示。**验收**：`out/kani-report.txt` 存在且含通过结论 + 至少一条反例样例；负向演示可复现（`spec.md §5.2.3-3`）。

---

## 9. Web 控制台 Rust→WASM 三屏（`wasm-web`，P1 核心 / P2 外延）

- [ ] **9.1 建立 `crates/wasm-web` 与 `wasm-bindgen` 导出**（P1）：`crate-type=["cdylib","rlib"]`，`#[wasm_bindgen]` 导出 `decide_json(operation_json, policy_json) -> String`、`verify_json(package_json, seal) -> bool`、`parity_recompute(input_json) -> String`；内部立刻 `parse` 成强类型、绝不透传 JSON；纯函数无网络；仅此 crate 引 `wasm-bindgen`。**验收**：`wasm-pack build` 产物可被 `www/` 加载；`decide_json` 对删库请求返回 `block` + seal；核心 crate 仍零依赖（`spec.md §5.6.1-1/2`）。

- [ ] **9.2 实现 Web 拦截台（主角屏）**（P1）：`www/index.html + app.js + styles.css`——贴/流入 `OperationRequest` + 预设按钮（删除数据库/删除项目外文件→红、项目内写入→绿、5万/5千退款、导出含身份证→红），一键 `decide_json` → 红/绿/黄大卡片 + 命中规则 + 原因 + SHA-256 封签；判定单推入审计台内存。**验收**：浏览器内点预设按钮得红拦/绿放/黄待复核并附封签；断网可用（`spec.md §5.5.1-3/4`、`§5.6.1-7`）。

- [ ] **9.3 实现 Web 策略台**（P2）：展示 active 策略版本 / `scope` / 三类规则列表 / `proof_ref` 三层结论徽章（Lean 性质 + 对账 + Kani）/ 可展开对账表；对账表行点选触发 `parity_recompute` 本地重算并与展示值比对，不一致标红。**验收**：策略台展示 proof 徽章与对账表；点行本地重算一致；篡改证据显示「对账不一致，证据可能被篡改」（`spec.md §5.6.1-4`、`§5.6.3-3`）。

- [ ] **9.4 实现 Web 审计台**（P2）：本地留痕列表（内存 / IndexedDB），按 `verdict`/`channel` 过滤，每条展示 seal；「复核」调 `verify_json` 现场重算。**验收**：审计台可按判定结果过滤；点复核现场重算一致/不一致有明确结果。

- [ ] **9.5 Web 端 Proof 展示与诚实边界/降级/隐私**（P1）：页面展示离线结论徽章 `Proof passed, no counterexample`（不触发 Lean/Kani 运行）；固定「诚实边界条」：形式化只保证实现忠实与代码健壮、不保证规则合法；WASM 不支持/加载失败明确降级提示且**不返回放行**；网络面板零原始数据外发。**验收**：页面无 Lean/Kani 运行、展示证明结论；断网/禁用 WASM 有降级提示且无放行；网络面板无原始数据外发（`spec.md §4.6-5`、`§5.6.3-1/2`、`§4.3`）。

- [ ] **9.6 前端零框架、纯静态、秒开验证**（P1）：前端尽量原生 HTML/JS + wasm glue，不拉 CDN、断网可用；验证首屏秒开、无后端冷启动。**验收**：静态资源加载后秒开可用；断网开页面仍能判定与本地存证复核（`spec.md §4.1`、`§4.7-2`）。

---

## 10. 三端一致性验证（DFX 红线）

- [ ] **10.1 实现 `scripts/check-three-way-consistency`**（P1）：脚本对一组固定操作请求，分别经 CLI（native）、MCP server（native）、WASM（Node/浏览器）判定，比对 `verdict`/`matched_rules`/`seal` 完全一致。**验收**：同一笔 5 万退款经 CLI/MCP/Web 结论均为拦截、命中规则一致；任一端差异即脚本红（`spec.md §4.2`、`§5.3.1-10`、`§5.6.1-3`）。

- [ ] **10.2 跨端固定向量单测**（P1）：在 evidence/wasm 层放置跨端固定向量（同规范字节 → native SHA-256 与 WebCrypto 同十六进制），钉住 `canonical_encode` 跨端一致。**验收**：固定向量单测在 native 与 wasm/JS 两侧均通过；`canonical_encode` 字段序变更即断言失败。

---

## 11. 演示脚本、联调与文档

- [ ] **11.1 编写个人主线演示脚本**（P0）：按 `design.md §2.9.1` 编写录屏脚本——写规则 → 跑证明（`just proof` 出 `Proof passed`）→ 挂 `gate hook-pre` → AI 发删库/删目录外文件（红拦 + 命中规则 + seal）→ 项目内写入（绿放）→ 导出含身份证（红拦）。**验收**：脚本步骤固定、可一键复现；每步给出屏幕应出现内容（`spec.md §5.5.1`）。

- [ ] **11.2 同框硬门槛联调**（P0）：联调确保**同一画面同时出现**「`Proof passed, no counterexample`」「MCP 执行前钩子已生效」「删库操作红色拦截」，并含「未挂钩子 vs 挂钩子」对比段。**验收**：录屏中三项同框可见；对比段清晰体现「事中拦截 vs 事后建议」分水岭（`spec.md §5.5.1-1/2`、`design.md §2.9.2`）。

- [ ] **11.3 文档撰写（Word 4 章 + 诚实边界声明）**（P0）：撰写交付文档——命题落点对照、双层证明分工与能力边界、不可绕过三重卡口、复用与新建说明；所有证明结论处固定标注「形式化只保证实现忠实与代码健壮，不保证规则本身合法合规」。**验收**：文档含上述 4 块 + 诚实边界声明；无「证明通过=合规无疑」表述（`spec.md §4.6-5`、`§5.2.1-10`）。

---

## 12. 集成测试与最终验证

- [ ] **12.1 端到端集成测试**（P0）：覆盖合法放行 / 阈值拦截 / 敏感导出拦截 / 未授权拦截 / 幂等重放返回首次结论 / 请求字段非法拒绝，串通 parse→rules→core→evidence。**验收**：`cargo test --workspace` 端到端用例全绿；幂等重放返回与首次一致结论（`spec.md §5.3.3-4`）。

- [ ] **12.2 fail-closed 红线验证**（P0）：验证策略未加载 / 判定异常 / 超时 / 存证写入失败 / WASM 加载失败等场景一律返回 block/review，**绝无 allow**。**验收**：逐场景构造测试均不返回 allow；断言「失败即拦截」成立（`spec.md §4.2`、`§5.3.1-7`）。

- [ ] **12.3 形式化红线验收**（P0）：逐条核对 `spec.md §4.6` 与 `§5.2.1`——Lean 规格独立（不引 Rust）、规则集合四性质通过、实现-规格穷举对账通过、Kani harness 通过（或离线存档）、诚实边界声明到位；证明为发布硬门槛生效。**验收**：`just proof` 出 `Proof passed, no counterexample` + 对账 PASS；负向（制造偏差）必红；缺层策略无法 active。

- [ ] **12.4 全量回归与离线构建**（P1）：`cargo build --offline`、`cargo test --workspace`、`wasm-pack build`、`just proof`、`just demo` 全链路复跑；确认 vendor/镜像双保险生效。**验收**：断网环境下上述命令可跑通；三端一致脚本通过。

---

## 附：需求覆盖对照

| 需求章节 | 对应任务组 |
|---|---|
| §1 组件定位 / §1.6 MVP 闭环 | 1、11、12 |
| §4.1–4.5 DFX（性能/可靠性/安全/可维护/兼容） | 2.4、4.x、10.x、12.2 |
| §4.6 形式化验证红线 / §5.2 双层证明 | 7.x、8.x、12.3 |
| §4.7 前端 Rust→WASM | 9.x、10.x |
| §5.1 策略定义与发布 | 3.x |
| §5.3 操作前合规判定（闸门核心） | 2.x、3.2、6.x |
| §5.4 留痕与审计复核 | 4.x、9.4 |
| §5.5 结果呈现与演示 | 5.3、9.2、11.x |
| §5.6 Web 控制台三屏 | 9.x |
| §6 数据约束 | 2.1、3.1、4.1 |
| 参考/移植（anneal/assay/yucun/taiyin-guqin/moonpub/roselet/tyrchen 系列） | 1.2、1.3、1.4、6.1、7.x、8.1、9.1、5.x |

---

## 13. 借鉴 tyrchen/sbe 的加固项（P1/P2，来源 https://github.com/tyrchen/sbe）

> 领域不同，只借其"安全边界工程"做法，不移植沙箱实现。对应 design.md 第三章。

- [ ] **13.1 显式 fail-closed 清单与启动自检**（P1）：列出策略未加载/解析失败/证明缺失/存证失败等所有必须 fail-closed 的前置条件，启动逐项自检，缺失即拒绝进入判定（绝不 allow）。**验收**：逐条构造缺失场景均不返回 allow；自检报告列出生效/缺失项。

- [ ] **13.2 策略分层合并 + 加载即校验**（P1）：政策支持内置→组织→个人/项目→CLI 分层合并；加载拒绝未知/缺字段、非法阈值、规则 id 冲突、版本环、超大策略。**验收**：分层覆盖生效；脏策略（未知字段/环/非法阈值）加载即报错且 fail-closed。

- [ ] **13.3 低信任来源只能收紧**（P2）：来自不可信渠道的规则只能加严（新增 block/review），不能放宽（改 allow/抬阈值）；放宽须显式 --trust + proof_ref。**验收**：构造"被审方自带策略试图放宽"→ 被拒；显式 trust 后才生效。

- [ ] **13.4 三端能力诚实报告**（P2）：CLI/MCP/WASM 与 proof 子命令输出结构化能力报告（生效/降级/不保证），不 overclaim。**验收**：降级项（Kani 存档、WASM 不可用）与不保证项（规则合法性）显式可见。

- [ ] **13.5 CLI 退出码契约**（P1）：gate exec 采用 `--` 分隔；固定退出码 0/1/125/126/3 语义。**验收**：各退出码用例符合契约并写入 --help。

- [ ] **13.6 工程化基线**（P2）：just ci 跑 fmt/clippy(-D)/test/audit/deny；发布附 SHA-256+SBOM。**验收**：CI 一键跑通；核心 crate 仍零第三方依赖。


---

## 14. 借鉴 MoonPub 的加固项（来源 ~/code/Rust/moonpub）

> 对应 design.md 第四章；与任务组 13（sbe）互补，不重复。

- [ ] **14.1 门禁负向覆盖双向对账**（P1）：建 `scripts/gates/coverage.toml` 登记每个门禁负向样本；`check-gates-coverage` 做清单↔检查链双向对账。**验收**：新增门禁未登记负向样本或两清单不一致 → 对账失败（spec §4.8）。
- [ ] **14.2 门禁 `--selftest`**（P1）：检查脚本注入合成坏样本，证明会红且不误报。**验收**：造坏样本 → 脚本报失败；正常样本不误报（spec §4.8）。
- [ ] **14.3 证据收据 `evidence.json` + stale 校验**（P1）：记录 source_hash/test_count(单调)/coverage_floor/gates/commit；`check-evidence` 校验。**验收**：源码改了而证据未重录 → 判 stale 失败（spec §4.8/§6.6）。
- [ ] **14.4 变异测试防假绿**（P2）：对 merge_verdicts/parse 关键分支做变异，存活=失败。**验收**：注入一处等价偏移 → 存活并被判失败（spec §4.8）。
- [ ] **14.5 零依赖属性测试**（P1）：手写伪随机+固定种子，覆盖 merge 幂等/单调、canonical_encode 确定性、parse 不 panic。**验收**：同种子可复现；破坏性质即失败（spec §4.8）。
- [ ] **14.6 覆盖率下限门禁**（P2）：cargo llvm-cov 设 floor，低于即失败。**验收**：低于 floor 时 CI 红（spec §4.8）。
- [ ] **14.7 gitleaks/cargo-deny/typos**（P1）：接入三项扫描。**验收**：植入假密钥/未登记 action/错拼 → 对应检查失败（spec §4.9）。
- [ ] **14.8 发布产物 sha256 + release-smoke**（P2）：产物附 .sha256 清单；发布后重算资产哈希对账。**验收**：篡改资产 → smoke 失败（spec §5.8）。
- [ ] **14.9 release-please 语义化版本**（P2）：分节 changelog + draft + pre-major patch。**验收**：合并提交后生成规范版本与 changelog（spec §4.9）。
- [ ] **14.10 CI action 版本门禁**（P2）：拒绝旧运行时/未登记 action。**验收**：用未登记 action → CI 失败（spec §4.9）。
- [ ] **14.11 凭据/URL/错误去敏**（P1）：手写 Debug 掩码不泄露长度；URL query/错误信息去除敏感值。**验收**：含密钥/查询参数的输出无明文（spec §5.8）。
- [ ] **14.12 PII 掩码 + 媒体元数据剥离**（P1）：证据包敏感字段掩码；媒体剥离 EXIF/GPS，残留阻断。**验收**：含身份证明文 → 输出掩码；含 GPS 图片 → 剥离或阻断（spec §5.8）。
- [ ] **14.13 合规包 manifest+checks+receipt+溯源**（P1）：compliance_package 含 manifest/checks(publish_action=none,passed)/receipt/溯源清单。**验收**：校验未过或哈希不符 → 拒绝交付（spec §5.8/§6.7）。
- [ ] **14.14 本地优先 + 二次确认 + 危险误用硬失败 + 能力诚实报告**（P1）：默认 dry-run 零副作用；review/高风险 allow 需人工确认；危险命令误用 --dry-run 硬失败；输出 next_step/requires_confirmation/limits。**验收**：默认运行零外部调用；未确认不放行；输出含诚实能力字段（spec §5.7）。
