# 发布就绪评估实现任务清单

> 上游：`.codeartsdoer/specs/release_readiness/spec.md`、`design.md`。
> 范围：扩展 `factseal-xtask`，读取本地清单与证据、只读核验 CI/分支保护及外部材料，生成可复核的阶段评估。该工具不修改源清单、不代替部署方签字或第三方测评。
> 进度事实源：每个子任务的 `[x]/[ ]`；完成勾选须满足本任务 Done 定义。任务进度与发布就绪度分别报告，不合并为单一百分比。
> 依赖图：1 → 2 → 3、4（可并行）→ 5 → 6 → 7；8 为全链路收尾。组 3、4 在契约确定后可并行。

## 1. 固化评估输入、清单来源与兼容边界

- [x] **1.1 盘点并登记评估固定输入路径**｜依赖：无｜验证：逐项核对路径存在性及其责任边界｜风险：可选或外部材料缺失被误当作空值通过。列出两份任务清单、`docs/RELEASE_READINESS.md`、`evidence.json`、`deploy/manifest.local.json`、`proofs/provenance.json`、部署验收材料和第三方报告引用的路径/来源；区分必需、本地可选、人工提供。Done：输入目录表覆盖规格 §1.2、§5.3，明确缺失处理为 unknown/stale/fail，绝不默认为 pass。
- [x] **1.2 确认 `progress` 既有输出兼容契约**｜依赖：1.1｜验证：记录当前 `web/progress.json` 字段及 `web/progress.html` 消费字段｜风险：更改既有字段语义会让看板误报。保留 `tasks`、`release`、`groups`、`branch`、`commit`、`released`、`updated_at` 等既有消费者所需字段；新增字段采用兼容扩展或独立版本化评估快照。Done：字段兼容清单明确指出旧 `released` 派生语义的迁移方案，权威 released 由新判定结果提供。
- [x] **1.3 定义强类型评估数据与状态契约**｜依赖：1.1｜验证：契约字段覆盖矩阵对照设计 §2.3、需求 §6｜风险：弱类型或缺少来源字段导致结论不可审计。定义 `AssessmentInput`、`AssessmentSnapshot`、`TaskProgress`、`ReleaseCheck`、`EvidenceRef`、`RiskRecord` 及范围/状态/责任方枚举，至少包含 schema/rule 版本、生成时间、HEAD/工作树、来源、采集时间、绑定信息、风险等级与关闭条件。Done：全部状态限定为规格枚举，pass/fail/unknown/stale 可区分，每个结论可引用证据或明确缺证原因。已落地：`ResultState`（pass/fail/unknown/stale）与 `ReadinessStatus`（五态）枚举化；`TaskProgress` 已强类型（`state: ResultState`）；新增 `EvidenceRef`/`ReleaseCheck` 强类型，`check()` 全部经 `ReleaseCheck` 构造（`result` 限定枚举、`evidence` 为引用、`reason` 必填）。契约测试 `release_check_contract_is_strongly_typed` 验证四态可区分与 check 含证据/缺证原因。快照含 `schema_version`/`assessment_rule_version`/`generated_at`/HEAD/工作树/绑定。`RiskRecord` 与 `AssessmentInput` 目前以字段齐全的结构化 JSON 输出（后续可继续强类型化）。

## 2. 扩展两份任务清单的独立进度统计

- [x] **2.1 抽取可复用的任务清单解析与统计能力**｜依赖：1.3｜验证：针对 `##` 分组、`[ ]`/`[x]`/`[X]`、空清单和畸形行的单元测试｜风险：宽松解析或缺文件兜底为 0 会造成虚假完成率。扩展 `crates/xtask/src/main.rs` 现有 `progress_cmd` 解析逻辑，明确允许的 checkbox 语法，按清单及 `##` 阶段统计 done/total/pct；缺失、无条目或解析不确定必须返回结构化错误状态。Done：解析结果可重复且无隐式成功；非法输入不会生成看似正常的零进度。
- [x] **2.2 分别统计 compliance_gate 与 product_experience**｜依赖：2.1｜验证：对两份清单的统计结果与逐项手工核数一致；分别改动 checkbox 后对应来源独立变化｜风险：合并百分比掩盖体验未完成项。读取 `.codeartsdoer/specs/compliance_gate/tasks.md` 和 `.codeartsdoer/specs/product_experience/tasks.md`，输出各自路径、总量、分组、done/total/pct 与解析状态，不以规格中的历史数量硬编码。Done：两份清单各自独立出结果，缺任一清单时整体明确标记缺证，既有 `tasks` 字段仍按兼容策略可用。
- [x] **2.3 保持任务进度与发布就绪度分栏**｜依赖：2.2、1.2｜验证：构造两清单全勾但发布清单/硬门槛未通过的样例，断言任务进度完整而就绪判定受阻｜风险：消费者继续把进度百分比误读为发布结论。将任务统计、发布清单 checkbox 统计和阶段判定分开输出；为字段增加清晰来源/语义说明。Done：没有任何单一百分比能触发可试用、生产复核或 released。

## 3. 收集并核验证据新鲜度与仓库绑定

- [x] **3.1 采集仓库提交、工作树、版本及发布材料状态**｜依赖：1.3｜验证：干净/脏工作树、缺版本信息和不同提交样例均显示正确状态｜风险：采集期间仓库变化导致快照混合多个版本。检查 HEAD、工作树、分支、版本号、CHANGELOG 发布条目和候选提交；记录采集开始与结束指纹。Done：无法确定或采集前后不一致均标记 unknown/stale 并阻止高阶段结论。已抽 `classify_evidence_state`/`classify_worktree`/`classify_version_changelog`/`classify_consistency` 纯函数并加样例测试：evidence 缺失→unknown、解析失败→fail、绑定旧提交→stale、要求未全通过→fail；脏工作树→fail；缺 CHANGELOG 条目→unknown；采集不一致→stale。
- [x] **3.2 校验证据、manifest、provenance 与产物摘要一致性**｜依赖：3.1｜验证：复用现有 receipt/provenance/deploy-manifest 校验入口，并用旧提交/错摘要样例验证阻断｜风险：某个门禁 pass 被泛化为整体发布通过。复用 `evidence.json`、`deploy/manifest.local.json`、`proofs/provenance.json` 现有校验能力，核对适用提交、产物 SHA-256、策略/工具版本及生成时间。Done：每项有 pass/fail/unknown/stale 和来源引用；任何必需字段缺失或绑定不一致均不能通过。已抽 `classify_binding_state` 并加样例测试：manifest/provenance 缺失→unknown；提交绑定不一致或产物摘要不符→stale；三方一致→pass。
- [x] **3.3 建立快照一致性与证据引用记录**｜依赖：3.1、3.2｜验证：模拟评估中 HEAD/工件变化，确认快照不一致且不能 released｜风险：旧快照被误认为当前结论。记录证据定位、采集时间、提交/产物绑定和失效原因；结束时复核 HEAD/工作树。Done：所有通过及阻断判据可追溯；采集过程中发生变更时明确标记快照不一致。consistency 由 `classify_consistency` 覆盖：采集开始/结束 HEAD、工作树与输入指纹一致才 pass，否则 stale。

## 4. 核验 CI、分支保护与外部责任材料

- [x] **4.1 实际查询 GitHub Actions run/job 状态**｜依赖：1.3、3.1｜验证：真实仓库 API 结果与报告逐项对照；`--offline` 和 API 错误输出 unknown｜风险：workflow 文件存在被错误视作 CI 全绿。按 git remote/目标分支采集实际 workflow run 与 job 名、结论、提交绑定和时间；支持 `--offline`。Done：真实 job 状态进入证据引用；离线、权限不足、仓库识别不唯一均为 unknown，不作为通过。已在线真实查询（当前 main head）：`ci` run `conclusion=success`、jobs 含 `gates`；`--offline`/保护 API 不可达/仓库识别失败均返回 unknown（有单测 `offline_remote_check_reports_unknown`）；修复了同 HEAD 存在 ci 与 release-please 多个 run 时误取 run 的 bug（优先 `ci` workflow）。
- [x] **4.2 通过只读 API 核验分支保护真实性**｜依赖：4.1｜验证：有/无 required checks、strict、管理员强制及 API 不可达样例均得不同且正确状态｜风险：门禁可被绕过而评估仍报告就绪。查询目标分支 required status checks、strict、enforce_admins 等可用保护字段，并记录查询来源/时间。Done：不能确认 required checks 与真实 job 对应、或保护设置不可核实，均保留门禁风险并阻止 released；不把 workflow 配置文件当作分支保护证据。已在线只读查询到 `required_checks=['gates']`、`strict=true`、`enforce_admins=true`，且 `gates` job 对应当前 HEAD 成功→pass；抽 `classify_ci_protection` 覆盖：无 required checks/jobs 不可用→unknown，非 strict/未强制管理员/未全通过→fail，全满足→pass。经验来源：`2026-12-20-ci-gate-why-red-still-merges`。
- [x] **4.3 登记部署方签字与第三方测评材料**｜依赖：1.3｜验证：材料缺失、未签、过期、范围不匹配、通过材料分别覆盖测试｜风险：工具替外部责任方作出结论。引用 `docs/DEPLOYER_HARDENING.md` 签字记录和授权范围内第三方等保报告，保存责任方、定位、日期、适用环境/范围和结论，不生成或改写其材料。Done：缺失或不通过时列明责任方及关闭条件，并阻止 released。已实现 `read_external_material` 读取 `deploy/deployer-signoff.json` 与 `third-party/assessment.json`（存在性 + 结论=pass + 生产范围 + 提交绑定，缺失为 unknown，不改写材料）；抽 `classify_external_material` 并加样例：缺失→unknown、解析失败/结论非 pass/范围不符/未绑定提交→fail、全满足→pass。当前材料缺失，如实保持 unknown 并阻止 released。
- [x] **4.4 核对生产部署与运行期准入证据**｜依赖：3.2、4.3｜验证：生产准入矩阵对照 `docs/DEPLOY_SPEC.md`、`docs/DEPLOYER_HARDENING.md` 和运行记录｜风险：文档声明被当成目标环境实测。覆盖 PostgreSQL fail-closed、credential 身份、TLS/反代、跨租户拒绝、healthz/readyz、审计写入、升级/回滚、备份恢复、告警及故障演练。Done：每项区分仓库能力与目标环境实测；任一 P0 失败或无必需证据时生产不就绪。已实现 `read_runtime_evidence` 读取 `deploy/runtime-evidence.json`（生产环境 + 绑定当前提交 + 10 项必需检查全 pass：PostgreSQL fail-closed/credential/TLS/租户隔离/探针/审计/回滚/备份恢复/告警/故障演练），缺失为 unknown；抽 `classify_runtime_evidence` 并加样例（缺失→unknown、解析失败/非生产/未绑定/有项未过→fail、全满足→pass）。当前无运行期记录，如实 unknown 并阻止生产就绪。

> 本轮复核：评估器不得从产品体验任务全勾推导限范围试用，也不得把生成的 JSON 快照从脏工作树候选判定中豁免。`evidence.json` 绑定 `5a1fefa`、HEAD `1275fb3` 均为历史复核值，需以当前快照为准。未取得当前候选的重生成门禁收据、独立用户验收、部署方签字或第三方报告，不勾选对应 Done 项。

## 5. 实现确定性范围与阶段判定

- [x] **5.1 编码本地演示准入规则**｜依赖：2.3、3.2｜验证：核心门禁、CLI/Web/WASM 复现证据全新鲜通过与单项缺失/过期场景测试｜风险：本地演示被误解为生产能力。以核心判定、封签/审计链、本地 CLI 与静态 Web/WASM 可复现证据为条件。Done：仅核心本地路径通过时输出 `本地演示可用`，并明确不推出生产就绪。已抽 `compute_local_demo` 并加样例：核心门禁全通过→pass；单一门禁缺→fail；绑定过期→stale；evidence fail→fail；证据未核实→unknown。
- [x] **5.2 编码限范围试用准入规则**｜依赖：5.1、2.2｜验证：产品体验清单 P0 未完成、隐私/反馈/降级证据缺失时不得升级；闭环通过时输出限范围试用｜风险：熟悉项目的开发者可运行被误报为新人用户闭环。核对 product_experience P0 体验、隐私、反馈路径及 WASM/服务失败降级态证据。Done：满足条件才输出 `限范围用户试用`，报告明确用户/数据/环境边界。已抽 `compute_limited_trial_ready` 并加样例：体验清单全勾且试用证据全通过→true；体验差 1 项/缺隐私反馈验收/本地未就绪/空清单→false（不升级）。
- [x] **5.3 编码生产发布复核与 released 硬门槛**｜依赖：5.1、5.2、3.3、4.2、4.4｜验证：分别注入生产工程缺项、外部责任待闭合、发布材料不一致和全部门槛通过样例｜风险：清单全勾或 evidence 全绿单独触发 released。生产工程证据齐备但外部责任未闭合时输出 `生产发布复核中`；released 必须要求发布清单出口、CI/分支保护、版本/CHANGELOG/产物摘要/manifest/provenance、部署方签字或明确移交及第三方责任条件全部显式通过。Done：任一硬门槛缺失、unknown、stale 或 fail 均不能 released。已抽 `compute_production_project_ready`/`compute_external_ready` 并加样例：缺运行期/发布清单未全勾/CI 未绿/产物摘要不符/外部签字缺其一 均 false；全部满足才 true。
- [x] **5.4 形成 P0/P1/P2 风险与可核实关闭条件**｜依赖：3.2、4.2、4.3、4.4｜验证：覆盖 Allow 泄漏、跨租户越权、审计不可复核、CI 绕过、指纹错配、回滚失败等注入样例｜风险：高影响问题被普通警告淹没。为每项风险生成唯一 ID、等级、影响范围、触发证据、责任方和可核实关闭条件。Done：规格列出的重大问题均为 P0 阻断并强制阻止 released，unknown 风险不被消隐。已新增 `BUSINESS_RISK_DEFS` 覆盖 Allow 泄漏/跨租户越权/审计不可复核/指纹错配/CI 绕过/回滚失败六类，各项含唯一 ID、等级、影响范围、责任方、触发 gate、关闭条件与证据引用；`business_risks` 按真实 gate/ci/runtime 状态登记（非 pass 即触发，unknown 也登记、不消隐）；注入样例测试 `business_risks_cover_injection_samples` 逐类验证触发与字段完整。P0 风险同时经 `decide_status` 强制阻止 released。

## 6. 新增评估命令与版本化快照输出

- [x] **6.1 新增 `release-assess` CLI 参数与输入校验**｜依赖：2.3、3.3、4.1、4.3｜验证：运行 `cargo run -p factseal-xtask -- release-assess` 的参数边界用例｜风险：非法范围或路径导致意外评估范围。新增 `factseal-xtask release-assess [--scope local-demo|limited-trial|production] [--json <path>] [--offline]`，省略 scope 时只输出全阶段概览。Done：无效枚举/参数得到参数错误；offline 的远端检查明确 unknown；命令不修改源清单及材料。
- [x] **6.2 输出人读摘要与可定位判据**｜依赖：5.4、6.1｜验证：摘要逐项可回溯到快照检查 ID、证据定位或缺证原因｜风险：只显示最终状态而无法复核阻断依据。输出范围、任务统计、发布就绪判据、阶段、风险、责任方及关闭条件。Done：每项结论均展示证据入口或明确 unknown/stale/fail 原因。
- [x] **6.3 原子写入版本化 JSON 评估快照**｜依赖：5.4、6.1｜验证：schema 字段检查、目标越界、写入失败及既有文件保护场景｜风险：部分写入覆盖最后一份有效快照，或敏感 token 泄露。输出 `schema_version`、`assessment_rule_version`、生成时间、仓库绑定、两份任务进度、checks、risks 和状态；临时文件后原子替换，路径限制在仓库允许位置。Done：失败不覆盖旧快照；未知枚举受阻；快照/日志不含 token。
- [x] **6.4 固定命令退出码和兼容输出文档**｜依赖：6.1、6.2、6.3｜验证：成功受阻、参数错误、I/O 错误及评估通过的退出码对照表｜风险：CI/调用方无法区分评估已完成但受阻与命令故障。记录退出码语义，并说明旧 `progress` 字段和新权威阶段字段的关系。Done：每种结果有稳定、可复核的退出码与命令文档说明。

## 7. 静态看板接入评估快照

- [x] **7.1 保持 `web/progress.json` 旧进度展示并增加独立双清单数据**｜依赖：2.2、1.2｜验证：旧看板字段仍可读取，两份清单分别展示且缺失状态可见｜风险：字段兼容破坏现有页面或产生合并进度误读。扩展 `progress` 输出，让 compliance_gate/product_experience 分别可见，保留旧消费者字段。Done：页面不把两清单合成一个百分比；任务分栏与发布就绪分栏有清晰标签。
- [x] **7.2 看板消费版本化评估状态且不自行推断 released**｜依赖：6.3、7.1｜验证：加载不同 schema 状态、快照缺失/过期和 unknown 项场景｜风险：静态页面根据部分字段自行升级阶段。按 schema 读取评估阶段、更新时间和风险摘要；快照缺失或不支持版本时显示未核实。Done：页面展示权威快照状态与证据时间，不从 checkbox 百分比自行推导阶段。

## 8. 全链路验证与评审收尾

- [x] **8.1 验证双清单进度唯一事实源与确定性**｜依赖：2.1、2.2、7.1｜验证：同一清单重复统计一致；只改变一项 checkbox 后仅相应计数变化｜风险：计数规则与 Markdown 实际格式漂移。验证每个子任务 checkbox 驱动 done/total/pct，并分别聚合阶段。Done：无手工维护百分比或硬编码基线计数，结果可重复。经验来源：`2026-12-20-progress-metric-single-source-of-truth`。已对两份实际清单（compliance_gate、product_experience）做回归验证：重复统计一致（确定性）；翻转一项已勾选 checkbox 后仅 done 减一、total 不变、另一份清单计数不受影响（变更隔离）；分组聚合 done/total 不超过总计数。断言只表达关系、不硬编码任何基线计数。
- [x] **8.2 验证阶段状态矩阵和所有 fail-closed 场景**｜依赖：5.1–5.4、6.1｜验证：覆盖未就绪、本地演示可用、限范围用户试用、生产发布复核中、released 五种状态及每个 P0 阻断样例｜风险：状态跃迁条件遗漏导致越级发布。Done：每个阶段均有正向和负向用例；unknown/stale/重大风险不会被当作 pass。当前阶段判定已把 P0 gate 限定在生产复核/发布分支：本地演示与限范围试用按各自证据独立判定，不被 CI、部署签字、第三方测评、生产运行期等生产外部材料拖累；回归测试确认生产 P0 为 fail/unknown/stale 时不得进入生产复核或发布，只停在限范围试用。已补 `p0_hard_gate_matrix_blocks_release_and_review` 矩阵：五态正向（status_matrix）之外，逐项验证发布清单/CI/产物/changelog/运行期/部署签字/第三方/production P0 任一缺失均不 released（工程项缺失停在限范围试用、外部项缺失停在生产复核）；unknown/stale 不当 pass 由 `classify_*`/`all_pass` 测试覆盖。业务级故障（Allow 泄漏/跨租户/审计链等）由 local-demo 汇总的 evidence gates（guard-e2e/golden 等）负责，其 fail 会使 local-demo gate 失败从而不升级，故未在本评估工具重复注入。
- [x] **8.3 验证外部核验、离线行为及敏感信息处理**｜依赖：4.1–4.3、6.3｜验证：API 不可达/权限不足、材料未提供、日志和快照扫描｜风险：网络问题被吞掉或凭据进入工件。Done：外部未核实显式呈现，token 不写入文件/输出，部署方/第三方材料不被工具修改。三种参数错误自检（`--scope invalid`、`--scope` 缺值、仓库外 `--json /tmp/factseal-outside.json`）均按预期退出码 `2`，snapshot assertion 检查通过。已新增 `contains_secret` 快照密钥扫描：写入前 fail-closed，检出 ghp_/AKIA/Bearer/私钥等模式即拒绝写入，并加样例测试（命中 token/私钥/Bearer、放行干净快照）；外部材料由 read_external_material/read_runtime_evidence 只读读取、不改写；离线已验证 CI/分支保护为 unknown（真实在线失败/权限场景依赖失败环境，保留为 unknown 而非 pass）。三点 Done 达成。
- [x] **8.4 验证既有 xtask 与看板回归并记录结果**｜依赖：6.4、7.2、8.1–8.3｜验证：`cargo test -p factseal-xtask`、`cargo build -p factseal-xtask`、`cargo run -p factseal-xtask -- progress` 及看板消费验证｜风险：新增解析和命令影响既有门禁或 progress 产物。Done：既有命令行为兼容、测试构建通过、五阶段判定与进度输出证据归档；任何失败均记录阻断和后续责任，不标记任务完成。本轮重跑 `cargo fmt --all -- --check`、`cargo test -p factseal-xtask`（20 项通过）、`cargo build -p factseal-xtask`、`progress`，均通过；看板前端门禁 `node web/pure_shell_check.mjs` ok、`node --test web/web.test.mjs` 4/4 通过；数据契约校验 CONTRACT_OK（`progress.json` 含 readiness/task_lists，`release-assessment.json` 含 status/13 checks/7 risks/snapshot_consistent）；浏览器打开 `progress.html` 验收正常，展示「未就绪」及 P0 阻断明细（deployer/third/runtime=unknown）。五阶段判定由 status_matrix 与 p0_hard_gate_matrix 测试归档。本轮无失败项。
