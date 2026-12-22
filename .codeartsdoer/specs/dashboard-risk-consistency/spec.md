# 鉴真·合规闸门——发布看板风险状态一致性需求规格（EARS）

> 项目：FactSeal Gate
> 文档性质：需求规格（What）。用于回答“发布看板上的风险列表如何如实体现实时状态，并与发布结论（released）保持一致”。不规定实现方式。
> 关联上游：`.codeartsdoer/specs/release_readiness/spec.md`（发布就绪评估）、`crates/xtask/src/release_assess.rs`（评估快照产出）、`web/progress.html`（发布看板）、《`evidence.json` / `release-assessment.json` / `progress.json` 输出》.
> 触发诉求：用户原话“要一致啊 否则 看板没有意义啊”——发布看板必须与发布状态一致。
> 当前事实（供核对）：`readiness.status = released`（生产发布口径已达成），但看板同时固定展示 4 条「P0 阻断须解除才可发布」，观感矛盾、误导。其中 `RR-P0-CI-001`/`RR-P0-DEPLOY-001`/`RR-P0-AUDIT-001` 对应 check 已机读 pass，`RR-P0-TRIAL-CLOSURE-001` 为真开放（仅影响个人试用）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责让发布看板的「风险与关闭条件」区块如实反映每条风险的真实状态（仍开放 / 已关闭 / 外部依赖待取得），并使其与发布结论（released）自洽，确保看板不被误读。

## 1.2 核心输入

1. **发布评估快照**（`release-assessment.json`）：`status`（released / 生产发布复核中 / 限范围用户试用 / 未就绪 等）、`checks`（每条含 `check_id`、`result`（pass/fail/unknown/stale）、`owner`、`reason`）、`risks`（每条含 `risk_id`、`level`、`owner`、`close_condition`、`impact_scope`，以及本规格新增的状态类字段）、`schema_version`。
2. **进度/就绪镜像**（`progress.json`）：`released`（布尔）、`readiness.status`、`commit`、`updated_at`。
3. **看板读者操作**：在浏览器打开 `web/progress.html` 查看风险区块。

## 1.3 核心输出

1. **评估器风险状态表达**：评估快照 `risks` 中每条风险携带可机读的状态字段（真实状态）与影响范围，供看板直接消费。
2. **看板风险区块呈现**：动态自洽的标题、按状态分组的风险列表，每条展示状态徽标（仍开放 / 已关闭 / 外部待取得）、影响范围、责任方与关闭条件。
3. **一致性结论呈现**：当发布结论与风险列表互相矛盾时，看板显式呈现“快照不一致（禁止据此宣称已发布）”的告警，而非静默展示。

## 1.4 职责边界

本组件不负责、且明确不做：

1. 不改变 `released` 的判定逻辑、硬门槛与退出码语义。
2. 不放宽任何 `fail-closed` 门禁，不为让看板“好看”而把未满足项标为已关闭。
3. 不补充证据、不代填签字/测评结果、不代部署方或第三方作出结论。
4. 不修改 `checks` 的通过/失败语义，不删除任何真实风险项。
5. 不抹掉真实外部依赖（部署方签字、第三方等保复测）的诚实标注，即使这些项当前为作者自评估占位、机读为 pass。
6. 不负责 `design.md` / 实现代码之外的技术方案决策（由后续阶段承担）。

# 2. 领域术语

**风险状态**
: 描述一条风险在其影响范围下当前是否构成阻断的机读结论，取值为“开放 / 已关闭 / 外部待取得”之一。

**开放风险（open）**
: 对应判据尚未满足（check 为 fail/unknown/stale，或真缺证据），在发布口径下仍需解除的风险。

**已关闭风险（closed）**
: 对应判据已满足且不依赖未取得的外部责任，已实质解除、不构成阻断的风险。

**外部待取得风险（pending_external）**
: 对应判据机读已通过（pass），但其本质依赖外部责任方正式取得（部署方签字、第三方等保复测）的结果；当前为作者自评估占位，尚不能等同于真实外部关闭，但按机读口径不阻断 `released`。看板必须对此类风险显式标注“外部责任待正式取得”。

**影响范围（impact_scope）**
: 一条风险所作用的阶段或边界，至少为“个人试用 / 生产服务 / 外部合规结论 / 本地演示 / 发布产物”之一。

**发布口径（released）**
: 由发布就绪评估给出的“生产发布已达成的机读结论”。它与“风险列表是否全部关闭”是两个不同概念：`released` 允许存在仅影响非生产阶段（如个人试用）的开放风险。

**作者自评估占位**
: 在缺少真实外部主体签字/测评材料时，由项目方以自检方式登记、使对应 check 机读为 pass 的替代材料；它不等同于外部真实取得。

**一致性不变量**
: 一组必须始终成立的约束：当 `released=true` 时，任何被展示为“须解除/阻断”的风险必须确实处于开放状态；已关闭或外部待取得的风险不得被展示为阻断。

# 3. 角色与边界

## 3.1 核心角色

- **项目负责人**：确认风险状态口径，确保看板与发布结论一致，对“外部待取得”标注负责。
- **安全/合规复核人**：复核开放风险与外部依赖标注是否诚实，不接受“洗绿”式呈现。
- **部署方**：真实外部责任方之一，其签字状态决定相关风险是“外部待取得”还是“已关闭”。
- **第三方测评方**：真实外部责任方之一，其等保复测结论决定相关风险的真实关闭状态。
- **看板读者**：依据看板判断当前是否可发布、还需解除哪些风险。

## 3.2 外部系统

- **`release-assess` 评估命令**：产出带风险状态的评估快照（`release-assessment.json`）。
- **`progress` 进度命令**：产出去绪镜像（`progress.json`），含 `released` 与 `readiness.status`。
- **GitHub CI / 分支保护**：CI 与分支保护 check 的真实来源。
- **部署方签字材料 / 第三方等保材料**：外部责任项的真实来源。

## 3.3 交互上下文

```plantuml
@startuml
actor 看板读者 as Reader
actor 项目负责人 as Owner
actor 部署方 as Deploy
actor 第三方测评方 as Third
component "发布看板（progress.html）" as Board
component "发布评估（release-assess）" as Assess
database "release-assessment.json" as RA
database "progress.json" as PG
Owner --> Assess : 触发评估
Assess --> RA : 产出 checks + 带状态 risks
Deploy --> RA : 提供真实签字（外部待取得→关闭）
Third --> RA : 提供等保结论（外部待取得→关闭）
Assess --> PG : 镜像 released / readiness
Board --> RA : 读取 checks 与 risks（含状态）
Board --> PG : 读取 released / readiness
Reader --> Board : 查看风险状态与发布结论
@enduml
```

# 4. DFX 约束

## 4.1 性能

- 看板渲染风险区块 shall 不引入额外网络请求，仍只读取既有 `release-assessment.json` 与 `progress.json` 两个数据源。
- When 风险项数量为 N 时，the 渲染 shall 以单次线性遍历完成分组与排序，N 在当前规模（个位数至数十）下不引起可感知延迟。

## 4.2 可靠性

- If 风险数据缺失状态字段（旧 schema）或字段取值非法，the 看板 shall 采用 fail-closed 呈现：视为“状态未知/按开放保守展示”，禁止默认标注为“已关闭”或“不阻断”。
- If `release-assessment.json` 加载失败，the 看板 shall 显示明确的加载失败提示，而非空白或臆测结论。

## 4.3 安全性

- The 看板 shall 对所有来自 JSON 的字段（含 `risk_id`、`owner`、`close_condition`、`impact_scope`、状态文案）做 HTML 转义后再渲染，禁止拼接未转义内容。
- The 看板 shall 不新增任何外部脚本、外链或跨域请求，保持既有 CSP 约束不变。

## 4.4 可维护性

- The 风险状态取值枚举 shall 在评估器输出与看板渲染之间保持一致定义，禁止两处各写一套含义不同的字符串。
- The 看板 shall 通过集中的状态→徽标/文案映射渲染，便于后续增改状态而不散落修改。

## 4.5 兼容性

- The 风险状态字段 shall 以“可选扩展”方式加入快照：旧消费者忽略新字段仍可正常工作；新增字段不改变既有 `risk_id`/`level`/`owner`/`close_condition`/`impact_scope` 语义。
- When 快照 `schema_version` 发生升级，the 评估器 shall 保证只增字段、不改既有字段含义；看板 shall 对未知/缺失状态做降级呈现而非报错。
- The 本次改动 shall 不改变 `release-assessment.json` 中 `status`、`checks`、`released` 的既有取值口径。

# 5. 核心能力

## 5.1 风险状态建模与表达（评估器输出）

### 5.1.1 业务规则

1. **必带状态**：评估快照 `risks` 中的每条风险必须携带可机读的 `status` 字段，取值限定为 `open`、`closed`、`pending_external` 之一。
   a. 验收条件：任意 `release-assessment.json` 中每条 risk 均含合法 `status` → 无缺失、无越界取值。
2. **状态与判据一致**：风险的 `status` 必须与其对应判据（check/gate）的实际结果一致：判据 fail/unknown/stale 或缺证据 → `open`；判据 pass 且不依赖未取得的外部责任 → `closed`。
   a. 验收条件：把某判据从 pass 改为 fail → 对应风险 `status` 变为 `open`；反之恢复 pass → 变为 `closed`（或 `pending_external`）。
3. **外部依赖诚实标注**：当某风险判据机读为 pass，但其本质依赖外部责任方正式取得（部署方签字、第三方等保复测），且当前仅为作者自评估占位时，其 `status` 必须为 `pending_external`，并携带 `external_dependency=true` 标注，禁止直接标为 `closed`。
   a. 验收条件：`RR-P0-DEPLOY-001`、`RR-P0-AUDIT-001` 在机读 pass 但外部材料为占位时 → `status=pending_external` 且带外部依赖标注。
4. **影响范围保留**：每条风险必须保留至少一项 `impact_scope`，并据此说明其作用于“个人试用 / 生产服务 / 外部合规结论 / 本地演示 / 发布产物”。
   a. 验收条件：`RR-P0-TRIAL-CLOSURE-001` 的 `impact_scope` 含“个人试用”且不含“生产服务”。
5. **已满足项同样保留**：已满足的风险不得从列表中删除，必须以 `closed`/`pending_external` 状态保留展示，以便读者看到“曾经的风险现已关闭”。
   a. 验收条件：一条判据由 fail 转 pass 后，该风险仍出现在 `risks` 中，状态为 `closed`（或 `pending_external`）。
6. **禁止项**：禁止在判据已 pass 的情况下仍将对应风险无条件标为 `open` 或 `P0 阻断须解除`。
   a. 验收条件：`readiness.status=released` 时，`RR-P0-CI-001` 不得以 `open` 出现。

### 5.1.2 交互流程

```plantuml
@startuml
participant "评估器(release-assess)" as Assess
participant "checks 判定" as Checks
participant "risks 生成" as Risks
participant "release-assessment.json" as Out
Assess -> Checks : 计算各 check 结果(pass/fail/unknown/stale)
Assess -> Risks : 依据判据结果与外部依赖属性生成每条风险
Risks -> Risks : 设 status=open/closed/pending_external
Risks -> Risks : 附 impact_scope / status_reason / external_dependency
Risks --> Out : 输出带状态的 risks
@enduml
```

### 5.1.3 异常场景

1. **判据状态未知**：check 为 unknown（如离线/材料缺失）
   a. 触发条件：对应 check 无法确认通过。
   b. 系统行为：该风险 `status=open`（保守阻断），并记录 `status_reason`。
   c. 用户感知：看板显示“仍开放（状态未知）”，不显示为已关闭。
2. **外部材料为占位**：机读 pass 但材料为作者自评估
   a. 触发条件：部署方/第三方材料为自评估占位。
   b. 系统行为：`status=pending_external` + `external_dependency=true`。
   c. 用户感知：看板显示“外部待取得：作者自评估占位，真实外部未取得”。
3. **新增字段缺失（旧快照）**：风险评估快照由旧版本生成
   a. 触发条件：`risks` 条目无 `status`。
   b. 系统行为：看板按 fail-closed 保守视为“状态未知”，不标为已关闭。
   c. 用户感知：看板显示“状态未标注（按开放保守展示）”。

## 5.2 看板风险区块渲染

### 5.2.1 业务规则

1. **标题自洽**：风险区块标题必须与当前发布结论一致，不得使用与 `released` 相矛盾的固定文案。
   a. 验收条件：`released=true` 且存在 `open` 项时 → 标题明确“已达成 released；下列开放项仅影响 X 范围，不阻断生产发布”（或等价表述），不得仍写“P0 阻断须解除才可发布”。
2. **按状态分组与排序**：风险列表必须按状态分组呈现，`open` 项优先展示，`closed` 与 `pending_external` 随后展示。
   a. 验收条件：存在 1 条 open、3 条 pending_external → open 置于顶部，其余在后。
3. **状态徽标**：每条风险必须展示其状态徽标与文案（仍开放 / 已关闭 / 外部待取得），并附影响范围、责任方、关闭条件。
   a. 验收条件：每条渲染包含 status 徽标、impact_scope 标签、owner、close_condition。
4. **released 时不误标阻断**：`released=true` 时，`closed`/`pending_external` 风险不得被渲染为“须解除”或“P0 阻断”。
   a. 验收条件：`released=true` 且某风险 `status=pending_external` → 该行不出现“须解除/阻断”措辞。
5. **外部依赖显式标注**：`pending_external` 风险必须显式标注“外部责任待正式取得（当前为作者自评估占位）”。
   a. 验收条件：`RR-P0-DEPLOY-001`/`RR-P0-AUDIT-001` 在 `pending_external` 时显示该标注。
6. **禁止项**：禁止隐藏 `close_condition`、`impact_scope` 或外部依赖标注；禁止将开放风险折叠或省略。
   a. 验收条件：任何风险的关闭条件与影响范围均可见。

### 5.2.2 交互流程

```plantuml
@startuml
actor 看板读者 as Reader
participant "progress.html" as Board
database "progress.json" as PG
database "release-assessment.json" as RA
Reader -> Board : 打开看板
Board -> PG : 读取 released / readiness
Board -> RA : 读取 checks / risks
Board -> Board : 按 status 分组排序(open 优先)
Board -> Board : 生成自洽标题 + 状态徽标 + 影响范围
Board --> Reader : 展示风险真实状态与一致性结论
@enduml
```

### 5.2.3 异常场景

1. **released 与风险矛盾**：`released=true` 但存在影响“生产服务/外部合规结论”的 `open` 风险
   a. 触发条件：快照不一致。
   b. 系统行为：看板显示“快照不一致”告警并禁止宣称已发布为一致。
   c. 用户感知：风险区块顶部红色提示，须人工复核。
2. **状态字段非法**：`status` 值不在枚举内
   a. 触发条件：非法取值。
   b. 系统行为：按“状态未知（保守开放）”渲染。
   c. 用户感知：显示“状态未知”。

## 5.3 发布结论与风险列表一致性（验收核心）

### 5.3.1 业务规则

1. **须解除必真开放**：给定 `released=true`，任何被看板展示为“须解除/阻断”的风险必须确实 `status=open`。
   a. 验收条件：构造 `released=true` + 若干 closed/pending_external → 看板无任何“须解除”标注于这些项。
2. **生产口径不变量**：给定 `released=true`，不得存在 `status=open` 且 `impact_scope` 含“生产服务”或“外部合规结论”的风险。
   a. 验收条件：若出现此类组合 → 判定为快照不一致，触发 5.2.3-1 告警。
3. **已满足须标关闭**：已满足的风险必须明确标注为“已关闭/不阻断”（`pending_external` 另标外部待取得），不得展示为阻断。
   a. 验收条件：`RR-P0-CI-001` 在 CI check pass 时显示“已关闭/不阻断”。
4. **非生产开放允许保留**：`released=true` 时允许保留仅影响非生产阶段（如个人试用）的 `open` 风险，但看板必须明确其不影响生产发布口径。
   a. 验收条件：`RR-P0-TRIAL-CLOSURE-001` 为 open（影响个人试用）时，看板标注“仅影响个人试用，不阻断生产发布”。
5. **不变量自检**：评估器或看板必须能以机器方式判定上述不变量是否成立，并在不成立时输出显式不一致信号（不得静默）。
   a. 验收条件：注入“released=true + 生产范围 open 风险” → 出现显式不一致信号。

### 5.3.2 交互流程

```plantuml
@startuml
participant "看板/评估器" as B
participant "风险列表" as R
participant "released" as S
B -> S : 读取 released
B -> R : 读取各风险 status 与 impact_scope
B -> B : 校验不变量(released=true ⇒ 无生产/外部 open)
alt 一致
  B --> B : 正常呈现(自洽标题/徽标)
else 不一致
  B --> B : 告警“快照不一致，禁止宣称已发布”
end
@enduml
```

### 5.3.3 异常场景

1. **不变量被违反**：released=true 且生产范围存 open 风险。
   a. 触发条件：评估器逻辑回归或数据被篡改。
   b. 系统行为：fail-closed 呈现为不一致，不掩盖。
   c. 用户感知：显著告警并要求复核。
2. **released 缺失**：`progress.json` 无 `released`
   a. 触发条件：进度文件降级。
   b. 系统行为：风险区块以“发布结论未核实”为前提呈现，不推断 released。
   c. 用户感知：标题提示“发布结论未核实”。

## 5.4 fail-closed 保持与向后兼容

### 5.4.1 业务规则

1. **语义不变**：本次改动不得放宽任何既有 fail-closed 判定；未知/解析失败仍归为 review 或 block，绝不默认 allow 或默认 released。
   a. 验收条件：原有 fail-closed 相关测试全部保持通过；新增状态字段不改变 `released` 判定结果。
2. **状态缺失保守处理**：当风险无状态字段或状态非法时，呈现层按“未知/保守开放”处理，禁止默认“已关闭”。
   a. 验收条件：旧快照（无 status）→ 看板不显示任何“已关闭”。
3. **扩展不破坏**：新增字段只增不改，`schema_version` 升级遵循只增字段原则；旧消费者忽略新字段后行为不变。
   a. 验收条件：用旧解析逻辑读取新快照仍能取到 original 字段且不报错。
4. **外部诚实不可抹除**：任何为让看板“自洽”而删除外部依赖标注、或将 `pending_external` 直接降级为 `closed` 的行为均被禁止。
   a. 验收条件：代码评审确认不存在把外部占位直接标记为完全关闭的路径。

### 5.4.2 交互流程

系统读取既有快照 → 若含合法状态则按其呈现，否则降级为“未知/开放” → 校验一致性不变量 → 输出。全程不修改 `released` 判定与 `checks` 语义。

### 5.4.3 异常场景

1. **旧快照兼容**：旧版 `release-assessment.json`（无 status）。
   a. 触发条件：未重新生成快照。
   b. 系统行为：降级呈现，不误标关闭。
   c. 用户感知：提示“请重新运行 release-assess 以获取风险状态”。
2. **状态枚举漂移**：评估器与看板枚举不一致。
   a. 触发条件：维护失误。
   b. 系统行为：看板对未知值按“未知/保守”呈现。
   c. 用户感知：显示“状态未知”，不虚假关闭。

# 6. 数据约束

## 6.1 风险记录（`risks[]`）

1. **risk_id**：唯一且不可复用；沿用既有命名（如 `RR-P0-CI-001`）。
2. **level**：必须为 `P0 阻断`、`P1 高`、`P2 中` 或 `观察项` 之一（沿用既有）。
3. **status**：必须为 `open`、`closed`、`pending_external` 之一；为本次新增的机读状态字段。
4. **status_reason**：必填的人读说明，解释为何是该状态（引用判据/check 结果或外部占位事实）。
5. **external_dependency**：布尔；为 `true` 表示该风险的真实关闭依赖外部责任方正式取得结果（部署方签字 / 第三方等保复测）。
6. **satisfied_by**（可选）：当状态为 `closed`/`pending_external` 时，引用使其满足的 `check_id`。
7. **impact_scope**：至少一项，取值属于“个人试用 / 生产服务 / 外部合规结论 / 本地演示 / 发布产物”。
8. **owner**：项目方 / 部署方 / 第三方 / 联合责任 之一（沿用既有）。
9. **close_condition**：可核实的行为或证据，不得使用“后续关注”“尽快处理”等模糊表述（沿用既有）。
10. **evidence**：至少一个可定位来源（沿用既有）。

## 6.2 一致性不变量与快照状态

1. **status（顶层）**：沿用既有取值（`released` / `生产发布复核中` / `限范围用户试用` / `未就绪` 等），本次不改语义。
2. **released 派生**：`progress.json.released` 与 `readiness.status` 沿用既有口径，不以风险数量反推。
3. **一致性不变量（约束）**：当 `status=released` 时，`risks` 中不得存在 `status=open` 且 `impact_scope` 含“生产服务”或“外部合规结论”的条目；违反即为快照不一致。
4. **非生产开放约束**：当 `status=released` 时，允许存在 `status=open` 且 `impact_scope` 仅含非生产阶段（如“个人试用”）的条目，但看板必须标注其不阻断生产发布。
5. **schema_version**：仅增字段升级；旧版本读取时对缺失的 `status`/`status_reason`/`external_dependency` 按“未知/保守”处理。
