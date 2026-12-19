# 鉴真 · 合规闸门 —— 完整项目技术设计与实现方案（P0–P5）

> 本文由 `spec.md`（生产级需求规格 v2，903 行）翻译而来，只回答「怎么做」，不重复「做什么」。
> 覆盖范围：**P0 已实现基线（保持不变、零退步）+ P1 生产工程 + P2 真实集成 + P3 形式化扩展 + P4 规则与安全 + P5 部署与可靠性**。
> 命题：AI + 安全可信；题眼：从事后补救到事中拦截。
> 验证选型：Lean 4（逻辑/规格层，主力）+ Kani（运行时安全层），两层互补、不重叠，均离线预跑。
> 文档性质：技术架构 / 接口签名 / 数据模型 / 依赖取舍 / 分阶段切片；**不含业务实现代码**。
> v3 更新（本次）：① 存储选型改为 **PostgreSQL 主用 / SQLite 测试·离线·单机回退**（统一 `Storage` trait 双实现、`sqlx migrations`、连接池、启动 fail-closed，详见 §2.12）；② 新增 **WorkflowGuard 工作流级合规闸门**（按调用方给定顺序逐步判 + 整链留痕 + 整体收据，不自做编排调度，详见 §2.13）。核心 `core`/`evidence` 零依赖与三端一致红线不变。

---

# 零、先立总纲：不可退化红线如何在架构上落地

在写具体章节前，先把贯穿 P0–P5 的顶层判断讲清，后面的所有设计都以此为约束。

## 0.1 一句话架构演进

- **现状（P0）**：单机、零外部依赖、一份 Rust 判定核心，编译成三端（CLI / MCP stdio / Web-WASM 的 C ABI），判定、封签、审计链、Lean 对账、Kani proof 全在本地。
- **生产形态（P1–P5）**：**判定核心保持零依赖、保持纯函数、保持「一份源码多 target」不变**；在其外围**新增服务层**（HTTP/OpenAPI 服务端、持久化审计、策略管理、鉴权多租户、配置中心、可观测、部署与可靠性）。所有需要第三方 crate / 数据库 / 网络的能力**只准落在服务层与边缘 crate**，核心 crate 永远可离线 `cargo build -p factseal-core`。

一句话：**内核不动，外挂生长**。P0 的证明与封签语义是被保护的不变量，新增的一切都是「旁路增强 + 边界工程」，不触碰判定内核的纯度与可穷举性。

## 0.2 不可退化红线如何映射到架构（spec 三条核心 + 工程红线扩展）

| 红线（spec §7.4） | 架构上的落点 | 由什么机器守住 |
|---|---|---|
| **形式化不退化**（Lean + 穷举对账 + Kani） | `lean/` 独立规格 + `crates/core/tests/rule_parity.rs` + `#[cfg(kani)]` harness，P3 起进 CI | `gates.toml` 的 `lean-parity`/`kani` 门禁 + P3 新增 `proof` CI job |
| **执行前钩子强制不退化** | `crates/mcp`（native）的 `hook-pre` + `gate exec` 一次性 ticket（P0 设计里已定，见 2.6） | `guard-e2e` 端到端 + P2 真实客户端联调录像 |
| **fail-closed 不退化** | 服务层所有入口「策略不可用/超时/超限/存证失败」一律返回 block/review | P5 故障演练 + 服务层单测 |
| **三端一致不退化** | `canonical_op`（`crates/core/src/gate.rs`）是全项目唯一封签字节权威 | `scripts/e2e_parity.js` 三端一致 + P2 HTTP 入口并入同一比对 |
| **诚实边界不退化** | 收据三栏（proven/assumed/not_covered）+ P3 机器可读 proof receipt | evidence 门禁 + 文档红线表述 |
| **前端纯壳不退化**（本次新增硬约束） | Web 前端只做 DOM 与调用；判定、canonical 编码、SHA-256 封签、审计链、策略解析、guard 检测、收据 JSON 全部在 Rust/WASM（见 0.5、2.11） | `web-wasm` C ABI 导出面 + `scripts/e2e_parity.js` 三端同源比对 + 静态检查 `web/` 无业务算法 |

## 0.3 关键取舍：核心零依赖红线的「边界」在哪

这是全项目最重要的一条架构约束，必须显式定义「核心」与「服务层」的分界，否则新增依赖会悄悄污染内核。

- **核心层（零依赖、纯函数、多 target、禁 unsafe）**：`factseal-core`（判定、策略数据结构求值、规则计算、封签 canonical）、`factseal-evidence`（SHA-256、证据包、哈希链）。**只依赖 `core`/`alloc`，不碰 fs/net/线程/时钟，不引任何第三方 crate。**
- **薄适配层（native/wasm 各自能力）**：`factseal-cli`（编排 + MCP stdio）、`factseal-web-wasm`（C ABI 导出）。可少量依赖。
- **服务层（P1–P5 新增，允许引 axios/axum/sqlx/ed25519 等）**：`gate-server`（HTTP/OpenAPI）、`gate-store`（持久化审计/策略）、`gate-auth`（鉴权多租户）、`gate-observe`（可观测）、`gate-install`（一键安装）、`gate-sdk`（客户端 SDK）。**它们调用核心，核心不反向依赖它们**（依赖单向）。

> 依赖矩阵与 crate 划分详见 2.1.3 与 2.1.5；「核心仍零依赖、生产服务层才引依赖」由 `just check-arch`（P1 新增）机器核对。

## 0.4 诚实标注总则（贯穿全文，末章汇总）

每个能力、每条规则、每次判定，都要能回答「**哪些是形式化保证、哪些是规则/启发式、哪些不覆盖**」。
- 形式化保证 = Lean/Kani 覆盖、可机器复核的硬结论；
- 规则/启发式 = 确定但**未经形式化证明**的工程规则（危险命令、数据流、防绕过解码）；
- 明确不覆盖 = 规则是否符合现实业务/法律、工具链自身 bug、OS/FFI、「AI 是否真遵守钩子」等部署假设。
- **禁止把「证明通过」表述为「合规无疑」**；**禁止把工程规则说成「已证明」**。P3 起把「证明/假设/不覆盖」做成机器可读 receipt 进 evidence 门禁（见 2.6.4、第三章）。

## 0.5 前端纯壳原则：业务逻辑全部在 Rust/WASM（用户硬约束）

这是本次架构修订新增的第 5 条红线（承接 `docs/DEV_PRINCIPLES.md` §五），必须在 P0–P5 全程贯彻：

- **前端只做两件事**：操作 DOM（渲染 + 事件）与调用 WASM。**前端不承载任何业务逻辑。**
- **所有业务逻辑一律在 Rust、编成 WASM**：判定、`canonical_op` 规范字节编码、SHA-256 封签、审计哈希链（prev 相接）、策略解析、命令/文件/数据流 guard 检测、收据 JSON 生成——全部由 `factseal-core` / `factseal-evidence` 等核心 crate 提供，`factseal-web-wasm` 仅做 C ABI 适配导出。
- **JS 侧禁令**：禁止在 JS 里重写业务算法——禁止自拼 canonical 字符串、禁止用 WebCrypto 自行算 SHA-256、禁止在 JS 维护审计链 `prev`、禁止在 JS 拼收据 JSON。
- **三端同源**：CLI / MCP / Web 均由**同一份 Rust 核心多 target 编译**（native 与 `wasm32-unknown-unknown`）得到，判定与封签的一致性是「同源代码」保证，不是「JS 手动对齐」。
- **落地位置**：导出面设计见 2.11；现状 `web/index.html` 的 JS 业务逻辑列为 **P0 修正待办**（见 2.11.5）。

---

# 一、需求与存量功能关系分析

本章基于对当前仓库源码的通读（`crates/core`、`crates/evidence`、`crates/cli`、`crates/web-wasm`、`lean/`、`scripts/`、`gates.toml`、`.github/workflows/ci.yml`）得出，代码位置精确到文件:行号。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能（P0 基线，可直接复用 / 高度相似）

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
|---|---|---|---|
| 纯判定内核 total + 负金额 fail-closed 转 review（spec §6.3） | `decide_code` 返回 0/1/2；`decide_with_cap` 负金额→Review | `crates/core/src/gate.rs:100-139` | 100% |
| 金额阈值判定（整数分、`>` 而非 `>=`） | `Refund && amount_cents > cap` | `crates/core/src/gate.rs:96,101` | 100% |
| 敏感数据导出含即拦（PII） | `Export && contains_pii → 1` | `crates/core/src/gate.rs:103` | 100% |
| 未知操作类型转复核（fail-closed） | `Other → 2` | `crates/core/src/gate.rs:105-106,133-136` | 100% |
| 操作类型白名单判定 | `decide_with_policy` 查 `allowed_ops` | `crates/core/src/gate.rs:308-316` | 100% |
| 三态「拦截优先」合并（block>review>allow） | 内核分支顺序 + 规则层 `rank()` | `crates/core/src/gate.rs:100-110`；`crates/core/src/cmdguard.rs:23-30` | 75%（内核内联，无独立通用 `merge_verdicts`，仅规则层有 rank） |
| 规范字节 + SHA-256 封签（`factseal-gate/v1`） | `canonical_op` 唯一字节序权威 | `crates/core/src/gate.rs:259-266` | 100% |
| 封签复核 / 算法版本化（未知版本报错不退回） | `seal`/`verify`/`verify_tagged`/`SEAL_ALGO_V1` | `crates/evidence/src/lib.rs:183-249` | 100% |
| 追加式审计哈希链（prev_seal 相接、断链可定位） | `chain::append`/`chain::verify` | `crates/evidence/src/chain.rs:1-159` | 100% |
| 判定收据（文本三栏 + `--json` 可程序消费） | `receipt_json` + `cmd_receipt` | `crates/core/src/receipt.rs:16-39`；`crates/cli/src/main.rs:286-377` | 100% |
| 危险命令护栏（命令链拆分、最坏胜出、shell 包装解包） | `check`/`check_segment`/`normalize` | `crates/core/src/cmdguard.rs:41-238` | 100%（规则层，非形式化） |
| 敏感路径保护 `guard-file` | `check_file` | `crates/core/src/cmdguard.rs:301-320` | 100%（规则层） |
| 跨工具数据流「读敏感→外发」拦截 | `flowguard::check` | `crates/core/src/flowguard.rs:37-75` | 75%（单次序列，无跨会话状态） |
| 声明式策略（退款上限/白名单/命令开关） | `Policy::parse`（零依赖 TOML-ish） | `crates/core/src/policy.rs:37-74` | 75%（无版本/发布/回滚） |
| CLI 多子命令编排 | `main` 分发 + 薄壳 | `crates/cli/src/main.rs:37-65` | 100% |
| MCP stdio 闸门（5 工具、`isError` 表示拦截） | `serve`/`handle_call`/`tools_json` | `crates/cli/src/mcp.rs:245-422` | 100%（极简、无鉴权） |
| Web 控制台本地判定（仅「判定」部分在 WASM） | `gate_decide_code`（C ABI 导出） | `crates/web-wasm/src/lib.rs:17-28` | 50%（判定已走 WASM；但 canonical/封签/审计链/收据 JSON 仍在 JS，违背前端纯壳红线，见 1.1.2、2.11） |
| Lean 独立规格 + 穷举对账 | `GateSpec.decide` + `Parity` + `rule_parity` 测试 | `lean/GateSpec.lean:39-47`；`lean/Parity.lean`；`crates/core/tests/rule_parity.rs` | 100% |
| Kani 有界模型检查（2 条 proof） | `decide_code_is_total_and_in_range` / `refund_over_cap_always_blocks` | `crates/core/src/gate.rs:142-175` | 100%（范围窄） |
| evidence 五门禁 + golden 回归 + 三端 e2e | `gates.toml` 清单 + `evidence.json` + scripts | `gates.toml`；`scripts/e2e_parity.js`,`evidence.sh`,`guard_e2e.sh`；`crates/cli/tests/golden_decisions.rs` | 100% |
| CI：fmt/typos/clippy/build/test/e2e/web-test | `.github/workflows/ci.yml` | `.github/workflows/ci.yml` | 75%（不含 Lean/Kani，见 1.1.2） |

### 1.1.2 需要扩展的功能（部分匹配，需在存量上改造）

| 需求功能 | 存量功能 | 差异说明（输入/输出、逻辑、边界） | 扩展方向 |
|---|---|---|---|
| **P1 持久化审计存储 + 检索/导出**（spec §6.4） | `evidence/src/chain.rs` 仅在内存/内存 Vec 上追加哈希链，无落盘、无查询、无导出、无租户维度 | 存量只有「链结构计算」；无持久化、无按维度检索、无导出、无留存期、无租户隔离 | 服务层新增 `factseal-store`：SQLite/Postgres schema（见 2.3.3），把 `chain::verify` 作为写入后校验；查询/导出走服务层 API |
| **P1 策略版本化 / 发布 / 回滚**（spec §6.1） | `policy::Policy` 单文件静态参数，无 `version`/`status`/`proof_ref`/下发 | 存量是「一份参数的即时解析」；需求要 `draft/proven/active/retired` 状态机、唯一 active、proof_ref 硬门槛、原子下发与回滚、低信任来源只收紧 | 新建 `rules` 领域层（`PolicyVersion` 状态机 + 门禁）+ 服务层 `policy-mgmt` 模块与其 API |
| **P1 身份鉴权 + 多租户**（spec §6.5） | 无（MCP/CLI/HTTP 均无凭据、无租户） | 全无 | 服务层新增 `factseal-auth`：凭据摘要/角色/租户、签发/撤销/轮换、RBAC + 租户隔离中间件 |
| **P1 配置中心 + 结构化可观测**（spec §6.6） | 判定日志为 `println!` 文本；无指标、无追踪、无告警 | 全无 | 服务层新增 `factseal-observe`：结构化日志 + 指标 + 追踪 + 告警；配置版本化/审计/回滚 |
| **P2 HTTP/OpenAPI 服务端**（spec §6.8） | 无 HTTP 入口（仅 CLI/MCP/Web） | 全无 | 服务层新增 `gate-server`（axum），复用同一 `core::decide`，三端一致 |
| **P2 一键安装写配置+备份+diff**（spec §6.7） | `cmd_integrate` 仅 `println!` 打印 MCP 配置 JSON | 存量只打印不写文件、不备份、不 diff、不可撤销 | `cli` 新增 `install` 子命令（或独立 `gate-install`）：写配置 + 备份 + diff + 卸载还原 |
| **P3 Kani 覆盖面扩展**（spec §6.2） | 仅 `gate.rs` 2 条 proof，未覆盖解析/合并 | 范围窄，无「不可信输入解析」「三态合并」覆盖 | 扩展 harness（含 `parse`、`merge_verdicts`、防绕过解码核心分支） |
| **P3 CI 化证明**（spec §6.2.9） | `ci.yml` 不含 Lean/Kani（手动 `just`） | 证明未进每次提交门禁 | `ci.yml` 增 `proof` job（Lean build + 对账 + Kani，防假绿） |
| **P4 危险命令规则库数据化**（spec §6.10） | `cmdguard.rs` 硬编码 `if l.contains(...)` 分支 | 规则与代码耦合、不可外置、不可扩展 | 抽为数据化规则集（TOML/JSON 描述 + 通用匹配器），`cmdguard` 改为加载规则数据 |
| **P4 跨进程/会话行为追踪**（spec §6.10） | `flowguard` 仅对一次传入序列判定，无持久会话态 | 无跨多次工具调用/会话的累积状态 | 服务层 `flow-state`：按 session 维护「已读敏感」标记，承接 guard-flow |
| **P4 PII 脱敏加固**（spec §6.10、§6.13） | 仅有 `contains_pii: bool`；封签字节不含明文但无字段级掩码 | 无身份证/手机/银行卡/凭据识别与掩码 | 新增 `pii` 掩码/摘要模块（核心或规则层，视纯度而定） |
| **P4 防绕过**（spec §6.10） | 无解码；base64/十六进制/拼接直接漏判 | 输入未还原即判定 | 新增 `obfuscation` 解码层：decode-then-decide，解码失败 fail-closed |
| **P4 证据签名**（spec §6.10） | 仅 SHA-256 可复算摘要，**不证明签发者身份** | 无法归责、他人可伪造一致结果 | 服务层/存证层新增 Ed25519 签名（sign/verify + 密钥轮换），`seal` 之上叠加 |
| **P4 前端 SRI/CSP**（spec §5.3） | `web/` 无 SRI/CSP，运行时无加固 | 无子资源完整性、无内容安全策略 | `web/` 静态资源加 SRI + CSP（禁未签名外链） |
| **前端纯壳：业务逻辑全部下沉 Rust/WASM**（用户硬约束，`DEV_PRINCIPLES` §五） | `web/index.html` 内联 JS 自行拼 canonical（`:176`）、用 WebCrypto 算 SHA-256（`:160`）、在 JS 维护审计链 `prevSeal`（`:140,178`）、在 JS 组装收据 JSON（`:193-200`）；`web-wasm` 仅导出 `gate_decide_code` 一个函数 | 存量仅「判定」走 WASM；canonical 编码、封签、审计链、策略解析、guard、收据 JSON 全在 JS，三端一致性靠「JS 手动对齐字符串」而非同源代码，存在漂移风险 | 扩展 `web-wasm` 导出面（见 2.11.2），把 canonical/封签/审计链/策略/guard/收据全部下沉到 Rust；`web/index.html` 改为只调 WASM 并渲染，删除全部业务算法（列为 P0 修正任务，见 2.11.5） |
| **P5 容器化/部署/健康/限流/基准/演练**（spec §6.11） | 无 | 全无 | 服务层 + 部署资产（Dockerfile、compose、部署脚本、探针、限流、P99 基准、故障注入） |

### 1.1.3 需要新增的功能或接口（存量完全没有；按 P1–P5 业务模块分组）

**P1 · 服务层骨架与治理**
1. `gate-server`：HTTP/OpenAPI 判定与管理服务（axum），复用 `core::decide`；本文先定接口契约，P2 完整联调。
2. `gate-store`：持久化审计与策略存储（SQLite 默认 / Postgres 可选），提供 append / query / export / chain-verify。
3. `gate-auth`：凭据签发/撤销/轮换、角色（agent/policy_admin/auditor/super_admin）、租户隔离中间件。
4. `policy-mgmt`：策略在线编辑、语法/语义校验、草稿、版本、下发、原子回滚、proof_ref 门禁。
5. `gate-observe`：结构化日志、指标（判定量/拦截率/延迟/错误/钩子存活）、分布式追踪、告警。
6. `config-center`：策略来源/阈值/开关/留存期等配置的集中、版本化、审计、回滚。

**P2 · 真实集成**
7. HTTP 判定/审计/策略 REST/OpenAPI 接口（鉴权 + 限流 + 超时 + fail-closed）。
8. 客户端 SDK（Rust 优先，封装鉴权/判定/留痕查询/错误处理）。
9. 真实 Claude Code / Cursor / 码道 的 `hook-pre` 联调与可撤销一键安装。
10. 一键安装：写客户端配置 + 备份原文件 + 打印 diff + 卸载还原。

**P3 · 形式化扩展**
11. 把稳定工程规则（危险命令核心分支、防绕过解码后的判定）纳入 Lean 规格 + 穷举对账。
12. Kani harness 扩展（解析、合并、解码分支）。
13. CI 化证明（每次提交跑 Lean build + 对账 + Kani，防假绿）。
14. 机器可读 proof receipt（proven/assumed/not_covered 三栏 JSON）并入 evidence 门禁。

**P4 · 规则与安全**
15. 数据化危险命令规则库（可扩展、可配置）。
16. 跨会话数据流状态追踪（`flow-state`）。
17. PII 识别与脱敏（身份证/手机/银行卡/凭据）。
18. 防绕过解码层（base64/hex/拼接/间接调用）。
19. 前端 SRI/CSP + 前端纯壳化（业务逻辑全部下沉 Rust/WASM，JS 只调 WASM 与渲染，见 2.11）。
20. Ed25519 证据签名 + 密钥轮换。
21. 负金额/边界加固。

**P5 · 部署与可靠性**
22. Dockerfile / compose / 可复现构建。
23. 部署脚本与部署文档（依赖/配置/升级/回滚）。
24. 健康检查（存活/就绪，未就绪 fail-closed）。
25. 限流/超时（超限 fail-closed）。
26. 判定 P99 性能基准（纳入 CI 门禁）。
27. 故障演练（存储不可用/证明缺失/下游拒绝/限流触发，验证无放行泄漏）。

**横切增补 · spec §5.12 采纳项（`[横切增补]`，不新增平行编号，挂既有 17/18/19 分组；详见 §2.15）**

| 编号 | 需求（EARS） | 与存量关系 | 设计小节 | 映射 tasks |
|---|---|---|---|---|
| E1 | 熔断（closed/open/half-open，打开即 fail-closed） | **新增**：现仅限流+超时（18.2），无熔断 | §2.15.1 | **18.5（建议新增）** |
| E2 | 存储语句级超时（与请求级构成双层） | **扩展**：18.2 仅请求级超时，缺语句级 | §2.15.2 | 18.2、23.3（补充） |
| E13 | 统一错误处理 + 优雅关闭 | **扩展**：9.2 已定中间件链骨架，缺统一错误映射与优雅关闭 | §2.15.3 | 9.2、18.x（补充） |
| E12 | PID 启停 + 端口兜底强杀 | **新增**：17.3 仅有启停脚本，缺 PID/端口兜底 | §2.15.4 | 17.3（补充） |
| E10 | pre-commit 通用卫生 + 单一门禁事实源 | **扩展**：现有 `.githooks` 仅 fmt/typos/gitleaks/golden 且三处清单漂移 | §2.15.5 | **19.8（建议新增）**，补强 19.1/19.5 |
| E3（不纳入） | 数据库操作类规则 | 可选 backlog（本次不做） | §2.15.6 | 13.x（backlog） |

## 1.2 存量功能详细分析

> 只分析对增量设计有直接约束的存量模块。约束识别优先于逻辑复述。

### 1.2.1 `gate`（判定内核，`crates/core/src/gate.rs`）——P0 心脏，扩展但不改变纯度

- **接口契约**：`decide_code(kind, amount_cents, contains_pii, cap_cents) -> u8`（0/1/2，无字符串无分配）；`decide(&OperationRequest)` 用默认上限；`decide_with_cap` 把 code 翻译成带理由三态并对负金额 fail-closed；`decide_with_policy` 先查白名单再走阈值；`canonical_op` 产出唯一封签字节。
- **业务规则**：分支顺序即优先级（refund 超额 block > export PII block > other review > allow），天然实现「拦截优先」；`>` 非 `>=` 是边界语义（Lean 对账用 `limit-1/limit/limit+1` 三点钉死）。
- **扩展点**：`OpKind` 枚举是操作类型的唯一登记处（与 Lean `OpType` 一一对应）；新增操作类型只在此扩展并同步 Lean。
- **约束（对增量的硬约束）**：**纯函数、无 IO、确定性、`forbid(unsafe_code)`**。P1–P5 任何「解码、脱敏、规则数据化」若要碰内核，必须在**求值前**把输入归约为纯事实，绝不把 fs/net/时钟带进 `gate`。

### 1.2.2 `policy`（声明式策略，`crates/core/src/policy.rs`）——P1 策略管理的种子

- **接口契约**：`Policy::parse(text) -> Result<Policy, String>`，零依赖 TOML-ish（`key = value` / `#` 注释 / `[section]` 忽略）。
- **业务规则**：只影响**门面参数与白名单**（`refund_cap_cents` / `allowed_ops` / `cmd_enabled` / `cmd_extra_deny`），不改形式化内核 `decide_code`。
- **约束**：无版本、无状态、无发布门禁、无租户。**P1 需在它之上建立 `PolicyVersion` 状态机（draft/proven/active/retired）与 proof_ref 门禁**，但不能把「版本/发布」逻辑塞进这个纯解析器——那属于 `rules` 领域层与服务层。

### 1.2.3 `cmdguard` / `flowguard`（规则层）——P4 数据化与状态化的起点

- **接口契约**：`cmdguard::check(cmd) -> CmdVerdict`（命令链拆分 + `normalize` 解 sudo/env/bash-c 包装 + 段级 `check_segment` + 最坏胜出）；`check_file(action, path)`；`flowguard::check(&[Step]) -> FlowVerdict`（一次性序列扫描，`saw_secret_read` 状态只在单次调用内）。
- **业务规则**：规则命中靠 `to_lowercase().contains(...)` 字符串匹配；pipe-to-shell 需在整条串上判（因为拆分丢失 `|` 语义）。
- **约束**：规则硬编码在代码里，不可配置、不可外部扩展；`flowguard` 状态不跨调用。**P4 数据化时**须保留「命令链拆分 + 最坏胜出 + 包装解包」这套确定性骨架，只把「分支表」换成数据；**P4 状态化**须在不改 `flowguard::check` 纯函数签名的前提下，由服务层 `flow-state` 维护跨会话累积状态。

### 1.2.4 `evidence`（封签 + 哈希链）——P4 证据签名的底座

- **接口契约**：`seal(bytes) -> Seal`（零依赖 SHA-256，标准向量钉死）；`verify`；`verify_tagged(algo, sha, bytes)`（未知算法版本返回 Err，不退回）；`chain::append`/`chain::verify`（seq + prev_seal + action 的链式封签）。
- **约束**：确定性、无随机盐、`forbid(unsafe_code)`、零依赖。**P4 Ed25519 签名必须在这之上「叠加」而非替换**：`seal`（SHA-256 可复算摘要）继续存在，签名是「对封签字节用私钥再签一层」，使「谁签发」可验真。密钥管理/轮换放服务层（core 不引网络/IO）。

### 1.2.5 `cli` + `mcp`（薄适配层）——P2 一键安装与真实联调的落点

- **接口契约**：`main` 子命令分发（`decide/receipt/guard-*/decide-policy/integrate/demo/proof/mcp/...`）；`mcp::serve` 是零依赖 newline-delimited JSON-RPC 2.0，5 个工具，`isError=block`。
- **约束**：MCP 极简、无鉴权、无真实宿主联调（当前仅本地 stdio）。**P2 真实集成**须保持「MCP 永远是 native 本地进程」不变（WASM 不承载 MCP），在其上叠加真实客户端的 `PreToolUse` 钩子与 `gate exec` ticket。

### 1.2.6 `web-wasm` + `web/`（Web 控制台）——前端纯壳化（P0 修正）+ P1 审计持久化对接

- **接口契约**：`gate_decide_code` 以 C ABI `#[no_mangle]` 导出（**当前是 C ABI，非 wasm-bindgen，且按红线保持如此**）；前端 `web/index.html` + `web/web.test.mjs`。
- **前端纯壳红线（用户硬约束）**：前端只做 DOM 与调用 WASM，判定、canonical、封签、审计链、策略解析、guard、收据 JSON 全在 Rust/WASM。**现状违背**：`web/index.html` 在 JS 内自行拼 canonical（`:176`）、用 WebCrypto 算 SHA-256（`:160`）、在 JS 维护 `prevSeal` 审计链（`:140,178`）、在 JS 组装收据 JSON（`:193-200`），而 `web-wasm` 仅导出 `gate_decide_code` 一个函数——这是本次修订要消除的技术债（P0 修正，见 2.11.5）。
- **约束**：纯静态、无后端、本地判定。**P1 审计持久化**时，Web 审计台从「内存」升级为「经 HTTP 服务端查询」（可选，离线模式仍保留本地内存，且本地内存的链仍由 WASM `audit_append/verify` 维护）；**P4 前端加固**须加 SRI + CSP，且所有数据展示一律来自 WASM/服务端返回值，前端不重算。

### 1.2.7 `lean` + `gates` + `evidence.json` + `ci.yml`（证明与门禁）——P3 CI 化的基座

- **接口契约**：`lean/GateSpec.lean`（独立规格，只写 Bool 语义、不引 Rust）；`lean/Parity.lean`（枚举事实域全组合打印 CSV）；`crates/core/tests/rule_parity.rs`（逐行 Rust 重算比对）；`gates.toml`（门禁清单，kani/lean-build 为 slow 非 required）；`evidence.json`（五门禁 pass 收据）；`ci.yml`（fmt/typos/clippy/build/test/e2e/web-test，**不含 Lean/Kani**）。
- **约束**：对账表 `lean/parity_table.csv` 是「规格现算结果」，不得手改；`kani/` 目录当前为空（proof 内联在 `gate.rs` 的 `#[cfg(kani)]`）。**P3 CI 化**须把 Lean build + 对账 + Kani 并入 `ci.yml` 并防假绿（门禁自测 + 形状校验）；**P3 receipt** 须从「收据文本」升级为「机器可读 JSON 进 evidence」。

### 1.2.8 存量约束汇总（设计必须尊重的既有事实）

1. **核心零依赖已成事实**：`crates/core/Cargo.toml`、`crates/evidence/Cargo.toml` 的 `[dependencies]` 均为空；`unsafe_code = "forbid"`。
2. **web-wasm 坚持 C ABI、不引入 wasm-bindgen（用户硬约束，`DEV_PRINCIPLES` §五）**：现有 `#[no_mangle] extern "C"`；导出面扩展一律走 C ABI + 线性内存 `(ptr,len)` 协议（见 2.11.3），保持 `factseal-web-wasm` 零依赖、小体积。wasm-bindgen 仅作「将来可选」的取舍记录（见 2.11.4），当前不采用。
3. **无任何服务层**：没有 store/server/auth/observe/install/sdk crate——这是 P1/P2/P5 的主体工作量。
4. **Kani 覆盖窄、CI 不含证明**：P3 的核心缺口。
5. **规则硬编码、无跨会话状态、无解码、无签名、前端无加固**：P4 的核心缺口。
6. **集成只打印**：P2 一键安装的核心缺口。

---
# 二、增量设计方案

## 2.1 总体架构

### 2.1.1 现状上下文（P0，单机零依赖）

```plantuml
@startuml
skinparam componentStyle rectangle

actor "个人开发者" as DEV
actor "审计员(本地)" as AU
node "AI 工具宿主\n(Claude/Cursor/码道)" as AITOOL
node "CLI (native)" as CLI
node "MCP 闸门 (native, stdio)" as MCP
node "Web 控制台 (Rust→WASM)" as WEB
component "判定核心 (单份 Rust)\ngate · policy · cmdguard · flowguard · receipt" as CORE
component "存证层 (零依赖)\nSHA-256 seal · 追加式 chain" as EVID
node "码道/证明链路 (离线)\nLean GateSpec+Parity · Kani" as PROOF
database "生效策略 (policy.toml)" as POL
database "本地文件/内存留痕" as LOG

DEV --> CLI : 粘贴操作
DEV --> AITOOL : 使用 AI
AU --> WEB : 本地复核
AITOOL --> MCP : 执行前强制调用 (每操作 1 次)
MCP --> CORE
CLI --> CORE
WEB --> CORE : 模块内 (C ABI)
CORE --> EVID
CORE --> POL : 读取参数
EVID --> LOG : 追加留痕
PROOF ..> CORE : 离线对账/证明 (不在运行时)
@enduml
```

要点：三端（CLI/MCP/WASM）**进程内/模块内**调用同一份 `core`；无网络、无数据库、无后端；证明离线预跑、运行时只展示结论。这是必须保住的 P0 骨架。

### 2.1.2 生产形态上下文（P1–P5）

```plantuml
@startuml
skinparam componentStyle rectangle

actor "个人开发者" as DEV
actor "企业合规官" as CO
actor "安全负责人" as SO
actor "审计员" as AU
actor "平台开发者/运维" as OPS

node "AI 工具宿主\nClaude Code / Cursor / 码道\n(PreToolUse hook / MCP stdio)" as AITOOL
node "CLI (native)" as CLI
node "Web 控制台 (WASM, 纯静态)" as WEB
node "管理前端 (P1/P2 增强)" as ADMIN

node "gate-server (axum)\nHTTP/OpenAPI · 鉴权 · 限流 · 超时" as SERVER
node "核心判定 (零依赖, 多 target)\ngate · policy · rules · evidence" as CORE
node "gate-store (P1)\nSQLite 默认 / Postgres 可选" as STORE
node "gate-observe (P1)\n结构化日志/指标/追踪/告警" as OBS
node "码道/证明链路 + CI (P3)\nLean · Parity · Kani · receipt" as PROOF

DEV --> CLI
CO --> ADMIN : 在线编辑策略/下发/回滚
SO --> ADMIN : 审阅证明/高风险拦截
AU --> ADMIN : 检索/复核/导出证据
OPS --> SERVER : SDK / HTTP 接入
AITOOL --> CLI : hook-pre 强制 (native 本地)
CLI --> CORE : 进程内判定
WEB --> CORE : wasm 本地判定(离线可用)
ADMIN --> SERVER : 策略/审计/凭据 API
SERVER --> CORE : 同源判定 (进程内库调用)
SERVER --> STORE : 策略/留痕持久化
SERVER --> OBS : 日志/指标/追踪
PROOF ..> STORE : 证明 receipt 归档
PROOF ..> CORE : 离线对账/证明 (不在运行时)
@enduml
```

通信要点：
- **AI 工具 → CLI(`hook-pre`) → CORE**：本地进程内，保持「事中拦截挂执行层」不变，**不因上云而把钩子搬到网络**。
- **ADMIN/OPS → gate-server → CORE**：HTTP（JSON/OpenAPI），服务端进程内库调用同一份 `core`，确保与本地三端同判定同封签。
- **SERVER → STORE**：Postgres（生产主用，sqlx 异步连接池）或 SQLite（测试/离线/单机回退），仅服务层触达。
- **CORE 永远不被 SERVER 之外的东西依赖，也不反向依赖任何服务层 crate**。

### 2.1.3 服务/组件总体架构（workspace / crate 划分 + 依赖单向图）

在 P0 四 crate（`core`/`evidence`/`cli`/`web-wasm`）之上新增服务层与边缘 crate：

```
factseal/
├── Cargo.toml                # [workspace] members + [workspace.dependencies]
├── crates/
│   ├── core/         [P0 零依赖] 判定引擎 + 策略数据结构 + 规则求值 + canonical
│   ├── evidence/     [P0 零依赖] SHA-256 seal + 证据包 + 追加式哈希链
│   ├── cli/          [P0 薄适配] 子命令 + MCP stdio + P2 install 子命令
│   ├── web-wasm/     [P0 边缘]   C ABI 导出（判定/复核）
│   ├── rules/        [P1 新增, 零依赖] PolicyVersion 状态机 + 内置规则 + proof_ref 门禁
│   ├── pii/          [P4 新增, 零依赖] PII 识别/掩码/摘要（纯函数）
│   ├── obfuscation/  [P4 新增, 零依赖] base64/hex/拼接 解码-再判定
│   ├── store/        [P1 新增, 引 sqlx] 持久化审计/策略/凭据（trait + SQLite/PG）
│   ├── auth/         [P1 新增] 凭据摘要/角色/租户/RBAC 中间件
│   ├── server/       [P1/P2 新增, 引 axum/tokio] HTTP/OpenAPI + 限流/超时/健康检查
│   ├── observe/      [P1 新增] 结构化日志/指标/追踪/告警
│   ├── install/      [P2 新增] 写配置+备份+diff+卸载还原
│   └── sdk/          [P2 新增] 客户端 SDK（Rust）
├── lean/             [P0/P3] GateSpec + Parity（更多规则纳入）
├── kani/             [P3] 独立 harness（parse/merge/decode）
├── scripts/          [P0/P3] 门禁脚本 + proof-receipt 生成
├── deploy/           [P5] Dockerfile / compose / 部署脚本 / 探针配置
└── docs/             [P0/P5] 架构/威胁模型/部署文档
```

依赖单向图（禁止反向依赖）：

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam packageStyle rectangle

package "核心（零依赖 · 多 target · 禁 unsafe）" {
  [core] as CORE
  [evidence] as EVID
  [rules] as RULES
  [pii] as PII
  [obfuscation] as OBF
}
package "边缘适配（native/wasm）" {
  [cli] as CLI
  [web-wasm] as WASM
}
package "服务层（允许引依赖）" {
  [store] as STORE
  [auth] as AUTH
  [server] as SERVER
  [observe] as OBS
  [install] as INSTALL
  [sdk] as SDK
}

CLI --> CORE
CLI --> EVID
CLI --> RULES
CLI --> INSTALL
WASM --> CORE
WASM --> EVID
RULES --> CORE
PII --> CORE
OBF --> CORE
SERVER --> CORE
SERVER --> RULES
SERVER --> STORE
SERVER --> AUTH
SERVER --> OBS
STORE --> EVID
AUTH ..> STORE
SDK ..> SERVER : HTTP
note bottom of CORE : 零第三方依赖\nforbid(unsafe_code)
@enduml
```

各新增 crate 职责一句话：
- `rules`：`PolicyVersion` 状态机（draft/proven/active/retired）、内置规则集、`proof_ref` 发布门禁、低信任来源「只收紧」策略合并。
- `pii`：纯函数识别/掩码/摘要（身份证/手机/银行卡/凭据），供证据包与展示复用。
- `obfuscation`：纯函数解码（base64/hex/动态拼接），解码失败返回 `Err`（fail-closed），供判定前还原。
- `storage`：定义统一 `Storage` trait（审计 `append/head/all_by_tenant/verify` + 策略 `save/current/versions/toml`），实现 **Postgres（生产主用，`sqlx` 异步池）** 与 **SQLite（测试/离线/单机回退）**；详见 §2.12。
- `auth`：凭据校验（只存摘要）、角色 RBAC、租户隔离中间件。
- `server`：HTTP/OpenAPI、限流、超时、健康探针、把请求落到 `core::decide` 与 `store`。
- `observe`：结构化日志 + 指标 + 追踪 + 告警。
- `install`：写配置 + 备份 + diff + 卸载还原（借鉴 avakill setup / laya-guard install）。
- `sdk`：客户端 SDK，封装鉴权、判定、留痕查询、错误处理。

### 2.1.4 三条主数据流

1. **判定链路（事中拦截）**：AI 工具 `PreToolUse` → `cli hook-pre` → `obfuscation` 还原 → `pii` 打标记 → `core::decide`（三态）→ `evidence::seal_package` → `store` 落留痕（带 prev_seal 链 + P4 签名）→ allow 签发 ticket / block 阻断。**全程本地，不经网络。**
2. **管理链路（可运营）**：合规官在管理前端编辑策略 → `server` 校验 → `rules` 状态机（draft→proven 需 proof_ref）→ `store` 存版本 → 下发/回滚留痕 → 目标租户生效。
3. **证明/证据链路（可复核）**：规则/策略变更 → CI 跑 Lean build + 对账 + Kani → 生成机器可读 `proof_receipt` → 归档 `store` → evidence 门禁校验 → 对外展示三栏（证明/假设/不覆盖）。

### 2.1.5 核心零依赖红线的依赖矩阵

| crate | 第三方依赖 | 触碰平台能力（fs/net/clock/thread） | unsafe | 可进 wasm |
|---|---|---|---|---|
| core / evidence / rules / pii / obfuscation | **无** | 否（只收已给定输入/时间戳） | forbid | 是 |
| cli / web-wasm | cli 极少；**web-wasm 零依赖（纯 C ABI，不引 wasm-bindgen）** | cli 用 fs/clock；wasm 只用线性内存（SHA-256 走核心零依赖实现，不用 WebCrypto） | cli forbid / wasm 允许 FFI 边界 | wasm 是 |
| store / auth / server / observe / install / sdk | 允许（sqlx/axum/tokio/ed25519-dalek 等） | 是 | 遵循 clippy | 否（native 服务层） |

**机器核对**：P1 增 `just check-arch`，断言核心 crate 的 `[dependencies]` 为空且无 `std::net`/`std::fs` 引用，防止依赖悄悄渗入内核。

## 2.2 接口设计

### 2.2.1 总体设计

接口分类：① 判定核心（`core`，稳定）；② 策略/规则（`rules`，稳定）；③ 存证（`evidence`，稳定）；④ 服务层 HTTP/OpenAPI（`server`，稳定，P2 定稿）；⑤ 策略管理/审计/鉴权 API（P1）；⑥ MCP（稳定）；⑦ SDK（P2，实验）。

原则：**强类型、避免 `serde_json::Value`/字符串 Map 作为内部契约**；JSON 仅在 HTTP/MCP/WASM 最外层边界解析为强类型；接口语义变更（尤其 `Verdict`/`canonical_op`）必须同步 Lean 规格并重跑对账。接口版本策略：服务层 API 走 URL 主版本（`/v1/...`），破坏性变更升主版本并给迁移期。

### 2.2.2 核心判定接口（沿用 P0 契约，扩展不破坏）

```rust
// 三态：声明顺序即优先级（Block 最高）
pub enum Verdict { Allow, Review, Block }
pub struct RuleOutcome { pub rule_id: RuleId, pub verdict: Verdict, pub class: RuleClass } // class = Formal | Heuristic
pub struct Decision {
    pub verdict: Verdict,
    pub matched_rules: Vec<RuleId>,
    pub reason: String,
    pub policy_version: PolicyVersion,
    pub channel: Channel,          // cli|mcp|web|http
    pub decided_at: Timestamp,
}
pub trait Rule { fn id(&self) -> RuleId; fn eval(&self, req: &OperationRequest, p: &PolicyVersion) -> RuleOutcome; }
pub fn decide(policy: &Policy, req: &OperationRequest) -> Decision;
pub fn merge_verdicts(outcomes: &[RuleOutcome]) -> Verdict;   // Block>Review>Allow，P3 起纳入 Kani/Lean
pub fn canonical_op(op: &OperationRequest) -> String;         // 唯一封签字节权威（保持 v1）
```

- 业务说明：三端 + HTTP 唯一判定入口。
- 前置：`policy` 已加载 active 版本；`req` 已通过边界解析。
- 后置：确定三态；调用方写 1 条留痕（含 seal）。
- 异常映射：内部不 panic；策略不可用/超时 → `Decision{verdict:Block, reason:"策略不可用"}`（fail-closed）。
- 兼容：新增字段（如 `tenant_id`、`rule_class`）以「可选 + 默认值」方式演进，`canonical_op` 的 v1 语义不因非判定字段变动而变（channel/tenant 不入封签）。

### 2.2.3 服务层 HTTP/OpenAPI 接口（P1 骨架 / P2 完整，axum，服务层）

| 方法 & 路径 | 用途 | 鉴权/租户 | 稳定性 |
|---|---|---|---|
| `POST /v1/decide` | 判定一次操作 | 凭据 → 角色 agent | 稳定 |
| `GET /v1/audit/records` | 按维度检索留痕 | 凭据 → auditor/admin，按 tenant 过滤 | 稳定 |
| `GET /v1/audit/records/{id}` | 单条留痕 + 封签/签名 | 同上 | 稳定 |
| `POST /v1/audit/export` | 导出脱敏证据包（含校验清单） | auditor/admin | 稳定 |
| `GET /v1/policies` / `POST /v1/policies` | 列出/创建策略 | policy_admin | 稳定 |
| `POST /v1/policies/{id}/versions` | 保存草稿版本（校验） | policy_admin | 稳定 |
| `POST /v1/policies/{id}/versions/{v}/rollout` | 下发到租户 | policy_admin + 二次确认 | 稳定 |
| `POST /v1/policies/{id}/rollback` | 原子回滚到上一生效版本 | policy_admin | 稳定 |
| `POST /v1/credentials` / `DELETE /v1/credentials/{id}` | 签发/撤销凭据 | super_admin | 稳定 |
| `POST /v1/workflow/check` | 提交有序步骤 → 逐步三态判定 + 整体收据（WorkflowGuard，见 §2.13） | 凭据 → agent，按 tenant 隔离 | 实验（P1 MVP） |
| `GET /v1/workflow/{run_id}` | 按 `workflow_run_id` 取整体收据（幂等重放返回首次结论） | 同上 | 实验（P1 MVP） |
| `GET /healthz` / `GET /readyz` | 存活/就绪探针（`readyz` 含存储连通性，连不上 fail-closed） | 无（内网） | 稳定（P5） |

`POST /v1/decide` 契约（示意，强类型字段）：
- 入参：`{ request_id, agent_id, operation_type, target, amount_cents?, data_fields?, context?, submitted_at, channel:"http", hook_context? }`（`tenant_id` 由凭据推导，不信任请求体）。
- 出参：`{ verdict:"allow|block|review", matched_rules:[...], reason, policy_version, seal:{algo,sha256}, signature? }`。
- fail-closed：未鉴权 401 / 跨租户 403 / 超限 429 / 超时 504，**均不返回 allow**。
- **统一错误处理契约（E13，详见 §2.15.3）**：服务层以统一 `ApiError` 经 `IntoResponse` 映射标准失败状态（401/403/400/404/429/504/503/500）；错误响应**不含 verdict 或 verdict 恒非 allow**（类型层面将错误与 `Decision` 分离，编译期无法把错误当 allow 返回）；panic 由兜底中间件转 500，**任何错误路径绝不返回 allow**。

### 2.2.4 策略管理接口（P1）

```rust
// rules crate：状态机 + 门禁（无 IO，纯领域）
pub enum PolicyStatus { Draft, Proven, Active, Retired }
pub struct PolicyVersion { pub version: u32, pub scope: Scope, pub status: PolicyStatus, pub rules: Vec<Rule>, pub proof_ref: Option<ProofRef>, pub rollback_point: Option<u32> }
pub fn validate_draft(v: &PolicyVersion) -> Result<(), Vec<ValidationError>>;  // 非法阈值/未知字段/id 冲突/环/空策略
pub fn gate_active(v: &PolicyVersion) -> Result<(), GateError>;                // active 必须绑定 Lean+对账+Kani 三层/或 proof_receipt
pub fn can_only_tighten(base: &PolicyVersion, incoming: &PolicyVersion) -> Result<(), TightenError>; // 低信任来源只收紧
```

业务说明：合规官在线编辑 → `validate_draft` → 存草稿；发布前 `gate_active` 校验 proof_ref；下发/回滚由服务层调用 `store` 原子写 + 留痕。异常：缺证明层 → 拒绝 active 并提示缺哪层；回滚目标不可用 → 保持当前版本不变并告警。

### 2.2.5 审计检索 / 导出接口（P1，`Storage` trait）

> v3 起审计与策略统一收敛到服务层 **`Storage` trait**（审计 `append/head/all_by_tenant/verify` + 策略 `save/current/versions/toml`），由 `PgStore`（生产主用）与 `SqliteStore`（测试/离线/单机回退）双实现，注入方式与异步选型详见 §2.12。下面的 `AuditStore` 为其**审计子集**的历史签名，落地时并入统一 `Storage` 契约。

```rust
pub trait AuditStore {
    fn append(&self, rec: &AuditRecord) -> Result<Seal, StoreError>;       // 写后校验 prev_seal 链
    fn query(&self, f: &AuditFilter) -> Result<Vec<AuditRecord>, StoreError>;
    fn get(&self, id: &RecordId) -> Result<Option<AuditRecord>, StoreError>;
    fn verify_chain(&self, tenant: &TenantId, range: ChainRange) -> Result<ChainCheck, StoreError>;
}
pub struct AuditFilter { pub tenant: TenantId, pub from: Option<Timestamp>, pub to: Option<Timestamp>, pub agent: Option<AgentId>, pub op_type: Option<OperationType>, pub verdict: Option<Verdict>, pub channel: Option<Channel>, pub limit: usize, pub cursor: Option<String> }
```

导出：`export(filter) -> ExportPackage`（脱敏 + manifest + 逐项 sha256 + 溯源清单），导出前校验权限与脱敏，任一不符拒交付（对应 spec §6.13 合规包）。

### 2.2.6 鉴权 / 多租户接口（P1，`auth`）

```rust
pub enum Role { Agent, PolicyAdmin, Auditor, SuperAdmin }
pub struct Principal { pub tenant: TenantId, pub credential: CredentialId, pub role: Role }
pub trait Authenticator {
    fn authenticate(&self, presented: &CredentialToken) -> Result<Principal, AuthError>;  // 只比对摘要，不存明文
    fn authorize(&self, p: &Principal, need: Permission) -> Result<(), AuthError>;         // RBAC + 租户隔离
}
```

约束：`tenant_id` 一律由凭据推导，永不信任请求体；跨租户访问返回 403 并留痕告警；凭据只存可验证摘要/引用，日志/展示脱敏。

### 2.2.7 MCP 接口演进（P2，native only）

- 保留 P0 的 5 工具与 `isError=block` 语义（向后兼容）。
- 新增：`hook-pre`（宿主 `PreToolUse` 钩子入口，从 stdin 读「拟调用工具+参数」翻译成 `OperationRequest`）与 `gate exec --ticket <t> -- <cmd>`（受控执行器，无 ticket fail-closed）。
- 鉴权：P2 起 MCP 本地进程可携带本机凭据（由 `install` 写入），但「执行前钩子强制」不因鉴权而放宽。

### 2.2.8 客户端 SDK 接口（P2，`sdk`，实验级）

```rust
pub struct GateClient { /* base_url, credential, timeout */ }
impl GateClient {
    pub fn decide(&self, req: &OperationRequest) -> Result<Decision, SdkError>;
    pub fn query_audit(&self, f: &AuditFilter) -> Result<Vec<AuditRecord>, SdkError>;
    pub fn export(&self, f: &AuditFilter) -> Result<ExportPackage, SdkError>;
}
```

封装鉴权头、超时、429/5xx 重试与错误映射；判定语义与三端一致（同 `canonical_op`）。

## 2.3 数据模型

### 2.3.1 设计目标

- 领域对象与 `spec.md` §2 术语、§8 数据约束逐字对齐（`OperationRequest`/`Policy`/`Rule`/`Verdict`/`AuditRecord`/`VerificationReceipt`/`CompliancePackage`/`TenantCredential`）。
- **金额用整数分（`i64 cents`）**，不用浮点（跨端一致 + 可进 Lean 离散域 + Kani 可证无溢出）。
- **全静态类型**，JSON 仅在最外层边界解析为强类型。
- 与存量兼容：审计只追加、带版本与封签；策略升级后历史留痕仍可复核（封签格式版本化 `factseal-gate/v1`）。
- 租户隔离：策略/留痕/凭据一律带 `tenant_id`，服务层按 principal.tenant 强制过滤。

### 2.3.2 核心领域模型（类图，属性/方法签名，不含技术字段）

```plantuml
@startuml
skinparam classAttributeIconSize 0

enum Verdict { Allow Review Block }
enum Channel { Cli Mcp Web Http }
enum Scope { Personal Enterprise }
enum PolicyStatus { Draft Proven Active Retired }
enum RuleClass { Formal Heuristic }

class OperationRequest {
  request_id : RequestId
  agent_id : AgentId
  operation_type : OperationType
  target : String
  amount_cents : Option<i64>
  data_fields : Vec<DataField>
  channel : Channel
  hook_context : Option<HookAction>
  submitted_at : Timestamp
}
class DataField { name : String ; is_sensitive : bool }
class Policy { policy_id : PolicyId ; versions : Vec<PolicyVersion> }
class PolicyVersion { version : u32 ; scope : Scope ; status : PolicyStatus ; proof_ref : Option<ProofRef> ; rollback_point : Option<u32> }
class Rule { rule_id : RuleId ; description : String ; action : Verdict ; class : RuleClass ; source : String ; auto_decidable : bool }
class Decision { verdict : Verdict ; reason : String ; policy_version : u32 ; channel : Channel }
class AuditRecord { record_id : RecordId ; request_digest : String ; verdict : Verdict ; matched_rules : Vec<RuleId> ; channel : Channel ; seal : Seal ; signature : Option<Signature> ; prev_seal : Seal }
class ProofReceipt { policy_version : u32 ; proven : Vec<String> ; assumed : Vec<String> ; not_covered : Vec<String> ; source_hash : String }

Policy "1" *-- "many" PolicyVersion
PolicyVersion "1" *-- "many" Rule
OperationRequest "1" --> "0..*" DataField
OperationRequest ..> Decision : decide()
Decision "1" --> "1" AuditRecord : seal+sign
AuditRecord "1" --> "0..1" ProofReceipt : policy_version
@enduml
```

字段对齐说明：`OperationRequest` 在 P0 精简结构（kind/amount_cents/contains_pii/channel）之上扩展 `agent_id/target/data_fields/submitted_at/hook_context/tenant`（P1 起），但**判定内核只消费归约后的纯事实**；`AuditRecord.request_digest` 对敏感字段掩码/摘要、不含明文；`Rule.class` 区分形式化/启发式，对外表述据此分栏。

### 2.3.3 持久化存储 schema 与选型取舍（P1）

**选型（spec §5.11 v3 明确决策）：生产持久化主用 PostgreSQL（`sqlx-postgres`，异步连接池）；SQLite 仅作测试/离线演示/单机回退；二者以服务层统一 `Storage` trait 抽象，切换只换实现、不改判定。禁止「每请求新建 rusqlite 连接」作为生产形态（现状 `server.rs` 每 handler `AuditStore::open` 即属待替换项）。**

| 维度 | PostgreSQL（主用/生产） | SQLite（测试/离线/单机回退） |
|---|---|---|
| 定位 | 生产唯一合规形态 | 仅测试、离线 demo、无 PG 环境回退 |
| 部署/运维 | 独立实例（本地走 docker-compose；生产托管） | 单文件、零运维 |
| 并发/水平扩展 | 连接池 + 多实例 + RLS + PITR | 单写多读（WAL），不适合多实例高频写 |
| 多租户隔离 | 应用层 `WHERE tenant`（必选）+ RLS（可选加固） | 应用层 `WHERE tenant`（必选） |
| 备份/审计合规 | 成熟备份/PITR | 文件级备份 |
| 结论 | **生产默认** | **不得作为生产形态；仅测试/离线/显式回退** |

> 取舍理由、「为什么不采用纯 Postgres」、双后端契约一致性见 §2.12 与 §2.14。

核心表（逻辑 schema，Postgres 主用；SQLite 测试回退同构；**所有表必须含 `tenant` 列并强制应用层 `WHERE tenant = 凭据推导租户`，`tenant` 永不信任请求体**；详见 §2.12.4）：
- `tenants(tenant_id PK, name, created_at)`
- `credentials(credential_id PK, tenant_id, role, secret_digest, key_id, status, rotated_at, expires_at, created_at)`
- `policies(policy_id PK, tenant_id, created_at)`
- `policy_versions(policy_id, version, scope, status, proof_ref_json, rules_blob, created_by, created_at, rollback_point, PK(policy_id,version))`
- `audit_records(record_id PK, tenant_id, seq, prev_seal, request_digest, verdict, matched_rules_json, channel, policy_version, seal, signature, algo, key_id, created_at)`；**每 tenant 一条链**（`verify_chain` 按 tenant+seq 校验 `prev_seal`）
- `rollouts(id PK, tenant_id, policy_id, from_version, to_version, action, operator, created_at)`（下发/回滚留痕）
- `config_entries(key, scope, value_json, version, updated_by, updated_at)` + `config_versions(...)`
- `proof_receipts(policy_id, version, source_hash, commit, receipt_json, created_at)`

关键索引：`audit_records(tenant_id, created_at)`、`(tenant_id, verdict)`、`(tenant_id, op_type)`、`(tenant_id, channel)`。
迁移：采用 **`sqlx migrations`（`migrations/` 目录、版本化、只前向）**，取代原手写 `schema_version` 脚本；P1 上线时提供「存量内存/文本留痕 → 表」导入器，导入后 `verify`（复用 `evidence::chain::verify`）必须通过方可宣称迁移成功（详见 §2.12.4）。

### 2.3.4 策略版本 / 发布 / 回滚模型（P1）

状态机（`rules`）：`Draft → Proven → Active → Retired`。
- 进入 `Proven`：必须附 `ProofRef`（Lean 性质 + 穷举对账 + Kani 三层结论；P3 起为机器可读 `ProofReceipt`）。
- 进入 `Active`：同 policy_id 下「同一时刻唯一 active」；`rollback_point` 记录上一 active 版本。
- `Retired`：被新版本取代的旧版本保留下沉，不删除（历史可复核）。
- **原子回滚**：回滚 = 把 `rollback_point` 所指的已证明版本重新置 active，事务内完成并写 `rollouts` 留痕；目标不可用则保持现版本并告警。
- **低信任来源只收紧**：`can_only_tighten(base, incoming)` 只允许新增 block/review 或降低阈值，禁止放宽；放宽须显式 `--trust` 且经 proof_ref 生效。

### 2.3.5 证据签名与 proof receipt 模型（P3/P4）

- **证据签名（P4）**：在 P0 `seal`（SHA-256 可复算摘要）之上叠加 **Ed25519** 签名：`AuditRecord.signature = sign(私钥, seal 字节)`，`key_id` 指向登记公钥；验签 `verify(公钥, seal, signature)` 判定签发者真伪。密钥管理与轮换在服务层（`store.credentials.key_id`），core 不引 IO。
- **诚实边界**：P0 封签仅「不可静默篡改」，**不证明签发者身份**；P4 签名才升级为「可验真、可归责」。
- **机器可读 proof receipt（P3）**：JSON 结构 `ProofReceipt { schema_version, policy_id, policy_version, source_hash, commit, lean:{built,theorems}, parity:{combos,mismatches}, kani:{harnesses,version}, proven:[...], assumed:[...], not_covered:[...], recorded_at }`，随 CI 生成并纳入 evidence 门禁（见 2.6.4）。

---
## 2.4 P1 生产工程落地设计

> 主题：身份鉴权 + 多租户；持久化审计存储；策略管理（在线编辑+版本+发布/回滚）；配置中心；可观测。
> 全部落在服务层（`store`/`auth`/`server`/`observe`/`rules`），**判定核心不变**。

### 2.4.1 身份鉴权与多租户（`auth` + `store`）

- **凭据模型**：只存 `secret_digest`（对凭据做 SHA-256/HMAC 摘要，绝不存明文）；`credential_id`/`role`/`tenant_id`/`status(active|revoked|expired)`/`rotated_at`/`expires_at`/`key_id`。
- **角色**：`agent`（只能 `POST /v1/decide`）、`policy_admin`（策略编辑/下发/回滚）、`auditor`（检索/复核/导出）、`super_admin`（凭据管理 + 上述）。
- **租户隔离**：`tenant_id` 由凭据推导，**永不信任请求体**；任何查询注入 `WHERE tenant_id = principal.tenant`；跨租户访问返回 403 并写高优先级告警留痕。
- **凭据轮换/撤销**：`rotate` 生成新 `credential_id` 并置旧 `expired`；`revoke` 置 `revoked`；失效/过期请求一律拒绝并留痕。
- **鉴权流程**：

```plantuml
@startuml
start
:收到带凭据的请求 (HTTP / MCP-bridge);
:提取 credential_id + token;
:查 credential 摘要 + status;
if (凭据无效/过期/撤销?) then (是)
  :401/403 + 写鉴权失败留痕;
  stop
endif
:解析 principal (tenant, role);
if (角色无该权限?) then (是)
  :403 + 写越权留痕;
  stop
endif
if (目标数据跨租户?) then (是)
  :403 + 高优先级告警留痕;
  stop
endif
:进入判定 / 管理逻辑;
stop
@enduml
```

### 2.4.2 持久化审计存储（`Storage` trait，schema 见 2.3.3、详设见 §2.12）

- **抽象**：审计与策略统一由服务层 `Storage` trait 承载（审计 `append/head/all_by_tenant/verify` + 策略 `save/current/versions/toml`）；`PgStore`（生产）与 `SqliteStore`（测试/离线）双实现，切换只换实现、不改 `core`（v3 取代「SQLite 默认」旧表述）。
- **写入**：`append` 在事务内取该 tenant 链尾 `prev_seal` → 计算 `seal`（复用 `evidence::chain::entry_seal`）→ 插入 →（P4）叠加 Ed25519 `signature` → 返回 `AuditEntry`。**写入失败 → 该次判定 fail-closed（返回 review「存证失败」）**，绝不因存不了而放行（spec §6.4.3）。同租户链头追加须**串行一致**（PG：`pg_advisory_xact_lock(hashtext(tenant))` + `UNIQUE(tenant,seq)`；SQLite：`BEGIN IMMEDIATE`）。
- **检索**：`all_by_tenant(tenant)` 强制 `WHERE tenant`；`query(AuditFilter)` 按时间/agent/op_type/verdict/channel 过滤 + 游标分页。
- **导出一致性**：`export` 前 `verify(tenant)`，校验每条 `prev_seal` 相接、`seal` 自洽、（P4）签名有效；任一失败 → 标「不可信」拒绝导出。
- **留存期**：`config-center` 配 `retention_days`；过期归档不硬删关键记录（只追加）。
- **迁移**：`sqlx migrations` 只管 schema；提供「P0 内存/文本留痕 → 表」导入器，导入后全链复校（详见 §2.12.4）。
- **取舍**：生产用 Postgres（多租户高吞吐、RLS、PITR、连接池），SQLite 仅测试/离线/显式回退；连接、fail-closed、注入细节见 §2.12。

### 2.4.3 策略管理（在线编辑 + 版本 + 发布/回滚，`rules` + `server`）

- **编辑校验** `validate_draft`：拒非法阈值（负上限/超界）、未知字段、`rule_id` 冲突、版本环、空策略（spec §6.1.3）。
- **发布门禁** `gate_active`：`Active` 必须绑定 proof_ref 三层（Lean 性质 + 穷举对账 + Kani；P3 起机器可读 receipt），缺层拒绝并提示缺哪层。
- **下发 / 原子回滚**：服务层事务写 `policy_versions` 与 `rollouts`，回滚指向 `rollback_point`（已证明旧版本），目标不可用则保持现版本 + 告警。
- **只收紧** `can_only_tighten`：低信任来源（被审工具/项目内策略）只能加严，放宽须 `--trust` + proof_ref。

```plantuml
@startuml
[*] --> Draft : 在线编辑/校验通过存草稿
Draft --> Proven : 附 proof_ref (Lean+对账+Kani / receipt)
Proven --> Active : gate_active 通过 (同 policy 唯一 active)
Active --> Retired : 被新版本取代 (保留可复核)
Active --> Active : 原子回滚 (rollback_point 重新置 active)
Draft --> [*] : 校验失败拒绝保存
note right of Proven : 缺任一层禁止进入 Active
@enduml
```

### 2.4.4 配置中心（`config-center`）

- 集中管理：策略来源、阈值、开关（如 `cmd_enabled`）、留存期、限流参数、告警阈值。
- 版本化 + 审计 + 回滚：`config_entries` 每次变更生成 `config_versions`，变更留痕（`updated_by/at`），可回滚到上一版本。
- 与判定解耦：配置只调「门面参数/白名单/开关」，**不改形式化内核 `decide_code`**（与 P0 `Policy::parse` 同一哲学）。

### 2.4.5 可观测（`observe`）

- **结构化日志**：每次判定/管理事件输出 `{trace_id, tenant, channel, policy_version, verdict, matched_rules, latency_ms, error?}`，敏感字段脱敏。
- **指标**：判定量、拦截率、延迟直方图（P50/P99）、错误率、钩子存活、存储可用性。
- **追踪**：`trace_id` 贯穿「AI 工具 → hook-pre → core → store」，便于定位。
- **告警**：拦截率骤升、判定异常、证明失败、钩子失效、存储不可用 → 告警（spec §6.6）。

## 2.5 P2 真实集成落地设计

> 主题：HTTP/OpenAPI 服务端；真实 Claude Code / Cursor / 码道 联调；一键安装；客户端 SDK。

### 2.5.1 HTTP/OpenAPI 服务端（`server`，axum/hyper，服务层）

- **位置与红线**：`crates/server`（native、服务层），引入 `axum`/`tokio`/`tower`；**不影响 `core` 零依赖**——服务端进程内 `use factseal_core` 调用同一判定。
- **中间件链**：`auth → tenant 注入 → rate-limit → timeout → handler → observe`；超时/超限/未鉴权一律 fail-closed（504/429/401，绝不 200-allow）。
- **OpenAPI**：手写/生成 `openapi.json`（接口见 2.2.3），供非 MCP 场景（CI、后端服务、批量）接入。
- **一致性**：HTTP 入参解析为强类型 `OperationRequest{channel:http}`，走 `canonical_op`（channel 不入封签），保证与 CLI/MCP/Web 同判定同封签。

### 2.5.2 真实 Claude Code / Cursor / 码道 联调（非 printf 模拟）

| 客户端 | 集成方式 | 关键配置 | 验收（spec §6.7） |
|---|---|---|---|
| **Claude Code** | `PreToolUse` hook + MCP stdio | 项目 `.claude/settings.json` hooks → `factseal hook-pre`；MCP `mcpServers` → `factseal mcp` | 真实发起删库/退款 → 被钩子真实拦下拒绝执行；放行可执行 |
| **Cursor** | MCP stdio | 项目 `.cursor/mcp.json` 的 `mcpServers` → `factseal mcp` | 同上，真实联调录像/记录 |
| **码道** | MCP stdio | 码道 MCP 设置添加 stdio server（命令+args） | 同上 |

- **强制路径不变**：钩子/执行器仍为本地 native 进程；「不问即拦不住」由宿主 `PreToolUse` 保证（P0 三重卡口：宿主钩子 + 一次性 ticket + 绕过检测）。
- **联调验收物**：真实客户端「发起操作 → 被真实拦截/放行」的录像与日志（**禁止仅用 printf 模拟**）。

### 2.5.3 一键安装（`install`，写配置 + 备份 + diff + 撤销，借鉴 avakill setup / laya-guard install）

- **命令**：`factseal install <claude|cursor|codearts> [--project|--global]`。
- **流程**：定位客户端配置文件 → **备份原文件**（`*.bak.<ts>`）→ 合并写入 `mcpServers`/`hooks`（保留用户既有配置）→ **打印 unified diff** → 失败回滚备份。
- **卸载**：`factseal uninstall <...>` 从配置移除 factseal 项并还原（优先用备份 + 幂等合并删除）。
- **幂等与安全**：重复安装不重复写；改动前先读原文件、解析失败即中止不破坏；写后自检 JSON 合法性。

```plantuml
@startuml
start
:factseal install claude;
:定位 .claude/settings.json / .mcp.json;
if (文件存在?) then (是)
  :备份 -> *.bak.<ts>;
else (否)
  :创建最小骨架;
endif
:合并 mcpServers + PreToolUse hook 指向 factseal;
:打印 unified diff;
if (JSON 校验通过?) then (否)
  :回滚备份, 报错;
  stop
endif
:完成 (给卸载提示);
stop
@enduml
```

### 2.5.4 客户端 SDK（`sdk`，Rust 优先）

- 封装：鉴权头、`/v1/decide`、`/v1/audit/*`、超时、429/5xx 重试与错误映射（`SdkError`）。
- 判定语义与三端一致（同 `canonical_op`）；SDK 不实现判定逻辑，只做传输与类型封装。

## 2.6 P3 形式化扩展落地设计

> 主题：更多规则纳入 Lean + 穷举对账；Kani harness 扩展；CI 化证明；机器可读 proof receipt。
> 红线：规格独立于实现（只写 Bool 语义、不引 Rust）；纳入 Lean 的仍是「实现忠实于规格」，**不证明规则本身合法合规**。

### 2.6.1 更多规则纳入 Lean 规格 + 穷举对账

- **承接 P0**：`lean/GateSpec.lean` 已用 `Facts`（amountOver/isDataExport/hasSensitive/opAuthorized）+ `ruleHits` + `decide` 表达三态；`Parity.lean` 枚举 `2^k` 组合生成 `parity_table.csv`；`rule_parity.rs` 逐行重算比对。
- **P3 扩展对象**：把当前属**工程规则**中稳定的判定语义归约为纯事实后纳入对账域，例如：
  - 危险命令核心分支（`catastrophic-rm` / `pipe-to-shell` / `secret-read` / `git-destructive`）→ 归约为 `{isCatastrophicRm, isPipeToShell, isSecretRead, isGitDestructive, ...}` 布尔事实；
  - 防绕过解码后的关键判定（P4 解码层：「还原是否成功 + 还原后是否命中」）。
- **组织方式**：每条规则在 `GateSpec` 加一个 `ruleHits` 分支 + 一个 `verdictOf` 项；`Parity` 增加对应事实维度（`2^k` 仍穷举非抽样）；`rule_parity.rs` 逐行守一致。
- **诚实标注**：纳入 Lean 后，这些规则升级为「**实现-规格一致性有形式化保证**」，但「规则是否覆盖现实全部危险命令」仍属启发式，**不因此变成数学上完备**——证据包与文档必须分栏（见第三章）。

### 2.6.2 Kani harness 扩展

- **现状**：仅 `gate.rs` 的 `#[cfg(kani)]` 2 条（内核 total、退款超额必拦）。
- **P3 扩展**：独立 `kani/` 目录 harness，覆盖：
  - **不可信输入解析**：`parse::parse_operation`（P1 引入的真正解析器）/ `obfuscation` 解码：任意字节输入必返回 `Ok/Err`，不 panic、不越界；
  - **三态合并**：`merge_verdicts` 任意（有界长度）`RuleOutcome` 列表 → 必返回三态之一且「含 Block 必 Block」（拦截优先）；
  - **数值与边界**：金额整数比较、阈值 `>` 边界、负金额分派；
  - **解码分支**：base64/hex 解码长度计算用 `checked_*`，不溢出。
- **有界设定**：字节长度上限、规则数上限、金额界（`assume`），`-C overflow-checks=on`。
- **工具可用性**：Kani 未装机时「离线预跑 + 存档结论」继续有效；已装机则进 CI。

### 2.6.3 CI 化证明（每次提交自动跑，零退步，防假绿）

```plantuml
@startuml
start
:git push / PR;
partition "ci.yml" {
  :fmt + typos + clippy(-D);
  :build + test (nextest);
  partition "proof job (P3 新增)" {
    :lean build (lake build);
    :生成 parity 表 + 形状校验;
    :cargo test rule_parity (逐行对账);
    :cargo kani (harnesses);
    if (任一步失败?) then (是)
      :红 (阻断合并);
      stop
    endif
  }
  :golden + e2e + guard-e2e;
}
:全绿 -> 可合并;
stop
@enduml
```

- **防假绿**：门禁 `--selftest`（合成坏样本证明会红、好样本不误报）；对账表**形状校验**（表头/行数/分隔行，防「规格少打一段→空表也报一致」）；PATH 前置假 `lake`/`kani` 做负向自测（制造偏差须失败）。
- **零退步**：`evidence.json` 记录 `source_hash` + `gates` 结果；源码变更而证据未重录 → 判 `stale` 失败。

### 2.6.4 机器可读 proof receipt（`scripts/gen-proof-receipt` + evidence 门禁）

- **产物**：`ProofReceipt`（JSON，结构见 2.3.5），三栏 `proven/assumed/not_covered` 机器可读。
- **进 evidence**：`evidence.json` 增 `proof_receipt` 字段；`check-evidence` 校验 receipt 存在、`source_hash` 与当前源码一致、三栏非空、`lean/parity/kani` 结论为通过。
- **对外**：Web 策略台与 `factseal proof --json` 展示同一 receipt，杜绝「口头声称证明通过」而无可复核证据。

---
## 2.7 P4 规则与安全落地设计

> 主题：危险命令规则库数据化；跨进程/会话行为追踪；PII 脱敏；防绕过；前端 SRI/CSP；证据签名；负金额/边界加固。

### 2.7.1 危险命令规则库数据化（`cmdguard` 改造）

- **现状问题**：`cmdguard.rs` 用硬编码 `if l.contains(...)` 分支，规则与代码耦合、不可外置。
- **改造**：把规则抽为数据（`rules-data/commands.toml`）：

```toml
[[rule]]
id = "catastrophic_rm"
action = "block"
match = { all = ["rm -rf"], any = ["~", "/etc", "/usr", "/*", " /"] }

[[rule]]
id = "pipe_to_shell"
action = "block"
match = { scope = "full", all_any_of = [["curl","wget"], ["| sh","|bash","| sudo"]] }
```

- **通用匹配器**：保留「命令链拆分 + `normalize` 解包 + 段级匹配 + 最坏胜出」骨架，只把分支表换成加载的数据；`check` 的纯函数签名不变。
- **可扩展**：新增规则只改数据文件；数据加载失败 → fail-closed（视为启用最严规则或拒绝判定）。
- **诚实标注**：规则内容与匹配模式属**启发式**，扩充不改变「非形式化」性质。

### 2.7.2 跨进程/会话行为追踪（`flow-state`，承接 guard-flow）

- **现状问题**：`flowguard::check` 只对「一次传入的序列」判定，单次调用之间的状态不保留。
- **设计**：服务层 `flow-state` 按 `session_id` 维护「已读敏感」累积标记（`read .env` 发生在第 N 次调用、外发发生在第 N+3 次，也能拦）。
  - 本地 native（无服务层）：用会话文件 / 进程内 map，键为 `session_id`。
  - 判定时：`flow-state.read_secrets(session)` 作为 `flowguard` 的初始状态注入（`flowguard` 纯函数加一个 `initial: FlowState` 参数，保持无 IO）。
- **诚实标注**：session 如何绑定到一次 AI 会话属部署假设（依赖宿主传 `session_id`），漏绑即覆盖不到。

### 2.7.3 PII 脱敏（`pii`，纯函数）

- **识别**：身份证（18 位 + 校验位）、手机号（`1[3-9]\d{9}`）、银行卡（Luhn）、凭据（`sk-`、`AKIA`、`password=` 等）。
- **脱敏**：展示与留痕 `request_digest` 只存「掩码/摘要」，如保留前 3 后 2、中间 `*`，或直接存 SHA-256 摘要；**明文 PII 永不入日志/展示/留痕**。
- **落点**：`evidence` 在 `canonical_encode` 前对敏感字段投影；服务层日志对 PII 字段统一脱敏。
- **诚实标注**：正则识别**有漏报/误报**，属启发式；漏报的 PII 可能进入留痕摘要，需配合「最小化留存」原则。

### 2.7.4 防绕过（`obfuscation`，decode-then-decide）

- **输入**：命令/参数中的 base64、十六进制、`\x` 转义、字符串拼接（`"rm"+" -rf"`）、间接调用（`eval`、`sh -c "$(base64 -d ...)"`）。
- **设计**：判定前先「还原」：识别可疑编码段 → 解码 → 对**还原后的内容**再跑 `cmdguard`/`flowguard`；多层编码递归（有界深度）。
- **fail-closed**：识别到编码但**无法安全解码/超深度** → 直接 block/review，不因解不出就放行。
- **诚实标注**：混淆手法无法穷尽，解码是**启发式降低风险**，不是「证明不可绕过」；P3 可把「还原是否成功 + 还原后是否命中」的关键分支纳入 Lean 对账。

### 2.7.5 前端 SRI / CSP（`web/` / `www/`）

- **纯壳前提（本次修订）**：SRI/CSP 只是加固手段；在此之上，Web 前端**不得含业务逻辑**——判定/封签/审计链/收据/策略/guard 一律来自 WASM（见 2.11）。SRI 要覆盖 `*.wasm` 本身，确保被篡改的 WASM 引擎不会被执行。
- **SRI**：对 `index.html` 引用的 `app.js`/`styles.css`/`*.wasm` 生成 `integrity="sha384-..."`；资源被改则浏览器拒绝加载。
- **CSP**：`Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; object-src 'none'`（WASM 需 `wasm-unsafe-eval`）；禁止运行时拉取未签名外部资源。
- **降级**：CSP/资源加载失败 → 明确提示，**绝不返回放行**（fail-closed）。

### 2.7.6 证据签名（Ed25519，`store`/`evidence` 之上）

- **签名**：`AuditRecord.signature = ed25519_sign(priv_key, seal_bytes)`，随记录存 `key_id`；公钥表 `keys(key_id, pub, status, created_at, revoked_at)`。
- **验签**：`audit verify` 重算 `seal` → `ed25519_verify(pub, seal, signature)` → 判定「真伪 + 未篡改」。
- **密钥管理/轮换**：私钥存服务层受控位置（文件权限收窄 / 可选 KMS）；`rotate` 生成新 `key_id`，旧公钥保留用于验旧记录。
- **诚实升级**：P0 `seal` 只保证「不可静默篡改」；P4 签名才使「签发者可归责、他人不可伪造一致结果」。

### 2.7.7 负金额 / 边界加固

- **负金额**：`decide_with_cap` 已对 `amount_cents < 0` → Review；P4 再加固：`amount_cents` 解析用 `checked_mul` 防 `saturating_mul` 掩盖溢出、上限/下限显式拒绝。
- **边界**：阈值 `0`、负阈值、`i64::MAX` 等边界值纳入 Lean 对账（`limit-1/limit/limit+1`）与 Kani（无溢出）。
- **诚实标注**：数值健壮性可被 Kani 证；「阈值设多少合理」仍是人的业务决策。

## 2.8 P5 部署与可靠性落地设计

> 主题：容器化/可复现构建；部署脚本与文档；健康检查；限流/超时；判定 P99 基准；故障演练与 fail-closed 验证。

### 2.8.1 容器化与可复现构建（`deploy/`）

- **Dockerfile**：多阶段——`build` 阶段（固定 rust toolchain + `Cargo.lock`，`cargo build --release --locked`）→ `runtime` 阶段（`debian-slim` 仅带 `factseal` 二进制 + 静态 Web 资源）。Web 可用 `nginx` 静态镜像。
- **compose**：`gate-server`（默认 SQLite 卷）+ 可选 `postgres`（企业形态）+ `nginx`（Web）。
- **可复现**：钉死 toolchain（`rust-toolchain.toml`）、`Cargo.lock`、基础镜像 digest；产物附 SHA-256 清单。

### 2.8.2 部署脚本与文档

- `deploy/init.sh`（建库/迁移）、`start.sh`、`upgrade.sh`、`rollback.sh`；`docs/DEPLOY.md`（依赖、配置、升级、回滚、FAQ）。
- 升级保证向后兼容：DB 迁移前向 + 升级前自动备份；回滚脚本回退二进制与 schema。
- **启停脚本 PID + 端口兜底（E12，详见 §2.15.4）**：`start.sh`/`stop.sh` 以 **PID 文件**管理进程；`stop.sh` 先 `SIGTERM` 触发优雅关闭（§2.15.3），超时 `SIGKILL`，并以**端口占用探测兜底强杀**（`lsof`/`fuser`）清理残留；`upgrade`/`rollback` 先 `stop` 再操作。

### 2.8.3 健康检查 / 限流 / 超时

- **探针**：`/healthz`（liveness：进程存活）、`/readyz`（readiness：store 可达 + active 策略已加载 + proof 产物齐备）；**未就绪不得进入判定（fail-closed），并被编排摘除**。
- **限流**：`tower` 限流中间件，按租户/凭据设并发与速率上限；超限 429。
- **超时（双层）**：请求级超时（`tower::timeout`，超时 504）+ **存储语句级超时**（单次 `Storage` 调用上限，见 §2.15.2）；语句级须 **< 请求级**，超时均视为存储不可用、fail-closed。
- **熔断（E1，§2.15.1）**：依赖连续失败达阈值→熔断 open→后续请求**快速 fail-closed**（review/block，绝不 allow），半开探测恢复；open 期不再空等下游。
- **优雅关闭（E13，§2.15.3）**：收到 SIGTERM 后停止接收新请求、等待在途收尾、关闭连接池，避免半写留痕。
- **fail-closed**：429/504/熔断 open/健康未就绪/优雅关闭中**一律不返回 allow**。

### 2.8.4 判定 P99 性能基准（纳入 CI 门禁）

- **基准工具**：`criterion`（native）/ 自写 wasm 计时；测 `decide` 在典型负载下的 P50/P99。
- **红线**（spec §5.1）：native P99 ≤ 50ms、Web(WASM) P99 ≤ 100ms；单实例 ≥ 100 QPS（演示基线）。
- **门禁**：`benches/` 产出 `p99_report.json`；CI 比较阈值，超限判失败（零退步）。

### 2.8.5 故障演练与 fail-closed 验证

- **注入场景**：store 不可用、proof 产物缺失、下游拒绝、限流触发、策略未加载、超时。
- **断言**：任一故障下**无任何 allow 泄漏**（全部 block/review/拒绝）。
- **产物**：演练脚本 `deploy/drill/*.sh` + 报告（逐场景「无放行泄漏」可复核），对应 spec §7.2.6 Done。

## 2.9 每阶段落地切片与优先级（可拆任务、带依赖）

原则：**「形式化证明 + 执行前钩子强制 + fail-closed」是根，任何阶段不得退化**；每阶段给一个「最小可验收垂直切片」。

| 阶段 | 优先级 | 依赖 | 垂直切片（最小可验收闭环） | 主要 crate |
|---|---|---|---|---|
| **P0** | 已完成 | — | 三端可跑 + Lean 对账 + Kani 2 proof + 封签审计链 + 五门禁全绿 | core/evidence/cli/web-wasm/lean |
| **P1** | 高 | P0 | 起 `Storage` trait + `auth` + `server`(骨架)：凭据→租户→判定→落**Postgres（SQLite 测试回退）**→按维度检索→导出；`sqlx migrations` + 连接池 + 启停 fail-closed；策略草稿→proof_ref 门禁→下发→原子回滚端到端；**WorkflowGuard MVP：`POST /workflow/check` 3 步逐步判 + 整体收据**；结构化日志+指标可见 | storage/auth/server/observe/rules/workflow |
| **P2** | 高 | P1 | `install` 一键写配置(备份+diff+卸载) + 真实 Claude/Cursor/码道 联调拦截录像 + `/v1/*` OpenAPI + Rust SDK；未鉴权/超限 fail-closed | install/server/sdk |
| **P3** | 中高 | P0（可与 P1/P2 并行） | 新增规则进 Lean+对账 + Kani harness 扩展 + `ci.yml` proof job(可红) + `ProofReceipt` 进 evidence | lean/kani/scripts |
| **P4** | 中 | P1/P2 | 命令规则数据化 + 跨会话 flow-state + PII 脱敏 + 防绕过解码 + SRI/CSP + Ed25519 签名 + 边界加固 | cmdguard/flowguard/pii/obfuscation/store/web |
| **P5** | 中 | P1–P4 | Dockerfile/compose + 部署脚本/文档 + `/healthz``/readyz`+限流超时 + P99 基准进 CI + 故障演练报告 | deploy/server/benches |

依赖与并行（承接 spec §7.3）：**P3 可与 P1/P2 并行**（只动 Lean/Kani/CI）；**P2/P4/P5 强依赖 P1**（存储与鉴权形态）；**P5 依赖 P1–P4 定型**。任意阶段必须保证 P0 六条红线不回归（新增第 6 条：前端纯壳）。

### 2.9.1 前端纯壳化受影响的 P1/P2/P4 设计与待办

> 原则：凡「前端」相关设计，一律改为**调 WASM / 调服务端接口 + 纯渲染**，前端不含业务逻辑。

- **P1 · 策略管理 UI**：策略编辑表单只收集输入，调用 `policy_parse`（WASM，本地校验）或 `POST /v1/policies/*`（服务端校验）；草稿/发布/回滚的状态判定、`proof_ref` 门禁全在 Rust（`rules` crate）/服务端，前端只展示结果。
- **P1 · 审计展示**：审计台数据来自 `audit_query`（WASM 本地）或 `GET /v1/audit/records`（服务端）；链的 `prev` 相接与 `verify` 由 WASM `audit_append/verify` 或服务端 `store.verify_chain` 负责，前端不得自算封签或拼链。
- **P2 · 一键安装 UI（若提供图形化）**：安装/卸载/备份/diff 由 `install` crate（native）或服务端接口完成，前端只发起请求与展示 diff 文本，不自己拼配置或算备份。
- **P4 · 前端加固**：SRI/CSP + 「前端无业务算法」静态断言（`web/web.test.mjs` 禁止出现 `crypto.subtle` 拼封签、`prevSeal` 链维护等）。
- **待办登记：Web JS 逻辑迁 WASM（P0 修正，详见 2.11.5）**：
  1. `web-wasm` 扩展导出面（`factseal_alloc/free` + `gate_decide`/`canonical_and_seal`/`gate_receipt_json`/`audit_append`/`audit_verify`/`guard_cmd`/`guard_flow`/`guard_file`/`policy_parse`）。
  2. `web/index.html` 删除 JS 拼 canonical / WebCrypto SHA-256 / JS `prevSeal` / JS 拼收据 JSON，改为调 WASM。
  3. `web/web.test.mjs` 增「无业务算法」断言；`scripts/e2e_parity.js` 增 Web 端 canonical/seal 与 CLI/MCP 的比对。
  4. 验收：同一操作在 CLI / MCP / Web 产出**逐字节相同**的 canonical 与 seal，收据 JSON 结构一致。

## 2.10 风险与回退

| 风险 | 影响 | 缓解 / 回退 |
|---|---|---|
| 服务层引入依赖破坏「零依赖」叙事 | 内核被污染、离线不可构建 | `just check-arch` 机器核对核心 crate 依赖为空 + 依赖单向；服务层可旁路（本地三端不依赖服务层） |
| 主用 Postgres 不可用 / 配置错 | 服务拒绝（fail-closed）或误连 | 默认 `DATABASE_URL` 缺失即 fail-closed；仅显式 env 开关才回退 SQLite，且健康端点标注当前后端；`readyz` 探活 |
| SQLite 并发/多实例写瓶颈 | 高吞吐下写入争用 | 生产用 Postgres 连接池（主用）；SQLite 仅测试/离线/单机回退 |
| 双后端行为漂移（判定/封签不一致） | 违反三端一致 | `Storage` 契约测试 + 同操作双后端判定与封签逐字节对账（spec §5.11.6） |
| WorkflowGuard 聚合封签被误解为「整条合法」 | 过度承诺 | 收据显式声明「聚合封签可复核 ≠ 整条业务合法」；每步判定复用内核同策略版本（spec §6.14 非目标 7） |
| Kani/Lean 未装或离线 | 证明无法在 CI 跑 | 「离线预跑 + 存档结论」继续有效；CI 在有网机跑 proof job；缺证明不允许 active |
| 防绕过 / PII 识别漏报 | 有绕过/漏脱敏风险 | 诚实标注为启发式 + 解码/识别失败一律 fail-closed；不宣称「不可绕过」 |
| 真实客户端联调依赖外部环境 | 演示/验收不稳 | 演示前预演、录像留证；MCP native 本地进程降低依赖 |
| Ed25519 私钥管理 | 私钥泄露 → 可伪造 | 服务层受控存储 + 权限收窄 + 轮换；可选 KMS |
| 策略/工具升级破坏历史复核 | 旧留痕失效 | 封签/签名格式版本化（`factseal-gate/v1`）；迁移前备份 + 前向迁移；旧版本保留 |
| 前端擅自重写业务算法（canonical/封签/审计链/收据） | 与 CLI/MCP 产生判定/封签漂移，三端不一致、可复核性失效 | 前端纯壳红线 + 导出面只暴露 Rust 能力 + `web/` 静态检查无业务算法 + e2e 三端比对（见 2.11）；JS 仅调 WASM 与渲染 |
| 范围膨胀（一次性做 P1–P5） | 交付失控 | 按 §2.9 垂直切片逐阶段验收；每阶段「Done 标准」为准，不以代码量 |

## 2.11 Web 前端纯壳与 WASM 导出面设计（P0 修正 + P1–P5 贯穿）

> 用户硬约束：**尽可能全部用 Rust 实现（含前端）**。Web 前端只做 UI 与调用，所有业务逻辑在 Rust、编成 WASM；JS 只调 WASM 并渲染，**禁止在 JS 重写业务算法**。本节把这条红线落成：职责边界、导出面、零依赖返回协议、现状修正与三端一致机制。

### 2.11.1 前端纯壳职责边界

| 职责 | 归属 | 说明 |
|---|---|---|
| DOM 渲染、事件绑定、样式 | JS（`web/`） | 纯 UI |
| 读取用户输入、调用 WASM、把返回值渲染 | JS（`web/`） | 只传参/取值，不做计算 |
| 三态判定 | Rust `core::decide_code`/`decide_with_cap` → WASM | 同 CLI/MCP |
| canonical 规范字节编码 | Rust `core::canonical_op` → WASM | 唯一字节权威 |
| SHA-256 封签 | Rust `evidence::seal` → WASM | 不用 WebCrypto |
| 审计哈希链 append/verify | Rust `evidence::chain` → WASM | 不用 JS 维护 prev |
| 策略解析 | Rust `core::policy` / `rules` → WASM | |
| guard cmd/file/flow 检测 | Rust `core::cmdguard`/`flowguard` → WASM | |
| 收据 JSON 生成 | Rust `core::receipt::receipt_json` → WASM | JS 只 `JSON.parse` 渲染 |

铁律一句话：**JS 里出现任何「算」的逻辑就是 bug**（判定、拼串、摘要、链、校验一律回归 Rust）。

### 2.11.2 WASM 导出面清单（`web-wasm` 需导出的能力）

| 导出函数（C ABI） | 输入 | 输出 | 复用核心 | 用途 |
|---|---|---|---|---|
| `factseal_alloc(size) -> *mut u8` | 长度 | 指针 | — | JS 传字符串/字节前分配线性内存 |
| `factseal_free(ptr, len)` | 指针/长度 | — | — | JS 用完释放，避免泄漏 |
| `gate_decide(kind, amount_cents, contains_pii, cap_cents) -> i32` | 数字 | 0/1/2 三态码 | `core::decide_code`/`decide_with_cap` | 判定（在现有 `gate_decide_code` 上扩展 cap） |
| `canonical_and_seal(kind, amount_cents, contains_pii) -> (ptr,len)` | 数字 | JSON `{canonical,sha256,algo}` | `core::canonical_op` + `evidence::seal` | 替代 JS 手拼 + WebCrypto |
| `gate_receipt_json(kind, amount_cents, contains_pii, decision_tag) -> (ptr,len)` | 数字/标签 | 收据 JSON | 内部串联 `canonical_op`+`seal`+`receipt::receipt_json` | 替代 JS 拼收据 JSON |
| `audit_append(prev_ptr, prev_len, entry_ptr, entry_len) -> (ptr,len)` | 前一封签/条目 | 新封签 + 链节点 JSON | `evidence::chain::append` | 替代 JS `prevSeal` |
| `audit_verify(records_ptr, records_len) -> (ptr,len)` | 记录数组 JSON | 校验结果 JSON | `evidence::chain::verify` | 链完整性复核 |
| `guard_cmd(cmd_ptr, cmd_len) -> (ptr,len)` | 命令字符串 | `CmdVerdict` JSON | `core::cmdguard::check` | 命令护栏 |
| `guard_file(action, path_ptr, path_len) -> (ptr,len)` | 动作/路径 | 结果 JSON | `core::cmdguard::check_file` | 敏感路径 |
| `guard_flow(steps_ptr, steps_len) -> (ptr,len)` | 步骤 JSON | `FlowVerdict` JSON | `core::flowguard::check` | 数据流护栏 |
| `policy_parse(text_ptr, text_len) -> (ptr,len)` | 策略文本 | 解析结果/错误 JSON | `core::policy::Policy::parse`（+`rules` 校验） | 策略编辑校验 |

说明：函数名可按 C ABI 命名规范微调；**语义与 CLI/MCP 完全一致，因为都在调用同一核心函数**。`canonical_op` 取 `&OperationRequest`，WASM 层以 `channel="web"` 构造后调用，而 channel 不入封签（见 `crates/core/src/gate.rs:255-266`），故三端封签相同。

### 2.11.3 零依赖字符串/结构返回方案（C ABI + 线性内存，不引 wasm-bindgen）

设计要点：

1. **不引 wasm-bindgen**，保持零依赖、小体积、纯 `cargo build --target wasm32-unknown-unknown` 直出 `.wasm`，无需 wasm-pack/node 构建链。
2. **返回协议**：字符串/结构统一以「指向线性内存的 `(ptr,len)`」返回。Rust 侧把 `String`/`Vec<u8>` 返回前 `shrink_to_fit` 得到 `cap==len`，返回裸指针与长度。因 C ABI 单返回值，采用**打包 `u64`**：低 32 位 = `ptr`、高 32 位 = `len`，JS 用 `BigInt` 拆分；**备用方案**为结果函数只返回 `ptr`，另导出 `factseal_last_len() -> u32` 读长度（wasm 单线程可用模块内全局，简单但有隐式状态）。
3. **释放**：JS 读完必须调 `factseal_free(ptr,len)`；Rust 用 `Vec::from_raw_parts(ptr, len, len)` 回收。wasm 线性内存不 GC，**漏释放即泄漏**。
4. **内存增长陷阱**：`WebAssembly.Memory.buffer` 在任意分配/增长后可能失效，JS **每次读取都要重新 `new Uint8Array(memory.buffer, ptr, len)`**，禁止缓存旧 TypedArray。
5. **编码与序列化**：字符串统一 UTF-8；JSON 由 Rust 手写零依赖生成（沿用 `receipt_json` 既有做法），JS 只 `JSON.parse` 渲染，不重组字段。
6. **错误处理**：导出函数不 panic；解析/内部错误也以 `(ptr,len)` 返回 `{"ok":false,"error":"..."}`，JS 渲染为 fail-closed 提示，**绝不降级到 JS 兜底判定**。

读取/释放协议示意（仅内存边界适配，不含任何业务算法）：

```js
const dec = new TextDecoder();
function take(u64) {                       // u64: BigInt，低32=ptr 高32=len
  const ptr = Number(u64 & 0xffffffffn);
  const len = Number((u64 >> 32n) & 0xffffffffn);
  const view = new Uint8Array(wasm.memory.buffer, ptr, len); // 每次重取 buffer
  const s = dec.decode(view);
  wasm.factseal_free(ptr, len);
  return s;
}
// 只用 Rust 算出的结果做展示，JS 不重算
const { canonical, sha256, algo } = JSON.parse(
  take(wasm.canonical_and_seal(kind, cents, pii ? 1 : 0))
);
```

### 2.11.4 若将来改用 wasm-bindgen 的取舍

- **优点**：自动 string/struct 序列化、`#[wasm_bindgen]` 直接返回 `String`/`js_sys` 类型、生成 TS 类型声明、开发者体验更好。
- **代价**：引入 `wasm-bindgen-cli`/`wasm-pack`/node 构建链与运行时 glue JS；产物体积增大；破坏「`cargo build` 直出 wasm、零依赖、可离线复现」的叙事；手工 `(ptr,len)` 协议虽繁琐但完全可控，且当前导出面规模不大。
- **结论**：**当前不采用**，坚持 C ABI。仅当导出面复杂到手写 `(ptr,len)` 维护成本显著高于收益时，才考虑「只在 `web-wasm` 边缘 crate 局部引入 wasm-bindgen」，核心 crate 仍保持零依赖、纯 C ABI 不受影响。

### 2.11.5 现状修正：`web/index.html` 的 JS 业务逻辑 → P0 待迁移任务

现状（`web/index.html`，已逐行核对）违背前端纯壳红线：

- `:176` JS 自拼 canonical：`"factseal-gate/v1|op="+op+"|amount_cents="+cents+"|pii="+...`（虽与 `core::canonical_op` 当前格式碰巧一致，但**无同源保证**，属隐患）。
- `:160` 用 `crypto.subtle.digest("SHA-256", ...)` 算封签，而非 `evidence::seal`。
- `:140,178` 在 JS 维护 `prevSeal` 审计链。
- `:193-200` 在 JS 组装收据 JSON，字段与 `core::receipt::receipt_json` 不完全一致（如缺 `decision`）。
- `:139` JS 硬编码 `OP` 操作码映射。

迁移任务（P0，详见 2.9.1 待办）：

1. `web-wasm` 补全 2.11.2 导出面 + `factseal_alloc/free`。
2. JS 改为：收集输入 → 调 `gate_decide`/`canonical_and_seal`/`gate_receipt_json`/`audit_append`/`guard_*`/`policy_parse` → 渲染返回值；**删除所有自算逻辑**。
3. 收据 JSON 一律用 `gate_receipt_json`（与 CLI `receipt --json`、MCP `gate_receipt` 同一 `receipt_json`）。
4. 审计链 `prev` 与 `verify` 由 WASM `audit_append/verify`（复用 `evidence::chain`）负责。
5. `web/web.test.mjs` 增断言：源码中不得出现 `crypto.subtle`、`prevSeal`、手拼 `factseal-gate/v1|` 等业务算法痕迹。
6. **验收**：同一操作在 CLI / MCP / Web 产出**逐字节相同**的 canonical 与 seal；Web 收据 JSON 与 `receipt --json` 结构一致。

### 2.11.6 三端一致：同一 Rust 核心的多 target 编译

- Web 的判定、封签、收据**全部来自同一 `crates/core` + `crates/evidence` 的多 target 编译**（native：CLI/MCP/server；`wasm32-unknown-unknown`：Web）。`canonical_op`（`crates/core/src/gate.rs:259`）与 `seal`（`crates/evidence/src/lib.rs:183`）是全项目唯一字节权威，`web-wasm` 只是它们的 C ABI 适配层，**不含任何新算法**。
- 「三端一致」不是靠前端对齐字符串维持，而是靠「同源代码 + target 无关逻辑」保证；`scripts/e2e_parity.js` 应把 Web 端（经 WASM 导出的 canonical/seal）纳入与 CLI/MCP 的逐字节比对。
- **红线**：不允许前端另起算法；任何前端新增需求，一律**先在核心 crate 实现 → 加 WASM 导出 → 前端调用**。

---

## 2.12 PostgreSQL 存储后端与 `Storage` 抽象（spec §5.11）

> 目标：把现状「每请求新建 rusqlite 连接」（`server.rs` 每 handler `AuditStore::open`）替换为 **服务层统一的 `Storage` trait + Postgres 异步连接池（生产）+ SQLite 实现（测试/离线/单机回退）**；核心 `core`/`evidence` 零依赖不变，判定与封签不因存储变化。本章只给架构/接口/流程，不含业务实现代码。

### 2.12.1 存储抽象与模块划分

**模块划分（均在 `crates/service/src/`，属服务层，允许引依赖）：**

| 模块 | 职责 | 依赖 |
|---|---|---|
| `storage`（trait + 领域类型） | 定义 `Storage` trait、`PolicyRecord`、`StoreError`、`WorkflowRunRow`；`AuditEntry` 直接复用 `evidence::chain::AuditEntry` | core/evidence + async-trait |
| `storage::pg`（`PgStore`） | `sqlx-postgres` 异步连接池实现，`sqlx::migrate!` 内嵌迁移 | sqlx(postgres, runtime-tokio, migrate) |
| `storage::sqlite`（`SqliteStore`） | `rusqlite` 实现（承接现有 `store.rs` 逻辑），`Mutex<Connection>` + `BEGIN IMMEDIATE` | rusqlite |
| `storage::factory` | 依 env 选后端、启动探测、fail-closed、返回 `Arc<dyn Storage>` | 上述 |
| `server` | `AppState { storage: Arc<dyn Storage>, .. }`，handler 调 trait，不再 open 连接 | storage |

**`Storage` 契约（异步 trait：审计 + 策略 + 工作流整体结论）：**

```rust
#[async_trait]
pub trait Storage: Send + Sync {
    // 审计（链语义由 evidence 计算，DB 只落盘）
    async fn append(&self, tenant: &str, action: &str) -> Result<AuditEntry, StoreError>;
    async fn head(&self, tenant: &str) -> Result<(u32, String), StoreError>; // (seq, seal)；空链 (0, GENESIS)
    async fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError>;
    async fn verify(&self, tenant: &str) -> Result<(), StoreError>;         // 复用 evidence::chain::verify
    // 策略版本
    async fn save_policy(&self, tenant: &str, toml: &str, proof_ref: &str) -> Result<u32, StoreError>;
    async fn current_policy(&self, tenant: &str) -> Result<Option<(u32, String, String)>, StoreError>;
    async fn policy_versions(&self, tenant: &str) -> Result<Vec<(u32, String, String)>, StoreError>;
    async fn policy_toml(&self, tenant: &str, version: u32) -> Result<Option<String>, StoreError>;
    // 工作流整体结论（§2.13 幂等；MVP 可先省略、仅用审计链承载）
    async fn put_workflow_run(&self, run: &WorkflowRunRow) -> Result<(), StoreError>;
    async fn get_workflow_run(&self, tenant: &str, id: &str) -> Result<Option<WorkflowRunRow>, StoreError>;
}
```

**异步与对象安全的取舍（关键决策）——三选一，采用第一条：**
- **`async_trait` + `Arc<dyn Storage>`（采用）**：axum handler 全 `async`，PgStore 天生异步；`async-trait` 使 trait 对象安全，`AppState` 用 `Arc<dyn Storage>` 运行时切换后端，注入简单。代价是一次动态派发，可忽略。
- 泛型 `AppState<S: Storage>`（不采用）：零开销但 Router 编译期单态化、注入与测试复杂。
- 枚举 `enum Backend { Pg(PgStore), Sqlite(SqliteStore) }`（不采用）：无 boxing 但每加方法要改多处 match。

**SqliteStore 的同步→异步桥接**：rusqlite 同步，在异步 handler 内经 `tokio::task::spawn_blocking`（或专用阻塞线程池）包裹，避免阻塞 reactor；SQLite 仅测试/离线/单机低并发，开销可接受。

**A0 现状 → A1 异步契约迁移矩阵（缺口①，R-A1-1/R-A1-3）**

> A0 已落地的是 `AppState { storage: Arc<dyn Storage> }` 注入（`server.rs`）与 `impl Storage for Mutex<AuditStore>`（`storage.rs`），但**契约仍为同步签名**、`head/verify/save_policy/current_policy/policy_versions/policy_toml` **均缺 tenant 维度**（全局读写）、`append` 参数序为 `(action, tenant)`、且**尚无 `workflow_run`**。A1 必须在不改变调用语义的前提下，把这张表逐行迁移到 §2.12.1 的异步契约。

| 方法 | A0 现状（同步 · `storage.rs`） | A1 目标（async） | 变化类型 | 落地风险点 |
|---|---|---|---|---|
| `append` | `fn append(&self, action: &str, tenant: &str)` | `async fn append(&self, tenant: &str, action: &str)` | 加 `async` + **调参序**（action/tenant 互换） | 调用点须同步改参序，否则误传租户/动作；seal 语义不变（仍由 `evidence::chain::entry_seal` 算） |
| `head` | `fn head(&self)` | `async fn head(&self, tenant: &str)` | 加 `async` + **补 tenant**（当前全局链头） | 语义由「全局链头」收窄为「租户链头」；空链仍返回 `(0, GENESIS)` |
| `all_by_tenant` | `fn all_by_tenant(&self, tenant: &str)` | `async fn all_by_tenant(&self, tenant: &str)` | 加 `async` | 无 |
| `verify` | `fn verify(&self)` | `async fn verify(&self, tenant: &str)` | 加 `async` + **补 tenant**（当前整库校验） | 由「整库校验」收窄为「租户内校验」；端点 `/audit` 的 `verified` 语义随之变为「本租户链自洽」 |
| `save_policy` | `fn save_policy(&self, toml: &str, proof_ref: &str)` | `async fn save_policy(&self, tenant: &str, toml: &str, proof_ref: &str)` | 加 `async` + **补 tenant** | 版本号分配改为**按租户 MAX(version)+1**（主键 `(tenant,version)`）；单租户 P1 取 `default` 时与旧行为等价 |
| `current_policy` | `fn current_policy(&self)` | `async fn current_policy(&self, tenant: &str)` | 加 `async` + **补 tenant** | 按租户取最新版本；启动加载策略须带 tenant |
| `policy_versions` | `fn policy_versions(&self)` | `async fn policy_versions(&self, tenant: &str)` | 加 `async` + **补 tenant** | 同上 |
| `policy_toml` | `fn policy_toml(&self, version: u32)` | `async fn policy_toml(&self, tenant: &str, version: u32)` | 加 `async` + **补 tenant** | 回滚按 `(tenant,version)` 命中；跨租户取版本应 NotFound |
| `put_workflow_run` | **不存在** | `async fn put_workflow_run(&self, run: &WorkflowRunRow)` | **新增**（缺口③） | 幂等 upsert 语义见 §2.12.2；不重算 `workflow_seal` |
| `get_workflow_run` | **不存在** | `async fn get_workflow_run(&self, tenant: &str, id: &str)` | **新增**（缺口③） | 命中即返回首次结论（幂等读，`(tenant,run_id)` 唯一） |

**迁移原则（守住 R-A1-1 / R-A1-3）**：
1. **一次性切换、无并行访问路径**：禁止在异步契约之外再留一套同步旁路（R-A1-1 明文禁止）；`storage.rs` 旧同步 trait 直接演进，不新增「兼容层」。
2. **tenant 全量显式化**：所有审计/策略/工作流读写都显式接收「由凭据推导」的 tenant；禁止任何全局默认读写（R-A1-3）。P1 单租户期调用方统一传 `default`，保持行为与旧全局读写等价。
3. **对象安全不变**：仍 `#[async_trait]` + `Arc<dyn Storage>`（§2.12.1 决策第一条），handler 侧仅把同步调用改 `.await`，不改注入形状。
4. **seal/判定零漂移**：契约演进只改「取值入口与异步化」，`entry_seal`/`verify`/`workflow_seal` 仍全部由 `evidence` 计算，DB 只落盘（R-A1-2/R-A1-11 的根）。

**为什么必须同批切换（工程约束）**：trait 改 `async` 与 `tenant` 后，`SqliteStore` 实现与 `server.rs` 调用点会立即编译失败——不存在「只改 trait 不改调用方」的可编译中间态。故 §2.12.6 给出「契约+实现同批、handler 批量 `.await`、最后接 factory」的改造顺序，并以既有单测为红线闸门。

**为什么不采用「纯 Postgres」（spec §5.11.2）**：纯 PG 会让离线测试/单机 demo 强依赖外部数据库，破「核心可离线复现」红线；SQLite 回退保证无 PG 也能跑测试与离线 demo。但**默认不静默降级**（见 2.12.3）。

### 2.12.2 双后端实现要点

**PgStore：**
- `sqlx::PgPool`（有界 `max_connections`、`acquire_timeout`），启动 `PgPoolOptions::connect(DATABASE_URL)`。
- **语句级超时（E2，§2.15.2）**：`acquire_timeout` 限「取连接」，另对单条语句设 `statement_timeout`（事务内 `SET LOCAL statement_timeout` 或 sqlx 侧超时）并以 `tokio::time::timeout` 双保险；超时映射 `StoreError::Unavailable` → fail-closed（503 / review，绝不 allow），且语句级 **< 请求级**（18.2）。
- 用**运行时 API**（`sqlx::query`/`query_as`）而非编译期 `query!` 宏——**避免编译期连库**，保证可离线 `cargo build -p factseal-service`。
- 迁移：`sqlx::migrate!("./migrations").run(&pool)` 启动时或部署流水线执行。
- 链语义不在 DB 重算：`append` 读该租户链头 → 调 `evidence::chain::entry_seal` 算 seal → 插入；`verify` 读出后调 `evidence::chain::verify`。

**SqliteStore：**
- 承接现有 `store.rs`（`append/head/all_by_tenant/verify` + `save_policy/current_policy/policy_versions/policy_toml`）改造为满足 `Storage` trait；表结构补 `tenant`（`policy` 表也补，见 2.12.4）。
- 连接：由「每请求 open」改为 `AppState` 持有单条 `Mutex<Connection>`，写事务 `BEGIN IMMEDIATE` 串行；默认供单测（内存/临时文件）使用，保证无 PG 也能跑全量测试。
- **语句级超时（E2，§2.15.2）**：`spawn_blocking` 包裹的同步 rusqlite 调用以 `tokio::time::timeout` 限时，并配合 `busy_timeout`（锁等待上限）+ `InterruptHandle` 主动中断，超时即视为存储不可用、fail-closed（不因阻塞放行）。

**双后端行为一致**：对同一输入产生**相同 `AuditEntry` 序列与相同 seal**（`entry_seal` 同源）；策略版本号分配、当前版本语义一致。由契约测试与双后端对账保证（§2.14）。

**`workflow_run` 读写：SQLite 与 PG 对齐（缺口③，R-A1-10）**

> 背景：`workflow_run` 持久化（tasks 22.5）在 B0 阶段落地于 SQLite；A1 的缺口是 **`PgStore` 必须实现同语义的 `put/get_workflow_run`**，且两后端共用同一 `WorkflowRunRow` 领域类型与同一幂等语义。表结构见 §2.12.4 的 `0002_workflow_run.sql`（`PK(tenant, workflow_run_id)`）。

- **领域类型 `WorkflowRunRow`**（`storage` 模块，与 `evidence`/`workflow` 术语对齐，**不含技术自增 id**）：
  `tenant: String`、`workflow_run_id: String`、`overall_verdict: String`（`allow|block|review`）、`receipt_json: String`、`workflow_seal: String`、`anchor_len: u32`、`anchor_head: String`、`created_at: String`。
  该类型同时被 `SqliteStore` 与 `PgStore` 复用，保证双后端同构。
- **`put_workflow_run` 语义（幂等 upsert，非覆盖首次结论）**：按 `(tenant, workflow_run_id)` 写入；MVP 采用「先写 `running` 占位 → 逐步骤更新终态」。因此实现用 **upsert**：`INSERT ... ON CONFLICT(tenant,workflow_run_id) DO UPDATE SET overall_verdict/receipt_json/workflow_seal/anchor_len/anchor_head`（PG），SQLite 用等价 `INSERT ... ON CONFLICT(...) DO UPDATE`。**首次结论一旦为终态则不再被幂等重放改写**——该约束在 handler 层由「判定前 `get` 命中即返回首次 `receipt_json`、不再 append」保障（§2.13.7），存储层只保证同键可更新占位行。
- **`get_workflow_run` 语义**：`SELECT ... WHERE tenant=$1 AND workflow_run_id=$2`，命中映射 `WorkflowRunRow`，未命中 `Ok(None)`。
- **seal 零重算**：`workflow_seal` 由 `evidence::seal` 在业务层算好写入，存储层**只落盘/读回**，绝不重算聚合封签（守住 R-A1-11 双后端逐字节一致）。
- **租户隔离**：两方法均以 tenant 为主键前缀，跨租户 `get` 天然返回 `None`，配合应用层鉴权形成双重隔离（R-A1-3）。
- **前置**：若 B0 的 22.5（SQLite `workflow_run` 表 + 方法）尚未落地，则 A1 需先在 `SqliteStore` 补齐同 schema，再让 `PgStore` 对齐；二者以同一契约测试对账（§2.14.1）。


### 2.12.3 启动、连接与 fail-closed（spec §5.11.2）

| env | 含义 | 缺省 |
|---|---|---|
| `DATABASE_URL` | Postgres 连接串（生产必备） | 无 → 生产模式 fail-closed |
| `FACTSEAL_STORAGE` | `postgres` / `sqlite` / `auto` | `postgres` |
| `FACTSEAL_ALLOW_SQLITE_FALLBACK` | `1` 时允许 PG 连不上回退 SQLite | 未设（不许静默降级） |

**启动流程与 fail-closed：**
1. `postgres`（默认）：读 `DATABASE_URL` → 建池 → `SELECT 1` 探活 → 跑迁移。**任一步失败且未开回退 → 启动失败、进程非零退出、`readyz` 不通过；绝不「降级为默认放行」**。
2. `sqlite`：显式声明用 SQLite（离线/单机 demo/测试）。
3. `auto` 或 `FACTSEAL_ALLOW_SQLITE_FALLBACK=1`：仅当 PG 连不上时才回退 SQLite，并**在日志与 `/healthz`、`/readyz` 明示当前后端为 sqlite**，防止「以为在用 PG 其实用了 SQLite」。

**是否允许显式回退 SQLite 的取舍（回答 spec 提问）：**
- **允许，但必须显式（env 开关），绝不隐式/静默降级。** 理由：满足离线 demo 与单机部署（无 PG）；同时 fail-closed 要求「连不上就拒绝服务」，隐式回退会让运维误判生产后端。
- 风险：显式回退若被误用于生产，将失去 PG 的水平扩展/PITR/RLS；以健康端点标注 + 文档警示 + 生产 checklist 缓解。

**factory fail-closed 启动状态机（R-A1-7 / R-A1-8，`storage::factory::build`）**

> 关键不变量：**不存在「走到 ready 却用了非预期后端」或「默认放行」的路径**。每条到达 `Ready` 的边都必须满足「PG 探活成功」或「显式允许的回退」二者之一；其余一律落到 `FailClosed`（进程非零退出 / `readyz` 503，绝不返回 allow）。`FACTSEAL_STORAGE` 默认 `postgres`。

```plantuml
@startuml
skinparam stateStyle rectangle
[*] --> Parse
Parse : 读 FACTSEAL_STORAGE (默认 postgres)
Parse --> SqliteExplicit : = sqlite
Parse --> PgConnect : = postgres / auto (默认)

state PgConnect {
  [*] --> ReadUrl
  ReadUrl : 读 DATABASE_URL
  ReadUrl --> FailClosed : 缺失
  ReadUrl --> Connect : 存在
  Connect : 建 PgPool + SELECT 1
  Connect --> Migrate : 成功
  Connect --> FallbackCheck : 连不上/超时
  Migrate : sqlx::migrate! 前向执行
  Migrate --> PgReady : 成功
  Migrate --> FallbackCheck : 失败
}

state FallbackCheck <<choice>>
FallbackCheck --> SqliteFallback : ALLOW_SQLITE_FALLBACK=1 (或 auto)
FallbackCheck --> FailClosed : 未显式允许回退

PgReady : PgStore 就绪 (backend=postgres)
SqliteExplicit : SqliteStore 就绪 (backend=sqlite, 显式)
SqliteFallback : SqliteStore 就绪 (backend=sqlite, 回退标注)
FailClosed : Err -> 非零退出 / readyz 503\n绝不返回 allow

PgReady --> [*]
SqliteExplicit --> [*]
SqliteFallback --> [*]
FailClosed --> [*]
@enduml
```

**分支决策表（对齐 §2.12.3 上表）**：

| `FACTSEAL_STORAGE` | `DATABASE_URL` | PG 探活/迁移 | `ALLOW_SQLITE_FALLBACK` | 结果 | 健康端点标注 |
|---|---|---|---|---|---|
| `postgres`（默认） | 缺失 | — | 0 | **FailClosed**（非零退出 / readyz 503） | — |
| `postgres` | 存在 | 失败 | 0 | **FailClosed** | — |
| `postgres` | 存在 | 失败 | 1 | SqliteStore（回退） | `sqlite`（+「回退」标记） |
| `postgres` | 存在 | 成功 | 任意 | PgStore | `postgres` |
| `sqlite` | 忽略 | — | 任意 | SqliteStore（显式，非回退） | `sqlite` |
| `auto` | 缺失/失败 | — | 任意 | SqliteStore（回退）后标注 | `sqlite` |
| `auto` | 存在 | 成功 | 任意 | PgStore | `postgres` |

**返回契约**：`factory::build()` 返回 `Result<Arc<dyn Storage>, BuildError>`；`BuildError` 携带「失败阶段（无 URL / 连不上 / 迁移失败）+ 是否已开回退」。`server_main` 遇 `Err` 直接 `exit(1)`（现状已如此），确保 **fail-closed 到进程层**，而非仅日志告警。


### 2.12.4 迁移与数据治理（spec §5.11.3）

**`migrations/`（`sqlx` 命名，只前向、幂等）：**
- `0001_init.sql`：
  - `audit(tenant TEXT NOT NULL, seq BIGINT NOT NULL, prev_seal TEXT NOT NULL, action TEXT NOT NULL, seal TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT now(), PRIMARY KEY(tenant, seq))`
  - `policy(tenant TEXT NOT NULL, version BIGINT NOT NULL, toml TEXT NOT NULL, proof_ref TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT now(), PRIMARY KEY(tenant, version))`
  - 索引：`audit(tenant, created_at)`；`policy(tenant, version)`（主键已覆盖）。`PRIMARY KEY(tenant, seq)` 兼作链头串行一致的硬护栏（见 2.12.5）。
- `0002_workflow_run.sql`（§2.13 幂等）：`workflow_run(tenant TEXT, workflow_run_id TEXT, overall_verdict TEXT, receipt_json TEXT, workflow_seal TEXT, anchor_len BIGINT, anchor_head TEXT, created_at TIMESTAMPTZ, PRIMARY KEY(tenant, workflow_run_id))`。
- **存量兼容**：现有 SQLite `policy` 表无 `tenant`，迁移以 `ALTER TABLE ... ADD COLUMN tenant TEXT NOT NULL DEFAULT 'default'` 补列（PG/SQLite 各自适配）；`audit` 已含 tenant。
- **导入器**：`import_legacy(path)` 把 P0 内存/文本留痕逐条走 `append` 重建链 → 导入后 `verify` 必须通过，否则宣布迁移失败并回滚。

**多租户隔离**：两表均含 `tenant`；**所有查询强制 `WHERE tenant = 凭据推导租户`**（应用层必选），`tenant` 永不信任请求体；跨租户一律拒绝并留痕（沿 spec §6.5）。

**RLS（可选加固，不替代应用层）**：可在 PG 上 `ENABLE ROW LEVEL SECURITY` + 每租户 policy 作纵深防御；**应用层 `WHERE tenant` 仍是必须项**。测试：开启 RLS 后跨租户查询返回空且不报错。

### 2.12.5 并发与链头串行一致（spec §5.11.4）

**Postgres：**
- `append` 在单事务内：`SELECT pg_advisory_xact_lock(hashtext($tenant))` 先对该租户加事务级 advisory lock（覆盖空链「无行可锁」）→ 读链尾 `seq, seal` → `entry_seal` → `INSERT` → 提交。
- `PRIMARY KEY(tenant, seq)` 双保险：即便锁失效，重复 seq 插入报错 → 事务回滚 → 上层 fail-closed，杜绝分叉/断链。
- 连接池替换「每请求 open」：`Arc<PgPool>` 共享，`max_connections` 与 `acquire_timeout` 均有界。

**SQLite：** 单写者模型，`Mutex<Connection>` + `BEGIN IMMEDIATE` 天然串行，测试/离线足够。

**验收：** 并发追加 N 条（同租户）后整链 `verify` 通过、`seq` 无重复无空洞（§2.14 并发测试）。

### 2.12.6 server 注入与端点改造

- `AppState` 由 `{ db_path: Arc<String>, .. }` 改为 `{ storage: Arc<dyn Storage>, auth: Arc<Auth>, policy: Arc<Mutex<Policy>> }`。
- 所有 handler（`/decide`、`/audit`、`/policy*`、`/workflow/*`）经 `st.storage.append(...)/all_by_tenant(...)/..` 访问，**删除每 handler `AuditStore::open`**。
- `build()`/`serve()` 改为接收 `Arc<dyn Storage>`（由 `storage::factory` 依 env 构造）；启动先探活 + 迁移，失败即返回 `Err` 让 `server_main` 非零退出。
- 策略加载：`st.storage.current_policy(tenant)`（现状 `policy` 无 tenant，落地后按租户取；P1 单租户先 `default`）。

```plantuml
@startuml
skinparam componentStyle rectangle
node "factseal-server (axum)" {
  [AppState\nstorage: Arc<dyn Storage>] as ST
}
interface "Storage" as S
[PgStore\nsqlx PgPool] as PG
[SqliteStore\nrusqlite] as SQ
database "PostgreSQL\n(生产主用)" as PGD
file "SQLite\n(测试/离线)" as SQF
ST --> S
S <|.. PG
S <|.. SQ
PG --> PGD
SQ --> SQF
note right of S : append/head/all_by_tenant/verify\n+ save/current/versions/toml\n+ workflow_run
@enduml
```

**handler 同步→`.await` 改造点与顺序（缺口①，R-A1-2 零退步）**

> 现状：`server.rs` 的 7 个 handler 均以**同步**方式调 `st.storage.*`（`impl Storage for Mutex<AuditStore>`）。异步契约切换后，全部改为 `.await`；`AppState` 形状（`Arc<dyn Storage>`）与响应结构**保持不变**，这是「零退步」的结构性保证。

**通用规则（先立后改）**：
1. `st.storage.x(..)` → `st.storage.x(..).await`；错误仍 `.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?`（**状态码映射不改**，保持 500 fail-closed）。
2. **锁不得跨 `.await`**：`st.policy.lock()` 的 `MutexGuard` 非 `Send`，必须在 `.await` 前 `clone()` 或置于块作用域释放；否则 future 非 `Send` 导致 `axum` handler 编译失败。改造时统一采用「先 clone policy → 释放锁 → await 存储」模式。
3. 鉴权（`st.auth.can`）与 `tenant_user(&headers)` 逻辑**不动**；tenant 仍由 header/凭据推导、**不信任请求体**（R-A1-3）。

**逐 handler 改造点**：

| 端点 / handler | 现状（同步） | 改造后（`.await`） | 注意事项 |
|---|---|---|---|
| `POST /decide` `decide_handler` | `st.storage.append(&action, &tenant)` | `st.storage.append(&tenant, &action).await` | **参序互换**（tenant 前置）；policy lock 现有块作用域已合规，保留 |
| `GET /audit` `audit_handler` | `all_by_tenant` / `verify` / `head` | 三者均 `.await`，`verify(&tenant)` | `verified` 语义收窄为「本租户链自洽」；响应 JSON 字段不变 |
| `GET /policy` `get_policy` | `current_policy()` | `current_policy(&tenant).await` | tenant 源：P1 单租户取 `default`（与旧行为等价） |
| `PUT /policy` `put_policy` | `save_policy(&toml,&proof_ref)` | `save_policy(&tenant,&toml,&proof_ref).await` | 先 `Policy::parse`、proof_ref 校验在写前不变；写成功后 `*policy.lock()=p` 置于 `.await` 之后 |
| `GET /policy/versions` `policy_versions` | `policy_versions()` | `policy_versions(&tenant).await` | 响应 `versions[]` 结构不变 |
| `POST /policy/rollback` `rollback` | `policy_toml(ver)` → `save_policy(..)` | `policy_toml(&tenant,ver).await` → `save_policy(&tenant,..).await` | 跨租户取版本 → `None` → 404（原语义） |
| `POST /workflow/check` `workflow_check` | `all_by_tenant` + 循环 `append` | `all_by_tenant(&tenant).await` + 循环 `append(..).await` | 先 `policy.lock().clone()` 释放锁，再 await；循环体 append 逐个 await（同租户串行） |
| `GET /health` `health` | 返回 `"ok"` | 保留；另见 §2.12.9 新增 `/healthz`、`/readyz` 标注 backend | 保留旧 `/health` 不破坏既有探测 |

**改造顺序（同批切换、分步验证、以单测为红线闸门）**：

1. **依赖就位**（tasks 23.1）：`crates/service/Cargo.toml` 增 `async-trait`、`sqlx`（`postgres,runtime-tokio,migrate`，`pg-it` 可选 feature）；core/evidence **不改**。
2. **契约与 SQLite 实现同批切**（无编译中间态）：
   - `storage` 模块化（`mod.rs` trait 异步+tenant+workflow / `sqlite.rs` / `pg.rs` / `factory.rs`）；
   - `store.rs` 内部方法补 tenant（`head/verify/save/current/versions/toml`）、补 `workflow_run` 表与方法、写 `BEGIN IMMEDIATE`；
   - `SqliteStore` 以 `spawn_blocking` 桥接同步 rusqlite 到异步 trait。
   - **红线**：此步不可拆成「只改 trait」——否则无法编译；须一次改到可编译。
3. **handler 批量 `.await`**（缺口①主战场）：按上表逐端点改，重点处理锁跨 await。
4. **装配切 factory**（tasks 23.4）：`build()` 从 `AuditStore::open` 改 `storage::factory::build()`；`server_main` 从 `DATABASE_URL`/factory 构建，`Err` 即 `exit(1)`（现状已如此）。
5. **零退步验收**：重跑既有 **4 个 A0 端点单测**（`auth_member_allowed_nonmember_403`、`policy_versions_rollback_persist`、`audit_filters_by_tenant`、`policy_requires_proof_ref`）+ **workflow 用例**（`workflow_check_three_steps_blocks`），断言**逐字不变**；`just check-arch` 绿（core/evidence 依赖仍为空）。详见 §2.14.1 R-A1-2 行。

> 顺序理由：先让「契约 + 实现」一次性可编译，再切调用方，最后接后端工厂；每一步都以既有单测断言为不可退让的红线，避免「异步化顺手改语义」。


### 2.12.7 依赖选型与红线（spec §5.11.5）

- **服务层依赖**：`sqlx`（features `postgres,runtime-tokio,migrate`）、`async-trait`；（SQLite 保留）`rusqlite`。全部只进 `crates/service`。
- **红线**：`factseal-core`、`factseal-evidence` **零外部依赖、可编 WASM、不直接连库**；由 `just check-arch` 机器守护「核心依赖为空 + 依赖单向」。
- **离线**：用运行时 `sqlx::query`（非 `query!` 宏）避免编译期连库；`migrate!` 只内嵌 SQL 文件不连库。因此 `cargo build -p factseal-service` 可离线；`cargo test` 默认走 SQLite、无需 PG。

### 2.12.8 部署（本地/CI）（spec §5.11.2 第 2 条）

- `deploy/docker-compose.yml`：Postgres 固定镜像 digest + `POSTGRES_*` + 端口 + volume；文档写明 `DATABASE_URL=postgres://...` 与初始化步骤。
- CI：无 PG 环境跑 SQLite 测试；PG 端到端用 **testcontainers 或 CI service container**，以 `#[cfg(feature="pg-it")]` 标记、无 PG 时跳过（不阻断离线测试）。
- `docker compose up` 后可执行 `sqlx::migrate!` 并跑通审计/策略端到端（验收）。

### 2.12.9 健康 / 就绪探针与后端标注（R-A1-8，spec §2.8.3）

- **`/healthz`（liveness）**：进程存活即 `200`；返回体标注当前后端 `{ "status":"ok", "backend":"postgres|sqlite" }`。
- **`/readyz`（readiness）**：判定前就绪检查——① store 连通性（轻量 `SELECT 1` 或 `head(tenant)` 探测）；② active 策略已加载。两者皆满足 `200`，否则 `503`；**未就绪不得进入判定（fail-closed）**，并应被编排摘除实例。
- **后端标注来源**：`AppState` 增 `backend: BackendKind`（`postgres|sqlite`，由 `factory::build()` 返回时一并带出，且回退场景附 `fallback: true`）；探针**不逐请求探测后端**，避免抖动。
- **兼容**：保留现有 `GET /health`（返回 `"ok"`）不删除，避免破坏既有探测；`/healthz`、`/readyz` 为新增路由。
- **双保险**：即便 `readyz` 已被前置换算漏过，handler 内 store 失败仍映射 `500` 且**绝不返回 allow**（§2.12.6 通用规则 1）。

### 2.12.10 A1 改动清单与 tasks 23.0–23.7 映射

**改动清单（文件级，均限服务层）**：

| 文件 | 改动要点 | 关联缺口 / 需求 |
|---|---|---|
| `crates/service/Cargo.toml` | `+async-trait`、`+sqlx(postgres,runtime-tokio,migrate)`、`[features] pg-it`；**不加进 core/evidence** | R-A1-4 / R-A1-5 |
| `crates/service/src/storage.rs` → `storage/{mod,sqlite,pg,factory}.rs` | trait 异步化 + tenant + workflow；`SqliteStore` `spawn_blocking` 桥接；`PgStore` 池实现；`factory` 状态机 | 缺口① / ③ |
| `crates/service/src/store.rs` | 内部方法补 tenant（`head/verify/save/current/versions/toml`）；加 `workflow_run` 表与方法；`BEGIN IMMEDIATE` | 缺口① / ③ |
| `crates/service/src/server.rs` | 7 handler 改 `.await`；锁不跨 await；`AppState.backend`；`build()`→`factory`；新增 `/healthz`、`/readyz` | 缺口① / ② |
| `crates/service/src/lib.rs` | 声明 `storage` 子模块（`mod`） | 缺口① |
| `crates/service/src/bin/server_main.rs` | 经 `factory` 构建；`Err` → `exit(1)`（fail-closed 至进程层） | R-A1-7 |
| `migrations/0001_init.sql`、`0002_workflow_run.sql` | 版本化、只前向、幂等 | R-A1-6 |
| `deploy/docker-compose.yml` | 固定镜像 digest + `POSTGRES_*` + volume | R-A1-8 / 本地联调 |
| `tests/`（`#[cfg(feature="pg-it")]`） | PG 端到端/并发/对账；无 PG 跳过 | R-A1-10 / R-A1-12 |

**tasks 23.x 映射（含建议新增 23.0）**：

| 任务 | 本设计对应小节 | 覆盖缺口 / 需求 |
|---|---|---|
| **23.0（建议新增）A0 同步契约收口与迁移基线**：tasks 21.1（异步 trait）与 21.3（factory）实际未落地，当前为**同步 trait + `server::build` 直接 `AuditStore::open`**；A1 首批须锁定现状基线（4 端点单测全绿）并逐行确认 §2.12.1 迁移矩阵，明确「契约+实现同批切」策略 | §2.12.1 迁移矩阵、§2.12.6 顺序 | 缺口① 前置 / R-A1-2 |
| **23.1** 依赖引入 **并** 把 `Storage` trait 异步化（+tenant、+workflow 方法签名）首批落地 | §2.12.1、§2.12.7 | R-A1-1 / R-A1-4 / R-A1-5 |
| **23.2** `migrations/0001_init.sql` + `0002_workflow_run.sql` | §2.12.4 | R-A1-6 |
| **23.3** `storage::pg::PgStore` 实现（含 `put/get_workflow_run`、advisory lock） | §2.12.2、§2.12.5 | 缺口③ / R-A1-9 / R-A1-10 |
| **23.4** `storage::factory` 升级：`DATABASE_URL` 探活 + fail-closed + 显式回退 | §2.12.3 状态机 | R-A1-7 / R-A1-8 |
| **23.5** 健康端点标注 backend + `/readyz` 就绪探针 | §2.12.9 | R-A1-8 |
| **23.6** `deploy/docker-compose.yml` + `pg-it` feature gate | §2.12.8 | R-A1-12 / 本地联调 |
| **23.7** A1 测试矩阵（迁移/双后端对账/并发/fail-closed/跨租户/RLS），**含 R-A1-2 端点零退步** | §2.14.1 | R-A1-2 / R-A1-10 / R-A1-11 / R-A1-12 |

> **23.0 的必要性**：tasks 21.1/21.3 标注为未完成，而 21.2/21.4/21.5 已落地——即当前是「同步 trait 的 A0」。若不先设 23.0 收口基线，A1 的「异步演进」会缺一个明确的「演进起点」与「零退步回归基线」，容易把「异步化」与「语义变更」混作一步。23.0 仅做盘点/基线/矩阵确认，**不改代码**，作为 23.1 的前置闸门。


> 本章诚实边界：存储层是**工程保证（非形式化）**；链的正确性仍由 `evidence::chain` 纯函数计算/校验，DB 只落盘不重算链语义；PG/SQLite 的 fail-closed 依赖部署正确配置 `DATABASE_URL` 与开关，属部署假设。

---

## 2.13 WorkflowGuard 工作流级合规闸门（spec §6.14）

> 一句话：**WorkflowGuard 不是新判定内核，而是「把现有单步闸门按调用方给定顺序串起来 + 整链留痕 + 出整体收据」的服务层外壳**；判定语义、封签算法、三态规则一律复用既有内核（`core::gate` / `evidence::chain` / `core::receipt` / `SessionFlow`），确保三端一致与零退步。
> **关键边界**：不自做编排调度——顺序、串行/并行/分支/循环、重试、超时重排、补偿回滚全部归外部 Agent/CI；闸门只「逐条判 + 整链留痕 + 出收据」，绝不抢编排器职责。

### 2.13.1 目标与非目标（spec §6.14.1）

**目标**：①每步执行前调单步闸门得三态（复用 §6.3 同策略同结论）；②每步判定写入同一租户审计链（step 级 `prev_seal` 相接）；③工作流结束出**整体收据**（每步结论 + 三栏 + 对全部步骤摘要再计算的**聚合封签** + 防删尾**锚点**）；④增量复用现有 `SessionFlow`/`flowguard`/`chain`/`receipt`/`store`，仅在服务层做「按序逐条判 + 整体收据」外壳。

**非目标**：不做编排调度器 / 不执行步骤 / 不改变顺序·不跳步·不补步 / 不做通用 BPM / 不求解跨工作流依赖图 / 不评价步骤业务合理性 / **不担保聚合结论 = 合规无疑**。

**模块**：`crates/service/src/workflow.rs`（服务层，允许引依赖），复用 core/evidence，**不改判定内核**。

### 2.13.2 数据结构（对齐 spec §8.9）

```plantuml
@startuml
skinparam classAttributeIconSize 0
enum OverallVerdict { Allow Block PendingReview }
enum RunState { Pending Running Allowed Blocked PendingReview }

class Workflow {
  workflow_run_id : String
  tenant : String
  submitted_by : String
  channel : Channel
  status : RunState
  order_authority : bool
  steps : Vec<Step>
}
class Step {
  step_index : u32
  op : OperationRequest
  flow : Option<FlowStep>
  expect : Option<String>
}
class StepVerdict {
  step_index : u32
  verdict : Decision
  reason : Option<String>
  prev_seal : String
  seal : String
  executed : bool
}
class WorkflowReceipt {
  overall_verdict : OverallVerdict
  steps : Vec<StepVerdict>
  workflow_seal : Seal
  anchor : Anchor
  proven : Vec<String>
  assumed : Vec<String>
  not_covered : Vec<String>
  run_state : RunState
}
VerificationReceipt "1" --> "*" StepVerdict : steps
Workflow "1" --> "*" Step : steps
WorkflowReceipt "1" --> "*" StepVerdict : steps
@enduml
```

- `OperationRequest`（`core::gate`）、`Decision`（三态）、`Channel`、`Seal`/`Anchor`（`evidence`）**直接复用**，不新造判定类型。
- `FlowStep`（`core::flowguard::Step{tool,detail}`）用于跨步累积检测；`Step.flow` 可空（空则不做流检测，诚实标注）。
- `StepVerdict.seal = evidence::seal(canonical_op(op))` 的摘要，与单步 `/decide` **同一算法**（零退步）。
- 字段约束与 spec §8.9 对齐：`workflow_run_id` 唯一幂等；`step_index` 从 1 递增无跳号；`overall_verdict` 按「拦截 > 待复核 > 放行」聚合；`anchor={len,head_seal}`。

### 2.13.3 处理流程（含聚合语义与 fail-closed）

```plantuml
@startuml
start
:校验定义（≥1 步、step_index 连续、tenant 由凭据推导）;
if (定义非法 / 空工作流 / 跳号?) then (是)
  :拒绝，返回「工作流定义无效」;
  stop
endif
:鉴权 auth.can(tenant, member, user);
if (无凭据 / 跨租户?) then (是)
  :拒绝(401/403)并留痕;
  stop
endif
:幂等查询 (tenant, workflow_run_id);
if (已存在?) then (是)
  :返回首次结论（不新增留痕）;
  stop
endif
:写入 workflow_run 占位(running);
repeat
  :第 i 步 gate 判定 decide_with_policy(op, policy);
  :第 i 步 flow 累积 SessionFlow.observe(tool, detail);
  :合并 Block>Review>Allow;
  :append 审计到同租户链（得 seq/seal/prev_seal）;
  if (该步 Block?) then (是)
    :终止；后续未执行;
    :overall=BLOCK;
    break
  elseif (该步 Review?) then (是)
    :终止；后续未执行;
    :overall=PENDING_REVIEW;
    break
  endif
repeat while (还有步骤?) is (是)
:计算 workflow_seal + anchor;
:更新 workflow_run 终态 + receipt_json;
:返回整体收据;
stop
@enduml
```

**聚合规则（spec §6.14.3 第 6 条）**：任一步 Block ⇒ 整体 `BLOCK`；否则任一步 Review ⇒ 整体 `PENDING_REVIEW`；全部 Allow ⇒ 整体 `ALLOW`。

**fail-closed（spec §6.14.5）**：策略不可用/判定异常/超时 → 该步转 Review 或 Block，整条不得放行；存证写入失败 → 该步及整条 fail-closed（存证失败，不因存不了留痕就放行）；空工作流/非法步骤 → 拒绝不判定；重复 `workflow_run_id` → 返回首次结论；跨租户/无凭据 → 拒绝并留痕。**宁可暂停/拦截，绝不默认放行。**

**严格按序、不重排**：循环严格按 `step_index` 升序逐条判；某步 Block/Review 后**不再判后续步骤**（其 `executed=false`），闸门绝不自动重试、并行、跳过或补齐。

### 2.13.4 聚合封签与锚点（防删尾）

- **`workflow_seal`**：对全部 `steps[].seal` 有序拼接 + `overall_verdict` + `policy_version` 再经 `evidence::seal` 计算（版本化 `SEAL_ALGO_V1="v1"`，可复算）；算法变更即升版本，旧收据按声明版本复核（不默认 v1）。
- **`anchor`**：`{ len: head.seq, head_seal: head.seal }`，取自 `store.head(tenant)` / `evidence::chain::Anchor::of`；存外部可信位置后 `verify_against_anchor(chain, anchor)` 可发现删尾/截断与锚点内篡改。
- **整体完整性校验**：`verify(tenant)`（链自洽）+ `verify_against_anchor(chain, anchor)`（含锚点）；任一失败即报断点（复用 `evidence` 纯逻辑，不在 DB 重算）。

### 2.13.5 接口契约

**`POST /workflow/check`**——给定有序步骤，逐步判定 + 整体收据。`tenant` 由凭据/header 推导，**不信任请求体**。

请求（强类型，`channel` 可缺省 `http`）：

```json
{
  "workflow_run_id": "wf-2026-0001",
  "channel": "http",
  "steps": [
    {"step_index": 1, "op_type": "refund", "amount_cents": 5000, "contains_pii": false},
    {"step_index": 2, "op_type": "refund", "amount_cents": 5000000, "contains_pii": false},
    {"step_index": 3, "op_type": "export", "amount_cents": 0, "contains_pii": false,
     "tool": "send_email", "detail": "external.example"}
  ]
}
```

响应（整体收据，`--json` 可程序消费）：

```json
{
  "workflow_run_id": "wf-2026-0001",
  "overall_verdict": "block",
  "policy_version": 3,
  "steps": [
    {"step_index": 1, "verdict": "allow", "executed": true, "seal": "v1:<sha256>", "prev_seal": "GENESIS", "reason": null},
    {"step_index": 2, "verdict": "block", "executed": true, "seal": "v1:<sha256>", "prev_seal": "<step1 seal>", "reason": "退款超单笔上限"},
    {"step_index": 3, "verdict": "block", "executed": false, "seal": null, "prev_seal": null, "reason": "前序步骤被拦截，未执行"}
  ],
  "workflow_seal": {"algo": "v1", "sha256": "<aggregate>"},
  "anchor": {"len": 2, "head_seal": "<step2 seal>"},
  "proven": ["逐步复用形式化内核判定", "封签 SHA-256 可复算", "整链 prev_seal 相接可校验"],
  "assumed": ["规则由合规官/法务给出", "编排器按闸门给定顺序执行、未绕过"],
  "not_covered": ["规则现实正确性", "聚合封签可复核≠整条业务合法", "步骤业务合理性"],
  "run_state": "blocked"
}
```

**`GET /workflow/{run_id}`**：返回首次结论（幂等重放同结果）；不存在 → 404。

| 端点 | 前置 | 后置 | 异常映射 |
|---|---|---|---|
| `POST /workflow/check` | 有效凭据、合法有序步骤 | 逐步落同租户审计链、写 `workflow_run`、返回整体收据 | 401 未鉴权 / 403 跨租户 / 400 定义非法 / 503 存储不可用(fail-closed) |
| `GET /workflow/{run_id}` | 有效凭据、同租户 | 返回收据，不改状态 | 401 / 403 / 404 |

**稳定性等级**：实验（P1 MVP，契约可微调）；P2 与真实编排器联调后转稳定。

### 2.13.6 与租户 / 鉴权 / 策略 / `SessionFlow` 衔接

| 关注点 | 做法 | 复用 |
|---|---|---|
| 单步判定 | 每步 `decide_with_policy(op, &policy)` | `core::gate`（三态内核，与 `/decide` 同一函数） |
| 跨步累积 | 每步 `SessionFlow.observe(tool, detail)`，Block 升级 | `service::flow_session` / `core::flowguard` |
| 审计留痕 | 每步 `storage.append(tenant, action)`，同租户链 `prev_seal` 相接 | `evidence::chain` / `Storage` |
| 聚合封签/锚点 | `evidence::seal` + `evidence::chain::Anchor` | `evidence` |
| 鉴权/租户 | `auth.can(tenant, member, user)`，tenant 由凭据 | `service::auth`（simple-zanzibar） |
| 策略版本 | 当前策略版本下发判定，收据记 `policy_version` | `Storage::current_policy` |

**零退步保证**：每步 `verdict` 与单步闸门**同策略版本同结论**、`seal` 同一 `canonical_op`+`seal` 算法；由契约测试做「同一操作：`/decide` 与 `/workflow/check` 单步结果封签逐字节一致」对账（§2.14）。

### 2.13.7 幂等与持久化（`workflow_run`）

- **幂等**：`workflow_run` 主键 `(tenant, workflow_run_id)`；进入判定前先 `get_workflow_run` 命中即返回首次 `receipt_json`，**不重复 append**，杜绝矛盾留痕（spec §6.14.3 第 9 条）。
- **崩溃窗口与取舍（诚实标注）**：审计链 append 是追加式、不可回退；若"逐步 append 后、写终态前"崩溃，重放会再次判定。MVP 采用**先写 `running` 占位、逐步骤后更新为终态**；重放命中 `running` 时以「已写审计链为准」重建或直接返回当前结论，避免二次 append。**严格"整条工作流原子提交"在跨多条链记录下不成立**——此为已知边界，用「(tenant,run_id) 唯一 + 幂等读」把影响限制为"至多重复判定、绝不产生矛盾矛盾留痕"，并在文档标注该崩溃窗口不覆盖。
- `WorkflowRunRow { tenant, workflow_run_id, overall_verdict, receipt_json, workflow_seal, anchor_len, anchor_head, created_at }`，经 `Storage::put/get_workflow_run` 持久化（表见 2.12.4 `0002`）。

> 本章诚实边界：每步判定复用形式化内核，故**单步结论**享与 P0 相同的形式化保证；但**聚合规则、幂等、整链编排属工程保证**。**聚合封签「可复核」≠「整条工作流业务合法」**（spec §6.14 非目标 7）；「步骤顺序正确、未跳步、执行前真的调用闸门」属调用方/编排器责任（部署假设），闸门不自证。

---

## 2.14 统一测试矩阵、阶段切片与风险回退（§2.12 + §2.13）

> 本章汇总两项增量（**A：Postgres 存储 / `Storage` 抽象；B：WorkflowGuard**）的验收口径、落地顺序与回退策略，供 `spec-task-agent` 拆任务。

### 2.14.1 测试矩阵

| 类别 | 用例 | 期望 | 后端 / 环境 | 关联 |
|---|---|---|---|---|
| 存储契约 | 两后端跑同一组 append/head/all_by_tenant/verify/save/current/versions/toml | 行为一致 | SQLite 默认 / PG feature | §2.12 |
| 双后端对账 | 同一操作分别落 PG/SQLite，比较判定与封签 | 逐字节一致 | 需 PG | spec §5.11.6 |
| 迁移 | 空库 migrate、重复执行、前向升级带存量 | 成功/幂等/verify 通过 | PG + SQLite | §2.12.4 |
| 并发串行 | 并发 append N（同租户）后 verify | seq 无重复无空洞、链自洽 | PG(advisory lock) | §2.12.5 |
| fail-closed | 无 `DATABASE_URL` 且未开回退 | 启动失败/`readyz` 不通过、不返回 allow | PG | §2.12.3 |
| 显式回退 | `FALLBACK=1` 且 PG 不可用 | 回退 sqlite 且健康端点标注 | — | §2.12.3 |
| 跨租户 | A 查 B 租户审计/策略 | 拒绝(403)并留痕 | 两后端 | spec §6.5 |
| RLS(可选) | 开启 RLS 后跨租户查询 | 返回空 | PG | §2.12.4 |
| Workflow MVP | 3 步全 Allow | ALLOW 收据 + steps[] + 聚合封签 + 锚点 | SQLite | spec §6.14.6 |
| Workflow Block | 第 2 步超上限 | 第 2 步 Block、整体 BLOCK、第 3 步未执行 | SQLite | §2.13.3 |
| Workflow Review | 某步命中待复核 | 整体 PENDING_REVIEW、后续未执行 | SQLite | §2.13.3 |
| 跨步流 | `read:.env` 步 + `send_email` 步 | 第 2 步 Block（会话累积） | SQLite | §2.13.6 |
| 完整性 | 篡改 / 删尾 | 整链/锚点校验失败并指出断点 | SQLite | §2.13.4 |
| 幂等 | 同 run 提交两次 | 返回首次结论、不新增矛盾留痕 | SQLite | §2.13.7 |
| 零退步 | `/decide` 与 `/workflow` 单步同一操作 | 判定与封签逐字节一致 | SQLite | §2.13.6 |
| 红线 | core/evidence 依赖为空；service 可离线 build | check-arch 通过、`cargo build` 离线成功 | — | §2.12.7 |
| **端点零退步（R-A1-2）** | 7 端点（decide/audit/policy GET/PUT/versions/rollback/workflow）响应字段、状态码、鉴权与演进前一致；重跑 A0 4 单测 + workflow 用例 | 逐字不变、全绿 | SQLite | §2.12.6 / R-A1-2 |
| **契约迁移（异步+tenant）** | 同一组 10 方法（8 旧 + workflow 2 新）在 SqliteStore 上行为一致，含 tenant 收窄语义 | 行为一致 | SQLite | §2.12.1 / R-A1-1、R-A1-3 |
| **workflow_run 双端**| `put/get_workflow_run` 在两后端同 schema、同幂等（同键二次读首次结论） | 行为一致 | SQLite + PG(feature) | §2.12.2 / 缺口③ |
| **断网 build（R-A1-4）** | 无 PostgreSQL 实例、断网下构建服务层 | `cargo build -p factseal-service` 成功；core/evidence 依赖空 | 离线 | R-A1-4 / R-A1-5 |
| **readyz fail-closed** | store 不可达 / 策略未加载 | `readyz` 503、绝不返回 allow | PG / — | R-A1-7 / §2.12.9 |
| **熔断三态（E1）** | 依赖连续失败达阈值→open；冷却→half-open 探测；探测成功→closed | open 期请求快速 review、无 allow 泄漏；探测失败保持 fail-closed | — | R-EXT-1 / §2.15.1 |
| **语句级超时（E2）** | 存储单次调用超语句级上限 | 该次判定 fail-closed（review/block）、不静默放行 | 两后端 | R-EXT-2 / §2.15.2 |
| **统一错误映射（E13）** | handler 内部错误 / panic | 5xx/503 且错误体不含 verdict 或恒非 allow | — | R-EXT-6 / §2.15.3 |
| **优雅关闭（E13）** | 收到 SIGTERM（在途判定） | 在途收尾、无半写留痕、无 allow 泄漏 | — | R-EXT-6 / §2.15.3 |
| **启停兜底（E12）** | stop（PID 丢失/端口占用） | 端口释放、残留进程被清理、无端口冲突 | macOS/Linux | R-EXT-5 / §2.15.4 |
| **门禁单一事实源（E10）** | 本地/CI 检查集一致性；`--no-verify` 提交 | 三处同源一致、坏提交 CI 仍红、钩子安装可验证 | 离线 | R-EXT-4 / §2.15.5 |
| **证明链分层（N1）** | receipt 的 `proof_chain[]` 覆盖 L0–L6 每层 `covered_by`+`quantification`+`axioms`+`per`；有界/样例层如实标注 | 结构齐备、量化范围如实、无「有界/样例→全称」夸大 | — | R-SVMA-1 / §2.16.1 |
| **简化清单（N2）** | `simplifications[]` 基线+版本增量逐项含 内容/理由/影响/承担者；削弱声明的项已对应降级标注 | 三要素齐、声明降级一致、无削弱未标注 | — | R-SVMA-2 / §2.16.2 |
| **无洞/无未登记公理门禁（N4）** | 注入 `sorry`/`admit`/未登记 `axiom`/漏跑声明 → `proof_honesty.sh` exit≠0 且 CI 红；manifest 与实数一致→exit 0 | fail-closed 硬 exit；`--selftest` 造上述偏差必红 | 离线 / CI | R-SVMA-3 / §2.16.3 |
| **证明↔版本/规则组合绑定（N8）** | active 版本缺本版本 receipt 或 `rule_set_hash`/`policy_version` 不符→拒绝 active；旧 receipt 覆新版本→拒 | 绑定一致；stale 即失败、禁止跨版本复用 | — | R-SVMA-4 / §2.16.4 |
| **证明进度路线图（R-PERC-1）** | `proofs/ROADMAP.md` 按层/领域/阶段「已证/总数/待证」+ 证据类型计数，由台账机读生成；`--write`/`--check` | 计数==台账实际；新增未证承诺→待证+总数同步；手改/过期→`--check` 红 | — | R-PERC-1 / §2.17.1 |
| **Expected Kani 表 + UNVERIFIED（R-PERC-2）** | 每 harness 期望 verdict（PASS/反例/INTRACTABLE）与 `kani_results.tsv` 比对；超时/无结论→`UNVERIFIED`=非通过 | 超时→UNVERIFIED 红；INTRACTABLE 必在 gaps；期望与实测一致→过 | Kani | R-PERC-2 / §2.17.2 |
| **可达性/覆盖 + gap map（R-PERC-3）** | 零依赖脚本列「无 harness 可达的函数」+ 覆盖摘要；关键未覆盖路径挂兜底证据 | 每个 proof 有覆盖结论；无覆盖且无兜底→GAP 红；不引 cargo-llvm-cov | 离线 | R-PERC-3 / §2.17.3 |
| **gaps 机读登记（R-PERC-4）** | `proofs/gaps.json` 每项 id/area/reason/impact/owner/status=gapped-not-proved/fallback | 四要素齐；gapped 承诺不得 PROVED；与 simplifications 分栏 | — | R-PERC-4 / §2.17.4 |
| **function contracts（R-PERC-5）** | 内核两函数 `#[kani::proof_for_contract]`+`contract_check_*`；plain proof 用已验证契约（`stub_verified`） | 契约证成；篡改被覆盖实现→契约红；scope 仍 bounded_model | Kani | R-PERC-5 / §2.17.5 |
| **panic/溢出 PO 合取（R-PERC-6）** | `proofs/po.json` 每个可能 panic/unchecked 算术点单列 no-panic/no-wrap；if-it-returns 须∧PO | PO 全覆盖；无证据→结论 conditional；构造溢出→PO 红 | 离线 | R-PERC-6 / §2.17.6 |
| **逐函数变更检测（R-PERC-7，可选暂缓）** | changed_fns 比对，未变函数复用旧证明；无法判定→保守重录 | 改无关函数→复用；改入口类型→需重建；无法判定→重录 | — | R-PERC-7 / §2.17.7 |


### 2.14.2 阶段切片（MVP 落地顺序，可拆任务）

先做低风险、去缺陷、可离线验证的部分，再引入需 PG 环境的部分：

1. **A0（MVP-1，最高优先）**：抽 `Storage` trait + 重构现有 `store.rs` 为 `SqliteStore` + `AppState` 改 `Arc<dyn Storage>`，**消除「每请求 open 连接」**；契约测试走 SQLite。→ 低风险、纯内聚，先拿掉现状缺陷。
2. **B0（MVP-2）**：`workflow.rs` + `POST /workflow/check` + `GET /workflow/{id}`，3 步 MVP、整链留痕、整体收据、幂等（`workflow_run` 用 SQLite）。复用 A0 存储。→ 业务价值闭环，仍可离线演示。
3. **A1（MVP-3）**：`PgStore`（sqlx 池）+ `migrations/` + `storage::factory` fail-closed + `docker-compose` + 并发串行；PG 一致性/并发测试进 CI（feature gate）。→ 需 PG 环境，最后落地。
4. **收尾**：RLS（可选）、存量导入器、双后端对账纳入 evidence 门禁。

> 顺序理由：B 依赖存储但只需 `Storage` 抽象（A0 即可），故 A0→B0 可先跑通演示；A1 的 PG 需外部环境，放最后避免阻塞进度。

### 2.14.3 风险与回退

| 风险 | 影响 | 缓解 / 回退 |
|---|---|---|
| sqlx + rusqlite 双栈增大依赖/编译面 | 构建变慢、叙事被质疑 | 依赖只进服务层 + feature gate；核心零依赖由 check-arch 守 |
| `async_trait` 动态派发/对象安全 | 轻微性能与实现复杂度 | 已选 `Arc<dyn Storage>`；非瓶颈，可忽略 |
| SqliteStore `spawn_blocking` 开销 | 阻塞线程池压力 | SQLite 仅测试/离线低并发；生产用 PG |
| PG 环境不可得 | 无法本地端到端 | docker-compose + 显式 sqlite 回退 + PG 测试 feature gate |
| 双后端行为漂移 | 三端不一致 | 契约测试 + 双后端封签逐字节对账 |
| 工作流非原子提交（崩溃窗口） | 至多重复判定 | `(tenant,run_id)` 唯一 + 幂等读；文档标注不覆盖该窗口 |
| 聚合封签被误当「整条合法」 | 过度承诺 | 收据显式 `not_covered` + 每步复用内核 |
| 步骤顺序/漏步由调用方负责 | 闸门不自证编排正确 | 明确 `order_authority`；不自做编排、不重排 |

> 回退策略：任一新后端/工作流异常，服务可回退到「单步 `/decide` + SQLite 审计」的 P0+P1 基线；PG 与 WorkflowGuard 均为增量旁路，不影响核心判定与既有端点。

---

## 2.15 外部工程实践增量设计（spec §5.12 采纳项）

> **定位**：把 spec §5.12 判定的「适配后采纳」项（E1/E2/E10/E12/E13）翻译为可落地技术设计。**横切增补**：不新增平行体系，均挂在既有 tasks 分组（建议新增 **18.5**、**19.8**；补充 **17.3/18.2/23.3/9.2**）。所有增量都在**服务层 / 部署脚本层 / 门禁工具层**，**不触碰 `core`/`evidence` 零依赖红线**。
> **红线守则**（逐条核对见 §2.15.8）：判定与封签仍走唯一 `core::decide`/`canonical_op`/`evidence`；熔断/超时/错误映射/脚本/门禁只在服务可用性与工程流程层，任何失败一律 fail-closed（review/block/5xx），**绝不返回 allow**；断网可 build、生产代码零 panic/unwrap。

### 2.15.0 采纳项 → 设计小节 → tasks 映射总表

| 采纳项 | 能力 | 设计小节 | 映射 tasks | 落地优先级（默认假设） |
|---|---|---|---|---|
| E1 | 熔断器（closed/open/half-open，打开即 fail-closed） | §2.15.1 | **18.5（建议新增）** | 随服务端增强即做（18.x 内） |
| E2 | 存储语句级超时（与请求级构成双层） | §2.15.2 | 18.2、23.3（补充） | P5（随 18.2） |
| E13 | 统一错误处理 + 优雅关闭 | §2.15.3 | 9.2、18.x（补充） | 随 9.2 中间件链 |
| E12 | PID 启停 + 端口兜底强杀 | §2.15.4 | 17.3（补充） | P5 部署脚本 |
| E10 | pre-commit 通用卫生 + 单一门禁事实源 | §2.15.5 | **19.8（建议新增）**，补强 19.1/19.5 | P1 起（横切） |
| E3（不纳入） | 数据库操作类规则 | §2.15.6 | 13.x（可选 backlog） | 本次不做 |

### 2.15.1 E1 · 熔断器（快速失败，fail-closed）→ 建议新增 tasks 18.5

**问题与目标**：现有仅有限流 + 请求级超时（18.2），缺「连续失败快速失败」的保护。当下游（持久化存储）持续失败时，若不熔断，每个判定请求都会空等下游直到超时，耗尽连接/线程、拖垮服务（雪崩）。熔断的价值：连续失败即「跳闸」，后续请求**立即快速失败**，不再空等下游；冷却后放少量探测决定是否恢复。

**关键不变量（fail-closed）**：熔断打开期间，**任何判定请求都不得返回 allow**——判定虽由纯函数 `core::decide` 得出，但留痕写入（`Storage::append`）不可用时按 §5.2「存证失败即 fail-closed」必须降级为 review/block。因此熔断打开时直接将结果短路为 `Review`（默认）或按配置 `Block`，响应时间显著低于超时上限。

**落点与边界**：熔断器是**服务层纯 Rust 模块**（建议 `crates/service/src/resilience.rs`，零外部依赖自写状态机，**不引入第三方熔断库**），包裹「依赖调用」边界（存储 `append/query/...` 的调用外层）。**不进 `core`/`evidence`，不改判定函数本身。**

**状态机（PlantUML 状态图）**：

```plantuml
@startuml
skinparam stateStyle rectangle
[*] --> Closed
state Closed : 放行调用；连续失败计数\n成功归零
state Open : 短路一切调用（不发起下游）\n直接 fail-closed (review/block)\n记录短路计数
state HalfOpen : 仅放少量探测调用\n(≤ half_open_max_probes)
Closed --> Open : 连续失败 ≥ failure_threshold
Open --> HalfOpen : 冷却 open_cooldown 到期
HalfOpen --> Closed : 探测成功 ≥ half_open_success_threshold
HalfOpen --> Open : 任一探测失败
@enduml
```

- **closed（闭合/正常）**：放行依赖调用并累计「连续失败计数」；成功则归零；连续失败达 `failure_threshold` → open。
- **open（打开/跳闸）**：**所有依赖调用直接短路由 fail-closed**（不发起下游调用，立即返回 review/block）并记录短路计数；冷却 `open_cooldown` 到期后 → half-open。
- **half-open（半开/探测）**：只放行 `half_open_max_probes` 个探测调用；成功达 `half_open_success_threshold` → closed 并清零；任一探测失败 → 立即回 open 并重置冷却。**探测失败绝不放行。**

**决策表（熔断状态 × 依赖调用结果 → 对外判定语义）**：

| 熔断状态 | 是否发起下游调用 | 对外判定（fail-closed） | 说明 |
|---|---|---|---|
| closed | 是 | 依赖成功→按 `core::decide` 原判定（可 allow）；依赖失败→review | 正常路径 |
| open | **否**（短路） | **review**（默认）或 block（可配） | 快速失败，绝不 allow |
| half-open（名额内） | 是（≤ max_probes） | 成功→进入恢复判定；失败→review | 探测仅决定是否恢复，不改 fail-closed |
| half-open（名额已满） | 否（短路） | **review** | 名额外请求仍快速失败 |

**接口契约（服务层，签名级，不写实现）**：
- 状态：`enum CircuitState { Closed, Open, HalfOpen }`
- 配置：`struct BreakerConfig { failure_threshold: u32, open_cooldown: Duration, half_open_max_probes: u32, half_open_success_threshold: u32, open_verdict: FailClosedVerdict }`
- 门面（示意签名）：`fn allow(&self) -> Admission`（返回 `Proceed | ShortCircuit(FailClosedVerdict)`）、`fn on_success(&self)`、`fn on_failure(&self)`、`fn state(&self) -> CircuitState`（供指标/健康）。
- **类型安全**：`enum FailClosedVerdict { Review, Block }` 只有两个变体，**类型层面排除 allow**（编译期保证熔断短路永不产出 allow）。

**与限流/超时（18.2）、`/readyz` 的关系**：
- **限流**：最外层（超额 429）；熔断在依赖调用边界（快速失败）。串联顺序：限流挡住超额流量，熔断挡住下游故障。
- **超时（双层）**：请求级超时（18.2）限制整体 handler；语句级超时（§2.15.2）限制单次下游调用；熔断是「不发起调用」的快速失败（微秒级返回，比两种超时更快）。洋葱从外到内：限流 → 请求级 timeout → 熔断准入 → 语句级 timeout → 存储调用。
- **`/readyz`**：`/readyz` 直接探活存储连通性（§2.12.9），熔断器**不替代** readyz。语义区别：readyz 回答「本实例能否接判定流量」（失败→被编排摘除）；熔断器回答「请求路径如何快速失败」（open→请求快速 review）。两者都导向 fail-closed，形成纵深防御；熔断状态可选作 readyz 辅助信号（open 持续超阈值时让 readyz 失败以摘除），但默认不耦合，避免抖动。

**指标埋点（服务层 `observe`，spec 6.3）**：`breaker_state{backend}` gauge（closed=0/open=1/half_open=2）、`breaker_open_total`、`breaker_short_circuit_total{verdict}`、`breaker_probe_success_total`/`breaker_probe_failure_total`、`breaker_failure_streak` gauge。

**可配置项**：`failure_threshold`、`open_cooldown`、`half_open_max_probes`、`half_open_success_threshold`、`open_verdict`（默认 Review）；来源 config-center（§2.4.4），有安全缺省值；配置解析失败 → 按 open（最保守）处理。

**失败语义总结**：熔断器自身任何异常（配置坏/时钟异常/内部错误）一律**按 open 处理**（fail-closed）；探测失败绝不放行；短路响应带 `reason="circuit_open"` 便于审计与告警。

**诚实边界**：熔断是工程可用性机制（非形式化保证），不改变判定语义，只决定「依赖不可用时快速 fail-closed 而非空等」。

**tasks 18.5 建议内容**：`resilience.rs` 纯状态机 + 配置 + 指标 + 门面/中间件接入 + 单测（三态流转、阈值、冷却、半开探测、短路无 allow、指标计数）；接入 18.4 故障演练。验收：连续失败达阈值→open 且后续请求快速 review（响应时间显著低于超时上限）、探测成功恢复、全程无 allow 泄漏。

### 2.15.2 E2 · 存储访问语句级超时（双层超时）→ 补充 18.2 / 23.3

**问题**：18.2 的请求级超时只限制整体 handler；若存储访问（取连接或单条 SQL）在下游无限阻塞，请求级超时虽能砍掉请求，但会长期占用连接/线程，且在半写场景（workflow 逐步 append）产生不一致风险。故须对**每次存储访问**设语句级上限；超时视为存储不可用 → fail-closed。

**双层超时模型**：

| 层 | 范围 | 触发后 | 实现落点 | 典型值（安全缺省，可配） |
|---|---|---|---|---|
| 请求级超时 | 整个 handler（auth→…→audit） | 504，绝不返回 allow | `tower::timeout`（18.2 / 9.2 中间件链） | 3–5s |
| 语句级超时（存储） | 单次 `Storage` 调用（取连接 + 单条 SQL/事务） | 该次判定 fail-closed（review/block） | `PgStore`/`SqliteStore`（23.3 / 21.2） | 0.5–1s |

**约束**：语句级超时必须**严格小于**请求级超时（`statement_timeout < request_timeout`），确保语句超时先在存储层触发并 fail-closed 返回，避免被外层砍断产生半写/悬空连接。

**Postgres（`PgStore`，23.3）**：连接池 `PgPoolOptions` 设 `acquire_timeout` + `max_connections`（有界）；对会话/事务设 `statement_timeout`（`SET LOCAL statement_timeout` 或 sqlx 连接选项），并以 `tokio::time::timeout` 包装单次 `query/query_as` 作双保险；`Err(Timeout/AcquireTimeout/StatementTimeout)` → `StoreError::Unavailable` → handler 映射 503 或 review（**绝不 allow**）。

**SQLite（`SqliteStore`，21.2/23.3）**：`rusqlite` 同步阻塞，包在 `spawn_blocking` 内并以 `tokio::time::timeout` 包裹其 join；同时配 `busy_timeout`（锁等待上限）+ `rusqlite::InterruptHandle` 主动中断，避免底层 SQL 持续阻塞占用线程（防线程泄漏）。缺省供测试/离线，低并发。

**与熔断（§2.15.1）协同**：语句级超时是「下游慢」的失败来源之一，其超时计入熔断失败计数；连续超时达阈值 → 熔断 open → 后续快速 fail-closed（不再逐次等语句超时）。

**失败语义**：语句级超时 = 存储不可用 = fail-closed；与 18.2 请求级超时**共同构成双层**，任一层触发都不返回 allow。

**任务落点**：18.2 增补「双层超时」验收（语句级超时用例）；23.3 增补 `PgStore` 的 `statement_timeout`/`acquire_timeout` 与 `SqliteStore` 的限时桥接（实现归 23.x A1）。

### 2.15.3 E13 · 统一错误处理 + 优雅关闭 → 补充 9.2 / 18.x

**问题**：若 handler 内部错误（panic/未捕获类/存储错误）未被统一处理，可能被默认成 200 或含糊响应，存在「错误变相放行」的风险。须以**统一错误类型**将所有内部错误映射为标准失败状态（5xx/503），**任何错误路径绝不返回 allow**；并支持**优雅关闭**避免重启时在途判定被腰斩、产生半写留痕。

**统一错误类型（服务层 `crates/service/src/error.rs`，示意签名）**：
- `enum ApiError { Unauthorized, Forbidden, BadRequest{detail}, NotFound, RateLimited, RequestTimeout, StoreUnavailable, PolicyNotLoaded, Internal{detail} }`
- `impl IntoResponse for ApiError`：把变体映射为 `StatusCode` + 标准错误 JSON `{ code, message, trace_id }`。
- **类型契约关键**：错误响应体**不含 `verdict` 字段**；`ApiError` 与「判定结果 `Decision`」是**不同类型**，编译期无法把错误当 allow 返回。

**状态码映射表（绝不映射为 allow）**：

| `ApiError` 变体 | HTTP 状态码 | 语义 |
|---|---|---|
| Unauthorized | 401 | 未鉴权 / 凭据失效 |
| Forbidden | 403 | 跨租户 / 角色不足 |
| BadRequest | 400 | 请求不合法（强类型边界解析失败） |
| NotFound | 404 | 资源不存在 |
| RateLimited | 429 | 限流触发（18.2） |
| RequestTimeout | 504 | 请求级超时（18.2） |
| StoreUnavailable | 503 | 存储不可用 / 语句级超时 / 熔断 open |
| PolicyNotLoaded | 503 | active 策略未加载 |
| Internal | 500 | 未捕获内部错误 |

**全局中间件洋葱顺序（对齐 9.2）**：`trace/observe → request-id → auth(401/403) → tenant(403) → rate-limit(429) → 请求级 timeout(504) → 熔断准入(open→review) → handler →（响应阶段）统一错误映射(IntoResponse)`。
- 关键：错误映射在**响应转换阶段**统一生效，不让任何 handler 自行拼错误码；panic 由兜底中间件捕获转 `Internal(500)`（`catch_panic` 或 `tower` panic 捕获，**绝不 200**）。熔断准入在 handler 前，open 时短路为 review（§2.15.1）。

**优雅关闭（graceful shutdown）**：
- axum `serve(...).with_graceful_shutdown(shutdown_signal())` 监听 `SIGTERM`/`SIGINT`。
- 收到信号后：①**停止接收新连接**；②**等待在途请求完成**（上限 `grace_period`，如 10–30s，超时强制退出）；③在途清零后**关闭连接池**（`PgPool::close().await`），正常释放 SQL 连接。
- **半写留痕防护**：workflow 逐步 `append` 中途被砍会产生半条链；优雅关闭保证在途判定收尾（要么完成整链，要么在步骤事务边界中止）；进程被 `kill -9` 的崩溃窗口诚实标注**不覆盖**（沿用 §2.13.7）。
- **与 E12 部署脚本衔接**：`stop.sh` 发 `SIGTERM` 触发优雅关闭，等待 `grace_period` 仍未退出再 `SIGKILL`（§2.15.4）。

**红线**：只借 axum 范式（中间件洋葱 + 统一错误映射 + 优雅关闭），**不搬**教学仓库膨胀结构；服务层依赖不进 `core`；错误映射强化「零 panic + 错误不变放行」。

**任务落点**：9.2 增补「统一 `ApiError`→`IntoResponse` + panic 兜底 + 优雅关闭」验收；18.x 增补关闭期间「在途收尾、无半写、无 allow 泄漏」演练（并入 18.4）。

### 2.15.4 E12 · PID 启停 + 端口占用兜底强杀 → 补充 17.3

> 范围：**仅部署脚本 / 文档层**（17.3），不动服务代码、不影响判定。

**问题**：仅靠启动脚本管理进程，遇到「PID 文件丢失」「进程僵死未退」「端口被旧进程占用」会重启失败。`stop` 须以**端口占用探测兜底强杀**。

**脚本设计**：
- `deploy/start.sh`：PID 文件存在且进程存活 → 拒绝重复启动（幂等报错）；否则后台启动服务，记录服务进程 PID 到 `deploy/run/factseal.pid`；启动后端口探测确认监听成功（超时报错并清理）。
- `deploy/stop.sh`：读 PID → `SIGTERM`（触发优雅关闭 §2.15.3）→ 等待 `grace_period` → 仍存活则 `SIGKILL`；**端口兜底**：无论 PID 文件是否存在，均按端口探测残留进程并强制清理——`lsof -ti tcp:$PORT`（macOS/Linux）或 `fuser -k $PORT/tcp`（Linux，脚本探测可用工具）；最后清理 PID 文件。
- `deploy/upgrade.sh`/`rollback.sh`：先 `stop.sh`（含端口兜底）→ 备份 → 迁移/替换二进制 → `start.sh`。
- 平台兼容：`os` 为 macOS/Linux，脚本探测 `lsof`/`fuser`；容器内以 PID 1 信号处理为准（与 17.2 compose 配合）。

**验收（R-EXT-5）**：`stop` 后端口已释放；即便 PID 文件丢失，`stop` 仍能按端口清理残留进程；`start` 后无端口冲突；重复 `start` 被安全拒绝。

### 2.15.5 E10 · pre-commit 通用文件卫生 + 单一门禁事实源 → 建议新增 19.8

> 范围：**开发期工具 / CI 门禁层**；不入 `core`/`evidence` 依赖图，不破断网 build 红线。

**问题（「配置存在却失效」的结构性根因，spec §5.12.4）**：当前门禁体系存在四处漂移——
1. **安装方式漂移**：`install-hooks`（`cp` 到 `.git/hooks`）与注释里的 `core.hooksPath .githooks` 两种安装路径并存，都需手动执行，新克隆者默认无钩子（静默失效）。
2. **门禁清单三处不一致**：`gates.toml`（evidence 用）、`just check`、`ci.yml` 三份命令集互不相同（如 `typos` 在本地不在 CI；`gitleaks`/`cargo-deny` 在 CI 不在 `gates.toml`）→「本地过、CI 红」或「CI 不查本地查的项」。
3. **可被本地绕过**：`git commit --no-verify` 跳过钩子，唯一不可绕过的防线只能是 CI。
4. **lint 存在但从不阻断**：`clippy` 对 `unwrap/expect/panic` 仅 `warn` 不阻断。

**整改设计总纲：单一事实源（Single Source of Truth）+ CI 强制 + 钩子可验证。**

**(A) 单一事实源：`gates.toml` 唯一清单（收敛）**——每项含 `id`、`command`、`scope`（`staged`|`all-files`）、`stage`（`pre-commit`|`ci`|`both`）、`required`（是否阻断）、`why`（可读说明）。清单覆盖通用文件卫生（trailing-whitespace、end-of-file、check-yaml/json/toml、check-added-large-files、check-merge-conflict、check-case-conflict）+ 既有 Rust 门禁（`cargo fmt --check`、`cargo clippy`、`typos`、`golden`）+ 供应链（`gitleaks`、`cargo-deny`）。**本地钩子、`just check`、CI 三者都从 `gates.toml` 派生**，不再各自维护命令集——消除三处漂移。

**(B) 本地钩子（零依赖自写 `.githooks`，默认选型，见 §2.15.6）**——`.githooks/pre-commit`（shell）读取 `stage=pre-commit|both` 项、按 `scope=staged` 对暂存文件跑，只作**快速反馈**；**统一安装路径**只用 `git config core.hooksPath .githooks`（删除 `cp` 到 `.git/hooks` 的第二条路径），提供 `just install-hooks`；**安装可验证**：`just install-hooks` 与自检脚本须断言 `git config --get core.hooksPath == .githooks` 且钩子可执行，未安装时给出**显式告警**（不再静默）；可选 `just doctor` 检查钩子/门禁一致性。

**(C) CI 强制（不可绕过）**——`.github/workflows/ci.yml` 读取同一 `gates.toml` 中 `stage=ci|both` 项，**无条件 `--all-files`** 跑（含通用卫生与 typos），作为**唯一不可绕过的强闸门**；`git commit --no-verify` 跳过的提交，仍被 CI 以同一清单 `--all-files` 拦下。

**(D) lint 阻断策略（回答拍板点①，默认分阶段）**——clippy `unwrap/expect/panic`：**先 CI 以 deny 观察 + 存量白名单**，不阻塞本次合并；白名单随清理逐步收缩，待存量清零再转硬红线（详见 §2.15.6）。

**根因 → 整改映射表**：

| 失效根因 | 整改措施 | 验证点（验收 R-EXT-4） |
|---|---|---|
| ①安装方式漂移、静默失效 | 单一 `core.hooksPath .githooks` + `just install-hooks` 可验证 | 未装→显式告警；`git config` 断言通过 |
| ②门禁清单三处不一致 | `gates.toml` 唯一事实源，钩子/`just check`/CI 均派生 | 三处命令集由同一清单生成、逐项一致 |
| ③`--no-verify` 可绕过 | CI 无条件 `--all-files` 跑同一清单 | 跳钩子的坏提交在 CI 仍报红 |
| ④lint 配了不阻断 | clippy unwrap/expect/panic 分阶段 deny + 白名单 | 新增 unwrap（白名单外）→ CI 红 |

**通用卫生的零依赖实现**：优先用 shell/`just` 简单检查或一个小 `xtask`（Rust bin）实现，**不引入 Python pre-commit 框架**（默认选型，见 §2.15.6），契合零依赖偏好；均属开发期工具，不入运行时/构建期依赖图。

**改动清单（门禁层）**：`gates.toml`（唯一清单）、`.githooks/pre-commit`、`just install-hooks`/`just doctor`（Justfile）、`.github/workflows/ci.yml`（从清单派生 `--all-files`）、`scripts/`（通用卫生检查）。验收：提交含行尾空白/坏 YAML/合并冲突标记 → 本地与 CI 均报红；`--no-verify` 同类提交 CI 仍拦下；本地与 CI 检查集一致。

### 2.15.6 待拍板取舍的推荐默认（默认假设 · 待最终确认）

> 用户本轮仅回复「继续」，未逐条拍板。以下以**推荐默认**写入设计并落地；任一项若用户后续改判，仅影响对应小节，不牵动其他采纳项。

| # | 拍板点 | 推荐默认 | 理由 | 影响面 |
|---|---|---|---|---|
| 1 | clippy `unwrap/expect/panic` 是否 `deny` 阻断 | **分阶段**：先 CI 以 deny 观察 + 存量白名单，不在本次全量强制 | 立即全量 `deny` 会因存量告警阻塞全部合并；分阶段既守红线③又可持续治理 | 19.8 / 19.1；`Justfile` clippy |
| 2 | pre-commit 框架 vs 零依赖自写 | **零依赖自写 `.githooks`（shell）+ CI `--all-files` 同源**，不引 Python pre-commit 框架 | 契合零依赖/断网 build 偏好；同样满足「单一事实源 + CI 强制」；避免开发期 Python 依赖 | 19.8 |
| 3 | 是否本次纳入 E3 数据库操作类规则 | **本次不纳入**，标可选 backlog（13.x） | 守护「数据库工具调用」属新场景、会小幅扩规则库；不纳入不影响其余采纳项 | 13.x（backlog） |
| 4 | 熔断 18.5 落地优先级 | **随服务端增强即做**（在 18.x 内），不推迟到 P5 收尾 | 熔断价值在服务端上线即有；属 18.x 可靠性增强的自然组成 | 18.5 |

> **默认假设 · 待最终确认**：以上四项均为推荐值，最终以用户确认或后续评审为准；凡涉及取舍均已在对应小节标注「默认假设」。

### 2.15.7 改动清单与 tasks 映射

**文件级改动清单（均限服务层 / 部署脚本 / 门禁工具，不碰 `core`/`evidence`）**：

| 文件 | 改动要点 | 关联采纳项 / 需求 |
|---|---|---|
| `crates/service/src/resilience.rs`（新） | 熔断器纯状态机 + 配置 + 指标（零外部依赖） | E1 / R-EXT-1 / 18.5 |
| `crates/service/src/error.rs`（新） | `ApiError` + `IntoResponse` + panic 兜底 | E13 / R-EXT-6 / 9.2 |
| `crates/service/src/server.rs` | 中间件链接入熔断准入 + 统一错误映射 + graceful shutdown | E13 / E1 / 9.2 / 18.x |
| `crates/service/src/storage/pg.rs` | `acquire_timeout` + `statement_timeout` / 单语句超时包装 | E2 / R-EXT-2 / 23.3 |
| `crates/service/src/storage/sqlite.rs` | `busy_timeout` + `tokio::time::timeout` + `InterruptHandle` 限时桥接 | E2 / R-EXT-2 / 21.2/23.3 |
| `deploy/start.sh` / `stop.sh` / `upgrade.sh` / `rollback.sh` | PID 文件 + 端口兜底强杀 + 优雅关闭衔接 | E12 / R-EXT-5 / 17.3 |
| `gates.toml`（唯一清单） | 收敛为单一门禁事实源 | E10 / R-EXT-4 / 19.8 |
| `.githooks/pre-commit`、`Justfile`、`.github/workflows/ci.yml` | 钩子/`just check`/CI 均从 `gates.toml` 派生；`--all-files` 强制 | E10 / R-EXT-4 / 19.8、19.1/19.5 |

**tasks 映射（建议新增 + 补充）**：

| 任务 | 类型 | 本设计小节 | 需求 | 验收要点 |
|---|---|---|---|---|
| **18.5（建议新增）熔断器** | 新增 | §2.15.1 | R-EXT-1 | 连续失败→open 快速 review、半开探测恢复、无 allow 泄漏、指标 |
| 18.2（补充）双层超时 | 补充 | §2.15.2 | R-EXT-2 | 语句级超时 fail-closed，语句级 < 请求级 |
| 23.3（补充）语句级超时 | 补充 | §2.15.2 / §2.12.2 | R-EXT-2 | PgStore `statement_timeout`/`acquire_timeout`、Sqlite 限时桥接 |
| 9.2（补充）统一错误 + 优雅关闭 | 补充 | §2.15.3 / §2.2.3 | R-EXT-6 | 错误→5xx/503 不 allow；关闭在途收尾无半写 |
| 17.3（补充）PID 启停 | 补充 | §2.15.4 / §2.8.2 | R-EXT-5 | stop 后端口释放、PID 丢失仍能清理 |
| **19.8（建议新增）单一门禁事实源** | 新增 | §2.15.5 | R-EXT-4 | 单一清单同源、CI `--all-files`、钩子可验证、`--no-verify` CI 兜底 |
| 19.1/19.5（补强） | 补充 | §2.15.5 | R-EXT-4 | 通用卫生 + 三项扫描纳入 `gates.toml` |
| 13.x（可选 backlog）E3 | backlog | §2.15.6 | R-EXT-3 | 本次不纳入 |

### 2.15.8 六条红线一致性核对

| 红线 | 是否触碰 | 说明 |
|---|---|---|
| ①核心零依赖 / 断网可 build / 可编 WASM | **不破** | 熔断/超时/错误映射/脚本/门禁均在服务层或工具层；`core`/`evidence` 依赖仍为空；`gates.toml`/`.githooks` 属开发期工具 |
| ②三端同判定同封签 | **不破** | 判定仍走唯一 `core::decide`/`canonical_op`/`evidence`；熔断/超时只在依赖不可用时短路为 fail-closed，不改判定函数 |
| ③封签唯一权威 / 生产零 panic/unwrap | **不破且增强** | 统一错误处理用 `Result` + `ApiError`，强化零 panic；E10 分阶段 deny 治理 unwrap |
| ④前端纯壳 | **不破** | 全部为服务端/工具层，不涉前端 |
| ⑤执行前钩子强制 + fail-closed | **不破且增强** | 熔断 open、语句/请求级超时、统一错误映射**全部 fail-closed，绝不 allow** |
| ⑥诚实边界 | **不破** | 熔断/超时/门禁标注为工程保证（非形式化）；不宣称「证明通过=合规无疑」 |

> 本章诚实边界：熔断、双层超时、统一错误、优雅关闭、PID 脚本、单一门禁事实源均为**工程保证（非形式化）**；其正确性由单测/演练/CI 对账保证，不改变核心判定与封签的形式化保证范围。

## 2.16 svm-antt 形式化纪律落地（spec §5.13 采纳项 N1/N2/N4/N8）

> **定位**：把 svm-antt 的**方法论/结构**落为 factseal 的可执行技术设计。与 §2.15 同性质横切增补，**不改既有 P0–P5 编号语义**，只在既有 tasks（12.x / 5.3 / 5.7 / 19.8 / 20.3）内新增/补强。
> **工具边界（贯彻 spec §5.13 总则）**：svm-antt 用 AnTT/Rattle（Haskell 证明检查器），factseal 用 **Lean + Kani**；**只借方法论与证明链结构，绝不引入 AnTT/Rattle 或任何外部证明工具链**（X-SVM-1，破红线①断网可 build 即拒绝）。
> **落地层次（不破红线）**：N1/N2/N4/N8 全部落在 **proof receipt / 门禁脚本 / 文档** 层（开发期与证据层产物），**不进 `core`/`evidence` 运行时依赖**；判定/封签仍走唯一 `core::decide`/`canonical_op`/`evidence`；门禁失败一律 fail-closed（红/阻断，绝不默认放行）。
> **复用底座（不重造）**：`lean/GateSpec.lean`（全称定理 P1–P3）+ `lean/Parity.lean` + `crates/core/tests/rule_parity.rs`（50 组合穷举对账）+ `crates/core/tests/proofs_gate.rs`+`crates/core/kani-list.json`+`scripts/kani.sh`（12 条 Kani）+ `scripts/proof_check.py`（承诺↔证据↔源码三方 + no `sorry`/`admit` + `--selftest` 7 变异体）+ `proofs/{promises,ledger,kani_results}.tsv` + `docs/PROMISES.md`（四层证据/不承诺）+ `scripts/evidence.sh`（`evidence.json`）。本节的增补是把这些既有能力**显式结构化**为：分层证明链表、可机器核对的简化清单、无洞/无未登记公理的一键硬门禁、证明与策略版本/规则组合的强绑定。

### 2.16.0 采纳项 → 设计小节 → tasks 映射总表

| # | 采纳项（spec §5.13.1） | 本设计小节 | 核心产物 | tasks 映射 | 需求 |
|---|---|---|---|---|---|
| N1 | 证明链分层 + 量化范围表 | §2.16.1 | `docs/PROOF_CHAIN.md` + `ProofReceipt.proof_chain[]` | 12.1（补）、**12.7（新增）**、5.7、20.3 | R-SVMA-1 |
| N2 | 未建模/简化显式清单 | §2.16.2 | `ProofReceipt.simplifications[]`（基线+版本增量） | 12.1（补）、**12.7（新增）**、20.3、§3 | R-SVMA-2 |
| N4 | 一键门禁「无洞/无未登记公理」+ claim manifest | §2.16.3 | `scripts/proof_honesty.sh` + `proof-manifest.json` | **12.7（新增）**、12.2/12.3/12.4（补）、19.8（补） | R-SVMA-3 |
| N8 | 证明与策略版本/规则组合严格绑定 | §2.16.4 | `ProofReceipt` 增 `policy_version/source_hash/rule_set_hash/proof_tool_version/manifest_hash` + evidence 绑定校验 | 12.1/12.5（补）、**12.8（新增）**、5.3（补） | R-SVMA-4 |

### 2.16.1 N1 · 证明链分层 + 量化范围表

#### 2.16.1.1 分层上下文（部署/组件视图）

factseal 的验证链与 svm-antt 的「model→程序→编译指令→optimizer→CPI→runtime/计量→逐程序组合」同构，映射为下列 7 层（**每层只显示覆盖物与接口，不显示内部结构**）：

```plantuml
@startuml
skinparam componentStyle rectangle
package "L0 独立规格（Lean）" {
  [GateSpec.decide / 全称定理] as L0
}
package "L1 实现忠实（穷举对账）" {
  [Parity.lean ↔ rule_parity.rs] as L1
}
package "L2 决策内核（Kani）" {
  [decide_code / decide_with_cap_code] as L2
}
package "L3 判定门面" {
  [decide / decide_with_policy] as L3
}
package "L4 canonical 封签" {
  [canonical_op + evidence::seal/entry_seal] as L4
}
package "L5 三端产物" {
  [CLI / MCP / WASM / HTTP] as L5
}
package "L6 服务层编排/存储" {
  [server / storage / workflow] as L6
}
L0 --> L1 : 穷举对账（per_proof）
L1 --> L2 : 规格==实现（per_proof）
L2 --> L3 : 内核→三态理由（per_call）
L3 --> L4 : 判定字段→规范字节（per_call）
L4 --> L5 : 同源编译+逐字节（per_build）
L5 --> L6 : 判定/封签复用（per_call）
note bottom of L2 : 有界模型（bounded_model），禁称"对所有输入"
note bottom of L5 : golden/e2e 样例级（sampled）
@enduml
```

#### 2.16.1.2 每层覆盖工具 / 量化范围 / 公理状态 / 量化周期

**量化范围 `quantification.scope` 枚举**（严格区分，禁止把有界/样例表述为全称）：
- `forall_inputs`：全称命题（Lean 对任意整数/布尔成立）；
- `exhaustive_domain`：对穷举事实域**全组合**（当前 5×5×2=50，扩展后 `2^k`）逐行对账；
- `bounded_model`：Kani 有界模型检查（i64 符号化、CBMC 有界，配参考模型差分）；
- `sampled`：golden/e2e/契约样例集（只对测过的域成立）。

**量化周期 `per` 枚举**（对应 svm-antt「对每个程序证明一次 vs 每程序都成立」）：
- `per_proof`：证明对象是「某规格版本/某规则组合」，**证明一次覆盖其整个输入域**；对象（规格/规则组合）变更即须重证（由 N8 绑定）；
- `per_build`：每次构建/发布重跑一次产物级证明（e2e/golden 逐字节），运行期复用同一编译产物逻辑；
- `per_call`：每次判定调用都执行，其正确性由上层 `per_proof` 的证明担保——**调用不重证，但每次调用都落入被证输入域**。

| 层 | 名称 | 产物/代码位置 | 覆盖工具 | 量化范围 | 公理状态 | per | 关联承诺 |
|---|---|---|---|---|---|---|---|
| L0 | 独立规格语义 | `lean/GateSpec.lean` | Lean 全称定理 | `forall_inputs`（`∀ amount:Int pii:Bool`） | `kernel+stdlib`（+白名单扩展） | `per_proof` | P1–P5 |
| L1 | 实现忠实（规格↔实现） | `lean/Parity.lean`、`lean/parity_table.csv`、`rule_parity.rs` | 穷举对账 | `exhaustive_domain`（50→2^k 全组合） | 无（纯计算） | `per_proof` | P9、P18 |
| L2 | 决策内核 | `gate.rs::decide_code`/`decide_with_cap_code` | Kani + 参考模型差分 | `bounded_model`（i64 符号化；无循环，配差分 T01） | 无（CBMC 求解器属 TCB，§3.3） | `per_proof` | P1–P8、P10 |
| L3 | 判定门面 | `gate.rs::decide`/`decide_with_policy` | 参考模型差分 + 属性测试 + golden | `sampled`+差分（字符串翻译非全称，靠 L2 全称内核） | 无 | `per_call` | P11、P18 |
| L4 | canonical 封签 | `gate.rs::canonical_op` + `evidence::seal/entry_seal` | 标准向量 + 属性（单射/channel 无关/可复算） | `sampled`（标准向量）+ 属性（单射） | 无 | `per_call` | P16、P19 |
| L5 | 三端产物同源 | CLI/MCP/WASM/HTTP + `scripts/e2e_parity.js` + golden | golden + e2e 逐字节 | `sampled`（golden 用例逐字节） | 无 | `per_build` | P12、P22 |
| L6 | 服务层编排/存储 | `service`（server/storage/workflow） | 契约测试 + 双后端对账 + 演练 | `sampled`（契约测试域，**工程保证**） | 无 | `per_call` | P23、§2.13 |

> **诚实口径**：L0 为 `forall_inputs`、L1 为 `exhaustive_domain`、L2 为 `bounded_model`、L3–L6 为 `sampled`——**只有 L0 是全称，L2 是"有界"**。任何对外材料/收据不得把 L2/L5 的有界/样例结论表述为"对所有输入证明"（R-SVMA-1 a）。

#### 2.16.1.3 `docs/PROOF_CHAIN.md` 结构与字段

`docs/PROOF_CHAIN.md` 为**人工可读**的证明链权威文档，采用「机读生成块 + 固定说明」两种内容，防手改漂移：

- **文件骨架**：
  1. `# 证明链分层与量化范围`（标题 + 定位说明，固定）；
  2. `<!-- proof-chain:begin (generated by scripts/proof_check.py --write-chain; do not edit) -->`；
  3. 分层表（列：层 / 名称 / 覆盖工具 / 量化范围 / 公理状态 / per / 关联承诺 / 证据 ID），**由 `proofs/promises.tsv`+`ledger.tsv`+`proof-manifest.json` 生成**；
  4. 生成统计行（各 `covered_by` 计数、`forall/bounded/sampled` 分布）；
  5. 诚实边界块（引 §3，明确 L2 有界、L5 样例、禁止夸大）；
  6. `<!-- proof-chain:end -->`；
  7. 尾部「如何复核」命令块（`bash scripts/proof_honesty.sh`）。
- **每层机读字段**（进 `ProofReceipt.proof_chain[]`，与 md 表逐项一致）：

```json
{
  "layer": "L2_kernel",
  "name": "决策内核 total/承诺",
  "artifact": ["crates/core/src/gate.rs"],
  "covered_by": "kani",
  "quantification": { "scope": "bounded_model", "detail": "i64 符号化；无循环; 配参考模型差分 T01" },
  "axioms": [],
  "per": "per_proof",
  "status": "PROVED",
  "evidence": ["K01", "K02", "T01"]
}
```

- **`covered_by` 枚举**：`lean | kani | parity | golden | e2e | test | contract`（与既有 `ledger.kind` 对齐并扩展 `e2e/contract`）。
- **一致性约束**：`PROOF_CHAIN.md` 生成块的新鲜度由 `proof_check.py --write-chain` 保证；`ProofReceipt.proof_chain[]` 必须与生成块逐层一致，缺层/多层/量化范围不符 → 门禁红（§2.16.3）。

### 2.16.2 N2 · 未建模/简化显式清单（simplifications）

在 §3「诚实标注」的 TCB/明确不覆盖之上，收敛为**结构化 `simplifications[]`**，粒度采用「**项目基线 + 版本增量**」（默认假设·待最终确认，见 §2.16.5）。它与「可信基（TCB）」「明确不覆盖」**分栏并列**，不混用。

#### 2.16.2.1 基线清单（项目级，随仓库固定）

| id | 简化/未建模了什么 | 为什么（技术边界） | 影响哪些声明/能力 | 承担者 |
|---|---|---|---|---|
| **S1** | `channel` 不参与判定、不进 canonical 封签 | 三端同源需与来源无关（`canonical_op` 只钉 op/金额/PII） | P12 三端同封签**依赖**此简化 | 规格作者 |
| **S2** | 负金额 fail-closed 在门面 `decide_with_cap`，非规格 `GateSpec` | Lean 规格域为任意整数，符号检查由 Rust 门面实现 | P6 由门面 + Kani `proof_negative_amount_never_allows` 保证；规格未建模该分支 | 门面层 |
| **S3** | 审计链不防整段截尾 | `evidence::chain::verify` 仅保证链内自洽 | P20（防删尾靠 receipt `chain_len/head_seal` 锚点 + 外部锚定） | 运维/外部锚定 |
| **S4** | `cmdguard`/`flowguard` 规则层未纳入 Lean | 属规则/启发式，稳定语义可分阶段迁入 | P13/P14/P15/P21 为 `HEURISTIC`，**不构成形式化保证** | 规则层（不证） |
| **S5** | 服务层/存储/工作流编排为非形式化 | 工程保证、非纯函数、依赖 IO | 存储/WorkflowGuard 正确性靠契约测试/演练 | 服务层 |
| **S6** | 不建模 CU/gas 计量模型 | 判定内核为无状态纯函数，无计量概念（X-SVM-2） | 停机性由 Kani total + P99（18.3）覆盖（N5） | — |
| **S7** | 工具链自身（rustc/Lean/Kani/CBMC）不证 | 属 TCB 可信基 | 见 §3.1/§3.3 | 工具链 |

#### 2.16.2.2 版本增量清单

- 每个策略版本可在其 `ProofReceipt.simplifications[]` 追加 `{ "id": "S-<ver>-<n>", "baseline_ref": "Sx", ... }` 的**版本特有简化**（如某版本引入新的规则参数近似）。
- 增量项同样含「内容/理由/影响/承担者」四要素；**若某增量简化削弱了某声明强度，对应 `promises.tsv` 的该承诺须相应降级**（`PROVED→TESTED` 或标注 `ASSUMED`），门禁校验降级一致性。

#### 2.16.2.3 与 `ProofReceipt` 的关系

- `ProofReceipt.simplifications[]` = **基线引用**（`S1..S7`，按需列）+ **版本增量**（若有）。
- **可机器核对**：门禁校验（a）每个被引用基线 id 在 `docs/PROOF_CHAIN.md`/`PROMISES.md` 存在；（b）标记"削弱声明"的简化项，其对应承诺状态已降级；（c）`assumed` 栏非空且与简化/不覆盖不矛盾。
- 与现有 `receipt.rs` 三栏（`proven/assumed/not_covered`）的关系：三栏是**判定收据**（运行期，零依赖手写）；`simplifications[]` 是**证明收据**（生成期，脚本产出 JSON）——两者分属运行期/证据期，字段互相引用（`assumed` 可引用 `S*` id），但**不合并、不互替**。

### 2.16.3 N4 · 一键门禁「无洞/无未登记公理」+ claim manifest

#### 2.16.3.1 `scripts/proof_honesty.sh` 聚合流水线（fail-closed）

一条命令 `bash scripts/proof_honesty.sh` 给出**可机器判定**的 exit 结论：**exit 0 当且仅当**下列每步皆通过，任一失败即非零（严格 `set -euo pipefail`，绝不吞错）：

| 步 | 命令 | 校验内容 | 未装机策略 |
|---|---|---|---|
| 1 | `cd lean && lake build` | Lean 全量编译（含 GateSpec/Parity 定理） | SKIP 但记 `unverified`；CI 必装 |
| 2 | `python3 scripts/proof_check.py` | no `sorry`/`admit` + 承诺↔证据↔源码三方 + parity 行数 + README 新鲜度（既有） | 必须通过 |
| 3 | `python3 scripts/proof_check.py --axioms` | **新增**：`axiom`/`native_decide`/`bv_decide` 对照 `proof-manifest.json` 白名单 + claim 集合相等（见 2.16.3.3） | 必须通过 |
| 4 | `cargo test -p factseal-core --test rule_parity` | 规格↔实现穷举对账（50→2^k） | 必须通过 |
| 5 | `bash scripts/kani.sh` | 12 条 harness 无 `FAIL`/`TIMEOUT`（已 PASS 复用） | 未装机→读 `offline_archives` 存档，否则 fail-closed 阻断 |

- **`--selftest` 扩展**：在既有 7 变异体基础上增 3 类——注入未登记 `axiom`、注入 `native_decide` 未登记、manifest 漏声明某 theorem/harness——三者**必须令门禁红**（证明"门禁本身不是摆设"）。

#### 2.16.3.2 `proof-manifest.json`（claim/proof 清单，显式声明）

显式登记「被证声明集合 + 允许公理白名单 + trusted 扩展 + 工具版本下限」，是「无未登记公理」判定的唯一事实源（默认假设·待最终确认，见 §2.16.5）：

```json
{
  "schema_version": "1",
  "claims": {
    "P1": { "lean": ["refund_over_cap_blocks"], "kani": ["proof_refund_over_cap_blocks"], "parity": true }
  },
  "lean": {
    "allowed_axioms": ["Classical.choice", "propext", "Quot.sound"],
    "allowed_trusted_extensions": ["native_decide", "bv_decide"]
  },
  "kani": { "manifest_ref": "crates/core/kani-list.json" },
  "tools": { "lean": ">=4", "kani": ">=0.68.0", "cbmc": ">=6" },
  "offline_archives": ["proofs/kani_results.tsv"]
}
```

- `claims` 与 `proofs/promises.tsv` 承诺 id 对齐；每项登记其 Lean 定理名、Kani harness 名、是否参与 parity。
- `allowed_axioms`：Lean 内核/标准库公理常量名白名单（非项目自定义 `axiom`）；`allowed_trusted_extensions`：**显式登记** `native_decide`/`bv_decide` 等编译器可信扩展（**纳入白名单 = 显式登记，不是隐式放行**，默认假设①，见 §2.16.5）。
- `offline_archives`：Kani/Lean 未装机时的离线存档路径（沿用"离线预跑存结论"纪律 11.4）。

#### 2.16.3.3 「无未登记公理」判定算法（步骤）

```
输入: lean/**/*.lean（排除 .lake 与 .olean 生成物）、proof-manifest.json、proof_check 发现的 theorem/harness 集合
1. A_actual_decl ← 扫描证明源码中的 `axiom NAME` 声明（正则 ^\s*axiom\s+(\w+)）
2. A_actual_ext  ← 扫描证明体中 `native_decide` / `bv_decide` 使用点
3. A_allow ← manifest.lean.allowed_axioms；E_allow ← manifest.lean.allowed_trusted_extensions
4. 违规 = (A_actual_decl \ A_allow) ∪ (A_actual_ext \ E_allow)；违规 ≠ ∅ → FAIL（列出未登记项）
5. claim 集合核对：manifest.claims 全定理/harness 名集合 == discover_lean ∪ discover_kani；
   差集 ≠ ∅（漏声明或漏检查）→ FAIL
6. 仅当上述全通过且步1/2/4/5 均 exit 0 → 门禁 exit 0
```

- **失败语义（fail-closed）**：任一违规/差集非空 → `proof_honesty.sh` exit≠0 → `gates.toml` 的 `proof` 门禁（`required=true, stage=ci`）令 CI 红、阻断合并；本地 `git commit --no-verify` 跳过的坏提交仍由 CI `--all-files` 兜底（19.8）。
- **不做隐式放行**：未在 `allowed_axioms`/`allowed_trusted_extensions` 出现的公理/扩展一律视为违规；宁可误红不可漏放（fail-closed 精神）。

#### 2.16.3.4 纳入 `gates.toml` 单一门禁事实源（19.8）

在 `gates.toml` 新增聚合硬门禁（既有 `kani`/`lean-build` 保留为细粒度诊断）：

```toml
[[gate]]
name = "proof"
desc = "形式化一键门禁：Lean 无洞/无未登记公理 + Kani 无失败 + 穷举对账 + claim manifest 一致（fail-closed）"
cmd = "bash scripts/proof_honesty.sh"
stage = "ci"
scope = "all-files"
required = true
slow = true
```

- `scripts/evidence.sh` 的 `run proof-honesty` 由「直接调 `proof_check.py`」改为「调聚合 `bash scripts/proof_honesty.sh`」，并在 `evidence.json` 增 `proof_manifest_hash`（manifest 的 sha256），供 N8 stale 校验复用。

### 2.16.4 N8 · 证明与策略版本/规则组合严格绑定

#### 2.16.4.1 `ProofReceipt` 字段扩展（在 §2.3.5 基础上，向后兼容新增）

| 字段 | 类型 | 含义 | 来源/算法（口径） |
|---|---|---|---|
| `policy_id` / `policy_version` | string / u32 | 既有：所属策略与版本 | 策略存储 |
| `source_hash` | string(hex) | 既有：**证明源码**聚合哈希 | sha256(排序拼接：`lean/**/*.lean` + `crates/core/src/{gate,policy,receipt}.rs` + `scripts/proof_*` + `gates.toml`) |
| **`rule_set_hash`** | string(hex) | **新增**：规则组合规范化哈希 | sha256(canonical(policy.allowed_ops 排序 + refund_cap_cents + 各 rule{id,class,version} 排序)) |
| **`proof_tool_version`** | object | **新增**：证明工具版本 | 运行时采集 `{lean, kani, cbmc}` 版本 |
| **`manifest_hash`** | string(hex) | **新增**：对应 `proof-manifest.json` 的 sha256 | 防 manifest 偷换 |
| **`proof_chain[]`** | array | N1 分层（每层 `covered_by`+`quantification`+`axioms`+`per`） | §2.16.1.3 |
| **`simplifications[]`** | array | N2 简化清单（基线引用+版本增量） | §2.16.2 |
| `proven` / `assumed` / `not_covered` | array | 既有三栏 | 生成脚本 |
| `recorded_at` / `commit` | string | 既有 | 生成脚本 |

> 生成器 `scripts/gen-proof-receipt`（§2.6.4）扩展产出上述字段；仍为**证据期 JSON 产物**，不引入 `core`/`evidence` 运行时依赖（`receipt.rs` 的运行期三栏保持零依赖手写）。

#### 2.16.4.2 evidence 绑定一致性校验（stale 即失败）

`check-evidence`（§2.6.4 / 12.5）对 `evidence.json.proof_receipt` 逐项校验，任一不符即 **stale 失败、门禁红**：

| 校验项 | 通过条件 | 失败语义 |
|---|---|---|
| 策略版本绑定 | `receipt.policy_version == active 策略版本` | 版本不符 → stale 失败 |
| 规则组合绑定 | `receipt.rule_set_hash == 当前规则组合哈希` | 规则组合变更未重证 → 失败 |
| 源码绑定 | `receipt.source_hash == 当前源码哈希` | 改源码未重录 → 失败 |
| 工具绑定 | `receipt.proof_tool_version` 满足 `manifest.tools` 下限 | 工具越界 → 失败 |
| manifest 绑定 | `receipt.manifest_hash == sha256(proof-manifest.json)` | manifest 被换 → 失败 |
| 三栏齐备 | `proven/assumed/not_covered` 均非空 | 空栏 → 失败 |
| 证据链齐备 | `proof_chain[]` 覆盖 L0–L6 且量化范围与 `PROOF_CHAIN.md` 一致 | 缺层/夸大 → 失败 |

#### 2.16.4.3 `gate_active` 三层门禁升级（5.3，绑定本版本 receipt）

- **现状（5.3）**：`Active` 须绑「Lean 性质 + 穷举对账 + Kani」三层结论；缺层拒绝并提示缺哪层（`proof_ref` 三层门禁）。
- **N8 升级**：`Active` 还须绑定**该策略版本专属**的 `ProofReceipt`，且：
  1. `receipt.policy_version == 待激活版本`；
  2. `receipt.rule_set_hash == 待激活规则组合哈希`；
  3. `receipt` 通过 §2.16.4.2 全部绑定校验（非 stale）。
- **禁止跨版本/跨规则组合复用**：用旧版本 receipt 覆盖新版本、或规则组合变更未重证 → **拒绝 active** 并明确指出缺「哪一版本/哪一层」证明。规则组合变更即视为**新的证明对象**（对应 svm-antt「逐程序组合定理」：每个程序/每次编译独立成立）。

### 2.16.5 待拍板取舍的推荐默认（默认假设 · 待最终确认）

> 用户本轮仅回复「继续完成项目」，未逐条拍板。以下以**推荐默认**写入设计并落地；任一项若后续改判，仅影响对应小节。

| # | 拍板点 | 推荐默认 | 理由 | 影响面 |
|---|---|---|---|---|
| 1 | `native_decide`/`bv_decide` 等编译器可信扩展口径 | **纳入 `proof-manifest.json` 的 `allowed_trusted_extensions` 白名单显式登记**（非隐式放行） | 显式登记可审计、可拒绝未登记项；既不破坏 Lean 内核可信链，又保留可用性 | §2.16.3、R-SVMA-3 |
| 2 | 证明链量化范围表落地形态 | **文档（`PROOF_CHAIN.md`）+ `ProofReceipt.proof_chain[]` 结构化字段双落**，进 evidence 硬门禁（缺字段即红） | 双落保证"人可读 + 机可核"；进硬门禁防口头声称 | §2.16.1、R-SVMA-1 |
| 3 | `simplifications` 清单粒度 | **项目基线 + 每版本增量**（基线固定、增量随 receipt） | 基线复用避免每版本重复；增量记录版本特有简化 | §2.16.2、R-SVMA-2 |
| 4 | N5 取舍复核 | **不引入 CU/计量模型**，停机性以 **Kani total + P99（18.3）** 覆盖 | factseal 判定无计量概念（X-SVM-2）；Kani total 已证有界终止、P99 证实际界内 | §5.13.3、11.x、18.3 |

> **默认假设 · 待最终确认**：以上四项均为推荐值，最终以用户确认或后续评审为准；涉及取舍均已在对应小节标注「默认假设」。

### 2.16.6 改动清单与 tasks 映射

**文件级改动清单（均限文档 / 门禁脚本 / 证据期产物，不碰 `core`/`evidence` 运行时依赖）**：

| 文件 | 改动要点 | 关联 |
|---|---|---|
| `docs/PROOF_CHAIN.md`（新） | 分层表（机读生成块 `proof-chain:begin/end`）+ 量化范围 + 诚实边界块 | N1 / R-SVMA-1 |
| `proof-manifest.json`（新） | claims + allowed_axioms + allowed_trusted_extensions + tools + offline_archives | N4 / R-SVMA-3 |
| `scripts/proof_honesty.sh`（新） | 聚合 Lean/Kani/对账/axiom/claim 一致性，fail-closed exit | N4 / R-SVMA-3 |
| `scripts/proof_check.py`（扩） | 增 `--axioms`（公理/扩展白名单核对+claim 集合相等）、`--write-chain`（生成 PROOF_CHAIN.md）、selftest 增 3 变异体 | N1/N4 |
| `scripts/gen-proof-receipt`（扩） | 增 `proof_chain[]`/`simplifications[]`/`rule_set_hash`/`proof_tool_version`/`manifest_hash` | N1/N2/N8 |
| `gates.toml`（扩） | 新增 `proof` 聚合门禁（`stage=ci, required=true, slow`） | N4 / 19.8 |
| `scripts/evidence.sh`（扩） | `proof-honesty` 改调聚合脚本 + `evidence.json` 增 `proof_manifest_hash` | N4/N8 |
| `docs/PROMISES.md` / §3（扩） | 增"证明链/量化范围/简化清单"小节，与既有四层证据对齐 | N1/N2 / 20.3 |
| `crates/core/tests/proofs_gate.rs` / `kani-list.json` | 无需改（L2/L0 复用）；仅当新增规则时同步 | 复用 |

**tasks 映射（建议新增 + 补充；不改既有编号语义）**：

| 任务 | 类型 | 本设计小节 | 需求 | 验收要点 |
|---|---|---|---|---|
| 12.1（补充）`ProofReceipt` 增字段 | 补充 | §2.16.1/2/4 | R-SVMA-1/2/4 | 含 `proof_chain[]`+`quantification`+`simplifications[]`+`rule_set_hash`+`proof_tool_version`+`manifest_hash`，三栏齐备可机器解析 |
| **12.7（建议新增）证明链 + manifest + 一键门禁** | 新增 | §2.16.1/3 | R-SVMA-1/3 | `PROOF_CHAIN.md`+`proof-manifest.json`+`proof_honesty.sh`；无洞/无未登记公理硬 exit；`--selftest` 造偏差必红 |
| **12.8（建议新增）证明↔版本/规则组合绑定 + stale 校验** | 新增 | §2.16.4 | R-SVMA-4 | receipt 的 `policy_version/rule_set_hash/source_hash/manifest_hash` 绑定一致；stale 即失败；禁跨版本复用 |
| 12.2/12.3（补强）gen-proof-receipt / evidence 门禁 | 补充 | §2.16.3/4 | R-SVMA-3 | evidence 门禁纳入 proof_honesty 聚合 + manifest 校验 + 三栏非空 |
| 12.4（补强）门禁 `--selftest` | 补充 | §2.16.3 | R-SVMA-3 | 增 3 变异体：未登记 axiom / 未登记 `native_decide` / manifest 漏声明 → 必红 |
| 5.3（补充）`gate_active` 三层门禁升级 | 补充 | §2.16.4 | R-SVMA-4 | Active 须绑本版本 receipt；`rule_set_hash`/`policy_version` 不符→拒绝并指出缺哪版本 |
| 5.7（补充）形式化保证章节 | 补充 | §2.16.1/2 | R-SVMA-1/2 | 增证明链分层、量化范围、简化清单；标注 L2 有界/L5 样例 |
| 19.8（补充）`gates.toml` 增 `proof` 门禁 | 补充 | §2.16.3 | R-SVMA-3 | `proof` gate（stage=ci, required=true, slow）调 `proof_honesty.sh`；CI `--all-files` 兜底 |
| 20.3（补充）honesty 矩阵 | 补充 | §2.16.1/2 | R-SVMA-1/2 | 能力矩阵增 `proof_chain`/`quantification`/`simplifications` 三列/小节，无"证明通过=合规无疑"表述 |

### 2.16.7 六条红线一致性核对

| 红线 | 是否触碰 | 说明 |
|---|---|---|
| ①核心零依赖 / 断网可 build | **不破** | 全部落在文档/脚本/证据期 JSON；`core`/`evidence` 依赖仍为空；拒绝任何外部证明工具链（X-SVM-1） |
| ②三端同判定同封签 | **不破** | 只声明与核对"证了什么"，不改 `core::decide`/`canonical_op`/`evidence` |
| ③封签唯一权威 / 零 panic | **不破且增强** | 无 `sorry`/`admit`/未登记 axiom 硬门禁强化证明可信度、防假绿；脚本非生产代码 |
| ④前端纯壳 | **不破** | 不涉前端 |
| ⑤执行前钩子强制 + fail-closed | **不破且增强** | 门禁失败即 exit≠0/CI 红，无"默认放行"路径 |
| ⑥诚实边界 | **本组核心强化** | 证明链分层 + 量化范围 + 简化清单 + 无公理声明，使"证了什么/假设了什么/简化了什么/没证什么"可机器核对 |

> **本节诚实边界**：证明链分层、量化范围、简化清单、无公理门禁、版本绑定均为**强化诚实边界与防假绿**的工程/证据机制；它们**不扩大**形式化保证范围（L2 仍有界、L5 仍样例级），**不证明规则本身合法**，也**不改变**判定与封签语义。对外仍严格遵守："证明通过" ≠ "合规无疑"。

## 2.17 percolator 证明工程化落地（spec §5.14 采纳项 C1/C2/C3/C5/C6/C7 · R-PERC-1~8）

> **定位**：把 `aeyakovenko/percolator` 与 `percolator-antt` 的**证明工程化方法论**（进度路线图、Expected Kani Results、可达性覆盖、intractable gap 登记、function contracts、溢出 PO 纪律、逐函数变更检测）落为 factseal 的可执行技术设计。与 §2.15/§2.16 同性质**横切增补**，**不改既有 P0–P5 编号语义**，只在既有 tasks（11.x / 12.x / 19.x / 20.x）内新增/补强。
> **工具边界**：percolator 用 Aristotle 云 + AnTT/Rattle；factseal 用 **Lean + Kani（本地、断网可 build）**。**只借方法论/结构/纪律，绝不引入 Aristotle/AnTT/Rattle 或第三方 fuzz 框架**（X-PERC-1/2/3）；Kani 属现有已用工具，可用。
> **落地层次（不破红线）**：C1–C7 全部落在**证据期产物（`proofs/`）/ 门禁脚本（`scripts/`）/ `gates.toml` / 文档**，**不进 `core`/`evidence` 运行时依赖**；判定/封签仍走唯一 `core::decide`/`canonical_op`/`evidence`；所有新门禁 **fail-closed**（红/阻断，绝不默认放行；`UNVERIFIED` 绝不冒充 PASS）。
> **复用底座（不重造）**：`crates/core/kani-list.json`（12 harness 清单）、`scripts/kani.sh`（隔离 runner）、`scripts/proof_check.py`（三方反注水 + `--write-readme` + 7 变异体 selftest）、`scripts/proof_honesty.sh`（聚合门禁）、`scripts/proof_receipt.py`（receipt 生成/verify）、`proofs/{ledger,promises,kani_results}.tsv` + `proofs/proof-receipt.json`、`docs/{PROOF_CHAIN,FORMAL_GUARANTEES,KANI,PROMISES}.md`、`proof-manifest.json`。本节只增补「尚未覆盖的证明工程化纪律」，已覆盖项一律回指（见 §2.17.12 漂移校对）。

### 2.17.0 采纳项 → 设计小节 → tasks 映射总表

| # | 采纳项（spec §5.14.1） | 本设计小节 | 核心产物 | tasks 映射 | 需求 |
|---|---|---|---|---|---|
| C1 | 证明进度路线图（层/领域 已证 vs 总数 + 证据类型） | §2.17.1 | `proofs/ROADMAP.md`（机读块，`--write`/`--check`） | **12.9（新增）**、20.3（补强） | R-PERC-1 |
| C2a | Expected Kani Results + `UNVERIFIED` 非通过 | §2.17.2 | `proofs/EXPECTED_KANI.md`（机读块）+ 门禁规则 | **11.6（新增）** | R-PERC-2 |
| C2b | 可达性/覆盖报告 + gap map | §2.17.3 | `scripts/kani_reach.py` + `proofs/KANI_COVERAGE.md` / `reachability.json` | **11.7（新增）** | R-PERC-3 |
| C3 | intractable/gap 机读登记（gapped-not-proved） | §2.17.4 | `proofs/gaps.json` + receipt `gaps[]` | **12.10（新增）**、20.3（补强） | R-PERC-4 |
| C5 | Kani function contracts | §2.17.5 | 内核两函数 `#[kani::proof_for_contract]` + `contract_check_*` | **11.5（新增）** | R-PERC-5 |
| C6 | panic/溢出 PO 清单 + 合取纪律 | §2.17.6 | `proofs/po.json` + 纪律 | **11.8（新增）** | R-PERC-6 |
| C7 | 逐函数变更检测（可选·效率） | §2.17.7 | changed_fns 比对（默认暂缓） | 12.5（补强·可选） | R-PERC-7 |
| C8 | 跨端 ABI/错误码共享 fixture（Rust 单源） | §2.17.8 | 回指 20.2 三端 e2e/golden（不预设多语言 ABI） | 20.2（补强·可选）、9.x | R-PERC-8 |

### 2.17.1 R-PERC-1 证明进度路线图（`proofs/ROADMAP.md` 机读生成）→ 12.9、20.3

#### 2.17.1.1 设计目标与数据源（单一事实源）

- **目标**：给出「按证明层 / 领域 / 阶段」的**证明进度视图**（每项 `已证 / 计划总数 / 待证` + 每片证据**类型**计数），区别于现有 `docs/ROADMAP.md`（产品里程碑完成度，非证明维度）。
- **数据源（唯一事实源，禁止另存）**：`proofs/promises.tsv`（承诺 id/level/status/evidence）+ `proofs/ledger.tsv`（证据 id/kind）+ `proofs/kani_results.tsv`（harness verdict）+ `proofs/gaps.json`（R-PERC-4，未证/证不了）+ `proofs/EXPECTED_KANI.md`（R-PERC-2）。ROADMAP 由这些**派生**，不手填。
- **计数口径（诚实边界核心）**：`已证` 仅计 `status ∈ {PROVED}` 且其 `evidence` 非空、所引 Kani/Lean 证据均 PASS/存在 的承诺；`待证` = 计划总数 − 已证 − 显式 gap；`TESTED/HEURISTIC/ASSUMED/gapped` **不计入已证**（杜绝把「待证/有界/样例」虚增为已证）。

#### 2.17.1.2 `proofs/ROADMAP.md` 结构与机读块

- **骨架**（与 `PROOF_CHAIN.md` 同款「机读生成块 + 固定说明」双段，防手改漂移）：
  1. 标题 + 定位说明（固定）；
  2. `<!-- proof-roadmap:begin (generated by scripts/proof_roadmap.py --write; do not edit by hand) -->`；
  3. 三张机读表：
     - **按层**：层（对齐 `PROOF_CHAIN.md` **实际层号**）| 已证 | 总数 | 待证 | 证据类型（Lean/Kani/parity/test/golden/e2e/gate 各计数）；
     - **按领域**：kernel / spec / system / rule（对齐 `promises.level`）| 已证 | 总数 | 待证；
     - **按阶段**：P0–P5 | 已证承诺 | 计划 | 待证；
  4. 生成统计行（合计、各 `status` 分布、gaps 计数、`UNVERIFIED` harness 计数）；
  5. 诚实边界块（引 §3：已证≠规则合法、有界≠全称、gapped≠已证）；
  6. `<!-- proof-roadmap:end -->` + 尾部「如何复核」命令块。
- **机读伴生**（供 receipt/前端复用）：`proofs/roadmap.json`，字段 `{by_layer[], by_level[], by_phase[], totals{gap,unverified}, generated_from{...}}`（仅引用数据源，不内嵌）。

#### 2.17.1.3 `--write` / `--check` 陈旧即失败（fail-closed）

- `python3 scripts/proof_roadmap.py --write` 生成/刷新 ROADMAP.md 机读块与 roadmap.json；
- `python3 scripts/proof_roadmap.py --check` 重算并与已提交件逐字节比对，**不一致（手改/台账变动未刷新）即 exit≠0**；
- 接入 `scripts/proof_honesty.sh` 聚合（§2.17.9 新增一步），`gates.toml` 的 `proof` 门（required=ci）随之覆盖——**手改进度表 → 门禁红**。
- **验收（R-PERC-1 a）**：进度表计数 == 台账实际；新增一条未证承诺 →「待证+总数」同步变化；手改 ROADMAP → `--check` 红。

### 2.17.2 R-PERC-2 Expected Kani Results 表 + `UNVERIFIED` 显式非通过 → 11.6

#### 2.17.2.1 `proofs/EXPECTED_KANI.md` 机读块（每 harness 期望 verdict）

- 每条 `kani-list.json` harness 在**预期结果表**显式声明期望：`PASS` / `COUNTEREXAMPLE`（预期反例，用于负向 harness）/ `INTRACTABLE`（超预算、有意不证），并附一句判据。
- 骨架同款：`<!-- expected-kani:begin (generated; do not edit) -->` + 表列 `harness | expected | tier | note` + `<!-- expected-kani:end -->`；机读伴生 `proofs/expected_kani.json`，并与 `proof-manifest.json` 的 `kani.expected[]` 同源（单处维护，见 §2.17.9）。
- **与实测比对**：`kani_results.tsv` 的 verdict 与期望表逐 harness 比对。

#### 2.17.2.2 状态分类与门禁规则（`UNVERIFIED` 绝不冒充 PASS）

| harness 实测 | 期望 | 门禁判定 |
|---|---|---|
| `PASS` | `PASS` | 通过 |
| `FAIL/TIMEOUT` 或**无任何记录**（未跑/超时/无结论） | `PASS` | → 记 `UNVERIFIED`，**非通过、门禁红**（禁止「没报错就算过」） |
| `FAIL` 且带反例 | `COUNTEREXAMPLE` | 通过（负向 harness 预期即反例） |
| 任何非 PASS/无记录 | `INTRACTABLE` | 通过**当且仅当**该 harness 同时出现在 `proofs/gaps.json`（R-PERC-4）；否则红 |

- 新增门禁集中在 `scripts/expected_check.py`（零依赖 python），接入 `proof_honesty.sh`：`UNVERIFIED > 0` 或「标 `INTRACTABLE` 未登记 gap」→ exit≠0。

#### 2.17.2.3 与既有第 3 条门禁衔接

- 现有 `proof_check.py` 第 3 条已要求「每个 `#[kani::proof]` 在清单+台账+`kani_results.tsv` 有 PASS 记录」；本项**在其上加「期望声明 + `UNVERIFIED` 显式化 + `INTRACTABLE`→gap」**，不重复其「源码↔清单↔台账」三方一致性。
- **验收（R-PERC-2 a）**：某 harness 超时/无结论 → `UNVERIFIED` 且门禁红；预期标 `INTRACTABLE` 者必在 gaps 登记出现；期望与实测一致时通过。

### 2.17.3 R-PERC-3 Kani 可达性/覆盖 + gap map → 11.7

#### 2.17.3.1 零依赖自写脚本（不引 cargo-llvm-cov）

- **默认假设·待确认（C2 工具形态）**：**自写零依赖 python**，不引 `cargo-llvm-cov` 等覆盖工具（守红线①断网 build、避免新增构建面）。
- `scripts/kani_reach.py` 的输入与算法（**静态、离线、确定性**）：
  1. 读 `crates/core/kani-list.json` + `crates/core/tests/proofs_*.rs`，取每个 `#[kani::proof]` harness 及其**直接/间接调用**的 `core` 函数集合（基于轻量解析 `fn` 名与调用点，等价 `rg` 语义）；
  2. 枚举 `crates/core/src/**` 的 `pub fn` 全集，减去「被任一 harness 可达」者，得**无 harness 可达的函数**列表；
  3. 对每个无覆盖函数，从 `proofs/gaps.json` / `docs/PROMISES.md` 查其**兜底证据**（属性测试/参考模型差分/Lean 对账/golden），标注 `fallback` 或 `none`。

#### 2.17.3.2 覆盖摘要 + gap map 结构

- 产物：`proofs/KANI_COVERAGE.md`（人读）+ `proofs/reachability.json`（机读）：
  - `covered[]`：每个 proof 的覆盖结论（可达函数数、所在文件）；
  - `uncovered[]`：无 harness 可达函数 → `{fn, file, fallback: <证据 id 列表>|none, status: covered_by_fallback|GAP}`；
  - 摘要：`coverage_summary{total_fns, kani_reachable, fallback_only, gap}`。
- **诚实口径**：报告「哪些路径没上 Kani」，**禁止**把无覆盖路径报告为「已证明」；有兜底≠已证（仍按证据类型如实标 test/parity/lean）。

#### 2.17.3.3 门禁（无覆盖且无兜底 → GAP 红）

- `scripts/kani_reach.py --check`：`status=GAP`（无覆盖且无兜底）非空 → exit≠0；构造「无覆盖且无兜底」路径 → 报告标 `GAP` 或门禁红。
- **验收（R-PERC-3 a）**：每个 proof 有覆盖结论；关键未覆盖路径出现在 gap map 且挂兜底证据；构造无覆盖无兜底 → GAP/红。

### 2.17.4 R-PERC-4 intractable/gap 机读登记（gapped-not-proved）→ 12.10、20.3

#### 2.17.4.1 `proofs/gaps.json` schema（与 simplifications 分栏）

- **默认假设·待确认（C3 归属）**：**独立 `gaps.json`**（不并入 `simplifications[]`），语义更清晰：`gaps`=**想证但证不了（超预算/不可判定）**；`simplifications`=**主动简化/未建模**。两者分栏并列、不混用。
- schema（每项四要素 + 兜底 + 状态 + 关联承诺）：
  ```json
  {
    "schema_version": "1",
    "gaps": [
      {
        "id": "GAP-001",
        "area": "L2/canonical_op | L4/format! | rule/guard-*",
        "reason": "字符串/分配型，超出 CBMC 求解预算",
        "impact": "影响哪条声明/承诺（如 P16 canonical 全称→降级为 sampled）",
        "owner": "模块负责人",
        "status": "gapped-not-proved",
        "fallback": ["T06", "T17"],
        "linked_promise": ["P16", "P19"]
      }
    ]
  }
  ```
- `fallback` 必指向真实 `ledger` 证据 id（由 §2.17.9 门禁核对存在性）。

#### 2.17.4.2 纪律与门禁断言

- **gapped 承诺不得为 `PROVED`**：若某 `promise` 的 `linked gap` 存在，其 `status` 须相应降级（如 `PROVED→TESTED`/标 `ASSUMED`）——门禁核对 `gaps[].linked_promise` 对应承诺状态。
- **与 `simplifications[]` 分栏**：receipt 同时保留 `simplifications[]`（§2.16.2）与 `gaps[]`，二者不互替。
- **与 Expected 表联动**：`EXPECTED_KANI.md` 标 `INTRACTABLE` 的 harness 必在 `gaps.json` 有对应项（R-PERC-2 门禁）。

#### 2.17.4.3 receipt 引用

- `scripts/proof_receipt.py` 的 `build()` 增 `gaps[]` 字段（读 `proofs/gaps.json`），与 `proof_chain[]`/`simplifications[]` 并列；`verify` 不变（gaps 属声明、非绑定哈希）。
- **验收（R-PERC-4 a）**：每项含 内容/原因/兜底/状态 四要素；gapped 承诺 `status≠PROVED`；无「把 gap 冒充已证」表述。

### 2.17.5 R-PERC-5 Kani function contracts（内核两函数先契约化）→ 11.5

#### 2.17.5.1 迁移策略（默认假设·待确认：仅内核两函数先做）

- **默认假设·待确认（C5 迁移粒度）**：**先把高频复用内核 `decide_code` / `decide_with_cap_code` 契约化**，其余 12 条 plain proof 暂保留；逐步收敛，风险最小（不一次性全改）。
- 现状核对（据实）：源码**无** `proof_for_contract`/`contract_check_*`/`stub_verified`（grep 全空）——真增补；Kani 为内置特性、本地断网可用。

#### 2.17.5.2 落地步骤与迁移判据

1. 在内核两函数上写 `#[kani::requires(...)]` / `#[kani::ensures(...)]` 契约（前置：输入域；后置：返回 ∈ {0,1,2} 且语义等价规格；不变式：负金额 fail-closed）；
2. 新增 `#[kani::proof_for_contract]` **`contract_check_decide_code` / `contract_check_decide_with_cap_code`**（登记进 `kani-list.json` 与 ledger）；
3. plain proof（如 K02/K03）改为经 `#[kani::stub_verified(decide_code)]` 复用已验证契约，减少重复建模；
4. **迁移判据**（何时把其它 plain proof 也契约化）：某函数被 **≥2 条** plain proof 重复建模、或其实现变更引发多 proof 重验时，迁为契约；否则保留 plain；
5. **变更触发重验**：契约或被契约覆盖的内核实现变更 → 相关契约 proof 与本 N8 `source_hash` 一起触发重验（stale 红）。

#### 2.17.5.3 量化范围不升格

- 契约证明仍是 `bounded_model`，**不得**升格为「对所有输入」；`quantification.scope` 保持 `bounded_model`（写入 PROOF_CHAIN L2 行与 receipt）。
- **验收（R-PERC-5 a）**：契约经 `#[kani::proof_for_contract]` 证成、plain proof 以已验证契约引用；篡改被契约覆盖实现 → 契约证明红；`scope` 仍 `bounded_model`。

### 2.17.6 R-PERC-6 panic/溢出 PO 清单与合取纪律 → 11.8

#### 2.17.6.1 事实核对（Cargo release profile）

- 据实核对：`crates/core/Cargo.toml` **无 `[profile.release]`**，根 `Cargo.toml` **无任何 `[profile.*]`** → release/deploy 构建沿用 Cargo 默认 **`overflow-checks = false`（关闭）**。
- **结论**：部署态下 unchecked 整数运算**回绕不 panic**（可能得错值），故 **PO 清单为硬需求**（no-panic + no-wrap 都要单列），而非仅 no-panic。**默认假设·待确认（C6 强度）**：按此实况定 PO 强度为「no-panic ∧ no-wrap 双列」。
- （附加建议·默认假设待确认）：可显式在根 `Cargo.toml` 增 `[profile.release] overflow-checks = true` 作额外防线；但其只把 wrap 变 panic，仍**需要 no-panic PO**，故 PO 清单纪律无论如何都要。

#### 2.17.6.2 `proofs/po.json` schema

- 每个**可能 panic / unchecked 算术**函数单列 Proof Obligation：
  ```json
  {
    "schema_version": "1",
    "pos": [
      { "id": "PO-decide_code", "function": "core::gate::decide_code", "kind": ["no_panic"], "evidence": ["K01"], "status": "proved", "note": "无算术，no-wrap 平凡" },
      { "id": "PO-chain-append-seq", "function": "evidence::chain::append", "kind": ["no_wrap","no_panic"], "evidence": [], "status": "conditional", "note": "len as u32 + 1 加法；实际不可达 u32::MAX 但形式需 PO" },
      { "id": "PO-anchor-idx", "function": "evidence::chain::verify_against_anchor", "kind": ["no_panic"], "evidence": [], "status": "gapped", "note": "(anchor.len as usize)-1 下溢；anchor.len==0 需防御" },
      { "id": "PO-redact-slice", "function": "core::redact::*", "kind": ["no_panic"], "evidence": [], "status": "gapped", "note": "切片 n-4 / [..6] 边界" }
    ]
  }
  ```
- `kind ∈ {no_panic, no_wrap}`；`status ∈ {proved, conditional, gapped}`；`gapped` 须在 `gaps.json` 有对应（R-PERC-4 联动）。

#### 2.17.6.3 合取纪律（if-it-returns 定理须 ∧ PO）

- **纪律**：任何**条件性结论**（「若函数正常返回，则性质 P 成立」）**必须与对应 PO（「函数必正常返回 / 不回绕」）合取**，才可宣称 P 无条件成立。
- **落地**：`promises.tsv`/receipt 中，凡依赖某 PO 的声明，其 `statement` 或 `assumed` 栏须显式引用 PO id；PO 未 `proved` 时该声明标 `conditional`（不得标无条件 `PROVED`）。
- **验收（R-PERC-6 a）**：PO 清单覆盖全部潜在 panic / unchecked 算术点；任一 PO 无证据 → 依赖结论降级 `conditional`；构造溢出/panic 输入 → 对应 PO 红或结论被标条件性。

#### 2.17.6.4 PO 覆盖范围（据实初版清单）

- **判定内核** `decide_code`/`decide_with_cap_code`：**无算术，no-wrap 平凡**；no-panic 由 K01/K09 total proof 覆盖 → `proved`。
- **证据链** `evidence::chain`：`len() as u32 + 1`（加法）、`(anchor.len as usize) - 1`（减法下溢）→ 需 no-wrap/no-panic PO。
- **core::redact / core::cmdguard**：字符串切片索引（`&chars[start..i]`、`digits[n-4..]`、`cur[14..]`）→ 需 no-panic PO；若属规则层不进 Kani，可标 `gapped` 挂属性测试兜底（诚实标 gapped-not-proved）。
- PO 脚本 `scripts/po_check.py`（零依赖）校验「清单覆盖 + 与 gaps 一致 + 合取引用齐」。

### 2.17.7 R-PERC-7 逐函数变更检测（可选 · 默认暂缓）→ 12.5 补强

- **默认假设·待确认（C7 暂缓）**：现 `source_hash`（整份聚合）**已保证「变了就重证、绝不误用旧证明」**（保守正确）。逐函数精化仅**省重证成本**，增维护面，**默认暂缓**，视重证耗时再决定。
- **设计思路（若启用）**：`scripts/changed_fns.py` 记录每个函数 `{name, signature_hash, body_hash, callees}` 到 `proofs/fn_fingerprint.json`；改版后逐函数比对：
  - **未变函数** → 其旧证明可复用（跳过重跑）；
  - **入口类型/契约变更** → 依赖证明标「需重建」；
  - **fail-closed**：无法确定「未变」即按「已变」处理（保守重录）。
- **诚实口径**：此项**非正确性必需**；`source_hash` 全量校验始终作为最终兜底；逐函数仅作增量优化，不改变 N8 的 stale 判定基线。
- **验收（R-PERC-7 a，若启用）**：改无关函数→其证明可复用、相关函数重验；改入口类型→依赖证明标「需重建」；无法判定→保守重录。

### 2.17.8 R-PERC-8 跨端 ABI/错误码共享 fixture（回指 · 不预设多语言 ABI）→ 20.2

- 三态/错误码/封签规范字节的**共享 fixture 须由 Rust 判定核心单一源导出**，供 CLI/MCP/Web(WASM)/HTTP/SDK 逐字节对账；前端仅消费/渲染，**不自生成**。
- **默认假设·待确认（C8 不做多语言）**：本设计**不为 SDK 预生成多语言 fixture 链**（拒绝 X-PERC-3 的 TS 生成源；不预设 ABI 多语言导出），仅内部三端对账用 Rust 单源 fixture，回指 **20.2** 的 e2e 逐字节 + golden + `storage_parity`。此项**无新增门禁义务**（已由现有 `three-way-e2e`/`golden` 覆盖）。

### 2.17.9 与既有门禁 / 产物的集成（fail-closed）

`scripts/proof_honesty.sh` 聚合流水线**新增/插入**下列步（严格 fail-closed，任一失败 exit≠0）：

| 步 | 命令 | 校验 | 失败语义 |
|---|---|---|---|
| a | `python3 scripts/expected_check.py` | R-PERC-2：期望表 ↔ 实测；`UNVERIFIED>0` 或 INTRACTABLE 未登 gap → 红 | exit≠0 |
| b | `python3 scripts/kani_reach.py --check` | R-PERC-3：无覆盖且无兜底 → GAP 红 | exit≠0 |
| c | `python3 scripts/po_check.py` | R-PERC-6：PO 覆盖 + 合取引用 + 与 gaps 一致 | exit≠0 |
| d | `python3 scripts/proof_roadmap.py --check` | R-PERC-1：ROADMAP 陈旧（手改/台账变）→ 红 | exit≠0 |
| e | `python3 scripts/gaps_check.py` | R-PERC-4：gaps.json 四要素 + gapped 承诺非 PROVED | exit≠0 |

- **`proof-manifest.json` 扩展（向后兼容）**：在原 `{version, claims, allowed_axioms, allowed_trusted_extensions}` 上增 `kani.expected[]`（与期望表同源）、`gaps_ref: "proofs/gaps.json"`、`po_ref: "proofs/po.json"`、`roadmap_ref: "proofs/roadmap.json"`（**引用式**，不内嵌，单处维护）。
- **`gates.toml`**：不新增独立 gate，统一由既有 `proof`（`cmd=bash scripts/proof_honesty.sh`, `stage=ci`, `required=true`, `slow=true`）覆盖——**新增步即自动纳入 CI required**（守 E10 单一事实源）。
- **`scripts/proof_receipt.py`**：`build()` 增 `gaps[]`/`po_summary`（读 gaps.json/po.json）；不改绑定哈希语义。
- **`--selftest` 扩展**：新增 a–e 步各配至少一个变异体（如伪造 harness 期望、构造无覆盖无兜底、伪造 PO 缺证据、手改 ROADMAP、伪造 gapped 承诺标 PROVED），**必须令门禁红**（防门禁摆设）。

### 2.17.10 待拍板取舍的推荐默认（默认假设 · 待最终确认）

> 用户本轮要求「按推荐默认写入并标注待确认」，未逐条拍板。以下 6 项以**推荐默认**写入设计并落地；任一项改判仅影响对应小节。

| # | 拍板点（spec §5.14.5） | 推荐默认 | 理由 | 影响面 |
|---|---|---|---|---|
| 1 | C5 function contracts 迁移粒度 | **仅内核两函数 `decide_code`/`decide_with_cap_code` 先契约化**，其余保留 plain，逐步收敛 | 风险最小、复用收益最大；不一次性全改 | §2.17.5、R-PERC-5 |
| 2 | C6 overflow-checks 强度 | **依据 `Cargo.toml` 实况（无 `[profile.release]`→默认关闭）定 PO 强度为 no-panic ∧ no-wrap 双列** | 实况优先；关闭下 wrap 不 panic，必须单列 no-wrap | §2.17.6、R-PERC-6 |
| 3 | C2 可达性/覆盖工具形态 | **零依赖自写 python（`kani_reach.py`），不引 cargo-llvm-cov** | 守红线①断网 build、不增构建面 | §2.17.3、R-PERC-3 |
| 4 | C3 gap 登记归属 | **独立 `proofs/gaps.json`（与 simplifications 分栏）** | 想证证不了 vs 主动简化，语义清晰 | §2.17.4、R-PERC-4 |
| 5 | C7 逐函数变更检测 | **默认暂缓**（`source_hash` 全量已保证正确性），仅留设计思路 | 非正确性必需、仅成本优化、增维护面 | §2.17.7、R-PERC-7 |
| 6 | C8 fixture 多语言导出 | **不预设多语言 ABI**；仅内部三端 Rust 单源 fixture | 避免过度设计；前端纯壳，拒绝 TS 生成链 | §2.17.8、R-PERC-8 |

> **默认假设 · 待最终确认**：以上 6 项均为推荐值，最终以用户确认或评审为准；对应小节已就地标注「默认假设·待确认」。

### 2.17.11 文件级改动清单与 tasks 映射

**文件级改动清单（均限 文档 / 门禁脚本 / 证据期产物 / `gates.toml`，不碰 `core`/`evidence` 运行时依赖）**：

| 文件 | 改动要点 | 关联 |
|---|---|---|
| `proofs/ROADMAP.md`（新） | 机读块（按层/领域/阶段 已证/总数/待证 + 证据类型计数）+ 诚实边界块；由 `--write` 生成 | R-PERC-1 / 12.9 |
| `scripts/proof_roadmap.py`（新） | `--write`/`--check`（陈旧即红）；读 promises/ledger/kani_results/gaps/expected | R-PERC-1 |
| `proofs/EXPECTED_KANI.md` + `proofs/expected_kani.json`（新） | 每 harness 期望 verdict 机读块 + 机读伴生 | R-PERC-2 / 11.6 |
| `scripts/expected_check.py`（新） | 期望↔实测比对；`UNVERIFIED`/INTRACTABLE→gap 门禁 | R-PERC-2 |
| `scripts/kani_reach.py`（新） | 零依赖可达性/覆盖统计 + gap map（`KANI_COVERAGE.md`/`reachability.json`） | R-PERC-3 / 11.7 |
| `proofs/gaps.json`（新） | gapped-not-proved 机读登记（id/area/reason/impact/owner/status/fallback/linked_promise） | R-PERC-4 / 12.10 |
| `scripts/gaps_check.py`（新） | gaps 四要素 + gapped 承诺非 PROVED + fallback 指向真实证据 | R-PERC-4 |
| `crates/core/tests/proofs_gate.rs`（扩） | 内核两函数 `#[kani::requires/ensures]` + `contract_check_*` + plain proof 改 `stub_verified` | R-PERC-5 / 11.5 |
| `crates/core/kani-list.json`（扩） | 登记 `contract_check_*` harness；与 `kani.expected[]` 同源 | R-PERC-2/5 |
| `proofs/po.json`（新）+ `scripts/po_check.py`（新） | PO 清单（no_panic/no_wrap）+ 合取纪律校验 | R-PERC-6 / 11.8 |
| `scripts/proof_honesty.sh`（扩） | 聚合增 a–e 五步（expected/reach/po/gaps/roadmap）+ selftest 变异体 | R-PERC-1~4/6 |
| `proof-manifest.json`（扩） | 增 `kani.expected[]`/`gaps_ref`/`po_ref`/`roadmap_ref`（引用式） | 全 |
| `scripts/proof_receipt.py`（扩） | `build()` 增 `gaps[]`/`po_summary`；不改绑定哈希 | R-PERC-4 |
| `gates.toml` | 不新增 gate，`proof` 门自动覆盖新步（E10 单一事实源） | 19.8 |
| `docs/FORMAL_GUARANTEES.md` / §3（扩） | 增「证明进度/Expected/可达性/gap/PO」小节，与四层证据对齐 | 20.3 |

**tasks 映射（建议新增 + 补充；不改既有编号语义）**：

| 任务 | 类型 | 本设计小节 | 需求 | 验收要点 |
|---|---|---|---|---|
| **11.5 Kani function contracts（内核两函数）** | 新增 | §2.17.5 | R-PERC-5 | `contract_check_decide_code`/`_with_cap_code` 证成；plain proof 用 `stub_verified`；篡改实现→契约红；scope=bounded_model |
| **11.6 Expected Kani 表 + UNVERIFIED 非通过** | 新增 | §2.17.2 | R-PERC-2 | 每 harness 有期望；超时/无结论→UNVERIFIED 红；INTRACTABLE→必在 gaps |
| **11.7 可达性/覆盖 + gap map（零依赖）** | 新增 | §2.17.3 | R-PERC-3 | 每个 proof 有覆盖结论；无覆盖无兜底→GAP 红；不引 cargo-llvm-cov |
| **11.8 panic/溢出 PO 清单 + 合取纪律** | 新增 | §2.17.6 | R-PERC-6 | PO 覆盖潜在 panic/unchecked 算术；无证据→结论 conditional；`po.json` 机读 |
| **12.9 证明进度路线图（ROADMAP 机读）** | 新增 | §2.17.1 | R-PERC-1 | 计数==台账；`--write`/`--check`；手改/过期→红 |
| **12.10 gaps 机读登记（gapped-not-proved）** | 新增 | §2.17.4 | R-PERC-4 | `gaps.json` 四要素；gapped 承诺非 PROVED；与 simplifications 分栏 |
| 12.5（补强·可选）逐函数变更检测 | 补强 | §2.17.7 | R-PERC-7 | 默认暂缓；启用时 changed_fns 比对 + fail-closed 保守重录 |
| 20.3（补强）honesty 矩阵增列 | 补强 | §2.17.1/2/3/4/6 | R-PERC-1~6 | 增进度/Expected/可达性/gap/PO 节；无「gap 冒充已证」表述 |

### 2.17.12 文档-实现漂移校对说明（据实核对，避免设计落空）

> 本节据实核对现有仓库，列出 spec §5.14 描述与本设计落地所依赖的**既有事实偏差**；本设计**以实际仓库为准**，不建立在漂移声明之上。

1. **`kani/` 目录与 `parse_harness` 不存在**：`tasks.md` 11.1 标 `[x]`（`kani/parse_harness.rs`），但实际**无 `kani/` 目录、无 `parse_harness`、`kani-list.json` 未登记**（`rg proof_parse|parse_harness` 全空）；design §2.1.3 目录树也画了 `kani/ [P3]`。→ 本设计以 `kani-list.json`（真实 12 条 `proofs_gate.rs` harness）为唯一事实源，**不依赖 11.1 的虚勾产物**；11.1 的真实性应另核。
2. **`proof_check.py` 无 `--write-chain`**：12.7 `[x]` 声称有 `--write-chain`，实际 `proof_check.py` 仅 `--write-readme`/`--selftest`；`PROOF_CHAIN.md` 机读块存在但非该命令生成。→ 本设计 §2.17.1 引入**独立的 `proof_roadmap.py --write/--check`**，不依赖并不存在的 `--write-chain`（补 `--write-chain` 可作 12.7 补强，不在本节展开）。
3. **层数漂移 L0–L5 vs L0–L6**：`PROOF_CHAIN.md`/`proof-receipt.json` 实际 **6 层（L0–L5）**，§2.16.1 设计图 **7 层（L0–L6）**。→ ROADMAP「按层」以**实际层号（L0–L5）**为准，不硬编码层数，避免二次漂移。
4. **`proof-manifest.json` 结构简化**：实际 `{version, note, claims(字符串说明), allowed_axioms:[], allowed_trusted_extensions:[]}`，与 §2.16.3.2 设计 `{schema_version, claims{id→{lean[],kani[],parity}}, lean{}, kani{}, tools{}, offline_archives[]}` **不同**（缺 tools/offline_archives/结构化 claims）。→ 本设计 §2.17.9 以**增字段引用**（`expected_ref`/`gaps_ref`/`po_ref`/`roadmap_ref`）方式扩展，不强推重构既有 manifest，避免漂移扩大。
5. **`simplifications[]` 语义错位**：`proof_receipt.py::SIMPLIFICATIONS` 与 `docs/FORMAL_GUARANTEES.md` S1–S7 现为 **Solana/svm-antt 风**（PDA/SPL/rent/CPI），与 factseal 合规闸门业务不完全贴合。→ 本设计新增**独立 `gaps.json`（贴合真实 intractable 点）**承接，`simplifications` 保持不动；建议后续（非本节）按 factseal 真实简化重写，标为待办。
6. **`proof_honesty.sh` 非严格 `set -euo pipefail`**（实际 `set -u` + 手动 `fail=1` 累加）：§2.16.3 描述的严格模式未落地。→ §2.17.9 新步沿用现有 `fail=1` 累加模式即等价 fail-closed（不强制改 `set -e`，避免与既有 `continue`/命令返回码语义冲突）。
7. **`decide_code` 无算术**：C6 关切「unchecked 算术」在**内核不成立**（仅比较 `amount_cents > cap_cents`、`amount_cents < 0`）；真实 unchecked 算术/切片在 `evidence::chain`（`len as u32 + 1`、`anchor.len - 1`）/`core::redact`/`core::cmdguard`。→ PO 清单 §2.17.6.4 **据实定位**，不虚构内核溢出风险。

### 2.17.13 六条红线一致性核对

| 红线 | 是否触碰 | 说明 |
|---|---|---|
| ①核心零依赖 / 断网可 build | **不破** | 全部落在 `proofs/`+`scripts/`+`gates.toml`+文档；`core`/`evidence` 依赖仍为空；不引 cargo-llvm-cov/Aristotle/AnTT/Rattle/fuzz 框架（X-PERC-1/2/3）；Kani 属现有工具 |
| ②三端同判定同封签 | **不破** | 只声明/核对「证了什么」，不改 `core::decide`/`canonical_op`/`evidence`；R-PERC-8 fixture 由 Rust 单源导出反而强化同源 |
| ③封签唯一权威 / 零 panic | **不破且增强** | R-PERC-5 内核契约 + R-PERC-6 PO 清单与合取纪律**强化**零 panic/无 wrap；脚本非生产代码 |
| ④前端纯壳 | **不破** | 不涉前端；R-PERC-8 前端只消费 fixture、不自生成 |
| ⑤执行前钩子强制 + fail-closed | **不破且增强** | `UNVERIFIED`=非通过、`GAP`/PO 缺证据/ROADMAP 陈旧/期望不符 → 门禁 exit≠0，无「默认放行」路径 |
| ⑥诚实边界 | **本组核心强化** | 进度不虚增、`UNVERIFIED`/`INTRACTABLE`/`gapped-not-proved` 显式、PO 合取防「条件当无条件」、量化范围不夸大，使「证了什么/证不了什么/假设了什么」可机器核对 |

> **本节诚实边界**：进度路线图、Expected 表、可达性覆盖、gap 登记、function contracts、PO 清单均为**强化诚实边界与防假绿**的工程/证据机制；它们**不扩大**形式化保证范围（L2 仍有界、L5 仍样例级），**不证明规则本身合法**，也**不改变**判定与封签语义。对外仍严格遵守：「证明通过」≠「合规无疑」。**`UNVERIFIED` 绝不冒充 `PASS`；`gapped` 绝不冒充 `PROVED`。**

---

# 三、诚实标注：形式化保证 / 规则启发式 / 不覆盖

> 这是全项目可信度的根（承接 spec §4）。一个验证器若不讲清「凭什么信它」，绿灯比没查更危险。以下清单对 P0–P5 全量适用。

## 3.1 形式化保证（Lean/Kani 覆盖、可机器复核）

| 保证 | 覆盖范围 | 工具 | 阶段 |
|---|---|---|---|
| 判定内核 total（任意输入不 panic）、结论必属三态 | `decide_code` | Kani | P0 |
| 退款金额 > 上限必拦（与 cap 具体值无关） | `decide_code` | Kani | P0 |
| 实现忠实于独立规格（穷举对账一致） | 已纳入事实域的全部组合 | Lean + `rule_parity` | P0 |
| 规格自身性质（确定性/互斥/边界/放行即合规） | `GateSpec` 规则集合 | Lean 定理 | P0 |
| 封签可复算（SHA-256 标准向量） | `evidence::seal` | 单测 + 标准向量 | P0 |
| 三态合并「含 Block 必 Block」、解析不 panic | `merge_verdicts`/解析器 | Kani | P3 扩展 |
| 更多工程规则「实现-规格一致」 | 危险命令核心分支、防绕过解码判定 | Lean + 对账 | P3 扩展 |

## 3.2 规则 / 启发式（确定但未经形式化证明）

危险命令规则库、`guard-flow` 数据流规则、敏感路径清单、操作类型白名单内容、阈值数字本身、防绕过解码规则、PII 识别规则、跨会话追踪规则——**均为工程规则/启发式**，P3 起把其中稳定语义逐步纳入 Lean，但「规则是否覆盖现实全部情况」**不因此变成数学完备**。对外**不得**称其为「形式化证明过的」。

## 3.3 明确不覆盖（由人负责）

规则是否符合现实业务/法律；工具链（rustc/lean/kani/CBMC）自身 bug；OS/FFI；「AI 工具是否真遵守钩子」「session 是否被正确绑定」等部署假设；P0 封签（不含签名）不证明签发者身份。

## 3.4 能力 honesty 矩阵（按阶段）

| 能力 | 性质 | 是否 offline 存档可复核 | 备注 |
|---|---|---|---|
| 三态判定 / 金额 / PII 导出 / 未知转复核 | `[形式化保证]` | 是（Lean 表 + Kani 报告） | P0 |
| Kani proof | `[形式化保证]` | 未装机时离线存档 | P0/P3 |
| CLI/MCP/Web 三端一致 | `[形式化保证]`（同源 canonical） | 是（e2e 比对） | P0 |
| guard-cmd / guard-file / guard-flow / 防绕过 | `[规则/启发式]` | 单测/golden | P0/P4 |
| 审计链 / 证据签名 | `[形式化保证]`（链可复算）+ 签名（可验真） | 是 | P0/P4 |
| 策略版本/发布/回滚 / 鉴权多租户 / 存储 | 工程保证（非形式化） | 单测/演练 | P1 |
| 存储后端（`Storage` trait：PG 主用 / SQLite 回退） | 工程保证（非形式化）；链语义仍由 `evidence` 纯函数校验 | 契约测试/双后端对账 | P1 |
| WorkflowGuard 逐步判定 + 整体收据 | 每步复用内核 `[形式化保证]`；聚合/编排为工程保证 | 单测 + 锚点校验 | P1/P2；不证整条业务合法 |
| 真实客户端拦截 | 部署假设 | 录像/日志 | P2 |
| 部署可靠性 / fail-closed 演练 | 工程保证 | 演练报告 | P5 |

**红线表述**：不得把「证明通过」表述为「合规无疑」；不得把工程规则说成「形式化证明过的」；每个能力、每条收据必须能回答「证明/假设/不覆盖」（P3 起由机器可读 `ProofReceipt` 保证）。

---

# 四、设计要点摘要（面向评审）

1. **一句话**：挂在 AI 工具执行前钩子上、动手前先过一道形式化证明过的合规策略的闸门——违规当场红拦、合规绿放、SHA-256/Ed25519 全程可复核留痕；核心是把「事后补救」提前成「事中拦截」。
2. **结构演进**：P0 三端共用一份零依赖 Rust 核心；P1–P5 **内核不动、外挂生长**——新增服务层（store/auth/server/observe/install/sdk），判定核心仍零第三方依赖、仍纯函数、仍多 target，由 `just check-arch` 机器守住边界。
3. **双层证明各司其职**：Lean 证「规格性质 + 实现与独立规格穷举对账一致」；Kani 证「不可信输入解析 + 数值 + 三态合并不 panic/不溢出」。P3 把证明 CI 化、产出机器可读 receipt 进 evidence，**都不证规则本身合法**。
4. **不可绕过**：三重卡口——宿主 `PreToolUse` 钩子强制 + 一次性 allow ticket（无 ticket 下游 fail-closed）+ 绕过检测留痕；P2 在真实 Claude/Cursor/码道 上联调验收，非模拟。
5. **可运营闭环**：鉴权多租户 + 持久化审计（**Postgres 主用 / SQLite 测试离线回退：`Storage` trait 双实现 + `sqlx migrations` + 连接池 + 启动 fail-closed**）+ 策略在线编辑/版本/proof_ref 门禁/原子回滚 + 配置中心 + 结构化可观测。
6. **安全加固**：危险命令规则数据化、跨会话行为追踪、PII 脱敏、防绕过解码、前端 SRI/CSP、Ed25519 证据签名、边界加固——全部诚实标注为「规则/启发式」，能 fail-closed 的绝不放行。
7. **可部署可靠**：容器化 + 部署脚本/文档 + 健康探针 + 限流超时 + P99 基准进 CI + 故障演练证明「零放行泄漏」。
8. **诚实边界**：形式化只保证「规则定好后，实现忠实、执行无漏、代码健壮」，**不证明规则符合现实业务/法律**；「证明通过」≠「合规无疑」，此为贯穿全文档的不可妥协红线。
9. **前端纯壳（本次修订新增）**：Web 前端只做 DOM 与调用，判定/canonical/封签/审计链/策略/guard/收据 JSON **全部在 Rust、编成 WASM**；CLI/MCP/Web 由同一份 Rust 核心多 target 编译保证同源一致，前端不另起算法；现状 `web/index.html` 的 JS 业务逻辑列为 P0 迁移待办（见 2.11）。
10. **工作流级闸门（v3 新增）**：WorkflowGuard 把现有单步闸门按**调用方给定顺序**串起——每步三态判定 + 整链留痕 + 整体收据（三栏 + 聚合封签 + 锚点）；**绝不自做编排调度**（顺序/重试/并行/补偿外归 Agent/CI）；判定与封签复用内核，零退步（见 §2.13）。
11. **外部工程实践增量（§5.12 采纳项，v4 新增）**：在服务端增强中补**熔断**（打开即 fail-closed）、**存储语句级超时**（与请求级构成双层）、**统一错误处理 + 优雅关闭**（错误绝不映射为 allow）、**PID 启停端口兜底**，并根治「门禁配了不生效」——以**单一门禁事实源 `gates.toml`** 驱动本地钩子与 CI `--all-files` 同源、钩子安装可验证；全部不破零依赖红线（见 §2.15）。

## 附录 Z：架构决策（可伪造 / 截断 / 完整性 / 客户端绕过）

1. **证据签名（Ed25519）**：P4 在**服务层**引入 `ed25519` 对 receipt/证据包签名（HMAC 可选，密钥走环境）。核心 `core/evidence` 保持零依赖，仅产出 hash+链。
2. **审计链锚定**：P4（可提前）在**核心**实现纯 hash 锚定——`AuditEntry`/`receipt` 增加 `chain_len`+`head_seal`；`verify(anchor)` 校验"链包含锚点 head 且长度≥锚定值"，防删尾。不引依赖。
3. **WASM 完整性**：P4/P5 **构建**脚本 `wasm-pack build` 后计算 sha256 → `web/integrity.json`；前端 `init` 前 fetch 比对，不符 fail-closed（校验属准入，不是业务算法）。生产层补 CSP/SRI。
4. **服务端权威判定**：P1 鉴权 + P2 HTTP/OpenAPI **服务端**做权威判定；CLI/MCP/Web 客户端仅发起；MCP 钩子在**宿主**执行前拦截。前端只展示（与"前端纯壳"一致）。
5. **持久化存储选型（v3）**：生产主用 **PostgreSQL（`sqlx-postgres` 异步连接池）**，SQLite 仅测试/离线/单机回退；统一 `Storage` trait 双实现，`sqlx migrations` 只前向；依赖只进服务层，核心零依赖不变。**默认 fail-closed：无 `DATABASE_URL` 即拒绝服务，仅显式 env 开关才回退**（见 §2.12）。
6. **WorkflowGuard 边界**：只做「按序逐步判 + 整链留痕 + 整体收据」的服务层外壳，不编排、不执行、不重排；聚合封签/锚点复用 `evidence::chain::Anchor`，判定复用 `core::gate`（见 §2.13）。

> 红线：以上均**不破核心零依赖**；需要依赖/密钥的放服务层，需要自动化的放构建/部署。

## 附录 Y：鉴权与治理的来源复用（simple-zanzibar / qintopia-agent-os）

1. **P1 鉴权/多租户**：**直接依赖 `simple-zanzibar`（Rust, crates.io 0.2.1）** 做 ReBAC——租户/角色/资源关系用 `check / lookup_resources / lookup_subjects / expand`，在**服务层**薄封装，不自研关系授权。核心 `core/evidence` 零依赖不变。
2. **P2/P4 治理**：参考 `qintopia-agent-os` 的 **agent profile(allowed skills / forbidden actions)**、**registry(yaml 索引)**、**MCP adapters**、**workflow**、**deploy(smoke/rollback)** 结构（TS 不搬，借结构与治理思想）；其 agent 的"允许技能/禁止动作"与 factseal 闸门策略同构，可互相映射。
3. **协作**：其 branch+Conventional Commits+PR+Release Please 已与 `CONTRIBUTING.md` 一致，后续可选接 `release-please` 自动 changelog。
