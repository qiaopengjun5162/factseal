# 鉴真 · 合规闸门 —— 产品可用性、用户反馈与经验沉淀 实现方案设计（design.md）

> 项目：鉴真·合规闸门（FactSeal Gate）
> 对应需求：`.codeartsdoer/specs/product_experience/spec.md`（**20 条需求：P0 8 / P1 7 / P2 5**，§8 九问已按推荐定稿）。
> 文档性质：**技术设计（How，只写架构、接口、文件布局与脚本职责，不写实现代码、不生成 tasks.md）**。
> 上游架构：继承 `.codeartsdoer/specs/compliance_gate/{spec,design}.md`（v3 生产级 P0–P5），本文是其「产品体验 / 反馈 / 经验」横向补强，**零冲突、零退化**。
> 状态：v1（待用户评审）。
> 语言：中文；命令、路径、接口保持原文。

---

# 0. 文档定位、红线继承与影响面边界

## 0.1 本设计解决什么

`spec.md` 已把「要做什么、做到什么程度」讲清（20 条，A–G）。本文回答「**用什么结构、什么接口、放在哪、怎么验收**」，且**只在产品外围（文档 / 前端 / 脚本 / 工具 / CI）落地**，不触碰判定内核与证据链。

## 0.2 继承的硬红线（本设计逐条落地方式）

继承 `compliance_gate/spec.md` §7.4 六条红线（记为 L1–L6），本主题的落地点：

| 红线 | 本设计要求 | 落地手段（见对应章节） |
|---|---|---|
| **L1 形式化不退化** | 体验/文档文案不得把「启发式」说成「已证明」、把「证明通过」说成「合规无疑」 | 文案分栏纪律 + 引用 `docs/HONESTY_MATRIX.md`；M-14 抽样评审（§4） |
| **L2 执行前钩子强制不退化** | 引导必须讲清「挂在执行前钩子、不问即拦不住」 | 技术轨文档强调 MCP hook（§2.4） |
| **L3 fail-closed 不退化** | Web 降级态（WASM 失败/服务不可达）明确「已禁止操作」，绝不显示放行 | 前端状态机三态（§3.4） |
| **L4 三端一致不退化** | 示例/演示/预设与真实判定同源；`www/` legacy 不得被误用为主入口 | 复用同一 WASM/策略加载路径（§2.4/2.5）；`pure_shell_check` 守护（§2.5） |
| **L5 诚实边界不退化** | 隐私/数据策略明确「不采集边界」；反馈渠道不夸大 | 零遥测策略（§2.3）；反馈模板脱敏（§2.3） |
| **L6 存储/核心依赖边界不退化** | 本主题**不新增后端、不引入遥测、不动 core/evidence**；反馈/诊断只在本地与 GitHub | 影响面（§0.3）；诊断本地生成不上传（§2.3） |

另继承既有生产红线：**生产默认 PostgreSQL + credential + Capability**、**前端纯壳（业务判定只在 Rust/WASM/服务端）**、**fail-closed**。本主题**不改变**它们。

## 0.3 影响面边界（什么动、什么不动）

| 区域 | 是否改动 | 说明 |
|---|---|---|
| `crates/core`、`crates/evidence` | **不动** | 判定/封签/链零改动 |
| `crates/service`（server/store/auth） | **不动** | 服务端判定/鉴权/持久化不变 |
| `crates/web-wasm`（导出面） | **不动**（仅可能新增 1 个只读辅助导出，见 §2.5 备注） | 判定导出面不变 |
| `web/index.html`、`web/*.mjs`、`www/` | **改** | 引导/状态/可视化/诊断/legacy 标注 |
| `docs/`、`README*`、`QUICKSTART`、`CONTRIBUTING` | **改/新增** | 双轨上手、FAQ、PRODUCT、EXPERIENCE 索引 |
| `.github/ISSUE_TEMPLATE/`、`Justfile`、`scripts/`、`crates/xtask` | **新增/扩展** | 反馈模板、demo/索引/验收脚本与子命令 |
| `gates.toml` / CI | **可选扩展** | 注册 `experience-index --check`、`ux-accept`（§4，默认可选） |

**一句话边界**：本设计只给「文档 + 纯壳前端 + 工具脚本 + CI 编排」加体验层，**不碰判定语义、不新增后端、不采集数据**。

---

# 一、架构总览与影响面分析

## 1.1 需求 × 存量功能关系（复用优先，避免造轮子）

| 需求（spec） | 存量可复用（已核实） | 需新增/扩展 | 关系 |
|---|---|---|---|
| A 经验库（P0-07/08,P1-04,P2-03） | `.codeartsdoer/experience-reuse/experiences/**`（frontmatter + 正文四段）、`index.md`、经验检索 hook `experience_retrieve`、`crates/xtask` | `docs/EXPERIENCE.md`（面向人的索引）+ `xtask experience-index` 子命令 + 条目模板 | **已实现底座 + 扩展对外索引** |
| B FAQ（P0-04） | `docs/TROUBLESHOOTING.md`、`docs/USER_GUIDE.md`、`docs/OPERATIONS.md` | `docs/FAQ.md`（使用者问答，引用深链，不重复） | **扩展 + 去重分区** |
| C 反馈渠道（P0-05/06,P1-05/06,P2-04） | `CONTRIBUTING.md`、`web/index.html`（纯壳）、`evidence.json`/`integrity.json` | `.github/ISSUE_TEMPLATE/{bug,feature,question}.yml` + Web「复制诊断」+ `docs/PRIVACY.md`（零遥测） | **新增（纯前端 + 文件模板）** |
| D 新手引导（P0-02/03,P1-03） | `just demo`（已有）、`scripts/demo.sh`、`web`「自动演示」、`QUICKSTART.md`、`USER_GUIDE.md`、`just doctor`（已有）、`examples/`（新增策略） | 双轨文档改写 + `examples/policy.toml` + Web 引导区 | **复用 `just demo` + 补双轨与示例** |
| E 前端体验（P1-01/02/07,P2-01/02/05） | `web/index.html` 三屏 + 状态徽章（WASM/证据/服务端已有雏形）、`web/pure_shell_check.mjs`、`web/web.test.mjs` | 引导区/状态板/三态可视化增强/可选动效/诊断按钮；`www/` legacy 标注与下线引用；调整 `pure_shell_check.mjs` | **扩展纯壳前端 + legacy 收敛** |
| F 用户分层（P0-01） | 各文档零散角色描述 | `docs/PRODUCT.md`（单一事实源矩阵）+ 各入口引用 | **新增单一事实源** |
| G 可度量验收（贯穿） | `scripts/acceptance.sh`、`just accept`、`gates.toml`、`crates/xtask --check` 模式 | `scripts/ux_accept.sh`（汇总可自动化项）+ 人工计时模板 | **复用验收框架 + 补 UX 项** |

> 匹配度结论：本主题**没有需要新增后端或改造内核**的部分；主体是「把已有文档/纯壳前端/工具链盘活 + 少量新增文件与子命令」。这保证低风险、可增量、可回滚。

## 1.2 分层组件视图（本主题新增部分高亮）

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam packageStyle rectangle

package "文档层（docs/ 面向人）" {
  [PRODUCT.md\n用户分层单一事实源] as PRODUCT
  [USER_GUIDE/QUICKSTART\n双轨上手] as GUIDE
  [FAQ.md\n使用者问答] as FAQ
  [TROUBLESHOOTING.md\n技术排障权威] as TS
  [EXPERIENCE.md\n经验索引（对外）] as EXPIDX
  [PRIVACY.md\n零遥测策略] as PRIV
  [CONTRIBUTING.md\n反馈处理流程] as CONTRIB
}

package "前端层（web/ 纯壳）" {
  [index.html\n引导/状态/三态/诊断] as WEB
  [web/*.mjs\n纯壳断言/测试] as WEBTEST
  [www/（legacy，非入口）] as WWW
}

package "工具层（Rust xtask / scripts）" {
  [xtask experience-index] as XEXP
  [scripts/ux_accept.sh] as UXACC
  [scripts/demo.sh / just demo] as DEMO
  [just doctor] as DOCTOR
}

package "CI 门禁层" {
  [gates.toml / .githooks / ci.yml] as GATES
  [.github/ISSUE_TEMPLATE/*] as ISSUE
}

cloud "GitHub Issues / mailto（外部）" as GH

WEB --> WEBTEST : 纯壳静态断言
WEB --> GH : 用户手动复制诊断→提 Issue
ISSUE --> GH
EXPIDX --> XEXP : 生成/校验
UXACC --> DEMO : 复用 demo 输出
UXACC --> XEXP
GATES --> XEXP : --check 可选门禁
GATES --> UXACC : 可选门禁
PRODUCT ..> GUIDE : 被引用
GUIDE ..> FAQ : 深链
FAQ ..> TS : 深链（不重复正文）
CONTRIB ..> GH : 流程指向 Issue
PRIV ..> WEB : 零遥测声明

note right of WWW : 保留文件，标 legacy，不再作为入口
@enduml
```

> 说明：本主题**不含**判定内核/服务端节点——它们保持不变；上图为「围绕既有系统的体验外环」。

## 1.3 红线落地矩阵（设计约束 → 校验手段）

| 设计约束 | 校验手段（可执行） |
|---|---|
| 前端纯壳（无业务算法） | `node web/pure_shell_check.mjs`（扩展：诊断按钮不得 `crypto.subtle`/拼 canonical/维护链） |
| 后端零改动 | `just check-arch`（核心零依赖、无反向依赖）保持全绿 |
| 零遥测 | `docs/PRIVACY.md` 声明 + 静态断言 `web` 无外部 `fetch`/埋点（可在 `pure_shell_check.mjs` 增加禁止外链规则） |
| 经验索引不陈旧 | `xtask experience-index --check`（索引计数/字段与实际文件一致，否则非零退出） |
| 三端/示例一致 | `web/web.test.mjs` 的封签断言 + `just demo` 输出与 `gate_decide` 一致 |
| 诚实分栏 | `docs/HONESTY_MATRIX.md` 引用 + M-14 抽样（§4） |

## 1.4 三条主数据流

**① 新手「首个 BLOCK」链路（技术轨 / 非技术轨）**
```plantuml
@startuml
actor "新用户" as U
U -> U : 技术轨: cargo build -> just demo
U -> U : 非技术轨: just web-serve -> 打开页面 -> 点「自动演示」
U -> U : 看到至少一次 BLOCK(红) + 命中原因 + 封签/收据
note right: 判定均由 Rust(core/WASM) 计算; JS 只渲染(fail-closed)
@enduml
```

**② 反馈诊断链路（本地生成，不上传）**
```plantuml
@startuml
actor "使用者" as U
participant "web/index.html(纯壳)" as W
participant "已加载 evidence.json/integrity.json" as EV
cloud "GitHub Issues / mailto" as GH
U -> W : 点「复制诊断信息」
W -> EV : 读版本/commit/后端/WASM状态(仅读取)
W --> U : 显示可复制诊断块(脱敏, 无PII/凭据/明文请求)
U -> GH : 手动粘贴提交(用户决定)
note right: 无上传/无遥测; 敏感字段从不进入诊断块
@enduml
```

**③ 经验沉淀链路（问题→根因→方案→验证）**
```plantuml
@startuml
actor "开发者/AI会话" as D
participant "experiences/**.md(frontmatter+正文)" as EXP
participant "xtask experience-index" as X
participant "docs/EXPERIENCE.md(面向人索引)" as IDX
D -> EXP : 新增/更新经验条目(模板字段)
D -> X : 运行 experience-index --write
X -> IDX : 汇总分类/关键词/计数(与 files 一致)
D -> X : experience-index --check(门禁校验不陈旧)
note right: index.md 由 experience-reuse 机制维护(会话检索); docs/EXPERIENCE.md 面向对外文档
@enduml
```

---

# 二、各模块设计（A–G）

## 2.1 A · 工程经验库

### 2.1.1 目录与复用策略（已定 Q1=A）

- **复用** `.codeartsdoer/experience-reuse/experiences/`（现有 8 分类目录 + `index.md` + frontmatter 规范），**不新建重复经验库**。
- 两类索引用途分工明确：
  - `experiences/index.md`：由 **experience-reuse 机制**（`.manager-history.jsonl` / 经验检索 hook `experience_retrieve`）维护，供**机器/AI 会话检索**（含 quality_score/tier/hit_count 等运行期字段）。
  - `docs/EXPERIENCE.md`：**面向人/对外文档**的索引指引（分类目录树 + 关键词 → 条目、按报错反查），由 `xtask experience-index` 从各条目 frontmatter **只读汇总**生成（不写回 experiences）。

### 2.1.2 条目字段规范（复用现有 frontmatter，向后兼容）

现有条目字段（已核实）：`id / title / category / nature / created_at / updated_at / tags / keywords / problem_patterns / source_sessions / project / severity / quality_score / hit_count / tier / related_experiences`；正文四段 `Scenario / Key Signals / Essence / Approach`。

**四要素映射（spec 要求的「问题→根因→解决方案→验证」）**：

| spec 四要素 | 现字段/段落 | 说明 |
|---|---|---|
| 问题现象 | `Scenario` + `Key Signals` + `problem_patterns` | 现场表现与信号 |
| 根因 | `Essence` | 本质原因 |
| 解决方案 | `Approach` | 处置步骤 |
| 验证方式 | `Approach` 末段 或**新增可选 `## Verification` 段** | 如何确认经验成立/复现 |

**新增可选字段（只增不改，旧条目不强制）**：`related_commits`（可选，提交短哈希列表）、`related_files`（可选，涉及文件路径列表）、`verification`（可选，验证命令/步骤）。旧条目缺这些字段仍合法。

### 2.1.3 索引生成方式（脚本，推荐；手工兜底）

- **推荐：`xtask experience-index`**（复用现有 Rust `factseal-xtask` 工具链，不重复造轮子）：
  - `experience-index --write`：扫描 `experiences/**/*.md` 的 frontmatter（手写最小 TOML/YAML 子集解析，项目已有此风格），生成 `docs/EXPERIENCE.md`（分类分组 + 标题链接 + 关键词索引 + 「条目总数/分类计数」页脚）。
  - `experience-index --check`：重算并与现有 `docs/EXPERIENCE.md` 比对，**不一致即非零退出**（防索引陈旧，可作为可选门禁，见 §4 M-07/M-08）。
  - 接口契约（签名级，不含实现）：`factseal-xtask experience-index [--write|--check] [--root <path>]`。
- **手工兜底**：若暂不加 xtask 子命令，则 `docs/EXPERIENCE.md` 手工维护，但须在文末标注「手工维护，更新时核对计数」，并**仍满足** M-07（索引计数=文件数）。

### 2.1.4 检索方式（复用已有 hook）

- **AI/会话检索**：复用已存在的经验检索 hook（工具 `experience_retrieve`，按 topic 取相关经验）。本设计不新增检索实现，仅在 `docs/EXPERIENCE.md` 说明「如何用关键词/报错反查」。
- **人检索**：`docs/EXPERIENCE.md` 提供「关键词 → 条目链接」的静态索引；并给「常见报错 → 相关经验」反查小表（如 `sqlx libsqlite3`、`WASM i64 BigInt`、`fail-closed`）。
- **跨入口串联（P1-04）**：条目 frontmatter 的 `related_commits/related_files` 提供「经验↔代码/提交」引用；`docs/EXPERIENCE.md` 展示这些引用。

### 2.1.5 条目模板（字段清单，非代码）

新增条目须含：标题(陈述句)、分类、日期、`Scenario`、`Key Signals`、`Essence`、`Approach`（含验证步骤）；推荐填 `keywords/problem_patterns/related_commits/related_files`。模板落 `experiences/.template.md`（或 `docs/EXPERIENCE.md` 附「新增模板」小节），与现有条目风格一致。

### 2.1.6 维护机制（P2-03）

- PR/提交模板提示「是否有可沉淀经验」（`.github/pull_request_template.md` 增一栏，见 §2.3 与 §7）；**不阻塞**但给便捷入口。
- 定期复盘清单（`docs/EXPERIENCE.md` 附「维护清单」小节）：哪些待重验、哪些过时、哪些归档。
- 「待重验」标记：条目可选 `verification_status: valid|stale`（前端仅文档层，新增可选字段，向后兼容）。

## 2.2 B · 用户问题与 FAQ

### 2.2.1 边界与分工（避免重复，P0-04）

| 内容类型 | 权威处 | 责任边界 |
|---|---|---|
| **技术排障**（现象/原因/命令处理：401/403、`/healthz`、stale 重签、WASM 完整性等） | `docs/TROUBLESHOOTING.md`（现状权威） | 唯一维护正文；命令级 |
| **使用者问答**（非技术：我该用哪个入口、为什么被拦、怎么导出证据、数据是否上传） | `docs/FAQ.md`（**新增**） | 面向角色/场景；涉及技术细节时**深链到 TROUBLESHOOTING 锚点，不复制正文** |
| **工程经验**（问题→根因→方案→验证） | `experiences/**`（§2.1） | 面向开发者/AI |

### 2.2.2 合并策略

- `docs/FAQ.md` 每条 = 「问题（大白话）+ 简短回答 + 如需深入→链接到 `TROUBLESHOOTING.md#锚点` 或 `USER_GUIDE.md#锚点`」。
- 同一问题**只在一处写正文**；其余处只引用链接（对应 M-07/M-12 的一致性）。
- `docs/FAQ.md` 顶部声明与 TROUBLESHOOTING 的分工，并给「问题分类导航（上手/判定理解/反馈/部署/隐私）」。

### 2.2.3 归属判定规则

新增问题时按「现象是否涉及命令/配置/版本」→ 是则 TROUBLESHOOTING；「是否是理解/流程/隐私类」→ 是则 FAQ；「是否是工程取舍/踩坑可复用」→ experiences。这条规则写入 `docs/FAQ.md` 与 `CONTRIBUTING.md`。

## 2.3 C · 反馈渠道（零后端、零遥测）

### 2.3.1 GitHub Issue 模板（`.github/ISSUE_TEMPLATE/`）

采用 **GitHub Issue Forms**（`.yml`），与 spec 指定的文件名一致：`bug.yml` / `feature.yml` / `question.yml`（+ 可选 `config.yml` 关闭 blank issue、给出 FAQ/文档链接）。

各模板**字段清单**（设计级，非完整 YAML）：

- **bug.yml**（label: `bug`）：`markdown`(引导脱敏) → `textarea`现象 → `textarea`期望 → `textarea`复现步骤 → `input`环境(OS/版本) → `dropdown`渠道(cli/mcp/web/http) → `textarea`日志/报错(脱敏) → `checkboxes`「我确认已脱敏、未贴密钥/PII」。
- **feature.yml**（label: `enhancement`）：`textarea`使用场景 → `textarea`期望能力 → `textarea`当前绕行 → `dropdown`影响角色(技术/非技术)。
- **question.yml**（label: `question`）：`input`问题摘要 → `dropdown`分类(上手/判定理解/反馈/隐私) → `textarea`详情 → `markdown`「常见问题见 FAQ/TROUBLESHOOTING」。
- 三类模板均在顶部 `markdown` 硬提示：**「请勿粘贴密钥、真实凭据、真实 PII；敏感信息务必脱敏」**，并设「脱敏确认」checkbox（对应 M-04/M-06 精神）。

### 2.3.2 应用内「复制诊断信息」按钮（纯壳、本地生成、不上传）

- **触发**：`web/index.html` 增加「反馈/复制诊断」按钮（降级态也可见，见 §3.3）。
- **诊断块数据结构（JSON-like schema，字段表）**——**只读既有已渲染状态与已加载 `evidence.json`/`integrity.json`，不判定、不算封签**：

| 字段 | 示例/来源 | 是否含敏感 | 说明 |
|---|---|---|---|
| `version` | 构建版本（来自 `integrity.json` 或注入） | 否 | 版本号 |
| `commit` | `evidence.json` 的 commit | 否 | 短哈希 |
| `channel` | 当前入口 `web` | 否 | 渠道 |
| `page` | `index`/`timeline` | 否 | 当前页 |
| `backend_mode` | `local-wasm` / `server` | 否 | 当前判定模式 |
| `wasm_state` | `loading`/`ready`/`failed` | 否 | WASM 状态 |
| `server_state` | `off`/`on`/`unreachable` | 否 | 服务端可达性 |
| `last_error` | 最近错误摘要（脱敏，仅类型/简短信息） | 否（脱敏） | 不含堆栈敏感参数 |
| `last_verdict` | `allow`/`block`/`review` | 否 | 最近一次结论（仅结论词） |
| `last_seal_prefix` | 封签前 12 位（**取 WASM 已算出的封签**，不自行计算） | 否 | 仅前缀 |
| `gates` | `evidence.json` 门禁名+状态 | 否 | 证据概览 |
| `generated_at` | 时间戳 | 否 | 生成时间 |

- **显式禁止字段（forbidden，永不进入诊断块）**：真实 PII、凭据/密钥、完整操作对象明细、请求明文字段、原始业务内容、可反查个人标识、任何完整原始请求体（对应 M-06/M-13）。
- **流程**：本地拼装 → 显示可复制文本框 → 用户**手动**复制并粘贴到 GitHub Issue / `mailto`；**不自动上传、不后台发送**（M-11 抓包应为 0 外发）。
- **纯壳约束**：诊断块只「读数 + 展示」，**不重算封签**（封签前缀取自 WASM 返回值）；`pure_shell_check.mjs` 增加断言：诊断逻辑不得含 `crypto.subtle` / `factseal-gate/v1|op=` / 自行维护链。

### 2.3.3 `mailto` 占位（已定 Q5）

- 在 `docs/FAQ.md` / `CONTRIBUTING.md` / 诊断块附「可选邮箱反馈」为 `mailto:` **占位**，地址以 `TBD` 明确标注（Q5：暂只用 GitHub Issues，mailto 地址待补）。不硬编码失效地址，避免用户点击无响应。

### 2.3.4 零遥测 / 不采集（已定 Q4=A）

- 新增 `docs/PRIVACY.md`（**数据隐私策略**）：明示「**默认零遥测、完全不采集任何使用数据**；不提供 opt-in、不提供聚合、不向远端发送使用数据」，并列出「不采集」清单（真实 PII、凭据、业务明文、原始操作明细、可反查标识、判定/操作计数等遥测）。
- **无后端、无埋点**：本设计不新增任何服务端采集；`web` 不含向外部域名的 `fetch`/埋点（`pure_shell_check.mjs` 可加「禁止外部 connect-src / 外链脚本」断言，与既有 CSP 一致）。
- **对应 R-PE-P2-04**：明确**不实现** opt-in 聚合；`docs/PRIVACY.md` 记录「若未来需要采集须先评审修改本策略」（与 spec 一致）。

## 2.4 D · 新手引导与上手路径

### 2.4.1 双轨 5 分钟路径（P0-02）

- **技术轨**（面向 A1/A2/A3）：改写 `QUICKSTART.md` / `docs/USER_GUIDE.md` 为「**一条线性可照做路径**」：
  1. 前置检查：`just doctor`（已存在，扩展为检查 rust/node/python3 + wasm 产物，见 §2.4.4）；
  2. `cargo build --offline`；
  3. `just demo`（**复用已存在的 `just demo` = `factseal demo`**）→ 看到 `BLOCK` + `ALLOW` + 审计链封签相连；
  4. 可选：`just web-serve` / MCP `factseal integrate`。
- **非技术轨**（面向 B1/B2）：改写为「**打开网页 → 点自动演示 → 看懂一次拦截**」：
  1. `just web-serve`（已存在，`node scripts/serve.mjs 8765 web`）；
  2. 浏览器打开 `127.0.0.1:8765`，进引导区（§3.1）；
  3. 点「自动演示」→ 依序看到放行/拦截/复核三态卡，其中至少一张红色 `BLOCK` + 命中原因 + 封签。
- 两条轨道互不依赖（非技术轨不要求先 build，用预构建 `web/pkg` 已在仓库内）。

### 2.4.2 一键 demo（P0-03，复用现有）

- **CLI**：`just demo`（既有，输出一拦一放 + 审计链）。本设计只**验收其输出含 `BLOCK`**（M-03）。
- **Web**：`web/index.html` 既有「▶ 自动演示」按钮（`#demoBtn`）逐个跑 4 个预设场景；本设计**增强可见性**（引导区指向它、末尾给「你刚看到了一次拦截」的收尾提示）。
- **端到端（可选）**：`scripts/demo.sh`（CLI + 本地服务端判定/审计）保留，作为进阶演示。

### 2.4.3 示例策略与示例数据（P1-03）

- **示例策略**：新增 `examples/policy.toml`（复用现有 policy toml 结构：`[gate] refund_cap_cents / allowed_ops`、`[cmdguard] cmd_enabled / cmd_extra_deny`）。加载方式：CLI `factseal decide-policy --policy examples/policy.toml ...`；Web 策略台 `policyIn` 预填该示例（现值已内联同类示例，改为与 `examples/policy.toml` 同源文案）。
- **示例场景**：Web `SCEN`（4 预设，已存在）+ CLI demo 内置场景，**与真实判定同源**（调用同一 WASM/核心），确保「示例结论 = 真实结论」。
- **示例数据虚构化**：示例中使用明显虚构数据（如「张三/示例单号 EXAM-0001」），避免误用真实 PII（对应 R-PE-P1-03 d）。

### 2.4.4 前置检查（`just doctor` 扩展）

  - 现有 `just doctor` 已打印 `core.hooksPath` 与 `gates --list`。**扩展**为同时检查：`cargo`/`node`/`python3` 是否存在、`web/pkg/*.wasm` 是否就绪、`web/integrity.json` 是否存在；缺失时打印「一键修复提示」。文档中前置步骤改为「先跑 `just doctor`」（对应 R-PE-P0-02 c 与 M-01/M-02 的前置单列）。

## 2.5 E · 前端体验优化（纯壳）

> 铁律：JS 里出现任何「算」的逻辑就是 bug（判定/拼串/摘要/链/校验一律回归 Rust）。本模块**只做 UI/状态/引导/诊断展示**，判定与封签仍全部经 WASM。

### 2.5.1 首页引导区（P1-01）

- 在 `web/index.html` 首屏加「引导区」（可收起，`localStorage` 记忆已读；无存储降级为每次显示，不报错）：
  - 一句话「这是什么」：AI 动手前先过闸门。
  - 「我该点哪」：指向主操作「选场景 → 过闸门」与「▶ 自动演示」。
  - 「会看到什么」：红/黄/绿三态卡 + 命中原因 + 可复制收据。
- 引导区为**纯静态文案 + DOM**，不含业务算法。

### 2.5.2 状态提示与三态状态机（P1-01，承接 L3 fail-closed）

- 既有状态徽章（`wasmChip`/`evChip`/`srvChip`）增强为「状态板」，并定义明确状态机：

```plantuml
@startuml
[*] --> Loading : 页面加载/init()
Loading --> Ready : WASM 就绪(audit_reset 成功)
Loading --> Failed : WASM 加载抛错
Ready --> ServerMode : 用户开启服务端模式
ServerMode --> Ready : 关闭服务端模式
ServerMode --> Degraded : 服务不可达
Ready --> Degraded : 服务不可达(仅server模式)
Failed --> Failed : 显示「已禁止操作(fail-closed)」+ 反馈入口仍可用
Degraded --> Degraded : 显示降级原因 + 反馈入口仍可用
@enduml
```
- **Failed/Degraded 绝不放行**：主按钮禁用或标记「已禁止操作」，并在结果卡显示明确原因（继承 L3）；反馈/诊断按钮在降级态**仍可用**（R-PE-P0-06 c）。

### 2.5.3 三态可视化增强（P1-02）

- 三态呈现**颜色 + 图标 + 文字**三重冗余（色盲友好），文字标签「ALLOW / BLOCK / REVIEW（放行/拦截/待复核）」。
- 非放行展示命中规则号 + 原因；放行明确「未命中任何拦截规则」而非空白。
- 可展开「收据摘录（脱敏）+ 封签前缀 + 复制」。
- 文案纪律：REVIEW 不得写成放行/拦截；规则/启发式拦截不得写成「形式化证明阻挡」（继承 L1/L5）。

### 2.5.4 可选动效（P2-01）

- 仅用**纯 CSS 过渡**（现有 `@keyframes strike` 已存在），不引重型框架；**尊重 `prefers-reduced-motion`** 媒体查询回退到无动效。
- 视频/录屏引导为**可选**，须本地静态资源（不拉外部未签名资源，保持 CSP/SRI）；关闭动效/不加载视频后全部功能可用。
- 结论：动效非功能前提（M 验收不以动效为条件）。

### 2.5.5 `www/` legacy 与 `pure_shell_check.mjs` 调整（P1-07，已定 Q2=A）

- **保留文件、标 legacy**：`www/index.html` 顶部加显式注释/横幅「legacy，非入口、不再维护；主入口为 `web/`」。
- **下线引用**：改写/移除以下处对 `www/` 的入口引用——`README.md`、`README.zh-CN.md`、`QUICKSTART.md`、`docs/USER_GUIDE.md`、`docs/DEMO_SCRIPT.md`（其 `python3 -m http.server ... --directory www` 改为指向 `web`）、`Justfile`（`web-serve` 已指向 `web`，核对）、`scripts/*`。
- **调整 `web/pure_shell_check.mjs`**：当前它把 `www/index.html` 也纳入 CSP/SRI 校验。因 www 已 legacy，改为——**不再把 www 作为主入口校验**；保留一条「若 `www/` 存在则须含 legacy 标记」的软检查（可选），或移除 www 分支。`web/web.test.mjs` 对 `web/index.html` 的纯壳断言**保留并加强**（诊断逻辑不得含算法）。

### 2.5.6 纯壳 / CSP / SRI / 无障碍约束

- **CSP 不放松**：新增内容不得引入外部 `connect-src`/外链脚本；诊断按钮不得调用外部域名。
- **SRI**：若诊断逻辑独立为 `web/diagnostics.mjs`，其 `<script>` 须带 SRI；优先**内联**到 `index.html` 以减少 SRI 维护面（见 §9 取舍 Q3）。
- **无障碍（P2-05）**：引导区/按钮须键盘可达、具 `aria-label`、对比度达标；窄屏可用（现有 `@media` 已有）。
- **web-wasm 导出面不动**：诊断块只读 DOM 与 `evidence.json`/`integrity.json`，**不新增 WASM 导出**（保持导出面稳定；如确需读封签前缀，取自页面已由 WASM 算好的值）。

## 2.6 F · 用户分层矩阵（单一事实源）

- 新增 `docs/PRODUCT.md` 承载「用户分层 × 入口 × 首个效果 × 可完成任务 × 不适用场景」矩阵，作为**单一事实源**；`README*` / `docs/USER_GUIDE.md` / `web` 引导区 / `docs/FAQ.md` **只引用不复制**（对应 R-PE-P0-01）。

| 层 | 角色 | 首选入口 | 首个效果 | 可完成 | 不适用 |
|---|---|---|---|---|---|
| 技术 | A1 开发者 | CLI + `just demo` + Web 控制台 | 一次 BLOCK + 收据 | 本地判定/读证明/看封签 | 不制定合规规则本身 |
| 技术 | A2 DevOps/SRE | HTTP 服务端 + `scripts/` + `/healthz` `/metrics` | 服务端判定+审计 | 部署/启停/备份回滚/健康检查 | 不判业务规则对错 |
| 技术 | A3 AI 平台开发者 | MCP 执行前钩子 + HTTP/SDK | AI 动手前被拦/放行 | 挂执行前钩子/接 HTTP/取整体收据 | 不承担编排调度 |
| 非技术 | B1 合规官/风控 | Web 控制台（三屏）+ 合规包导出 | 看懂某次拦截为何+证据 | 审阅策略/导出证据/提规则需求 | 不跑命令/不改代码/不判业务真实性 |
| 非技术 | B2 审计员 | Web 控制台 + 时间线 + 导出 | 检索/验签/复核留痕 | 按维度查留痕/复核/导出合规包 | 不做技术部署 |

## 2.7 G · 可度量验收实现映射

见 §四（M-01 ~ M-14 逐项给出可执行检查方式）。

---

# 三、前端交互与页面线框（文字描述）

## 3.1 `web/index.html` 区域线框（自上而下）

```
┌───────────────────────────────────────────────────────────────┐
│ Header: [鉴] 鉴真·合规闸门          [时间线][WASM状态][证据][服务端模式:关] │  ← 状态板(§2.5.2)
├───────────────────────────────────────────────────────────────┤
│ 引导区(可收起, §2.5.1): 这是什么 / 我该点哪 / 会看到什么  [收起×]        │
├──────────────────────────────┬────────────────────────────────┤
│ ① AI 想干什么?               │ ② 发票 Receipt(可复核)           │
│  [场景A][场景B][场景C][场景D] │  已机械验证 / 依赖假设 / 不覆盖   │
│  [▶ 自动演示] [过闸门]        │  + 封签前缀 + [复制发票JSON]      │
│  [结果卡: 红/黄/绿 + 原因]    │                                  │
├──────────────────────────────┴────────────────────────────────┤
│ ③ 三屏 Tab: [策略] [守卫台] [审计链]                            │
├───────────────────────────────────────────────────────────────┤
│ ④ 凭什么可信(Lean/Kani/证据/三端同源)                            │
├───────────────────────────────────────────────────────────────┤
│ ⑤ 反馈: [复制诊断信息] [去提 Issue] [mailto(待补)]   ← §2.3.2   │
└───────────────────────────────────────────────────────────────┘
```

## 3.2 Web「自动演示」交互序列

1. 点「▶ 自动演示」→ 清空审计（`audit_reset`）。
2. 依次载入 4 预设场景（退5千/退5万/导出含身份证/未授权脚本），逐个 `runScenario`。
3. 每步：WASM 判定 → 结果卡上色（绿/红/黄）→ 发票卡填三栏 + 封签前缀 → 审计链追加一行。
4. 末尾收尾提示：「你刚看到了一次红色 BLOCK —— 这就是『事中拦截』」。

## 3.3 诊断复制交互序列

1. 用户点「复制诊断信息」。
2. 前端读 DOM 状态 + `evidence.json`/`integrity.json`（只读），组装诊断块（§2.3.2 schema，**脱敏**）。
3. 弹出可复制文本框（`textarea` 只读），旁边给「去 GitHub Issue（预填模板）」链接与「mailto（待补）」。
4. 用户手动复制 → 到 Issue 粘贴。**全程无上传**。

## 3.4 状态机（WASM/服务可用性）

同 §2.5.2 PlantUML：`Loading → Ready ↔ ServerMode`、`Loading → Failed`、`ServerMode → Degraded`；**Failed/Degraded 显示「已禁止操作」且反馈入口可用**。

## 3.5 `www/` legacy 呈现

- `www/index.html` 顶部横幅：**「本页为 legacy 演示模板，非产品入口、不再维护；请使用 `web/`（`just web-serve` 打开）」**；保留其余内容原样，不参与主入口。

---

# 四、验收实现映射（M-01 ~ M-14）

> 目标：把 spec §5 的量化指标落成**可执行检查**（命令/脚本/人工步骤），供评审与发布逐项核对。自动化项尽量并入 `scripts/ux_accept.sh`，人工项给「步骤 + 记录模板」。

| 指标 | 检查方式（命令/脚本/人工） | 通过判据 | 关联 | 自动化 |
|---|---|---|---|---|
| M-01 首 BLOCK ≤5min（技术轨） | 人工计时：干净环境按 `QUICKSTART` 技术轨照做（先 `just doctor`），记录耗时 | 至看到 `just demo` 的 `BLOCK` 用时 ≤ 5min | P0-02 | 人工（模板） |
| M-02 首拦截 ≤5min（非技术轨） | 人工计时：`just web-serve` → 打开 → 自动演示 → 首张红卡 | 用时 ≤ 5min | P0-02 | 人工（模板） |
| M-03 一键 demo 必现 BLOCK | `just demo 2>&1 \| grep -q BLOCK`；Web 人工点「自动演示」看红卡 | CLI 命中 BLOCK；Web 见红卡 | P0-03 | 半自动 |
| M-04 Issue 三模板 | `bash scripts/ux_accept.sh` 内：`test $(ls .github/ISSUE_TEMPLATE/*.yml \| wc -l) -ge 3` | ≥3（bug/feature/question） | P0-05 | 自动 |
| M-05 反馈入口 ≤2 点击 | 人工：首页与降级态各点选至反馈入口 | ≤2 次点击，且降级态可达 | P0-06 | 人工 |
| M-06 诊断无敏感 | `scripts/ux_accept.sh`：静态扫描诊断逻辑/样例，命中敏感模式即失败；抽样人工复制核对 | 0 项真实 PII/密钥/明文 | P0-06 | 半自动 |
| M-07 经验索引不陈旧 | `cargo run -q -p factseal-xtask -- experience-index --check` | 退出码 0（计数/字段一致） | P0-07 | 自动 |
| M-08 条目四要素完整 | 同上 `--check`（模板字段非空校验） | 100% 收录条目含问题/根因/方案/验证 | P0-07/08 | 自动 |
| M-09 三态色盲友好 | 人工去色 + 键盘走查 | 三态均有文字/图标冗余 | P1-02 | 人工 |
| M-10 示例可改结论变 | 改 `examples/policy.toml` 上限后复跑 `decide-policy` | 结论随阈值翻转（非硬编码） | P1-03 | 半自动 |
| M-11 零遥测 | `scripts/ux_accept.sh`：断言 `web/*.html,*.mjs` 无外部 `fetch`/埋点；人工抓包辅助 | 未 opt-in 场景 0 外发 | P1-06 | 半自动 |
| M-12 入口唯一（下线 www） | `scripts/ux_accept.sh`：`grep -r "directory www\|www/index.html" README* docs Justfile scripts \| grep -v legacy` 期望空 | 除 legacy 说明外 0 入口引用 | P1-07 | 自动 |
| M-13 不采集清单明确 | `scripts/ux_accept.sh`：`grep -q "不采集" docs/PRIVACY.md` | 策略含显式不采集清单章节 | P1-06 | 自动 |
| M-14 诚实分栏一致 | 人工抽样评审引导/demo/前端文案；`typos` 辅助 | 无「证明=合规无疑」「启发式=已证明」 | L1/L5 | 人工 |

### 4.1 `scripts/ux_accept.sh`（新增，职责边界）

- **只做**上述可自动化/半自动项（M-03/04/07/12/13 + M-06/M-11 的静态断言）；输出 PASS/FAIL 汇总，非零退出即失败。
- **不做**任何判定/封签计算（复用 `just demo`/`xtask` 输出来判断）。
- 可选：并入 `scripts/acceptance.sh` 末尾，或在 `gates.toml` 新增 `ux-accept`（stage=ci，默认可选），避免拉长既有必过门禁（见 §9 取舍 Q4）。

### 4.2 人工计时模板（M-01/M-02）

- 提供 `docs/EXPERIENCE.md` 或验收说明中的「5 分钟上手计时记录表」：`环境前置(是否已装 rust/node) / 起止时间 / 是否 ≤5min / 卡点`；前置未装时**单列准备耗时**，保持诚实（对应 spec §5 说明）。

---

# 五、风险与回滚

| 风险 | 触发点 | 缓解（设计层约束） | 回滚 |
|---|---|---|---|
| 文档漂移（FAQ/TS/USER_GUIDE 各写一份） | 多文档复制正文 | §2.2 唯一权威+深链；M-12 校验 | git revert 单文件 |
| 经验索引陈旧 | 加了条目没重生成 | `experience-index --check` 门禁（M-07） | 重新 `--write` |
| 前端破坏纯壳（引入业务算法） | 诊断/可视化顺手在 JS 算 | `pure_shell_check.mjs` 扩展断言；`web.test.mjs` | revert `web/` 改动 |
| www 误引 / 死链 | 漏改某处引用 | M-12 grep 校验；legacy 横幅 | 恢复引用 |
| 诊断块泄漏敏感 | 组装时带入原始请求 | forbidden 字段清单 + 静态扫描（M-06） | 修正字段 |
| 降级态误放行（破坏 L3） | 状态机写错 | 状态机图 + 结果卡硬文案 | revert |
| 新增脚本引入外链/遥测（破坏 L6） | 图方便加统计 | 无后端、CSP、M-11 静态断言 | 移除 |

> **回滚总策略**：本主题所有改动为**文档 / 纯壳前端 / 脚本 / xtask 子命令 / CI 编排**，**不触核心/服务端/导出面**；任一处可独立 `git revert`，不影响判定与证据链，回滚零风险。前端保留改动前后的 `index.html` 对比即可。

---

# 六、不做的事（非目标，与 spec §6 对齐）

1. 不改判定内核 / 形式化证明 / 封签算法 / 三端一致语义（`core`/`evidence`/`service` 零改动）。
2. 不新增后端服务、不引入遥测/埋点、不采集任何使用数据（`docs/PRIVACY.md` 声明零遥测）。
3. 不做营销官网 / 增长 / 社区运营系统。
4. 不做基于大模型的「智能客服/自动答疑」替代确定性 FAQ/经验库。
5. 不承诺硬 SLA；仅公开反馈处理流程与去向（写 `CONTRIBUTING.md` / 反馈模板）。
6. 不做合规认证背书。
7. 不重写既有文档结构（以「整合去重 + 补缺口」为主）。
8. 不实现 opt-in 数据聚合（R-PE-P2-04 已否决）。

---

# 七、涉及文件清单（新增 / 修改）

| 文件 | 类型 | 对应需求 | 说明 |
|---|---|---|---|
| `docs/PRODUCT.md` | **新增** | F / P0-01 | 用户分层单一事实源矩阵 |
| `docs/FAQ.md` | **新增** | B / P0-04 | 使用者问答（深链 TS，不重复） |
| `docs/EXPERIENCE.md` | **新增** | A / P0-07/08,P1-04 | 面向人的经验索引（xtask 生成/校验） |
| `docs/PRIVACY.md` | **新增** | C / P1-06 | 零遥测、不采集边界 |
| `examples/policy.toml` | **新增** | D / P1-03 | 示例策略（与真实判定同源） |
| `.github/ISSUE_TEMPLATE/{bug,feature,question}.yml`（+`config.yml`） | **新增** | C / P0-05 | Issue Forms 三模板 |
| `.github/pull_request_template.md` | **新增/改** | A / P2-03 | 提示沉淀经验（不阻塞） |
| `web/index.html` | **改** | E / P1-01/02 | 引导区/状态板/三态可视化/诊断按钮/可选动效 |
| `web/pure_shell_check.mjs` | **改** | E / P1-07,L6 | www legacy 调整 + 诊断/外链断言 |
| `web/web.test.mjs` | **改** | E / P1-02 | 纯壳断言加强（诊断不得含算法） |
| `www/index.html` | **改** | E / P1-07 | 加 legacy 横幅（保留文件） |
| `README.md` / `README.zh-CN.md` / `QUICKSTART.md` | **改** | D/F / P0-02 | 双轨路径 + 引用 PRODUCT/EXPERIENCE + 下线 www |
| `docs/USER_GUIDE.md` | **改** | D / P0-02 | 双轨 5 分钟 + 前置 `just doctor` |
| `docs/DEMO_SCRIPT.md` | **改** | E / P1-07 | `--directory www` → `web` |
| `CONTRIBUTING.md` | **改** | C / P1-05,Q9 | 反馈渠道 + 处理流程 + 不承诺 SLA + 脱敏要求 |
| `Justfile` | **改** | A/D/G | 新增 `experience-index`、`ux-accept` 目标；核对 `demo`/`doctor`/`web-serve` |
| `crates/xtask/src/main.rs` | **改** | A / P0-07 | 新增 `experience-index [--write\|--check]` 子命令 |
| `scripts/ux_accept.sh` | **新增** | G / M-03..M-13 | UX 验收汇总（可自动化项） |
| `scripts/acceptance.sh` | **改（可选）** | G | 末尾并入 `ux_accept` |
| `gates.toml` | **改（可选）** | G | 注册 `experience-index --check` / `ux-accept`（默认可选） |
| `CHANGELOG.md` | **改** | — | 记录本主题新增/变更 |

> 说明：以上「可选」项（acceptance 并入、gates 注册）由用户拍板（§9 取舍 Q4）决定是否纳入必过门禁；无论如何，`ux_accept.sh` 与 `experience-index --check` 均**可独立手动运行**，不影响其验收价值。

---

# 八、与需求条目的映射（抽查完整性）

| spec 需求 | 设计落点 |
|---|---|
| R-PE-P0-01 用户矩阵 | §2.6 + `docs/PRODUCT.md` |
| R-PE-P0-02 双轨 5 分钟 | §2.4.1/2.4.4 + `USER_GUIDE`/`QUICKSTART` |
| R-PE-P0-03 一键 demo/首 BLOCK | §2.4.2（复用 `just demo`） |
| R-PE-P0-04 统一 FAQ | §2.2 + `docs/FAQ.md` |
| R-PE-P0-05 Issue 三模板 | §2.3.1 + `.github/ISSUE_TEMPLATE/*` |
| R-PE-P0-06 应用内反馈+诊断 | §2.3.2 + `web/index.html` |
| R-PE-P0-07 经验库+索引 | §2.1（复用 experiences + `docs/EXPERIENCE.md`） |
| R-PE-P0-08 经验字段规范 | §2.1.2/2.1.5 |
| R-PE-P1-01 首页引导/状态 | §2.5.1/2.5.2 |
| R-PE-P1-02 三态可视化 | §2.5.3 |
| R-PE-P1-03 示例策略/数据 | §2.4.3 + `examples/policy.toml` |
| R-PE-P1-04 经验关联检索 | §2.1.3/2.1.4 |
| R-PE-P1-05 反馈闭环 | §2.3 + `CONTRIBUTING.md` |
| R-PE-P1-06 零遥测数据策略 | §2.3.4 + `docs/PRIVACY.md` |
| R-PE-P1-07 www/web 取舍 | §2.5.5 + `pure_shell_check.mjs` |
| R-PE-P2-01 动效/视频 | §2.5.4 |
| R-PE-P2-02 非技术简化视图 | P2 预留（§3 引导区先做，专用视图后续，见 §9 Q5） |
| R-PE-P2-03 经验维护机制 | §2.1.6 + PR 模板 |
| R-PE-P2-04 opt-in 聚合 | **不实现**（§2.3.4，已否决） |
| R-PE-P2-05 多语言/无障碍/移动端 | §2.5.6 + P2 迭代 |
---

# 九、需用户确认的设计取舍（各含推荐；默认按推荐，可一句「按推荐」确认）

**Q1 · 经验索引生成方式**
- A) 新增 `xtask experience-index [--write|--check]` 子命令生成/校验 `docs/EXPERIENCE.md`（复用现有 xtask 工具链）**【推荐：可持续、可门禁防陈旧】**
- B) 纯手工维护 `docs/EXPERIENCE.md`
- 反悔成本：A→B 仅删子命令；B→A 需补脚本。默认 **A**。

**Q2 · FAQ 落地形态**
- A) 新建 `docs/FAQ.md`（使用者问答），与 `TROUBLESHOOTING.md`（技术排障）分工、深链去重 **【推荐：边界清晰、不重复】**
- B) 全部并入 `TROUBLESHOOTING.md`、不新建 FAQ
- 默认 **A**。

**Q3 · 应用内诊断按钮实现（与 SRI 相关）**
- A) 内联进 `web/index.html`（纯壳，减少 SRI 维护面）**【推荐】**
- B) 独立 `web/diagnostics.mjs`（须为其 `<script>` 配 SRI，且诊断逻辑不得含业务算法）
- 默认 **A**。

**Q4 · UX 验收是否纳入必过门禁**
- A) `scripts/ux_accept.sh` 独立可跑，**不**并入必过门禁（避免拉长 CI；仍可手动/按需跑）**【推荐】**
- B) 在 `gates.toml`（stage=ci）注册 `ux-accept` 作为必过门禁
- 默认 **A**（后续若要求「UX 项也红灯阻断」再切 B）。

**Q5 · 非技术简化视图（R-PE-P2-02）时机**
- A) 本次仅做首页引导区（§2.5.1/§3.1），**专用简化视图留 P2 迭代** **【推荐：先低成本见效】**
- B) 本次直接交付面向合规官/风控的专用简化视图
- 默认 **A**。

> 说明：以上默认按推荐取值，已贯穿正文相应小节（§2.5.6 / §4.1 / §八 引用的 Q3/Q4/Q5 即指本章）。如无异议回复「按推荐」即可；如需调整请指名 Q1–Q5。
