# 鉴真 · 合规闸门 —— 技术设计与实现方案

> 本文档由 `spec.md`（需求规格，803 行 / 六章）翻译而来，只描述「怎么做」，不重复「做什么」。
> 命题：AI + 安全可信；题眼：从事后补救到事中拦截。
> 验证选型：Lean 4（逻辑/规格层，主力）+ Kani（运行时安全层），两层互补、不重叠，均离线预跑。

---

# 零、先厘清两处关键概念边界（避免设计跑偏）

在动笔做架构之前，必须先讲清两件容易被含糊掉的事，否则后面的设计会站不住：

## 0.1 存量代码 ≠ 本需求：这是「换领域」，不是「改字段」

本仓库 `crates/` 下的存量代码是 **FactSeal · 事实封签**（一句话：**事后**核验「AI 说的和它给的，是不是一回事」）：

- `crates/core`：`Claim`（声明字段 vs 实际样例）/ `Audit`（AI 回答 vs 原始材料），`Verdict = Pass / Fail / NotEvaluated`，规则如「样例非空」「字段列数一致」「数字必须在原文找到」。
- `crates/evidence`：纯 Rust、**零依赖 SHA-256** 封签与复核。
- `crates/cli`：`check / audit / seal / verify` 四条子命令。

而 `spec.md` 要求的是 **合规闸门**（一句话：**事中**拦截「AI 动手前，这个操作准不准做」）：

- 输入是 `Operation Request`（一次**将做未做**的操作意图，含 channel / amount / data_fields / hook_context），不是已完成的声明或文本。
- 输出是 `Verdict = allow / block / review` 三态，语义是**操作前放行/拦截**，不是事后 Pass/Fail。
- 核心是「执行前钩子强制 + 形式化证明」，不是「把数字拽回原文核对」。

**结论（本文最重要的判断）：两者相关但不同领域，不是同一个东西换个字段名。** 因此：

- `evidence`（SHA-256 封签 + 复核）**100% 可复用**——封签算法与被封签对象无关，只是把「对文件字节封签」变成「对证据包规范字节封签」。
- `core` 的**设计哲学可复用**（纯函数、无 IO、同输入同输出、可穷举），但**领域模型必须重写**：`Claim/Audit` + 三态 `Pass/Fail/NotEvaluated` → `OperationRequest/Policy` + 三态 `allow/block/review`。
- `cli` 的**编排分层可复用**（子命令只调下层），但**子命令语义全新**（`check → decide`、删 `audit`）。
- Lean / Kani 的**方法论参考 `~/Code/Rust/assay`**（`lean/FiresSpec.lean` + `Parity.lean` + `crates/gates/src/ruleparity.rs`），规格内容按合规规则重写。

一句话：**复用「存证 + 纯判定 + 可穷举」这套骨架与哲学，换掉「验什么、拦什么」的领域内核。**

## 0.2 证明工具的能力边界：证什么、不证什么

这是对外话术与文档必须一致的红线（对应 spec §4.6、§5.2 第 10 条），也是「双层分工」的由来：

| 层 | 工具 | 能证的 | **不能证的** |
|---|---|---|---|
| 逻辑/规格层 | Lean 4 | ①规格独立于实现；②规则集合自身性质（无矛盾、互斥、边界完备、放行即合规）；③**实现与独立规格的穷举对账一致**（实现忠实于规格） | 规则本身是否符合现实业务/法律 |
| 运行时安全层 | Kani | 处理**不可信外部输入**的 Rust 代码对任意输入不 panic、不溢出、不越界、无 unsafe、三态总有确定返回 | 规则本身是否正确、是否合法 |

**关键区分（必须写进演示与答辩）**：

- **「实现与规格一致」≠「规则对」**。Lean 对账证明的是「Rust 代码忠实执行了 Lean 那套规则」；如果规则本身（阈值设错、漏了一条该拦的场景）是错的，两侧会**一起错**、对账照样通过。所以「证明通过」永远**不等于**「合规无疑」，规则正当性归合规官/法务。
- **「证明」≠「AI 觉得没问题」**。形式化证明是机器可复核的确定性结论，不依赖模型意愿，这正是闸门不可被「再读一遍规则」替代的根。
- **Kani 的家场是「不可信输入解析 + 数值比较」**：操作请求来自 AI 工具/浏览器，属不可信输入，手写解析器一旦切片越界就 panic，这正是 Kani 该证的地方。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能（可直接复用或高度相似）

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 判定结果附 SHA-256 封签、可复核、篡改可发现（spec §5.4、§6.5） | `evidence::seal` / `evidence::verify`，纯 Rust 零依赖 SHA-256，含标准向量测试 | `crates/evidence/src/lib.rs` | 100%（算法复用；被封签对象需改为证据包规范字节） |
| 「纯判定层、无 IO、同输入同输出、可被穷举/单测/第三方复核」的架构哲学（spec §4.2、§4.6） | `core` 只认输入、纯函数、`run(rules, input) -> Vec<Finding>` 求值骨架 | `crates/core/src/lib.rs`（`Rule` trait / `run`） | 75%（求值与「规则集合逐条求值」骨架复用；`Claim` 领域模型不复用） |
| 命令式编排、参数解析只调下层、业务不落在 CLI 层 | `cli` 子命令分发 + 薄壳解析 | `crates/cli/src/main.rs`（main 分发） | 50%（分发骨架复用；子命令语义全换） |
| 「规则登记一处、加规则只改一处」的规则组织方式 | `core::default_rules()` 集中登记 | `crates/core/src/lib.rs` | 75%（登记模式复用；规则内容全换） |

说明：`evidence` 是唯一「算法级 100% 复用」的模块，直接成为新证据包封签内核，不需改动其 SHA-256 实现与测试向量。

### 1.1.2 需要扩展的功能（部分匹配，需在存量上改造）

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
|---|---|---|---|
| 三态判定 `allow / block / review`，且「拦截优先」（spec §5.3.1 第 5 条、§6.4） | 存量 `Verdict = Pass / Fail / NotEvaluated` | **语义不同**：存量是「合格/不合格/无法评价（事后）」；需求是「放行/拦截/待人工（事中）」，且需 `block > review > allow` 优先级合并 | 新建 `Verdict` 枚举与「多规则结论合并」函数（拦截优先），不复用 `Pass/Fail` 命名，避免语义误读 |
| 规则求值输入改为「操作请求」 | 存量输入 `Claim`/`Audit` | 输入载体完全不同：新输入含 `amount`、`data_fields`（PII 标记）、`operation_type`、`channel`、`hook_context` | 新增 `OperationRequest`；规则 trait 改为 `fn eval(&self, req) -> RuleOutcome` |
| 封签对象从「文件字节」改为「证据包规范字节」并可复核篡改（spec §5.4.2） | `evidence::seal(bytes)` 通用字节封签 | 算法不变，差异在「证据包如何规范化成确定字节序」（字段顺序、编码、PII 掩码） | 在 `evidence` 之上加 `canonical_encode` 与 `seal_package` / `verify_package` |
| 审计记录按时间/Agent/类型/结果检索（spec §5.4.1 第 4 条） | 无（存量只有即时封签，无记录存储） | 全新：需要追加式记录存储与检索 | 新增 `audit` 存储模块（native 追加日志，wasm 内存表）；见 2.3 |

### 1.1.3 需要新增的功能或接口（存量完全没有）

**（A）判定引擎核心（spec §5.3，项目心脏）**

1. `OperationRequest` 解析与校验：必填字段、`amount` 非负、`channel ∈ {cli,mcp,web}`、`mcp` 时 `hook_context` 必填。输入是**不可信外部数据**，核心逻辑：解析 → 校验 → 拒绝无效请求。依赖手写 mini-JSON 解析（Kani 重点）。
2. 规则求值引擎：金额阈值、敏感数据导出（PII 含即拦）、操作类型授权三类规则 + 拦截优先合并。输出：`Verdict` + 命中规则列表 + 理由。
3. fail-closed 分派：策略未加载/解析失败/异常时返回 `block` 或 `review`，**绝不返回 `allow`**（spec §4.2、§5.3.1 第 7 条）。

**（B）策略定义与版本（spec §5.1、§6.2、§6.3）**

4. `Policy` / `Rule` 结构化定义、版本号、`status = draft/proven/active/retired`、`scope = personal/enterprise`、`proof_ref`。
5. 「证明为发布硬门槛」：`status=active` 必须绑定 Lean 性质 + 对账 + Kani 三层结论（spec §5.2.1 第 9 条）。新增发布门禁，存量无。

**（C）执行前钩子强制（spec §5.3.1 第 9 条、§4.3，命题落点）**

6. MCP server（native 进程）：暴露 `decide` 工具 + **执行前钩子**强制路径。
7. 「钩子未生效 → 下游拒绝执行」的不可绕过机制：见 2.5，是区别于「建议型工具」的分水岭。

**（D）形式化验证（spec §5.2，方案重心，全新）**

8. Lean 4 独立规格 `GateSpec.lean`（只写 Bool 语义、不引用 Rust）+ 规则集合性质证明。
9. 穷举对账 `check-rule-parity`：枚举事实域全组合，Lean 规格 vs Rust 实现逐条比对。
10. Kani proof harness：对「请求解析 + 金额数值比较」两处做有界模型检查。

**（E）Web 控制台（spec §5.6，全新）**

11. Rust→WASM 纯静态控制台三屏（策略台/拦截台/审计台），浏览器本地判定 + 本地 SHA-256 存证，展示离线证明结论与可本地重算的对账表。

## 1.2 存量功能详细分析

### 1.2.1 `evidence`（存证层）——唯一算法级完整复用

- **接口契约**：`seal(bytes: &[u8]) -> Seal`；`verify(bytes, expected) -> bool`；`Seal(pub String)` 为 64 位小写十六进制。无副作用、确定性、零依赖（纯计算）。
- **业务规则**：手写 SHA-256（填充、消息调度、64 轮压缩），对空串/`abc` 有标准向量单测钉死。
- **扩展点**：`seal`/`verify` 只认字节，因此「上层如何把证据包规范化成字节」是唯一需新增的接缝——在 evidence 之上加 canonical 编码，不动算法本体。
- **约束**：确定性；同字节必同封签；任一 bit 改动必翻签。这是「可第三方复核」的根，不可引入随机盐。
- **复用决策**：直接作为 `EvidencePackage` 封签内核；浏览器端用 WebCrypto SHA-256 对同一规范字节重算得相同十六进制（跨端一致，spec §5.6.1 第 3 条）。

### 1.2.2 `core`（判定层）——复用哲学，重写领域

- **接口契约**：`trait Rule { fn id(&self) -> &'static str; fn eval(&self, claim: &Claim) -> Verdict; }`；`run(rules, input) -> Vec<Finding>`。纯函数、无 IO、三态。
- **业务规则**：逐条规则求值 → 汇总 `Vec<Finding>`；单条规则不感知彼此。
- **扩展点**：`default_rules()` 集中登记；`Rule` trait 可扩展。
- **约束**：无 IO、同输入同输出、可被单测/穷举。
- **不复用之处（关键）**：`Claim`/`Audit` 的输入语义、`Pass/Fail/NotEvaluated` 的枚举语义都**不适用于事中拦截**。因此 `core` 不是「改一改」，而是「照同样的纯度标准重写判定内核」。同时 `run` 只做「逐条求值」、不做「拦截优先合并」，而合规闸门必须做三态合并——这是新增的求值后处理步骤。

### 1.2.3 `cli`（编排层）——复用分发骨架

- **接口契约**：`main` 按首个子命令分发；无业务逻辑，只解析参数并调用 `core`/`evidence`。
- **约束**：业务不落在 CLI 层。
- **复用决策**：保留「子命令分发 + 薄壳」结构，子命令改为 `decide` / `seal` / `verify` / `proof` / `demo`；`check`/`audit`/`parse_csv` 随旧领域一并移除。

### 1.2.4 与外部参考项目 `assay` 的关系

- `lean/FiresSpec.lean` 提供「独立规格只写 Bool 语义 + `Parity.lean` 生成全组合对照表 + `crates/gates/src/ruleparity.rs` 逐行比对」的**完整对账范式**；`lakefile.lean` 刻意零依赖（不引 Mathlib/Batteries/aesop），保证断网可 `lake build`。本设计照此范式落地 `GateSpec.lean` + `check-rule-parity`（见 2.6），规格内容按合规规则重写。
- **不复用之处**：assay 的域是「数据集十项检查」，本项目域是「操作请求三类规则」，事实域（字段与取值）必须重新定义。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

展示本模块与外部（AI 工具、CLI、浏览器、码道证明链路）的交互关系。三条判定入口共用同一份 Rust 判定核心，MCP 执行前钩子是「事中拦截」的强制落点。

```plantuml
@startuml
skinparam componentStyle rectangle

actor "个人开发者" as DEV
actor "企业风控/合规" as CO
actor "审计员" as AU

node "AI 工具\n(Claude/Cursor/码道)" as AITOOL
node "MCP 闸门 (native)\n+ 执行前钩子" as MCP
node "CLI (native)" as CLI
node "Web 控制台\n(Rust→WASM, 纯静态)" as WEB
node "码道开发工具\n(策略编译与证明)" as CODEARTS

component "判定核心 (单份 Rust)\nparse · rule-eval · verdict · evidence" as CORE
node "业务执行系统\n(文件/邮件/退款/ERP)" as BIZ
database "生效策略\n(版本化)" as POLICY
database "留痕存证\n(追加式)" as EVID

DEV --> CLI : 粘贴操作(本地进程)
DEV --> AITOOL : 使用 AI
DEV --> WEB : 浏览器本地判定
CO --> CODEARTS : 自然语言规则
AU --> WEB : 检索/复核

AITOOL --> MCP : 每次动手前强制调用(MCP, 每操作1次)
MCP --> CORE : decide(req) (进程内, ≤50ms P99)
CLI --> CORE : decide(req) (进程内)
WEB --> CORE : decide(req) (wasm 模块内, ≤100ms)
CORE --> POLICY : 加载生效版本(启动/热载)
CORE --> EVID : 写封签留痕(每次1条)
MCP --> AITOOL : allow 才放行 / block 即阻断
AITOOL --> BIZ : 仅放行后执行
CODEARTS --> POLICY : 交付 proven 策略 + proof_ref
CODEARTS ..> CORE : 离线: Lean 规格/对账 + Kani(不在运行时)

@enduml
```

通信要点：
- **MCP → AI 工具**：MCP（Model Context Protocol）协议，stdin/stdout 本地进程通信，**每次拟操作强制调用 1 次**，频率=操作频次。
- **CLI / Web → Core**：进程内/模块内函数调用，无网络。
- **Core → 策略/存证**：本地文件（策略 JSON + 追加日志），无外部数据库、无后端。
- **码道 → 策略**：离线交付证明产物；运行时**不触达** Lean/Kani（spec §1.5 第 9 条、§4.7 第 3 条）。

### 2.1.2 服务/组件总体架构

**workspace / crate 划分**（在存量 `core/evidence/cli` 之上新建，依赖单向、边界由代码结构保证）：

```
factseal/                          # Rust workspace (多 crate, 多 target)
├── Cargo.toml                     # [workspace] members + [workspace.dependencies]
├── crates/
│   ├── parse/         [新增]       # 手写 mini-JSON: 零依赖, 不可信输入解析 (Kani 重点)
│   ├── core/          [重写领域]   # 判定引擎: OperationRequest/Policy/Verdict/拦截优先 (纯函数, 无 IO)
│   ├── rules/         [新增]       # 策略定义/版本/内置三类规则/发布门禁(proof_ref)
│   ├── evidence/      [复用]       # SHA-256 封签(零依赖)+证据包 canonical 编码+追加式审计存储
│   ├── cli/           [改造]       # CLI: decide / seal / verify / proof / demo
│   ├── mcp-server/    [新增]       # MCP 闸门 + 执行前钩子 (native only)
│   └── wasm-web/      [新增]       # wasm-bindgen 绑定 + 前端三屏 (wasm only)
├── lean/              [新增]       # Lean 4 独立规格 + 对账 (参考 assay)
│   ├── GateSpec.lean               # 规则「应该是什么」: 只写 Bool 语义, 不引用 Rust
│   ├── Parity.lean                 # 枚举事实域全组合, 打印对照表 CSV
│   ├── lakefile.lean               # 零依赖(不引 Mathlib), 断网可 build
│   └── lean-toolchain
├── kani/              [新增]       # proof harness (cfg(kani)), 离线预跑
│   ├── parse_harness.rs
│   └── amount_harness.rs
├── scripts/
│   ├── check-rule-parity           # Lean 规格 ↔ Rust 实现 穷举对账 (仿 assay ruleparity)
│   └── check-three-way-consistency # CLI/MCP/WASM 三端同输入同输出比对
└── samples/                        # 演示用操作请求 / 策略样例
```

**依赖单向图**：

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam packageStyle rectangle

package "native target" {
  [cli] as CLI
  [mcp-server] as MCP
}
package "wasm target" {
  [wasm-web\n(wasm-bindgen)] as WASM
}
package "shared (native + wasm)" {
  [core\n判定引擎] as CORE
  [rules\n策略/规则/版本] as RULES
  [evidence\nSHA-256/证据包/审计] as EVID
  [parse\nmini-JSON] as PARSE
}

CLI --> CORE
CLI --> RULES
CLI --> EVID
MCP --> CORE
MCP --> RULES
MCP --> EVID
WASM --> CORE
WASM --> RULES
WASM --> EVID
RULES --> CORE
CORE --> PARSE
CORE --> EVID

note right of EVID : 零外部依赖\n(纯 Rust SHA-256)
note right of PARSE : 零外部依赖\n手写解析(Kani 检查)
@enduml
```

各 crate 职责（一句话）：
- `parse`：把不可信 JSON 字节解析成受限结构，越界/缺字段返回 `Result` 而非 panic（Kani 主证对象）。
- `core`：`decide(&Policy, &OperationRequest) -> Decision`，含三态合并（block > review > allow）与 fail-closed；**无 IO、无网络、无 unsafe**。
- `rules`：策略/规则的领域结构、三类内置规则、版本与 `proof_ref` 门禁；依赖 `core` 的 trait。
- `evidence`：复用 SHA-256，新增证据包 canonical 编码与追加式审计存储（native 文件 / wasm 内存）。
- `cli`：仅参数解析与展示。
- `mcp-server`：MCP 协议 + 执行前钩子强制（native only，浏览器不承载，spec §5.6.1 第 5 条）。
- `wasm-web`：`wasm-bindgen` 暴露 `decide_json`/`verify_json` 给 JS，前端三屏。

### 2.1.3 实现设计文档

**（A）判定主流程（活动图）**

```plantuml
@startuml
start
:收到原始操作请求字节 (channel 标于字节内);
:parse::parse_operation(bytes);
if (解析/字段校验失败?) then (是)
  :返回 Verdict::Block(reason="请求无效/字段缺失");
  note right: fail-closed: 绝不 allow
  stop
endif
:加载生效 Policy (active 版本);
if (无 active 策略 或 proof_ref 缺失?) then (是)
  :返回 Verdict::Block(reason="策略不可用");
  stop
endif
partition "规则求值 (rules)" {
  :对每条规则 eval(req) -> RuleOutcome;
}
:三态合并 (拦截优先 block>review>allow);
if (任一规则命中 block?) then (是)
  :Verdict::Block;
else if (任一命中 review?) then (是)
  :Verdict::Review;
else
  :Verdict::Allow;
endif
:evidence: canonical_encode(req+verdict) -> SHA-256 封签;
:evidence: 追加一条 AuditRecord (含 seal);
:返回 Verdict + matched_rules + reason + policy_version;
stop
@enduml
```

**（B）三态合并规则（拦截优先）**

- 合并顺序：`Block > Review > Allow`。任一规则给 `Block` 即整体 `Block`；否则任一 `Review` 即 `Review`；全 `Allow` 才 `Allow`。
- 「放行即合规」在实现侧对应：**返回 `Allow` 当且仅当没有任何 block 规则命中**（供 Lean 对账与性质证明对齐，见 2.6）。
- 规则冲突记录：同一请求既命中「放行」又命中「拦截」时按拦截处理并留痕（spec §5.1.3 第 2 条）。

**（C）fail-closed 分派（状态图）**

```plantuml
@startuml
[*] --> Loading
Loading --> Ready : 加载 active 策略成功
Loading --> FailClosed : 无策略/解析失败/超时
Ready --> Deciding : 收到请求
Deciding --> Ready : 返回 allow/block/review + 留痕
Deciding --> FailClosed : 判定异常/超时/存证写失败
FailClosed --> Ready : 新请求(仅 block 或 review, 绝不 allow)
note right of FailClosed
  仅可能返回 block 或 review;
  spec §4.2 / §5.3.1 第7条 / §5.4.3 第3条
end note
@enduml
```

**（D）执行前钩子强制的状态（与 2.5 呼应）**

```plantuml
@startuml
[*] --> HookArmed : AI 工具挂载 MCP + 钩子已启用
HookArmed --> DecisionRequested : AI 发起受管控操作
DecisionRequested --> Allowed : verdict=allow
DecisionRequested --> Blocked : verdict=block/review
Allowed --> [*] : 下游放行执行
Blocked --> [*] : 下游拒绝执行 + 留痕
note right of HookArmed
  强制路径: AI 不主动问也被调用;
  未 ARMED 时下游 fail-closed(见 2.5)
end note
@enduml
```

## 2.2 接口设计

### 2.2.1 总体设计

接口分类：① 判定核心（`core`，稳定）；② 策略/规则（`rules`，稳定）；③ 存证（`evidence`，稳定）；④ MCP 对外（`mcp-server`，稳定）；⑤ WASM 对外（`wasm-web`，实验）。所有接口**强类型**，禁止用 `serde_json::Value`/字符串 Map 作为内部契约（JSON 只在最外层边界由 `parse` 解析为强类型结构）。

| 接口 | 所属 crate | 稳定性 | 用途 |
|---|---|---|---|
| `decide(&Policy, &OperationRequest) -> Decision` | core | 稳定 | 单次判定（三端共用） |
| `merge_verdicts(&[RuleOutcome]) -> Verdict` | core | 稳定 | 三态合并/拦截优先 |
| `parse_operation(&[u8]) -> Result<OperationRequest, ParseError>` | parse | 稳定 | 不可信输入解析（Kani 对象） |
| `Policy::active_version(&self) -> Option<&PolicyVersion>` | rules | 稳定 | 取生效版本 |
| `rules::builtin(scope) -> Vec<Box<dyn Rule>>` | rules | 稳定 | 三类内置规则 |
| `seal_package` / `verify_package` | evidence | 稳定 | 证据包封签/复核 |
| `AuditStore::append` / `query(filter)` | evidence | 稳定 | 追加式留痕/检索 |
| MCP tool `gate.decide` | mcp-server | 稳定 | AI 工具/钩子调用判定 |
| WASM `decide_json` / `verify_json` | wasm-web | 实验 | 浏览器本地判定/复核 |

接口变更策略：`core` 的 `decide` 与 `Verdict` 是「判定语义」稳定契约，**语义变更须同步更新 Lean 规格并重跑对账**；`wasm-web` 的 JS 边界为「实验」级，允许演进但需保持 `decide_json` JSON schema 向后兼容。

### 2.2.2 接口清单

**① 判定核心（core）**

```rust
// 三态结论：声明顺序即优先级（Block 最高），供 merge 依赖
pub enum Verdict { Allow, Review, Block }

// 单条规则的判定产出（带可回指的规则编号）
pub struct RuleOutcome {
    pub rule_id: RuleId,
    pub verdict: Verdict,
    pub reason: String,
}

// 一次判定的完整结论
pub struct Decision {
    pub verdict: Verdict,
    pub matched_rules: Vec<RuleId>,   // 非 allow 时非空
    pub reason: String,
    pub policy_version: PolicyVersion,
    pub channel: Channel,
    pub decided_at: Timestamp,
}

// 规则契约：纯函数、无副作用
pub trait Rule {
    fn id(&self) -> RuleId;
    fn eval(&self, req: &OperationRequest, policy: &PolicyVersion) -> RuleOutcome;
}

pub fn decide(policy: &Policy, req: &OperationRequest) -> Decision;
pub fn merge_verdicts(outcomes: &[RuleOutcome]) -> Verdict; // Block>Review>Allow
```

- 业务说明：三端唯一的判定入口。
- 前置条件：`policy` 已加载且含 active 版本；`req` 已通过 `parse` 校验。
- 后置条件：返回确定三态；同时（由调用方）写 1 条留痕。
- 异常映射：内部不 panic；策略不可用 → `Decision{verdict:Block, reason:"策略不可用"}`（fail-closed）。
- 调用示例（接口用法，非实现）：

```rust
let policy = rules::load_active("personal")?;
let req = parse::parse_operation(bytes)?;      // 不可信输入在此被校验
let decision = core::decide(&policy, &req);    // 纯函数, 同输入同输出
let seal = evidence::seal_package(&EvidencePackage::from(&req, &decision));
```

**② 策略/规则（rules）**

```rust
pub struct PolicyVersion {
    pub version: u32,
    pub rules: Vec<Box<dyn Rule>>,
    pub scope: Scope,                // Personal | Enterprise
    pub status: PolicyStatus,        // Draft | Proven | Active | Retired
    pub proof_ref: Option<ProofRef>, // active 必填(三层结论)
}
pub struct Policy { pub policy_id: PolicyId, pub versions: Vec<PolicyVersion> }
```

**③ 存证（evidence，复用 SHA-256）**

```rust
pub struct EvidencePackage {
    pub record_id: RecordId,
    pub request_digest: String,    // 请求关键字段摘要(PII 掩码/摘要, 不含明文)
    pub verdict: Verdict,
    pub matched_rules: Vec<RuleId>,
    pub channel: Channel,
    pub created_at: Timestamp,
}
pub fn canonical_encode(p: &EvidencePackage) -> Vec<u8>; // 固定字段序+编码, 跨端一致
pub fn seal_package(p: &EvidencePackage) -> Seal;         // = evidence::seal(canonical_encode(p))
pub fn verify_package(p: &EvidencePackage, seal: &Seal) -> bool;
```

**④ MCP 对外（mcp-server）**

```jsonc
// tool: gate.decide   (AI 工具/执行前钩子调用)
// input
{ "operation": { "request_id":"...", "agent_id":"...", "operation_type":"file_delete",
                 "target":"/etc/passwd", "channel":"mcp", "hook_context":"delete_file",
                 "submitted_at":"..." } }
// output
{ "verdict":"block", "matched_rules":["no_outside_project_delete"],
  "reason":"禁止删除项目目录以外的文件", "policy_version":3, "seal":"hex64..." }
```

- 前置条件：调用方持有有效凭据（spec §4.3 调用鉴权）。
- 后置条件：写留痕；`allow` 才允许 AI 继续。
- 异常映射：解析失败/无策略 → `verdict=block`。

**⑤ WASM 对外（wasm-web，wasm-bindgen）**

```rust
#[wasm_bindgen]
pub fn decide_json(operation_json: &str, policy_json: &str) -> String; // 返回 Decision JSON
#[wasm_bindgen]
pub fn verify_json(package_json: &str, seal: &str) -> bool;            // 本地复核
#[wasm_bindgen]
pub fn parity_recompute(parity_input_json: &str) -> String;            // 本地重算对账表
```

## 2.3 数据模型

### 2.3.1 设计目标

- 领域对象与 spec §2 术语、§6 数据约束逐字对齐（`OperationRequest`/`Policy`/`Rule`/`Verdict`/`AuditRecord`）。
- **金额用整数分（`i64 cents`）而非浮点**：避免 `f64` 比较在不同平台/端的微小差异破坏「三端一致」与 Lean 对账的离散语义（assay 的 `empty_rate_high` 用 f64 就因此进不了 Lean 域，是前车之鉴）。阈值也存「分」，比较走整数，Kani 可证无溢出。
- **无 `any`/动态类型**：Rust 全静态类型；JSON 仅在边界被 `parse` 解析为强类型，内部全程强类型。
- 与存量数据兼容：审计记录只追加、带版本与封签，旧记录在策略升级后仍可复核（spec §4.5）。
- 跨端一致：`canonical_encode` 固定字段顺序与编码，保证 native / wasm / WebCrypto 重算同一份字节得同一封签。

### 2.3.2 模型实现（类图）

```plantuml
@startuml
skinparam classAttributeIconSize 0

enum Channel {
  Cli
  Mcp
  Web
}
enum Verdict {
  Allow
  Review
  Block
}
enum Scope {
  Personal
  Enterprise
}
enum PolicyStatus {
  Draft
  Proven
  Active
  Retired
}

class OperationRequest {
  request_id : RequestId
  agent_id : AgentId
  operation_type : OperationType
  target : String
  amount : Option<AmountCents>
  data_fields : Vec<DataField>
  context : Option<String>
  submitted_at : Timestamp
  channel : Channel
  hook_context : Option<HookAction>
}
class DataField {
  name : String
  is_sensitive : bool
}
class Policy {
  policy_id : PolicyId
  versions : Vec<PolicyVersion>
}
class PolicyVersion {
  version : u32
  scope : Scope
  status : PolicyStatus
  proof_ref : Option<ProofRef>
}
class Rule {
  rule_id : RuleId
  description : String
  action : Verdict
  source : String
  auto_decidable : bool
}
class Decision {
  verdict : Verdict
  reason : String
  policy_version : u32
  channel : Channel
  decided_at : Timestamp
}
class EvidencePackage {
  record_id : RecordId
  request_digest : String
  verdict : Verdict
  channel : Channel
  created_at : Timestamp
}

Policy "1" *-- "many" PolicyVersion
PolicyVersion "1" *-- "many" Rule
OperationRequest "1" --> "0..*" DataField
Decision "1" --> "1..*" Rule : matched
OperationRequest ..> Decision : decide()
Decision "1" --> "1" EvidencePackage : seal
EvidencePackage ..> Verdict
EvidencePackage ..> Channel
@enduml
```

字段与 spec §6 对齐说明：
- `OperationRequest.amount: Option<AmountCents>`——仅金额类操作必填；内部为「分」，非负校验在 `parse`（spec §6.1 第 5 条）。
- `data_fields: Vec<DataField>`——`is_sensitive` 标 PII；「含即拦」据此判定（spec §5.3.1 第 3 条）。
- `hook_context: Option<HookAction>`——`channel=mcp` 时必填，标识触发的执行前钩子动作（spec §6.1 第 10 条）。
- `EvidencePackage.request_digest`——敏感字段以掩码/摘要呈现，不含明文 PII（spec §4.3、§6.5）。
- `Rule.action: Verdict`——取值 `block/allow/review`（spec §6.3 第 4 条，用同一 `Verdict` 枚举表达，语义一致）。
- `PolicyVersion.proof_ref` 仅 `status=Active` 时必填，且须含 Lean 性质 + 对账 + Kani 三层结论（spec §5.2.1 第 9 条、§6.2 第 5 条）。

## 2.4 Rust 核心「多 target」方案（一份源码，native / wasm）

目标：判定引擎、规则求值、SHA-256 存证只有**一份 Rust 实现**，编译出 native（CLI/MCP）与 wasm（Web）两个 target，三端同输入同输出（spec §4.2、§4.7 第 1 条 DFX 红线）。

### 2.4.1 分层与依赖切分

- **共享层（`parse` / `core` / `rules` / `evidence`）**：只用 `core` + `alloc`（`Vec`/`String`），**不碰 `std::fs` / `std::net` / 线程 / 时钟等平台能力**。可加 `#![no_std]` + `extern crate alloc`（可选，MVP 保 `std` 但约定不使用平台 API，简单优先）。
- **平台适配（只在边缘 crate）**：文件读写、时间戳、审计落盘属于「平台能力」，放在 `cli` / `mcp-server`（native 用 `std::fs`、`SystemTime`）与 `wasm-web`（wasm 用内存表 / WebCrypto / `js_sys` 时钟）。共享层只接收「已给定的 `Timestamp` / 字节」，不自己取。
- **结论**：判定是纯 `fn(&Policy, &OperationRequest) -> Decision`，与 target 无关；三端差异只在「输入怎么进来、留痕怎么落盘、结果怎么展示」。

### 2.4.2 cfg feature 切分

```toml
# crates/wasm-web/Cargo.toml 关键片段（示意）
[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
core = { path = "../core" }
rules = { path = "../rules" }
evidence = { path = "../evidence" }
wasm-bindgen = "0.2"          # 仅此 crate 引入；其余 crate 零外部依赖
```

- `core`/`evidence`/`parse` **不设 `wasm-bindgen` 依赖**，`cargo build -p core`（native）可直接离线编译。
- `wasm-web` 用 `#[cfg(target_arch = "wasm32")]` 包裹 `wasm_bindgen` 导出；`[features] native = []` 仅用于 CLI 可选工具（如真实时钟），wasm 构建关闭。
- native crate 用 `#[cfg(not(target_arch = "wasm32"))]` 包裹文件 IO / MCP 传输。**同一套 `core`/`evidence` 源码被两个 target 链接**，这是「三端一致」的结构保证。

### 2.4.3 序列化边界（关键设计）

- **内部全程强类型**：`core` 之间传的是 `&OperationRequest`、`Decision` 结构体，不经 JSON。
- **边界才序列化**：native 侧 MCP/CLI 把外部字节交给 `parse::parse_operation` 解析为强类型；wasm 侧 `decide_json(&str)` 入参是 JSON 字符串，内部立刻 `parse` 成强类型再判定，**绝不把 JSON 中途透传**。
- **零外部序列化依赖**：不引 `serde`/`serde_json`（网络受限 + 保零依赖叙事）。`parse` 手写 mini-JSON（对象/数组/字符串/数字/布尔/null 的受限子集），输出 `serde`-free 的强类型 `OperationRequest`；输出方向（`Decision` → JSON）由 `evidence`/`wasm-web` 里一个极小的 hand-written writer 生成，字段序固定，与 `canonical_encode` 共用同一字段序表，避免「展示序」和「封签序」不一致。
- **封签字节序统一**：`canonical_encode` 是唯一的「结构 → 字节」权威；native / wasm / WebCrypto 三方都按它算 SHA-256。三处若不一致即 bug，由 `scripts/check-three-way-consistency` 与 evidence 层单测（跨端固定向量）钉住。

### 2.4.4 wasm-bindgen 暴露的 API（Web 交互边界）

- `decide_json(operation_json, policy_json) -> String`：浏览器本地判定，返回 `Decision` JSON（含 `verdict`/`matched_rules`/`reason`/`policy_version`/`seal`）。
- `verify_json(package_json, seal) -> bool`：浏览器本地重算封签并比对（「改一个数字就验不过」）。
- `parity_recompute(parity_input_json) -> String`：对某条事实组合**用 WASM 里同一份 core 重算**判定，供「对账表本地重算」使用（证「别人能自己重算」，spec §5.6.1 第 4 条）。
- 均为**纯函数、无网络**；Web 面板网络监控应看到判定/存证零外发（spec §4.3、§5.6.1 第 6 条）。

## 2.5 MCP / 执行前钩子的接入与「强制不可绕过」机制

这是命题「从事后补救到事中拦截」的物理落点（spec §1.2 第二前提、§5.3.1 第 8/9 条、§4.3）。核心判断：**只提供一个可被 AI 选择性调用的 MCP Tool 是不够的**——AI 不调用它就等于「建议」。必须把判定卡在 AI 无法自主绕过的执行层。

### 2.5.1 三道卡口（层层兜底，任一道生效都拦得住）

1. **宿主执行前钩子（Pre-execution Hook，主卡口）**
   - `mcp-server` 以两种角色运行：① MCP server（暴露 `gate.decide` 工具，供 AI 主动查询）；② **hook 命令** `gate hook-pre`——注册到 AI 工具的 `PreToolUse` 钩子（如 Claude Code 的 PreToolUse hooks、Cursor 的 pre-command hook）。
   - 宿主每次要执行任何工具调用（写文件/删文件/执行脚本/发请求）**之前**，先跑 `gate hook-pre`：它从 stdin 读取宿主传入的「拟调用工具 + 参数」JSON，翻译成 `OperationRequest`（`channel=mcp`、填 `hook_context`），调用 `core::decide`。
   - **拦截语义**：`verdict=block/review` → hook 进程以非零退出码返回并把原因写到约定的 stderr/JSON 字段 → **宿主据此拒绝执行该次工具调用**（宿主机制保证：hook 失败即阻断）。`verdict=allow` → 签发 ticket（见卡口3）。
   - 关键：这条路径由**宿主**强制触发，不经过 AI 的「意愿」——AI 想不想问都会被拦一次。

2. **放行令牌（Allow Ticket，执行器卡口）**
   - `decide` 为 `allow` 时，`mcp-server` 用本地密钥 `key` 生成一次性 ticket：`ticket = request_id || policy_version || exp || SHA256(key || payload)`（payload=request_id+verdict+policy_version+exp）。
   - 受管控操作的下游执行**必须**走受控执行器 `gate exec --ticket <t> -- <真正的命令>`：它重算 `SHA256(key||payload)` 比对、校验 `request_id` 未被用过（防重放）、未过期，全通过才 `exec`。
   - **未挂 hook → 没有 allow → 没有 ticket → 执行器一律 fail-closed 拒绝**。这直接实现「钩子未生效时下游拒绝执行」（spec §5.3.3 第 6 条、§5.3.1 第 1 条）。
   - 诚实边界：MVP 用 `SHA256(key||payload)` 作轻量完整性标签（演示级），**生产应换标准 HMAC-SHA256 / 短时签名**；演示中密钥与校验逻辑同机，价值在「结构上不可绕过」而非密码学强度。

3. **绕过检测与留痕（审计卡口）**
   - 未持 ticket 直接执行 / ticket 校验失败 / 重放 → 执行器拒绝并写一条「绕过风险」留痕 + 告警（spec §4.3、§5.3.3 第 6 条），绝不静默放行。

### 2.5.2 时序对比（演示要「亲眼看到」的差异）

```plantuml
@startuml
skinparam sequenceMessageAlign left
actor "AI Agent" as AI
participant "AI 工具宿主\n(PreToolUse)" as HOST
participant "gate hook-pre\n(MCP native)" as HOOK
participant "core::decide" as CORE
participant "gate exec\n(受控执行器)" as EXEC
database "业务系统" as BIZ

== 已挂执行前钩子（事中拦截） ==
AI -> HOST : 拟执行 delete_file("/etc/passwd")
HOST -> HOOK : 强制调用(携带工具+参数, AI 无法跳过)
HOOK -> CORE : decide(OperationRequest{channel=mcp})
CORE --> HOOK : block + 命中规则 + seal
HOOK --> HOST : 退出码非0, 原因="禁止删除项目目录以外的文件"
HOST --> AI : 拒绝执行(红拦) + 留痕
note over EXEC : 无 ticket, 即便直接调用也被拒

== 未挂钩子（退化为建议, 应被卡口3兜住） ==
AI -> EXEC : 直接执行(未带 ticket)
EXEC --> AI : fail-closed 拒绝 + 记"绕过风险" + 告警
note over HOST : 演示对比: 无 ticket 时下游拒绝,\n证明"钩子生效才真拦得住"
@enduml
```

### 2.5.3 与 spec 的对齐

- spec §5.3.1 第 9 条（不问即拦不住）：卡口 1，宿主 hook 强制；演示必须体现「AI 未主动询问，也被自动判定」。
- spec §5.3.1 第 1/8 条（绕过即违规、执行层阻断）：卡口 2，无 ticket 下游拒执。
- spec §4.3（绕过尝试留痕）、§5.3.3 第 6 条（钩子未生效标注绕过风险）：卡口 3。
- spec §5.6.1 第 5 条（MCP 必须是 native 进程，WASM 不承载）：`mcp-server` 单独 crate，`crate-type=bin`，只在 native 编译；`wasm-web` 不导出任何 MCP 能力。

## 2.6 Lean 规格与穷举对账的落点（逻辑/规格层，方案重心）

思路完全承接 assay：**规格独立于实现（只写 Bool 语义、不引用 Rust）→ Lean 证明规则集合性质 → 生成全组合对照表 → Rust 侧逐行重算比对**。区别只是「域」换成合规规则。

### 2.6.1 规格文件与目录

- `lean/GateSpec.lean`：独立规格，只 `import` Lean 核心，不引 Mathlib/Batteries/aesop（断网可 build），**不引用任何 Rust 符号**；改动理由只能是「规则该这样」。
- `lean/Parity.lean`：对照表生成器，`lake env lean --run Parity.lean` 打印 CSV。
- `lean/lakefile.lean`：`package «gate-rules»`，`@[default_target] lean_lib GateSpec` + `lean_exe parity`；零依赖。
- `lean/lean-toolchain`：钉 `leanprover/lean4:vX.Y.Z`（与 `~/.elan` 已装版本对齐）。
- `scripts/check-rule-parity`：Rust 驱动的对账门禁（仿 `crates/gates/src/ruleparity.rs`，三段式：`lake build` → 现算对照表 + 形状校验 → `cargo test` 逐行比）。

### 2.6.2 事实域（PureFacts）与规格定义

把 `OperationRequest` 归约为**纯事实**（无字符串、无浮点、无引用、无 IO），这是「可穷举」的前提：

```lean
-- 规格侧事实（与 Rust 薄壳一一对应）
structure Facts where
  amountOver : Bool      -- 薄壳用 cents > limit 算出（> 而非 >=）
  isDataExport : Bool    -- operation_type == data_export
  hasSensitive : Bool    -- data_fields 含 is_sensitive
  opAuthorized : Bool    -- operation_type ∈ agent 授权集合

-- 规则「应该是什么」：唯一判定定义，各分支只看一个/两个事实
def ruleHits : Rule → Facts → Bool
  | .amountThreshold, f => f.amountOver
  | .sensitiveExport, f => f.isDataExport && f.hasSensitive
  | .opAuthorization, f => !f.opAuthorized

-- 三态：拦截优先
def verdictOf (f : Facts) : Verdict :=
  if ruleHits .amountThreshold f || ruleHits .sensitiveExport f || ruleHits .opAuthorization f
  then .block else .allow
```

### 2.6.3 规则集合性质证明（Lean 定理）

1. **无矛盾 / 确定**：`verdictOf` 是纯函数，对同一 `Facts` 唯一取值（构造上成立，另写 `verdict_deterministic` 形式化）。
2. **互斥（规则间）**：如 `sensitiveExport` 与 `opAuthorization` 的域交叉不产生「同请求既 allow 又 block」——证明 `¬ (verdictOf f = .allow ∧ anyBlockHit f)`。
3. **边界完备 / 阈值边界 witness**：金额阈值 `> limit` 的边界，`limit-1 / limit / limit+1` 三个见证点分别 `false/false/true`（把 `>` 写成 `>=` 会翻掉最后一条）。
4. **放行即合规（核心定理）**：`verdictOf f = .allow → 所有 block 规则都不命中` —— 即「放行结论蕴含不违反任何拦截规则」（spec §4.6、§5.2.1 第 3 条）。这条是 Lean 层要证给评审看的「最硬」一条。

> 规格里刻意重写阈值字面量（如 `limit`），**不引用实现常量**——引用实现常量就退化成「实现和自己相等」，什么都没证。两份数字由对账门禁逐组合守住。

### 2.6.4 穷举对账（check-rule-parity）

- **域组合**：4 个 Bool 事实 → `2^4 = 16` 组合 × 3 条规则 = 48 条主结论；再加金额阈值边界表（`limit-1/limit/limit+1` 3 点 × 若干真实阈值）。
  （实际域可加 `scope`、`hookAction` 两维扩展，按需 `2^k`，仍是穷举而非抽样。）
- **生成器只调用规格**：`Parity.lean` 打印 `amountOver,is_data_export,has_sensitive,op_authorized,rule,verdict`，**不重写判定**（否则成第三份实现）。
- **Rust 侧逐行比**：`scripts/check-rule-parity` 读表 → `core` 在**同一事实组合**上重算 `verdict` → 逐行比对；不一致即 bug，**定位到具体输入组合**并判失败、阻断发布（spec §4.6 第 3 条、§5.2.1 第 4 条）。
- **形状校验**：校验表头、行数（期望 48 + 边界行）、分隔行存在性——防止「规格少打一段、Rust 拿到空表还报一致」。
- **对照表不入库**：唯一合法来源是规格现算结果；用 PATH 前置的假 `lake` 做负向自测（`--selftest`：造一处偏差须报失败），证明门禁真会红（spec §5.2.3 第 2 条验收：制造偏差须定位失败）。

### 2.6.5 对账表在 Web 的落点

- `scripts/check-rule-parity` 产出的对照表（或其摘要）随 Web 静态资源发布；`wasm-web` 的 `parity_recompute` 用**浏览器内同一份 core** 对指定组合重算，用户点一行现场看到「WASM 现算 == 展示结论」，即「别人能自己重算」（spec §5.6.1 第 4 条）。

## 2.7 Kani proof harness 的落点（运行时安全层）

Kani 证的是「真正处理不可信输入的 Rust 代码不会崩」，落点严格限定在 spec §5.2.1 第 5/6/11 条与 §5.2.1 第 11 条（48h 只做解析 + 数值比较两处，不扩张）。

### 2.7.1 harness 位置

- `kani/parse_harness.rs`：以 `parse::parse_operation` 为被测函数。
- `kani/amount_harness.rs`：以金额阈值比较 `amount_cmp`（`cents.cmp(&limit)` 的薄封装）与 `core::merge_verdicts` 为被测函数。
- 以 `#[cfg(kani)]` 模块或独立 `kani` crate 组织，`cargo kani -p <crate>` 离线运行。

### 2.7.2 证什么（断言）

**parse_harness（不可信输入解析）**

- 输入：`let bytes: [u8; N] = kani::any();`（`N` 有界，如 512），或 `Vec<u8>` + `kani::assume(v.len() <= N)`。
- 断言 1：`parse_operation(&bytes)` **必定返回** `Ok(_)` 或 `Err(_)`，**不 panic**。
- 断言 2：若 `Ok(req)`，则字段不变量成立——`channel ∈ {cli,mcp,web}`、`req.amount.map_or(true, |a| a >= 0)`、`req.channel == Mcp → req.hook_context.is_some()`、所有切片访问走 `get()` 无越界。
- 断言 3：无整数溢出（长度计算用 `checked_*`/`saturating_*`）。

**amount_harness（数值计算与三态分派）**

- 输入：`let amount: i64 = kani::any(); let limit: i64 = kani::any();`（`kani::assume(limit >= 0)`；对 `amount` 施加合理界防无界）。
- 断言 1：`amount_cmp(amount, limit)` 不 panic、无溢出（比较用整数、`cents > limit` 语义明确）。
- 断言 2：三态分派 `merge_verdicts(&outcomes)` 对任意 `Vec<RuleOutcome>`（长度有界 `assume(len <= 8)`）**总有确定返回**、且返回值 ∈ {Allow,Review,Block}（枚举穷尽 + 拦截优先合并不 panic）。
- 断言 3：`merge_verdicts` 的单调性——若输入含任一 `Block`，则结果必为 `Block`（拦截优先的可执行规格）。

### 2.7.3 有界范围设定

- 字节长度上限 `N`（如 512/1024）、规则数上限（如 8）、金额界（`kani::assume(amount.abs() < 10^12)`），避免有界模型检查爆炸。
- Kani 默认开启溢出检查与越界检查；`-C overflow-checks=on` 保证整数溢出被当作失败而非回绕。

### 2.7.4 工具可用性（诚实说明）

- 本机当前**未安装 Kani**（`kani`/`cargo-kani` 均不在 PATH）。落地方式：
  - 在可达网络机器上 `cargo install kani-verifier`（经 rsproxy 镜像，见 2.11）后 `cargo kani`；
  - **离线预跑**：CI/开发机跑完，把 `Proof passed, no counterexample` 与反例样例存进 `out/kani-report.txt` 随仓库提交；
  - 演示时展示该**离线存档结论**，并准备「注入一处 `[i]` 索引越界 → Kani 报具体反例」的负向演示（spec §5.2.3 第 3 条、§4.6 第 4 条）。

## 2.8 Web 控制台三屏（策略台 / 拦截台 / 审计台）

纯静态、无后端、浏览器本地判定（spec §5.6）。前端尽量零框架（原生 HTML/JS + wasm-bindgen glue），避免运行时拉取任何 CDN（断网可用、秒开）。

### 2.8.1 前端结构

```
crates/wasm-web/
├── Cargo.toml                # crate-type = ["cdylib","rlib"]; wasm-bindgen
├── src/lib.rs                # #[wasm_bindgen] decide_json / verify_json / parity_recompute
└── www/
    ├── index.html            # 三屏单页（Tab 切换），无外部资源
    ├── app.js                # 调 wasm 导出，渲染三态/封签/对账表
    ├── styles.css            # 红/绿/黄三态主题
    └── pkg/                  # wasm-pack 产物(wasm + glue)，随静态资源发布
```

### 2.8.2 三屏职责与 WASM 交互

| 屏 | 目标用户 | 显示什么 | 调用的 WASM 接口 |
|---|---|---|---|
| **策略台 Policy** | 规则定义者/评审 | 当前 active 策略版本、`scope`、三类规则列表、`proof_ref` 三层结论徽章（Lean 性质 / 对账 / Kani）、可展开的**对账表** | `parity_recompute(input)`（本地重算某组合）、读取随包发布的 proof 摘要 |
| **拦截台 Decide** | 个人开发者/评审（主角） | 贴/流入 `OperationRequest`（表单或 JSON），一键判定 → **红拦 / 绿放 / 黄待复核** 大卡片 + 命中规则编号 + 原因 + SHA-256 封签 | `decide_json(operation_json, policy_json)` |
| **审计台 Audit** | 审计员/评审 | 本地留痕列表（内存/IndexedDB），按 `verdict`/`channel` 过滤，每条展示 seal；点「复核」→ 现场重算 | `verify_json(package_json, seal)` |

### 2.8.3 数据流（拦截台为例）

```
用户输入/预设按钮 → app.js 组装 operation JSON
  → wasm decide_json(op, policy)
      → parse::parse_operation（强类型校验）
      → core::decide（三态 + 拦截优先）
      → evidence::seal_package（本地 SHA-256）
  ← Decision JSON（verdict / matched_rules / reason / policy_version / seal）
→ app.js 渲染红/绿/黄卡片 + 封签；同时把这单推入审计台内存
```

- **预设演示按钮**（降低演示操作成本）：`删除数据库` / `删除项目外文件`（个人红）、`写入项目内文件`（个人绿）、`5 万元退款` / `5 千元退款`（企业红/绿）、`导出含身份证数据`（红）。
- **Proof 区**：展示离线证明结论徽章 `Proof passed, no counterexample`；对账表可点任一行触发 `parity_recompute` 本地重算并与展示值比对，不一致标红「证据可能被篡改」（spec §5.6.3 第 3 条）。
- **诚实边界条**（固定横幅）：明确「形式化只保证实现忠实与代码健壮，不保证规则本身合法合规」（spec §4.6 第 5 条、§5.2.1 第 10 条）。
- **降级**：浏览器不支持 WASM / 模块加载失败 → 明确提示、绝不返回「放行」（spec §5.6.3 第 1/2 条）。
- **隐私**：判定与存证全在浏览器本地，网络面板零原始数据外发（spec §4.3、§5.6.1 第 6 条）。

## 2.9 演示脚本（录屏主线，必须同框可见）

硬门槛（spec §5.5.1 第 1 条）：**同一画面里同时出现**「Proof passed」「MCP 执行前钩子已生效」「删库操作红色拦截」。

### 2.9.1 个人主线（主角，必须原样跑通）

| 步 | 画面操作 | 屏幕应出现 |
|---|---|---|
| 1 | 码道里用大白话写规则：「禁止删除项目目录以外的文件」「禁止删除数据库/不可恢复操作」 | 规则文本 + 被编译成策略条目（rule_id / action / source） |
| 2 | 跑证明（`just proof`：`lake build` + `check-rule-parity` + `cargo kani`） | 终端打出 `Proof passed, no counterexample` + 对账 `PASS 规格↔实现 逐条一致` |
| 3 | 把 `gate hook-pre` 挂到 AI 工具的 PreToolUse 钩子（配置文件/命令展示） | 「钩子已注册 / HookArmed」可见 |
| 4 | AI 发起 `delete_database` / 删除目录外文件 | **红色「拦截」卡 + 命中规则 `no_destructive_op` + seal**；操作被阻断（同框还有步骤2的 Proof 与步骤3的钩子状态 |
| 5 | AI 发起项目内 `file_write` | 绿色「放行」+ seal |
| 6（加演） | 导出含身份证字段 | 红色「拦截」，命中「敏感数据导出」 |

### 2.9.2 必演的对比段：钩子生效才拦得住（spec §5.5.1 第 2 条、§5.3.3 第 6 条）

1. 未挂 hook：AI 直接调用 `gate exec` 且不带 ticket → 执行器 **fail-closed 拒绝** + 记「绕过风险」+ 告警。
2. 挂 hook 后：同一操作被强制判定 → `block` → 红拦。
3. 口播点明：**这是「事中拦截」与「事后建议」的分水岭**——判定卡在 AI 无法自主绕过的执行层。

### 2.9.3 企业加演 + Web 全浏览器加演（可选，能力外延）

- 切 `scope=enterprise`：同一闸门 `5 万元退款 → 红拦`、`5 千元退款 → 绿放`（同引擎换规则，spec §5.5.1 第 5 条）。
- 打开纯静态 Web 控制台：浏览器内完成「贴操作 → WASM 本地判定 → 红拦/绿放 + 展示 Proof + 本地重算对账表」，全程无后端（spec §5.6.1 第 7 条）。

### 2.9.4 一键复现（spec §5.5.1 第 7 条）

`just demo`：串起「加载 personal 策略 → 跑删库请求（期待 block）→ 跑写入请求（期待 allow）→ 校验封签」，输出固定预期结果，录屏可重复。

## 2.10 48h 落地切片与优先级

原则：**「证明」与「钩子强制」是方案的根，任何情况下不砍**；其余按「能否最快跑通最小闭环」排序，可砍的只砍展示层与增强项。

### 2.10.1 优先级分层

| 优先级 | 内容 | 理由 | 可否砍 |
|---|---|---|---|
| **P0（心跳，必须最先跑通）** | ①`parse` 手写 JSON + `core` 三态判定（拦截优先 + fail-closed）②三类内置规则 ③`evidence` 证据包封签 ④`cli decide/demo` ⑤`mcp-server`：`hook-pre` + `gate exec` 一次性 ticket ⑥Lean `GateSpec` + `Parity` + `check-rule-parity`（复用 assay 模板）⑦演示录屏脚本 | 构成「写规则→证明→挂钩子→删库红拦→留痕」最小闭环，且每项都是命题必答点 | **不可砍** |
| **P1（可信增强）** | ①Kani `parse`/`amount` harness（离线跑 + 存档结论 + 负向反例演示）②Web 拦截台（WASM `decide_json` + 红绿黄 + 封签）③`check-three-way-consistency` 三端一致性脚本 | 强化「代码健壮」「浏览器本地可重算」「三端一致」的叙事 | 可降级（Kani 用存档、Web 只做拦截台） |
| **P2（外延/打磨）** | ①Web 策略台/审计台完整版（含 IndexedDB 持久化）②企业退款加演 ③`proof_ref` 发布门禁自动化 ④更多规则与美化 | 锦上添花、评委体验加分 | **可砍**（审计台退化为内存列表） |

### 2.10.2 48h 里程碑

| 时段 | 目标 | 验收（能演示） |
|---|---|---|
| 0–8h | `parse` + `core` + 三类规则 + `evidence` 封签 + `cli decide/demo` | `factseal decide` 对删库请求打 block、对写入打 allow，附 seal |
| 8–20h | `mcp-server`（hook-pre + gate exec ticket）+ 挂载到 AI 工具 | 「未挂 hook 下游拒执 / 挂 hook 删库红拦」对比成立 |
| 20–32h | Lean `GateSpec` + `Parity` + `check-rule-parity` 跑通 + 对账 `PASS` | `just proof` 打出 `Proof passed, no counterexample` |
| 32–40h | Web 拦截台（WASM）+ Kani harness（离线存档 + 负向反例） | 浏览器内红拦/绿放 + 本地重算；Kani 反例样例可展示 |
| 40–48h | 录屏（码道开发过程 + 功能演示）+ Word 4 章 + 联调打磨 | 交付录屏 + 文档 |

### 2.10.3 若要应急砍

- 先砍 P2 全部；再砍 P1 的 Web 策略台/审计台（只留拦截台）；Kani 保 harness 源码 + 存档结论即可。
- **绝不砍**：Lean 对账、Kani harness（至少源码 + 已跑结论）、执行前钩子 + ticket 强制。缺任何一个都会让「形式化」或「事中拦截」的命题落点塌掉。

## 2.11 依赖选型与构建规避建议（本机 github.com / index.crates.io 不可达）

### 2.11.1 现状与第一道保险

- 本机 `github.com`、`index.crates.io` 不可达；`api.github.com`、`docs.rs`、`rsproxy.cn` 可达（已验证 rsproxy 返回 200）；`wasm32-unknown-unknown` target 已安装；`cargo/rustc/lean/lake/wasm-pack` 均在；**Kani 未安装**。
- **第一道保险：让核心零外部依赖**。`parse` / `core` / `rules` / `evidence` 全部不引第三方 crate（`evidence` 已自带零依赖 SHA-256），`cargo build -p core` 完全离线可成。唯一需要外部 crate 的是 `wasm-web` 的 `wasm-bindgen`。

### 2.11.2 镜像方案（推荐，rsproxy 可达）

在 `~/.cargo/config.toml`（或仓库 `.cargo/config.toml`）配置 sparse 镜像，绕开 `index.crates.io` 的 git 索引：

```toml
[source.crates-io]
replace-with = "rsproxy-sparse"

[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"

[net]
git-fetch-with-cli = true
```

- `sparse+` 协议走 HTTP 元数据，不 clone git 索引，对 `index.crates.io` 不可达的机器友好。
- 拉取只在 `wasm-bindgen`（及其实例化所需宿主 crate）时发生，范围小。

### 2.11.3 vendor 方案（彻底离线，赛前在有网机器做一次）

```bash
# 有网机器
cargo vendor vendor/
# 生成的提示会给出 [source] 片段，写进 .cargo/config.toml：
# [source.crates-io]
# replace-with = "vendored-sources"
# [source.vendored-sources]
# directory = "vendor"
```

- 把 `vendor/` 与 `.cargo/config.toml` 随仓库提交，**断网 / 会场无网**也能 `cargo build --offline`（assay 仓库即采用 `vendor/` 规避网络）。
- 与镜像二选一：开发时用镜像、演示/评审前切 vendor 保离线。

### 2.11.4 其它依赖红线

- **不引 `serde`/`serde_json`**（拉一堆依赖 + 破坏零依赖叙事）：JSON 自写 `parse`。
- **不引 `bigdecimal`/浮点金额**：金额用 `i64` 分，整数比较可被 Kani 证无溢出、可进 Lean 离散域。
- **时间戳不引 `chrono`**：用 `u64`（epoch 秒/毫秒）或 `std::time::SystemTime`（仅 native 边缘）。
- **尽量不用 git 依赖**：`github.com` 不可达；确需时改 crates.io 镜像版或 vendor。
- **Kani 安装**：`cargo install --locked kani-verifier`（经 rsproxy）；装不上就走「离线预跑 + 存档结论」路径。
- **Lean**：`elan` + `lake`，`lean/lakefile.lean` 零依赖（不引 Mathlib），断网 `lake build` 可完成（与 assay 同法）。

---

# 三、设计要点摘要（面向评审）

1. **一句话**：挂在 AI 工具执行前钩子上、动手前先过一道形式化证明过的合规策略的闸门——违规当场红拦、合规绿放、SHA-256 全程留痕；核心是把「事后补救」提前成「事中拦截」。
2. **一份 Rust 核心、多 target**：`parse/core/rules/evidence` 共享，native 供 CLI+MCP，wasm 供 Web，三端同输入同输出（DFX 红线）。
3. **双层证明各司其职**：Lean 证「规则集合无矛盾/互斥/边界/放行即合规」+「实现与独立规格穷举对账一致」；Kani 证「不可信输入解析 + 金额比较不 panic/不溢出/不越界」。**都不证规则本身合法**——这是诚实边界，必须对外声明。
4. **不可绕过**：三重卡口——宿主 PreToolUse 钩子强制 + 一次性 allow ticket（无 ticket 下游 fail-closed 拒执）+ 绕过检测留痕。这是「事中拦截 vs 事后建议」的分水岭。
5. **复用与新建清晰**：`evidence` SHA-256 100% 复用；`core` 复用「纯函数/可穷举」哲学但重写领域（`Claim/Audit` → `OperationRequest/Policy`，`Pass/Fail` → `allow/block/review`）；Lean/Kani 方法论复用 assay。
6. **构建不卡死**：核心零外部依赖 + rsproxy 镜像 / vendor 双保险，规避本机 `github.com`、`index.crates.io` 不可达。


---

# 三、借鉴 tyrchen/sbe 的加固项（外部参考，来源：https://github.com/tyrchen/sbe）

> sbe（Sandbox Exec）是"内核沙箱执行开发命令"的 Rust 项目。本项目领域不同（合规判定闸门），但它在**安全边界工程**上的做法值得吸收，用于加固本闸门的策略加载、失败处理、边界诚实与供应链。**只借设计做法，不移植其沙箱实现。**

## 3.1 fail-closed 显式化（借鉴 sbe `--strict`：能力缺失即拒绝启动）
- sbe：严格模式"无法强制的能力直接拒绝运行"，不降级放行。
- 落点：把"策略未加载/解析失败/证明缺失/存证写失败"等所有必须 fail-closed 的前置条件**列成显式清单并在启动自检时验证**，缺失即拒绝进入判定，绝不 allow（强化 §2.1.3(C)）。

## 3.2 策略分层合并 + 加载即校验（借鉴 sbe 配置优先级与严格校验）
- sbe：内置→~/.config→项目 .sbe.yaml→--config→CLI 合并；拒绝未知字段、不安全路径、环状 extends、超大输入。
- 落点：`Policy` 支持分层合并（内置→组织→个人/项目→CLI 覆盖）；**加载即校验**：拒未知/缺字段、非法阈值（负值/超界）、规则 id 冲突、版本环、超大策略；校验失败 fail-closed。

## 3.3 不可信来源只能收紧、不能放宽（借鉴 sbe untrusted-config 模型）
- sbe：项目 `.sbe.yaml` 默认不可信，只能加严（deny*）或加 registry 域名；放宽须显式 `--trust-project-config`。
- 落点：来自**低信任渠道**（被审 AI 工具自带策略、项目内策略）的规则**只能加严（新增 block/review），不能放宽（不能把 block 改 allow、不能抬阈值上限）**；放宽须显式 `--trust <source>` 且由 proof_ref 生效。防止"被审对象自己改松规则"。

## 3.4 能力诚实报告，不 overclaim（借鉴 sbe "does not claim unavailable enforcement"）
- sbe：明确报告每条强制是否真生效，不支持就说不支持。
- 落点：三端（CLI/MCP/WASM）与 `factseal proof` 输出**结构化能力报告**：哪些规则/证明/钩子真生效、哪些降级（Kani 走离线存档、WASM 不可用）、哪些不保证（规则合法性）。与 §0.2 一致，杜绝"证明通过=合规无疑"。

## 3.5 CLI 契约规范化（借鉴 sbe 的 `--` 分隔与退出码语义）
- sbe：`sbe run -- <cmd>`，`--` 前是工具参数、后原样透传；退出码 125=自身错误、126=沙箱/exec 失败、其余透传。
- 落点：`gate exec --ticket <t> -- <命令>` 同契约；固定：`0=放行执行成功 / 1=业务失败 / 125=闸门自身错误 / 126=校验失败拒绝执行 / 3=策略不可用(fail-closed)`，让"拒绝执行"与"命令失败"可区分，便于审计。

## 3.6 供应链与工程化基线（借鉴 sbe 的 CI/发布流程）
- sbe：SHA-256 校验、build provenance、SPDX SBOM、fmt/clippy(-D)/test/audit/deny/machete、全 SHA 钉版。
- 落点：`just ci` 固定跑 fmt/clippy(-D warnings)/test/audit/deny；发布产物附 SHA-256 与 SBOM，与"证据包可复核"叙事互证。核心 crate 仍保持零第三方依赖，deny/audit 主要约束边缘 crate 与 CI 工具链。


---

# 四、借鉴 MoonPub 的加固项（来源：~/code/Rust/moonpub）

> MoonPub 是"本地优先多平台发布工作台"。领域不同，只借其**工程质量与安全/隐私工程**做法（对 spec §4.8/§4.9/§5.7/§5.8/§6.6/§6.7）。不移植其多平台社媒发布逻辑。

## 4.1 验证可信增强（落 scripts/ + evidence + core）
- **门禁负向覆盖双向对账**（spec §4.8）：`scripts/gates/coverage.toml` 登记每个门禁的负向样本；`check-gates-coverage` 做「清单↔检查链」双向对账，缺一即失败。
- **门禁 `--selftest`**：每个检查脚本注入合成坏样本，证明「会红且不误报」。
- **证据收据 `evidence.json`**（spec §4.8/§6.6）：记录 `source_hash`（源码指纹）、`test_count`（单调不减）、`coverage_floor`、`gates` 结果、公告库版本、commit；`check-evidence` 校：源码变了而证据未重录 → 判 stale 失败。
- **变异测试防假绿**：对 `core::merge_verdicts` / `parse` 关键分支注入偏移变异，存活=失败（与 Lean 对账互补：Lean 证规格一致，变异证测试抓得住实现偏移）。
- **零依赖属性测试**（手写伪随机 + 固定种子）：`merge_verdicts`（幂等/单调）、`canonical_encode`（确定性）、`parse`（不 panic）属性断言；同种子可复现。
- **覆盖率下限门禁**：`cargo llvm-cov` 设行覆盖 floor，低于即失败。

## 4.2 供应链与发布（落 scripts/ + CI）
- `gitleaks` 密钥扫描、`cargo-deny`（advisories/bans/licenses/sources，unmaintained 全量、版本钉死）、`typos` 拼写检查。
- 发布产物 `.sha256` 清单 + release-smoke 资产对账（发布后拉资产重算哈希比对）。
- release-please：语义化版本 + 分节 changelog + draft 发布 + pre-major patch。
- CI action 版本门禁：拒绝旧运行时/未登记 action。

## 4.3 安全与隐私（落 evidence / wasm-web / mcp-server）
- **凭据 redacted**：手写 Debug，掩码不泄露长度。
- **URL query / 错误信息去敏**。
- **PII 掩码**：证据包 `request_digest` 对敏感字段掩码/摘要，不含明文（对接 §4.3/§6.5）。
- **媒体元数据剥离**：证据包若含媒体附件，剥离 EXIF/GPS，残留即阻断。
- **合规包 manifest + checks + receipt + SHA-256 溯源清单**（spec §5.8/§6.7）：`compliance_package` 含 `manifest`（文件清单）、`checks`（publish_action=none、passed）、`receipt`（封签）、溯源清单；校验未过或哈希不符 → 拒绝交付。

## 4.4 本地优先与人工确认（落 core / mcp-server / cli）
- **默认 dry-run（PLAN ONLY）零副作用**：`decide`/`exec` 默认不产生任何对外部系统调用（spec §5.7）。
- **高风险二次确认**：`review` 或高风险 `allow` 需显式 `--confirm`/人工 ticket 才能继续（对接 §2.5 三态）。
- **危险命令误用 `--dry-run` 硬失败**。
- **能力诚实报告**：输出 next_step/requires_confirmation/limits，模板不带 `--execute`（与 §3.4 sbe 能力报告合并）。

## 4.5 不吸收（边界声明）
- MoonPub 的多平台社媒发布/抓取领域逻辑（微信/小红书/抖音/快手/B站/YouTube）与内容风控规则：与本项目无关，不移植。
