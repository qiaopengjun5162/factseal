# 鉴真·合规闸门——生产发布与用户使用就绪评估实现方案

> 对应需求：`.codeartsdoer/specs/release_readiness/spec.md`（2026-12-20 基准）。
> 文档性质：技术设计（How）；规定评估组件边界、数据契约和判定编排，不实现功能、不生成任务清单。
> 设计状态：v1，待用户评审。
> 经验依据：采用 `2026-12-20-progress-metric-single-source-of-truth` 的任务勾选唯一事实源/自动统计原则；采用 `2026-12-20-ci-gate-why-red-still-merges` 的 CI/分支保护 API 核验原则。仅将其用于评估设计，不据此声称当前门禁已强制。

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 按任务清单勾选状态汇总阶段进度 | `xtask progress` 统计 `compliance_gate/tasks.md` 的 done/total/pct，并输出分组 | `crates/xtask/src/main.rs:1624-1673` | 75% |
| 任务与发布清单双口径数据输出 | 汇总任务及 `RELEASE_READINESS.md` 勾选项，写入 `web/progress.json` | `crates/xtask/src/main.rs:1674-1761` | 75% |
| 发布清单作为独立发布出口 | 清单明确任务完成度不等于生产/发布就绪，记录未完成项 | `docs/RELEASE_READINESS.md:1-27` | 75% |
| 部署方责任与签字边界 | 仓库负责应用层，部署方负责主机、网络、凭据、日志、备份等，签字后方可移交 | `docs/DEPLOYER_HARDENING.md:1-16,98-99` | 100% |
| 部署形态区分 | 本地演示、单机服务、生产服务分别描述及相应拓扑 | `docs/DEPLOY_SPEC.md:6-32` | 100% |
| 版本发布约束 | SemVer、CHANGELOG、主分支 CI 和发布清单约束 | `docs/VERSIONING.md:1-7` | 75% |
| 门禁执行/门禁定义的仓库内基座 | `gates.toml` 由 xtask driver 执行并要求冻结指纹 | `crates/xtask/src/main.rs:673-842`；`gates.lock` | 75% |
| 产品体验任务的勾选事实源 | 产品体验任务采用阶段、任务组、子任务结构，并明确当前 progress 尚未解析该清单 | `.codeartsdoer/specs/product_experience/tasks.md:19-24` | 50% |

匹配度按“需求所需的数据或判据已存在且能否完整支撑目标输出”判定。现存进度工具能生成两个汇总口径，但任务来源固定为 compliance_gate，不能直接代表产品体验进度；`released` 目前按发布清单全勾推导，未充分编码 CI 强制性、版本材料一致性、外部签字与第三方测评等全部条件。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| 两份任务清单分别统计 | `xtask progress` 只解析 `.codeartsdoer/specs/compliance_gate/tasks.md`；产品体验清单结构同构但未纳入 | 输入缺 `product_experience/tasks.md`，输出没有该清单独立 done/total/pct；兼容性需保留现有 progress 消费方字段 | 将进度汇总抽象为明确配置的清单集合，每份清单分别产生 `TaskProgress`；保持旧 `tasks` 字段兼容并增加来源标识，拒绝缺失/解析异常时静默输出 0 |
| 发布就绪度与任务进度隔离 | `progress` 输出 release 清单勾选百分比，并以全勾作为 `released` | 进度百分比是描述性指标，不足以判定阶段；全勾不能证明 required checks、产物指纹或第三方状态真实 | 保留发布清单计数作为独立描述值，`released` 改由硬门槛判定器得出；任何必需证据缺失或 stale 均不得通过 |
| 本地演示、试用、生产复核、released 分级 | 现有部署文档列部署形态，体验文档有试用能力，但没有统一分级引擎 | 输入项分散，输出阶段和限制/阻断原因缺少结构化契约 | 新增阶段判定服务，将范围、准入项、风险与证据绑定，阶段只升至证据支持的最高级别 |
| 证据新鲜度与绑定一致性 | xtask 有 evidence receipt、provenance、manifest 等检查工具 | 现有能力面向各自工件，不形成单一评估快照；不能将某个 pass 泛化成整体发布通过 | 只读复用现有校验结果；快照显式绑定 HEAD/工作树状态、产物摘要、工具/策略版本与采集时间；不复制实现另一套校验器 |
| CI/分支保护真实性 | 仓库有 CI workflow 和门禁定义 | workflow 文件存在不等于 GitHub required checks 生效；外部状态在离线/权限不足时不可证实 | 通过只读 GitHub API/`gh` 采集真实 run/job、required status checks、strict/enforce_admins 等；不可访问标为 `unknown`/未核实，不按通过处理 |
| 外部责任项、风险关闭条件 | 发布清单与部署加固单有人读记录 | 缺少统一风险 ID、责任方、影响范围、证据引用和可验证关闭条件的数据模型 | 建立评估快照风险条目；部署方签字和第三方报告作为外部证据引用，工具不代签、不伪造通过 |

### 1.1.3 需要新增的功能或接口

#### A. 评估编排与阶段判定

- **输入**：评估范围、仓库状态、清单统计、证据/CI/部署/测评观察值。
- **输出**：受限枚举的阶段、各范围状态、触发判据、阻断项及证据引用。
- **核心逻辑**：按保守顺序校验证据有效性与硬门槛，再判定各使用范围；禁止从低范围通过推导高范围就绪。
- **依赖**：进度读取器、证据适配器、Git/CI 只读适配器、部署和第三方证据登记。

#### B. 多清单进度读取器

- **输入**：仓库根目录下受配置允许的 `tasks.md` 路径集合。
- **输出**：每份清单及各 `##` 阶段的 `done/total/pct`，附路径、解析状态和快照绑定。
- **核心逻辑**：只把规范子任务勾选状态计入任务完成度；任何解析不确定、文件缺失或没有可统计条目均显式报告，不按 100% 或“0 项已完成”误导。
- **依赖**：`factseal-xtask` 现有 `progress` 命令与看板消费契约。

#### C. 证据及外部状态适配器

- **输入**：本地证据文件、git 状态、CI API 查询结果、部署验收材料和第三方报告引用。
- **输出**：统一的 `EvidenceRef` 与 `CheckResult`（pass/fail/unknown/stale），含来源、绑定、采集时间和责任方。
- **核心逻辑**：只读采集并复用现有门禁/校验结果；无法取证、身份权限不足、结果过期均不等于 pass。
- **依赖**：`evidence.json`、`deploy/manifest.local.json`、`proofs/provenance.json`、`docs/RELEASE_READINESS.md`、GitHub API；部署方签字及测评方材料仍由人提供。

#### D. 快照输出与呈现

- **输入**：一次评估的规范化结果。
- **输出**：版本化机读快照及人读摘要；可供 CLI/看板消费。
- **核心逻辑**：固定字段类型，保留历史快照而不覆盖来源证据；报告任务进度与发布就绪判定，不合成单一百分比。
- **依赖**：现有 `web/progress.json` 与静态看板；兼容升级时保留旧字段或明确 schema version。

## 1.2 存量功能详细分析

### 1.2.1 `factseal-xtask progress`：复用入口，扩展清单输入与判定语义

- **接口契约**：当前无显式参数契约（`progress_cmd(_sub)` 忽略参数），读取固定路径，写 `web/progress.json` 并输出摘要；文件读取失败使用空字符串继续，存在“缺源被统计为零”的风险。
- **业务规则**：按 `##` 聚合子任务状态；另外统计 `docs/RELEASE_READINESS.md` 勾选项。当前 `released` 等于 release 清单条目全部勾选。
- **扩展点**：`factseal-xtask` 子命令和 JSON 输出为最小侵入扩展点；应复用现有 Rust 工具链，不另起 Python 进度脚本。
- **约束**：看板及其他消费者可能依赖当前 JSON 字段；更改应采用版本字段/向后兼容策略。进度读取只表示清单事实，不验证实际 Done 证据是否真实。

### 1.2.2 发布清单与部署资料：事实源和责任边界

- `docs/RELEASE_READINESS.md` 是仓库维护的发布清单；两项外部阻断仍明示为部署方加固签字和等保复测（文件第 25、27 行）。它的勾选可用于清单状态，但不得覆盖 CI、版本一致性或外部证据检查。
- `docs/DEPLOYER_HARDENING.md` 明确部署方签字不由仓库代勾，第三方等保测评是独立流程；评估仅登记证据引用、责任方和结论。
- `docs/DEPLOY_SPEC.md` 提供本地演示、单机、生产三种拓扑与生产安全配置约束。其环境声明不能替代目标环境实测记录。

### 1.2.3 CI、门禁与证据工件

- `gates.toml`、`gates.lock` 和 `xtask gates` 支持仓库内门禁驱动及其定义完整性；其通过只证明本地/CI 执行结果，不单独证明 GitHub 分支保护设置生效。
- `evidence.json` 中门禁状态是评估输入之一。设计必须额外校验 stale、commit/产物绑定和生成来源，不能因 `required_all_pass=true` 直接输出 released。
- CI job 名须以实际 API 返回的 workflow run/job 为准。分支保护数据无法核验时保持 unknown，贯彻经验条目 `2026-12-20-ci-gate-why-red-still-merges` 的“先核真实状态”原则。

### 1.2.4 进度与体验资料

产品体验清单（`tasks.md`）已有一致的子任务格式，规格明确当前为 16/33 完成；现有 `xtask progress` 未读取它。新增统计需保持这份清单独立，不能把两个清单未经定义地加总成一个百分比。已完成/未完成数据均在运行时重新读取，规格所载快照只作为基准提示，不作为当前事实。

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

评估器以本地只读采集为主。GitHub API 仅用于核对 CI 与分支保护；部署验收和第三方测评通过人工登记的可定位材料进入评估，不调用外部系统替其作结论。频率为按需执行，一次评估内每类数据采集一次并绑定同一快照。

```plantuml
@startuml
actor "项目负责人" as Owner
actor "开发/验证人员" as Dev
actor "部署方/安全复核人" as Reviewer
component "factseal-xtask release-assess" as Assess
component "仓库清单/证据读取接口" as Local
cloud "GitHub REST API (只读)" as GH
database "评估快照 JSON" as Snapshot
component "静态进度看板" as Board
Owner --> Assess : 选择范围/请求评估（按需）
Dev --> Assess : 提供仓库及证据状态（按需）
Reviewer --> Assess : 登记签字/测评材料引用（按需）
Assess --> Local : 读取任务、版本、清单、工件（每次评估）
Assess --> GH : 查询 runs/jobs/branch protection（每次评估；可选）
GH --> Assess : API 状态或不可核验结果
Assess --> Snapshot : 写出带 schema 与绑定信息的快照
Board --> Snapshot : 静态读取（页面加载/刷新）
Assess --> Owner : 阶段、阻断和风险摘要
@enduml
```

### 2.1.2 服务/组件总体架构

架构选择是扩展 Rust `factseal-xtask`，而不是新增常驻服务：当前进度计算已在 xtask，评估属于仓库工具，按需运行且无需新增部署面；静态看板继续读取生成物。只读 API 适配器隔离外部查询失败，域判定不依赖网络可用性来“猜通过”。

```plantuml
@startuml
skinparam componentStyle rectangle
package "factseal-xtask" {
  [ProgressReader] as PR
  [EvidenceCollector] as EC
  [GitHubStatusAdapter] as GH
  [ReleaseReadinessEvaluator] as RE
  [SnapshotWriter] as SW
  [TextReportRenderer] as TR
}
component "tasks.md / RELEASE_READINESS.md" as Files
component "evidence / manifest / provenance" as Artifacts
component "Git / GitHub API" as Remote
component "web/progress.json 或版本化评估快照" as Output
component "web/progress.html" as UI
Files --> PR : 本地读取（每次评估）
Artifacts --> EC : 本地只读（每次评估）
Remote --> GH : CI/保护查询（每次评估）
PR --> RE : TaskProgress（一次）
EC --> RE : CheckResult（一次）
GH --> RE : RemoteCheck（一次）
RE --> SW : AssessmentSnapshot（一次）
RE --> TR : 人读摘要（一次）
SW --> Output : 原子写入
Output --> UI : 静态读取
@enduml
```

组件职责：`ProgressReader` 仅解析清单；`EvidenceCollector` 校验现有工件绑定并整理引用；`GitHubStatusAdapter` 对外部状态做只读查询；`ReleaseReadinessEvaluator` 实现确定性阶段规则；`SnapshotWriter` 输出版本化快照；`TextReportRenderer` 输出带范围和未知状态的人读报告。组件间以 Rust 结构体/枚举传值，禁止弱类型字符串 Map 作为公共契约。

配置策略：清单路径采用仓库内固定、显式登记的路径，不允许扫描任意 Markdown；GitHub 仓库/分支来自 git remote 与指定基线，无法唯一识别时要求显式参数或记为 unknown；超时、权限不足、API 不可用均 fail-closed（对发布判据而言即不通过/未核实）。不得把 token 写入快照或日志。

### 2.1.3 实现设计文档

#### 评估流程与状态决策

```plantuml
@startuml
start
:读取 HEAD、工作树、版本与清单;
:分别统计各任务清单;
:读取证据并校验提交/产物/策略绑定;
if (有必需输入缺失或解析不确定?) then (是)
  :记录 unknown/stale 与证据缺口;
else (否)
  :查询 CI run/job 与分支保护真实性;
endif
:核对发布清单、部署签字、测评和发布材料;
:形成 P0/P1/P2 风险及责任方;
if (核心本地演示证据通过?) then (是)
  :候选状态 = 本地演示可用;
  if (P0 用户体验/隐私/反馈闭环通过?) then (是)
    :候选状态 = 限范围用户试用;
  endif
  if (生产工程证据齐备且仅外部责任项未闭合?) then (是)
    :候选状态 = 生产发布复核中;
  endif
  if (所有发布出口硬门槛与签字/移交证据通过?) then (是)
    :候选状态 = released;
  endif
else (否)
  :候选状态 = 未就绪;
endif
:保存快照与可定位证据引用;
stop
@enduml
```

规则执行顺序为“证据有效性 → 本地能力 → 用户试用闭环 → 生产准入 → released 出口”。每个阶段是独立条件集，不用分数加权。P0 重大问题（Allow 泄漏、越租户、审计不可复核、指纹不一致、门禁可绕过、回滚失败）一经证据触发，设为发布阻断；CI/API 未核实视为未关闭，不能当作无风险。

异常策略：缺文件、JSON/Markdown 形状异常、外部 API 失败、身份权限不足、绑定不一致、证据过期均返回结构化 `unknown`/`stale`/`fail`，附来源和原因；禁止降级到默认 pass。生成中断时保留上一份快照但标明其旧生成时间，不覆盖为“当前通过”。

#### 事务与一致性边界

一次评估采用“采集开始时 git 指纹 + 采集结束时再核 HEAD/工作树”的快照边界；采集期间代码或关键工件改变则标记快照不一致，不输出 released。写入文件采用临时文件后原子替换；旧快照不作为新版本证据。评估不修改任务勾选、发布清单、部署材料或 CI 配置。

## 2.2 接口设计

### 2.2.1 总体设计

接口按命令入口、内部强类型领域契约、机读输出三类划分。当前命令行工具没有稳定的评估专用接口，新增独立子命令/选项而不改变现有 `progress` 调用语义；`progress` 输出逐步兼容扩充。机读 JSON 使用 `schema_version`，同一主版本只允许向后兼容新增字段；破坏性字段语义变化升主版本并同步静态看板。

| 接口 | 分类 | 调用关系 | 稳定性 |
|---|---|---|---|
| `factseal-xtask progress` | 现有进度命令扩展 | 清单读取 → 双口径进度输出 | 稳定（兼容扩展） |
| `factseal-xtask release-assess` | 新增评估命令 | 采集器 → 判定器 → 快照与摘要 | 实验（首版评审后定版） |
| `ProgressReader::read(config) -> Result<Vec<TaskProgress>, AssessmentInputError>` | 内部领域接口 | 清单读取器 → 评估器 | 实验 |
| `EvidenceCollector::collect(context) -> EvidenceBundle` | 内部领域接口 | 工件/远端适配器 → 评估器 | 实验 |
| `ReleaseReadinessEvaluator::evaluate(input) -> AssessmentSnapshot` | 核心判定接口 | 汇总输入 → 确定性阶段和风险 | 稳定（规则版本化） |
| `SnapshotWriter::write(snapshot, destination) -> Result<(), OutputError>` | 输出接口 | 评估结果 → JSON 文件 | 稳定（schema 版本化） |

### 2.2.2 接口清单

#### `release-assess` 命令

**接口签名**：命令行入口 `factseal-xtask release-assess [--scope <scope>] [--json <path>] [--offline]`；`scope` 为显式枚举 `local-demo | limited-trial | production`，省略时只生成全阶段概览，不自动把用户的意图当准入范围。

- **业务说明**：采集当前仓库证据，生成阶段、风险和证据链摘要；`--offline` 禁止远程查询并将 CI/分支保护标为 unknown。
- **前置条件**：在仓库根运行；git 状态可读。范围参数必须属于枚举值。
- **后置条件**：成功时输出带 `schema_version`、评估时间、HEAD/工作树状态、清单进度和各判据的快照；不修改源清单和证据。
- **异常映射**：输入无效→命令参数错误；仓库/输出不可读写→I/O 错误；证据 stale/门禁失败→评估完成但发布状态受阻，进程返回非零（具体退出码在实现时固定并文档化）；远端不可访问→unknown 并非通过。
- **调用示例**：`cargo run -p factseal-xtask -- release-assess --scope production --json web/release-assessment.json`。

#### `ReleaseReadinessEvaluator::evaluate`

**接口签名**：`evaluate(input: AssessmentInput) -> AssessmentSnapshot`。

- **业务说明**：纯确定性业务判定，不执行 shell、网络或文件 I/O；将每个检查结果映射到状态与阻断/风险。
- **前置条件**：输入已携带来源和采集状态；所有必需检查必须区分 pass/fail/unknown/stale。
- **后置条件**：每个阶段结论均能回溯到至少一个 `EvidenceRef` 或明确的缺证说明；最高状态不会超过证据支持范围。
- **异常映射**：不完整输入不抛出“默认成功”；输出受阻快照并列出 `AssessmentInputError` 对应的字段缺失或解析原因。
- **调用示例**：由 `release-assess` 命令调用，调用者构造强类型 `AssessmentInput`；不提供字符串键值袋接口。

#### `SnapshotWriter::write`

**接口签名**：`write(snapshot: &AssessmentSnapshot, destination: &Path) -> Result<(), OutputError>`。

- **业务说明**：序列化并原子发布单次评估快照，供看板与审阅者读取。
- **前置条件**：快照通过 schema 内部校验，目标路径位于配置的仓库内输出位置。
- **后置条件**：目标文件完整替换；不完整写入不得覆盖上一份快照。
- **异常映射**：序列化失败→`OutputError::Serialize`；目录/临时文件/替换失败→`OutputError::Io`；目标路径越界→`OutputError::InvalidDestination`。
- **调用示例**：由 `release-assess` 命令将结果写入指定 JSON 路径；页面只读该 JSON，不自行推断 released。

## 2.3 数据模型

### 2.3.1 设计目标

数据模型要覆盖多清单进度、范围化状态、证据新鲜度、风险责任和外部签字/测评，同时能明确区分“未通过”与“尚不可核实”。采集成本按需评估，任务清单按行扫描、证据按清单读取；不引入数据库或常驻服务。存量 `web/progress.json` 继续服务既有总进度展示；新版评估快照可独立保存，避免把新增风险和发布状态塞入不兼容的旧字段。

兼容策略：输出明确 `schema_version` 与 `assessment_rule_version`；未知字段可忽略，未知枚举值必须显示为不支持/不确定并阻止高阶段判定。评估快照不取代源清单、证据收据、CI 记录、签字单或测评报告。

### 2.3.2 模型实现

核心对象包括 `AssessmentInput`、`AssessmentSnapshot`、`TaskProgress`、`ReleaseCheck`、`EvidenceRef`、`RiskRecord`。生命周期为一次运行创建输入、计算快照、不可变保存；下一次评估创建新快照并保留前次快照以供审计。持久化为版本化 JSON 文件，不改现有业务数据库。

```plantuml
@startuml
class AssessmentInput {
  scope: AssessmentScope
  repository: RepositoryState
  task_progress: List<TaskProgress>
  checks: List<ReleaseCheck>
  risks: List<RiskRecord>
}
class AssessmentSnapshot {
  status: ReadinessStatus
  tasks: List<TaskProgress>
  checks: List<ReleaseCheck>
  risks: List<RiskRecord>
  generated_at: Timestamp
  source_commit: CommitFingerprint
}
class TaskProgress {
  source_path: RelativePath
  done: Count
  total: Count
  pct: Percentage
  groups: List<TaskGroupProgress>
}
class ReleaseCheck {
  check_id: CheckId
  result: CheckResult
  evidence: List<EvidenceRef>
  owner: Responsibility
}
class EvidenceRef {
  source: EvidenceSource
  locator: String
  captured_at: Timestamp
  binding: EvidenceBinding
}
class RiskRecord {
  risk_id: RiskId
  level: RiskLevel
  impact_scope: List<AssessmentScope>
  close_condition: String
  owner: Responsibility
  evidence: List<EvidenceRef>
}
AssessmentInput "1" *-- "1..*" TaskProgress
AssessmentInput "1" *-- "0..*" ReleaseCheck
AssessmentSnapshot "1" *-- "1..*" TaskProgress
AssessmentSnapshot "1" *-- "1..*" ReleaseCheck
AssessmentSnapshot "1" *-- "0..*" RiskRecord
ReleaseCheck "1" o-- "0..*" EvidenceRef
RiskRecord "1" o-- "0..*" EvidenceRef
@enduml
```

`AssessmentScope` 限定为本地演示、限范围试用、生产；`ReadinessStatus` 采用规格枚举（本地演示可用、限范围用户试用、生产发布复核中、released、未就绪）。`CheckResult` 为 pass/fail/unknown/stale；`RiskLevel` 为 P0 阻断/P1 高/P2 中/观察项；`Responsibility` 为项目方/部署方/第三方/联合责任。`EvidenceBinding` 至少包含适用提交或版本指纹；外部材料还需含来源定位和采集时间。风险关闭条件是可核实判据，不能只写自由文本的“后续处理”。

## 2.4 判据映射与当前基线处理

| 规格判据 | 设计输入 | 判定策略 |
|---|---|---|
| 本地演示 | CLI、静态 Web/WASM、核心门禁及三端复现证据 | 必需项全 pass 且新鲜才给本地演示可用；缺失/过期则未就绪或受阻 |
| 限范围试用 | 本地能力 + P0 体验闭环、隐私、反馈及降级态 | 不以熟悉项目者能运行替代新用户验收；清单和验收证据均纳入 |
| 生产发布复核 | 服务端、持久化、身份、多租户、部署/运维、主分支 CI、发布材料 | 项目侧证据齐备但外部责任项未闭合时输出生产发布复核中；缺少工程硬门槛时未就绪 |
| released | 发布清单、CI/分支保护、版本/CHANGELOG/产物指纹、部署签字或明确移交、测评责任闭合 | 所有硬门槛显式 pass；任务百分比和 evidence 全绿都不能单独触发 |
| 重大问题 | 安全、隔离、审计、门禁、产物与回滚证据 | P0 风险优先，强制阻止 released；影响范围及责任方必须可追溯 |

规格快照中的 `compliance_gate` 156/156、`product_experience` 16/33、发布清单两项未完成及十类 evidence pass，均作为评估前需重新读取的待核对基线，而非硬编码常量。现存 `progress` 对发布清单的全勾推导必须从最终 released 语义中剥离；推荐保留它作为兼容展示字段，并由新版评估结果提供权威阶段字段。

## 2.5 设计决策与经验来源

1. **进度不手工维护**：经验 `2026-12-20-progress-metric-single-source-of-truth` 指引以每条任务的 `[x]/[ ]` 为唯一事实源，由工具机械统计 `done/total/pct`。因此两份 tasks 分别统计，任何阶段或清单不共用一个合并完成百分比。
2. **CI 证据查真实状态**：经验 `2026-12-20-ci-gate-why-red-still-merges` 指引核对真实 run、required status checks 和管理员强制，而非仅看 workflow 文件。设计将 API 不可达/权限不足定义为 unknown，并保持发布阻断。
3. **不扩展为在线服务**：本需求是仓库级发布审查，已有 xtask、静态看板和文件证据体系；按需 CLI 评估最小化部署面，且不新增敏感状态汇聚后端。
4. **尊重外部责任边界**：部署方加固与第三方测评由对应责任方提供证据；本项目工具仅检查材料存在性、绑定和结论，不代替签署或测评。
