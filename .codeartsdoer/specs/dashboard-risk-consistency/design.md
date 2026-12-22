# 一、需求与存量功能关系分析

> 本章明确「发布看板风险区块与 released 一致」这一需求与既有代码的关系，作为增量设计的基础。所有代码位置均引用当前仓库（`main@9481bec`）实际行号。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---------|---------|---------|--------|
| 判据机读结果产出（pass/fail/unknown/stale） | `ResultState` 枚举与 `as_str()` 序列化，供 `checks[].result` 消费 | `crates/xtask/src/release_assess.rs:12-18`、`:316-325` | 100% |
| 发布口径（released）派生 | `decide_status()` 门槛组合 + `readiness_status()` 中文映射 | `release_assess.rs:49-68`、`:29-37` | 100% |
| released 镜像到进度文件 | `progress` 命令读取评估快照 `status`，派生 `released` 与 `readiness.{status,schema_version}` | `crates/xtask/src/main.rs:1744-1781` | 100% |
| 风险条目基础字段 | `risks` 构造（`risk_id`/`level`/`impact_scope`/`owner`/`close_condition`/`evidence`）与 `BUSINESS_RISK_DEFS` 表驱动定义 | `release_assess.rs:1177-1231`、`:366-432` | 100% |
| 按判据状态决定风险是否登记的先例 | `business_risks()` 以 gate 状态过滤（pass→不登记，非 pass→登记）| `release_assess.rs:434-455` | 75%（结构可用，但无 `status` 字段） |
| 看板读取两个数据源 + HTML 转义 + 徽标样式 | `esc()`、`load()`/`loadAssessment()`、`.badge/.rk` CSS | `web/progress.html:69`、`:70-142`、`:30-38` | 100% |
| 评估快照自洽判定 | `consistent` 计算 + `snapshot_consistent` 字段 | `release_assess.rs:1238-1240`、`:1332` | 100%（此为「快照输入稳定」，非「风险×released」不变量） |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---------|---------|---------|---------|
| CI/DEPLOY/AUDIT 三条 P0 风险随判据变化 | `RR-P0-CI-001`/`RR-P0-DEPLOY-001`/`RR-P0-AUDIT-001` 当前**无条件 push**，恒以「P0 阻断」语义出现 | 缺 `status`/`status_reason`，不绑定对应 check，pass 时仍呈现为阻断 | 保留条目，按 `ci-branch-protection`/`deployer-signoff`/`third-party-assessment` 结果计算 `status`（closed / pending_external / open） |
| TRIAL-CLOSURE 真开放语义 + 影响范围诚实标注 | `RR-P0-TRIAL-CLOSURE-001` 仅在 `trial_evidence_state != pass` 时 push，`impact_scope=["个人试用"]` | 缺 `status`，无论何种状态均无「非生产/不阻断」机读表达 | 条目补充 `status`（open/closed）、`status_reason`，`external_dependency=false` |
| business 六类风险状态表达 | `business_risks()` 仅在 gate 非 pass 时登记 | 无 `status`/`status_reason` | 在现有登记分支内补 `status="open"`、`status_reason`、`external_dependency=false`；保持「pass→不登记」既有条目集合不变 |
| 条件/环境型风险状态表达 | `RR-P0-BIND-001`/`RR-P0-WORKTREE-001`/`RR-P0-LOCAL-DEMO-001`/`RR-P1-RELEASE-AUTOMATION-001` 条件 push | 无 `status` | 登记时补 `status="open"`、`status_reason` |
| 看板风险区块分组渲染 | `loadAssessment()` 线性遍历 `risks`，仅显示 `risk_id/level/owner/close_condition` | 无状态徽标、无分组排序、无影响范围、标题静态「P0 阻断须解除才可发布」 | 按 `status` 分组（open 置顶）、状态徽标+影响范围+外部依赖标注、动态自洽标题、fail-closed 降级 |
| 快照结构版本升级兼容 | `SCHEMA_VERSION="1"`（`release_assess.rs:9`），经 `main.rs` 透传到 `progress.json.readiness.schema_version`，被 `progress.html:77` 的 `readinessSupported = schema_version==="1"` 消费 | 若升级版本而不改前端判断，会导致看板把 released 误显示为「未核实」 | 升至 `"2"` 的同时，`progress.html` 的版本判断改为兼容 `"1"/"2"`（连锁点，见 §2.6） |

### 1.1.3 需要新增的功能或接口

**A. 评估器（数据结构/契约）**
- 风险状态枚举集中定义：`RiskStatus ∈ {Open, Closed, PendingExternal}`，序列化 `open`/`closed`/`pending_external`，与看板渲染映射共用同一约定（对应 DFX §4.4）。
- `risks[]` 条目扩展字段契约：`status`（必填）、`status_reason`（必填人读说明）、`external_dependency`（布尔）、`satisfied_by`（可选，引用 pass 的 `check_id`）。
- 一致性不变量纯函数 `consistency_violations(status, risks) -> Vec<String>`（无副作用，仅供测试与可选自检；不改变 `status`/`checks`/退出码）。

**B. 看板（progress.html）**
- 状态→徽标/文案集中映射表（避免散落修改）。
- 「released × 风险列表」一致性不变量校验（运行时，纯计算）。
- fail-closed 降级路径：缺 `status`/非法值→「状态未知（保守开放）」；快照加载失败→明确错误提示。
- 动态标题生成逻辑（依据 `released` 与 open 项影响范围）。

**C. 前端门禁**
- 针对 `progress.html` 的静态/结构断言（新增轻量检查，纳入 gates），覆盖状态映射、`esc()` 转义、不变量关键字存在性。

## 1.2 存量功能详细分析

**接口契约（数据文件，非函数入参）**
- `web/release-assessment.json`：顶层 `schema_version`、`status`、`snapshot_consistent`、`checks[]`（`check_id`/`result`/`owner`/`reason`）、`risks[]`（基础字段如 §1.1.1）。出参为文件，写前经 `contains_secret` 校验（`release_assess.rs:1348`）。
- `web/progress.json`：`released`（bool）、`readiness.{status,schema_version,generated_at}`、`commit`、`updated_at`（`main.rs:1773-1781`）。

**业务规则**
- `released` 成立条件：`production_project_ready && production_p0_ready && external_ready`（`release_assess.rs:59`、`:1257-1306`）。
- `production_p0_ready`：`all_pass` 于 `local-evidence`、`artifact-binding`、`candidate-worktree`、`ci-branch-protection`、`deployer-signoff`、`third-party-assessment`、`production-runtime-readiness` 七个 check（`release_assess.rs:1265-1290`）。
- `external_ready`：`deployer-signoff` 与 `third-party-assessment` 均 pass（`release_assess.rs:1291-1298`）。
- `read_external_material` 判定：文件存在+可解析+`conclusion=pass`+含 production scope+绑定当前提交 → Pass，否则 Unknown/Fail（`release_assess.rs:211-235`、`:193-209`）。

**扩展点**
- `risks` 用 `serde_json::json!` 构造，追加字段无侵入；`business_risks` 由 `BUSINESS_RISK_DEFS` 表驱动，适合补 `status_reason`。
- 看板 `.rk`/`.badge` 样式已具备状态徽标视觉基础；`esc()` 为唯一渲染入口，扩展必须复用它。

**约束**
1. **schema_version 透传链**：`SCHEMA_VERSION` → `release-assessment.json.schema_version` →（`main.rs:1758-1762` 透传）→ `progress.json.readiness.schema_version` →（`progress.html:77`）`==="1"`。升级版本必须同步前端判断，否则破坏 released 显示。
2. **快照输入指纹不含输出文件**：`input_fingerprints` 移除 `web/release-assessment.json`（`release_assess.rs:893`、`:1236`），故新增 `risks` 字段不影响 `consistent`。
3. **判定语义不可动**：`decide_status`/`all_pass`/`compute_*`/退出码为 fail-closed 内核，只改风险表达，不改判定（对应 spec §1.4、§5.4）。
4. **既有测试锚点**：`business_risks_cover_injection_samples`（`release_assess.rs:1769-1817`）断言「全 pass → `business_risks` 为空」，即要求 business 保持「pass→不登记」的条目集合——本设计遵循该约束（见 §2.6 取舍说明）。
# 二、增量设计方案

> 本章将需求转化为可落地方案：先整体后局部，先接口契约后数据模型；关键决策附选择理由，不罗列多方案。核心原则——**只改风险状态表达与看板呈现，不动 `decide_status` 判定语义、`checks` 结果与所有 fail-closed 门禁**。

## 2.1 实现模型

### 2.1.1 上下文视图

评估器产出带状态的风险，镜像到进度文件，看板同时消费两份数据并对「released × 风险列表」做一致性校验。

```plantuml
@startuml
actor 看板读者 as Reader
actor 项目负责人 as Owner
actor 部署方 as Deploy
actor 第三方测评方 as Third
component "release-assess（评估器）" as Assess
component "progress（进度命令）" as Prog
component "发布看板 progress.html" as Board
database "web/release-assessment.json" as RA
database "web/progress.json" as PG
Owner --> Assess : 触发评估（本地，低频）
Assess --> RA : 写入 checks + 带 status 的 risks
Deploy --> RA : 提供签字材料（pending_external→closed 依据）
Third --> RA : 提供等保结论（pending_external→closed 依据）
Assess --> Prog : 间接（status 被 progress 读取）
Prog --> PG : 写入 released / readiness
Board --> RA : fetch 读取 status 与 risks（浏览器，单次）
Board --> PG : fetch 读取 released / readiness（浏览器，单次）
Reader --> Board : 查看风险真实状态与一致性结论
@enduml
```

通信协议：`fetch(..., {cache:"no-store"})`，仅同源、无外链（沿用 `progress.html:73`、`:108` 与 CSP `connect-src 'self'`，不改 DFX §4.3）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
package "crates/xtask/src/release_assess.rs" {
  [RiskStatus（新增枚举）] as RS
  [risk_builder（risks 构造，扩展）] as RB
  [business_risks（扩展补字段）] as BR
  [consistency_violations（新增纯函数）] as CV
  [decide_status / all_pass（不变）] as DS
}
package "crates/xtask/src/main.rs" {
  [progress 命令（不变，透传 schema/status）] as PR
}
package "web/progress.html" {
  [STATUS_META 映射表（新增）] as SM
  [renderRisks（重写渲染）] as RR
  [checkInvariants（新增纯函数）] as CI
  [degrade（fail-closed 降级）] as DG
}
[RB] --> [RS] : 使用枚举
[BR] --> [RS] : 使用枚举
[RB] --> [CV] : 可选自检
[PR] --> [RB] : 读取产物
[RR] --> [SM] : 状态→徽标/文案
[RR] --> [CI] : 一致性校验
[RR] --> [DG] : 异常降级
@enduml
```

职责：`RiskStatus` 单一定义状态字符串（一处真源）；`risk_builder`/`business_risks` 负责把判据结果映射为状态；`progress` 命令零改动；看板 `STATUS_META` 与评估器枚举镜像，`renderRisks` 分组排序，`checkInvariants` 判定快照是否一致，`degrade` 处理旧/坏数据。依赖均为「一次读取」，无循环调用、无额外请求。

### 2.1.3 实现设计文档

**（1）评估器：风险状态映射（状态机）**

```plantuml
@startuml
[*] --> 计算判据 : run() 收集 checks/gates
state "固定 P0 组（CI/DEPLOY/AUDIT，始终登记）" as F {
  state open
  state closed
  state pending_external
}
计算判据 --> F
F : CI: ci-branch-protection==pass ? closed : open
F : DEPLOY: deployer-signoff==pass ? pending_external : open
F : AUDIT: third-party-assessment==pass ? pending_external : open
state "TRIAL 组（个人试用）" as T
计算判据 --> T
T : trial_evidence_state==pass ? closed : open（impact_scope=[个人试用]）
state "条件/业务组（触发才登记）" as C
计算判据 --> C
C : gate!=pass → open；gate==pass → 不登记
F --> [*]
T --> [*]
C --> [*]
@enduml
```

映射规则（触发条件 → 处理策略）：
- `ci-branch-protection` pass → `RR-P0-CI-001.status=closed`，`external_dependency=false`，`satisfied_by="ci-branch-protection"`；非 pass → `open`。
- `deployer-signoff` pass → `RR-P0-DEPLOY-001.status=pending_external`，`external_dependency=true`，`satisfied_by="deployer-signoff"`；非 pass → `open`。
- `third-party-assessment` pass → `RR-P0-AUDIT-001.status=pending_external`，`external_dependency=true`，`satisfied_by="third-party-assessment"`；非 pass → `open`。
- `trial_evidence_state` pass → `RR-P0-TRIAL-CLOSURE-001.status=closed`；非 pass → `open`；两者 `impact_scope=["个人试用"]`、`external_dependency=false`。
- `business_risks`/条件组：仅非 pass 时登记，`status=open`、`external_dependency=false`、`status_reason` 说明触发 gate 与当前状态。
- DEPLOY/AUDIT 判为 `pending_external` 而非 `closed`：机读 pass 来自本地外部材料文件（`read_external_material`），在无真实外部主体取得前属「作者自评估占位」（spec §2、§5.1.1-3），禁止直接标 `closed`。
- **`decide_status` 与其入参完全不变**：状态映射只读取既有 check 结果，不参与 `released` 判定。

### 2.2 接口设计

### 2.2.1 总体设计

| 接口/契约 | 类别 | 稳定性 | 说明 |
|-----------|------|--------|------|
| `risks[].status`（`open`/`closed`/`pending_external`） | 数据字段（评估快照） | 实验（本次新增） | 机读风险状态，看板直接消费 |
| `risks[].status_reason` | 数据字段 | 实验 | 人读状态说明，必填非空 |
| `risks[].external_dependency` | 数据字段 | 实验 | `true` 表示真实关闭依赖外部责任方 |
| `risks[].satisfied_by` | 数据字段（可选） | 实验 | 引用使其满足的 `check_id` |
| `RiskStatus` 枚举 | 内部类型（Rust） | 稳定 | 状态字符串单一定义 |
| `consistency_violations(status, &risks)` | 评估器纯函数 | 稳定 | 不变量判定，无副作用 |
| `STATUS_META` / `checkInvariants(released, risks)` | 看板内部契约 | 稳定 | 状态→徽标映射 + 不变量判定 |
| `schema_version` `1` → `2` | 快照版本 | 稳定 | 只增字段；消费方需兼容 |

接口变更策略：全部为「只增字段」，不修改 `risk_id`/`level`/`owner`/`close_condition`/`impact_scope`/`evidence` 语义；旧消费者忽略新字段仍可用（spec §4.5、§5.4-3）。

### 2.2.2 接口清单

**A. 评估快照风险条目（`risks[]`，JSON 字段契约）**

```jsonc
{
  "risk_id": "RR-P0-DEPLOY-001",
  "level": "P0 阻断",
  "impact_scope": ["生产服务", "外部合规结论"],
  "owner": "部署方",
  "close_condition": "部署方完成 HIDS/WAF/强口令/集中日志加固并提交适用环境签字记录",
  "evidence": [{"source": "repository", "locator": "docs/DEPLOYER_HARDENING.md"}],
  "status": "pending_external",
  "status_reason": "deployer-signoff 机读 pass，但材料为作者自评估占位，真实外部签字未取得",
  "external_dependency": true,
  "satisfied_by": "deployer-signoff"
}
```

- 前置条件：`status ∈ {open,closed,pending_external}`；`status_reason` 非空。
- 后置条件：`closed`/`pending_external` 尽量携带 `satisfied_by`。
- 异常：判据 unknown/stale/缺证据 → `open`。
- 调用方：`web/progress.html` 只读消费；`business_risks_cover_injection_samples` 等测试断言。

**B. 评估器纯函数（Rust 签名）**

```text
enum RiskStatus { Open, Closed, PendingExternal }   // as_str(): open/closed/pending_external
fn consistency_violations(status: &str, risks: &[Value]) -> Vec<String>
```

- 业务说明：给定顶层 `status` 与 `risks`，返回违反不变量项（空表示一致）。
- 前置：`status` 为已派生字符串；`risks[].status`/`impact_scope` 已填。
- 后置：无副作用，不改变既有输出。
- 异常映射：不产生错误码，仅返回描述列表。
- 调用示例（概念）：`released` 且某 `open` 项 `impact_scope` 含「生产服务」→ 返回该 `risk_id`；否则空。

**C. 看板渲染契约（JS）**

```text
const STATUS_META = {
  open:             { label:"仍开放",   cls:"open"    },
  closed:           { label:"已关闭",   cls:"closed"  },
  pending_external: { label:"外部待取得", cls:"pending" },
  unknown:          { label:"状态未知（保守开放）", cls:"unknown" }
};
function checkInvariants(released, risks) -> { ok:boolean, violations:[risk_id] }
```

- 前置：`released` 取自 `progress.json.released` 或 `release-assessment.status`（交叉校验）；`risks` 已 `esc()` 处理。
- 后置：`ok=false` 时渲染顶部红色「快照不一致，禁止据此宣称已发布」。
- 异常降级：`status` 缺失/非法 → 用 `unknown` 徽标，按 `open` 归入顶部并提示「请重新运行 release-assess」。

### 2.3 数据模型

### 2.3.1 设计目标

- 支持场景：released=true（存在仅影响个人试用的 open + pending_external）、未就绪（存在生产范围 open）、旧 schema 快照三种读取场景。
- 容量/性能：风险规模个位至数十，单次线性遍历分组排序，O(N)，无额外请求（spec §4.1）。
- 兼容：新字段只增；旧快照缺 `status` 按「未知/开放」降级，不误标关闭；`schema_version` 升 `2` 但消费方兼容 `1`。

### 2.3.2 模型实现

```plantuml
@startuml
class Risk {
  risk_id : String
  level : String
  owner : String
  close_condition : String
  impact_scope : Vec<String>
  status : RiskStatus
  status_reason : String
  external_dependency : bool
  satisfied_by : Option<String>
  + is_blocking_production() : bool
}
enum RiskStatus {
  Open
  Closed
  PendingExternal
}
class AssessmentSnapshot {
  schema_version : String
  status : String
  checks : Vec<Check>
  risks : Vec<Risk>
  snapshot_consistent : bool
  + released() : bool
}
class Check {
  check_id : String
  result : ResultState
  owner : String
  reason : String
}
AssessmentSnapshot "1" *-- "0..*" Risk : 聚合
AssessmentSnapshot "1" *-- "0..*" Check : 聚合
Risk "1" --> "1" RiskStatus : 标注
@enduml
```

- 关系与生命周期：`Risk` 由 `run()` 每次评估重建（无持久领域状态，快照即序列化产物）；`RiskStatus` 为值枚举。
- 不变量方法语义：`is_blocking_production()` = `status==Open && impact_scope 含"生产服务"或"外部合规结论"`——released 时该值为真即快照不一致。
- 持久化：以 `release-assessment.json`（`serde_json`，`to_string_pretty`）落盘，字段名与图一致；不涉及数据库。禁止在类图引入技术字段（无 `id`/`create_time`）。

## 2.4 一致性不变量与 fail-closed 设计

**校验规则（机器可判定，spec §5.3）**
1. `released=true` 时，任何被渲染为「须解除/阻断」的项必须 `status=open`（closed/pending_external 一律标不阻断）。
2. `released=true` 时，不得存在 `status=open` 且 `impact_scope` 含「生产服务」或「外部合规结论」的风险；否则 `checkInvariants` 判 `ok=false`，顶部红色告警「快照不一致，禁止据此宣称已发布」。
3. `released=true` 且 open 仅影响「个人试用」→ **不报不一致**，标注「仅影响个人试用，不阻断生产发布」。
4. `released=false` → 标题按「未达成 released，下列 N 项须解除」呈现，open 置顶。
5. `released` 缺失（`progress.json` 无 `released` 且 `readiness.status` 未核实）→ 标题「发布结论未核实」，不推断 released。

**fail-closed 降级**
- 风险缺 `status` 或值非法 → 徽标「状态未知（保守开放）」，归入 open 组，提示「请重新运行 release-assess 以获取风险状态」；禁止展示「已关闭」。
- `release-assessment.json` 加载失败 → `assess-head` 明确「加载 release-assessment.json 失败…（先运行 release-assess）」，风险区块不为空白、不给臆测结论。
- 评估器侧保持既有 fail-closed：`contain_secret` 拒写、`consistent` 不变、`decide_status` 不动。

## 2.5 验证方案与验收

**测试用例矩阵（构造快照 → 期望）**

| 用例 | 输入 | 期望 |
|------|------|------|
| released + 非生产 open | released=true；TRIAL=open(个人试用)、CI=closed、DEPLOY/AUDIT=pending_external | 无「须解除」于 closed/pending；open 置顶标「仅影响个人试用，不阻断生产发布」；无不一致告警 |
| 未就绪 | released=false；CI=open(生产服务) | 标题「未达成 released」；open 置顶「须解除」 |
| 注入不一致 | released=true + 一条 生产服务 open | 顶部红色「快照不一致」告警 |
| 旧 schema | risks 无 status | 全按「状态未知/保守开放」，不显示任何「已关闭」 |
| 非法枚举 | status="widget" | 显示「状态未知」 |
| 加载失败 | release-assessment.json 404/坏 JSON | 明确错误提示，无臆测 |
| 评估器映射 | ci pass/fail、deployer pass/no、thirdpass pass/no、trial pass/no | status 分别为 closed/open、pending_external/open、pending_external/open、closed/open；**精确成员判定**（枚举集合判定，禁止子串 `contains`） |

**纳入 gates / 回归**
- `cargo test -p factseal-xtask`：新增 `RiskStatus` 映射单测、`consistency_violations` 正负例、旧字段兼容、`business_risks` 触发项含 `status_reason`；既有 `business_risks_cover_injection_samples` 保持通过（条目集合不变）。
- `cargo build -p factseal-xtask`；`cargo run -p factseal-xtask -- release-assess --scope production`（及 `--offline`）重生成 `web/release-assessment.json`，核对 4 条状态（CI=closed、DEPLOY/AUDIT=pending_external、TRIAL=open/仅个人试用），无「生产/外部 open」。
- `cargo run -p factseal-xtask -- progress` 重生成 `progress.json`，确认 `released=true`、`readiness.schema_version="2"`。
- 前端：`node web/pure_shell_check.mjs`、`node --test web/web.test.mjs`；新增 `progress.html` 静态断言（含 `STATUS_META`、`esc(`、`快照不一致`、`仅影响个人试用` 等关键字，纯静态、无外链），纳入 gates。
- 浏览器人工验收：标题自洽、open 置顶、closed/pending 无阻断措辞、外部依赖标注可见，消除旧「4 条 P0 阻断须解除」观感（对应 tasks §5.3）。

## 2.6 关键改动点、风险与回滚

**改动点（前后行为）**
- `release_assess.rs:1202-1204`：三条 P0 由「无条件 push 固定语义」→「始终 push 且按 check 计算 status/status_reason/external_dependency/satisfied_by」；条目集合不变，仅字段变化。
- `release_assess.rs:1187-1189`：TRIAL 补 `status`/`status_reason`（open/closed 由 `trial_evidence_state` 决定），条目集合与触发条件不变。
- `release_assess.rs:434-455`：`business_risks` 在登记分支补 `status="open"`/`status_reason`/`external_dependency=false`（pass→不登记保持不变）。
- `release_assess.rs:1178-1201`：条件/环境型风险补 `status="open"`/`status_reason`。
- `release_assess.rs:9`：`SCHEMA_VERSION` `"1"`→`"2"`。
- `release_assess.rs`：新增 `RiskStatus` 枚举与 `consistency_violations` 纯函数（不参与判定）。
- `web/progress.html:63` 标题动态化；`:130-138` 风险渲染重写为分组+徽标+影响范围+外部标注+降级；新增 `STATUS_META`、`checkInvariants`；`:77` 版本判断改兼容 `"1"/"2"`。
- `main.rs`：**无改动**（继续透传 `status`/`schema_version`）。

**风险与缓解**
1. `schema_version` 升 `2` 破坏 `progress.html:77` 的 `==="1"` 判断 → 同步改为兼容，回归确认首屏 `released` 正常显示。**最高优先级连锁点**。
2. business 类「pass→不登记」与 spec §5.1.1-5「已满足保留」的边界取舍 → 本设计遵循既有测试锚点（条目集合不变），仅固定 P0 组（核心矛盾来源）承载「曾开现已关」叙事；已在本文档透明记录，若需对 business 亦展示 closed，可按同样 `status` 机制扩展（改动点：`business_risks` 去掉 pass 过滤 + 更新 `is_empty` 断言）。
3. 前后端状态枚举漂移 → 以 `RiskStatus` 与 `STATUS_META` 同一字符串约定为准，看板对未知值按「未知/保守」降级（spec §4.4、§5.4-3）。
4. XSS → 所有 JSON 字段经 `esc()` 渲染，禁止拼接未转义内容（spec §4.3）。

**回滚**：改动集中于 `release_assess.rs` risks 构造 + `SCHEMA_VERSION` + `progress.html` 渲染与版本判断；回滚即 `git revert` 恢复静态标题与无条件 push；快照可由评估命令重生成，新字段为只增、不影响旧消费方，回滚无数据迁移成本。
