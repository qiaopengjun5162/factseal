# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)；版本号尽量语义化。

## [0.5.0](https://github.com/qiaopengjun5162/factseal/compare/v0.4.0...v0.5.0) (2026-12-30)


### Features

* A1 PostgreSQL 后端 + 熔断/部署 + 单一门禁 + percolator 证明工程化 ([#45](https://github.com/qiaopengjun5162/factseal/issues/45)) ([0e6c711](https://github.com/qiaopengjun5162/factseal/commit/0e6c711f18d8d3bc8d217aada4702e2fc257708e))
* **dashboard:** 发布看板风险状态一致性（RiskStatus + 分组渲染 + 不变量告警） ([#79](https://github.com/qiaopengjun5162/factseal/issues/79)) ([05f9004](https://github.com/qiaopengjun5162/factseal/commit/05f90045875df9192e97d06520d85078090c76f2))
* **dashboard:** 补全看板风险分组渲染+动态标题+不一致告警 + web.test(5.4) + 勾选 tasks ([#80](https://github.com/qiaopengjun5162/factseal/issues/80)) ([2203f9b](https://github.com/qiaopengjun5162/factseal/commit/2203f9bc3a5a401db77e0f8e8fc1cf25ce1324c5))
* **evidence:** 完整性与信任分开报——快照过期降级 ([#89](https://github.com/qiaopengjun5162/factseal/issues/89)) ([beeea51](https://github.com/qiaopengjun5162/factseal/commit/beeea518ae4636d8dd7c2cd0a03ea80bbc2740c3))
* **evidence:** 来源谱系独立性——同祖先只计一票 ([#83](https://github.com/qiaopengjun5162/factseal/issues/83)) ([8230e8a](https://github.com/qiaopengjun5162/factseal/commit/8230e8a695f0cfe514e1547aff01b5f857288585))
* **evidence:** 溯源审计——悬空引用/编号缺口拦截，无来源隔离 Unverified ([#88](https://github.com/qiaopengjun5162/factseal/issues/88)) ([7916585](https://github.com/qiaopengjun5162/factseal/commit/79165856e4388462ad40a771fc9fdd75e2cbe582))
* **evidence:** 溯源状态三级——未签名声明不得冒充凭证 ([#87](https://github.com/qiaopengjun5162/factseal/issues/87)) ([d04349a](https://github.com/qiaopengjun5162/factseal/commit/d04349a0e9fc66c9396a1d0b895dcb2134a77ed3))
* **evidence:** 离线逐字引用审计（mekiki 分工移植） ([#93](https://github.com/qiaopengjun5162/factseal/issues/93)) ([bf21414](https://github.com/qiaopengjun5162/factseal/commit/bf21414bd767dbadde35267a199ec4701ecd0651))
* **evidence:** 结论复现包校验 ([#91](https://github.com/qiaopengjun5162/factseal/issues/91)) ([7a13544](https://github.com/qiaopengjun5162/factseal/commit/7a13544721208a52b2652c18651ad8768cc5735d))
* **evidence:** 结论来源绑定——查不到留空 ([#86](https://github.com/qiaopengjun5162/factseal/issues/86)) ([d05da81](https://github.com/qiaopengjun5162/factseal/commit/d05da812ff19ed8941e7e63b0cc29e3864d6d5fc))
* **factseal:** 证明核查四态回执——无结论不算拒也不给可信等级 ([#90](https://github.com/qiaopengjun5162/factseal/issues/90)) ([b1b417c](https://github.com/qiaopengjun5162/factseal/commit/b1b417c36bd9fc1ba27c4ce0deff4057cf605075))
* **kani:** 移植 percolator 的 Kani 工程化（runner + 清单/文档 + 诚实边界） ([#38](https://github.com/qiaopengjun5162/factseal/issues/38)) ([7c54e96](https://github.com/qiaopengjun5162/factseal/commit/7c54e9696a7bff5f415b92b0d60fc3457f425476))
* **p1:** 审计按租户隔离（/audit 只返回该 x-tenant 记录）+ install 测试稳定化 ([#32](https://github.com/qiaopengjun5162/factseal/issues/32)) ([37e7c1e](https://github.com/qiaopengjun5162/factseal/commit/37e7c1e06006a958ec457343705b40bcf4a84ece))
* **p1:** 审计租户物理隔离——SQLite audit 真列 tenant + 按列查询 ([#34](https://github.com/qiaopengjun5162/factseal/issues/34)) ([ac71ef6](https://github.com/qiaopengjun5162/factseal/commit/ac71ef6a767baff45b1ef984c96cf1afaff911df))
* **p1:** 服务层骨架(auth/store/server/observe/install/sdk) + check-arch 架构门禁 ([#1](https://github.com/qiaopengjun5162/factseal/issues/1)) ([c4651bf](https://github.com/qiaopengjun5162/factseal/commit/c4651bfe69c16251b45bd2e2a5f888eb518e5b64))
* **p1:** 端到端安全落地——服务端 /decide 接鉴权(ReBAC) + 策略生效(/policy) ([#27](https://github.com/qiaopengjun5162/factseal/issues/27)) ([402fbf0](https://github.com/qiaopengjun5162/factseal/commit/402fbf0c0b3bd890e88b01299a8b3a1799a17aa8))
* **p1:** 策略发布强制 proof_ref 门禁（无证明引用拒绝发布） ([#33](https://github.com/qiaopengjun5162/factseal/issues/33)) ([153533b](https://github.com/qiaopengjun5162/factseal/commit/153533bb50fd25edd647e2dd60f1fb1b015b6b2f))
* **p1:** 策略持久化+版本+回滚（SQLite policy 表，重启不丢） ([#30](https://github.com/qiaopengjun5162/factseal/issues/30)) ([82d2d4d](https://github.com/qiaopengjun5162/factseal/commit/82d2d4da074a621cc77d68b3f975cbe71b6ec8c6))
* **p1:** 鉴权(ReBAC via simple-zanzibar) + 持久化审计存储(SQLite via rusqlite) ([#4](https://github.com/qiaopengjun5162/factseal/issues/4)) ([c6fd769](https://github.com/qiaopengjun5162/factseal/commit/c6fd769b2bd716fd745b824128536cc40014b6ee))
* **p2:** axum HTTP 服务端（服务端权威判定 /decide /audit /health） ([#6](https://github.com/qiaopengjun5162/factseal/issues/6)) ([ab29e87](https://github.com/qiaopengjun5162/factseal/commit/ab29e8721640a345ab1141f7e3b05f97b69ea022))
* **p2:** 一键安装（写 MCP 配置 + 备份 + 合并） ([#8](https://github.com/qiaopengjun5162/factseal/issues/8)) ([d46c795](https://github.com/qiaopengjun5162/factseal/commit/d46c795095b69f0467266dda90fccd3faad34c45))
* **p2:** 前端服务端模式（调 /decide /audit /policy，鉴权+策略+落库闭环） ([#29](https://github.com/qiaopengjun5162/factseal/issues/29)) ([ea9e614](https://github.com/qiaopengjun5162/factseal/commit/ea9e6147daba30eaef3ab119c7c760fb9780bca9))
* **p2:** 服务端加 CORS（前端可跨端口调 /decide /audit /policy，dev permissive） ([#28](https://github.com/qiaopengjun5162/factseal/issues/28)) ([9dc2a27](https://github.com/qiaopengjun5162/factseal/commit/9dc2a27beecaf079a37e3fda4df3f9beba4ff300))
* **p4:** Ed25519 证据签名（服务层，防伪造） ([#7](https://github.com/qiaopengjun5162/factseal/issues/7)) ([21b151b](https://github.com/qiaopengjun5162/factseal/commit/21b151b694069fb3ca309643b5b7bca70026be5a))
* **p4:** PII 脱敏（身份证/手机号/邮箱），审计落库前擦除 ([#14](https://github.com/qiaopengjun5162/factseal/issues/14)) ([d412378](https://github.com/qiaopengjun5162/factseal/commit/d4123781225d018730f0e8c9b9263ae96b73b887))
* **p4:** WASM 完整性产物(web/integrity.json) + 修 service unused import ([#12](https://github.com/qiaopengjun5162/factseal/issues/12)) ([cafddfe](https://github.com/qiaopengjun5162/factseal/commit/cafddfe04390f99ad57f2ab29235edb7c8a89a9d))
* **p4:** 命令防绕过（base64/xxd/uudecode 解码执行、eval 动态） ([#9](https://github.com/qiaopengjun5162/factseal/issues/9)) ([3c70f41](https://github.com/qiaopengjun5162/factseal/commit/3c70f41207e4417c0d4d92fba460a56143f6d057))
* **p4:** 审计链锚定（防删尾）——Anchor + verify_against_anchor ([#5](https://github.com/qiaopengjun5162/factseal/issues/5)) ([9081131](https://github.com/qiaopengjun5162/factseal/commit/90811318eea020bc75d2f70f93706a61e37d3db7))
* **p4:** 跨会话行为追踪 SessionFlow（服务层状态化） ([#23](https://github.com/qiaopengjun5162/factseal/issues/23)) ([3f3ac29](https://github.com/qiaopengjun5162/factseal/commit/3f3ac294d9e3f8f35b278d0adaed2c0e0019496d))
* **p5:** 容器化 + 服务端二进制 factseal-server + 部署文档（冒烟通过） ([#11](https://github.com/qiaopengjun5162/factseal/issues/11)) ([ca9a976](https://github.com/qiaopengjun5162/factseal/commit/ca9a976482cadcc707d62ccab2ce51575e9e52b9))
* **security:** gitleaks + cargo-deny + CI fmt ([#39](https://github.com/qiaopengjun5162/factseal/issues/39)) ([0207693](https://github.com/qiaopengjun5162/factseal/commit/02076932fb01a7a3a3c9e747f0202d504274930e))
* **service:** factseal-admin CLI（install / sign / verify） ([#16](https://github.com/qiaopengjun5162/factseal/issues/16)) ([2786a4b](https://github.com/qiaopengjun5162/factseal/commit/2786a4b7c0db50fb02fb8675d3f2cf39eadcaa24))
* **tooling:** 自动进度看板（tasks.md 勾选 -&gt; progress.json -&gt; 动态页，just progress） ([#43](https://github.com/qiaopengjun5162/factseal/issues/43)) ([6026a19](https://github.com/qiaopengjun5162/factseal/commit/6026a1923116bf1e922814ff2d9d520ad3ed3041))
* **web:** 一键演示自动播放（放行-&gt;拦截-&gt;数据外泄-&gt;文件保护） ([#20](https://github.com/qiaopengjun5162/factseal/issues/20)) ([af5c3b0](https://github.com/qiaopengjun5162/factseal/commit/af5c3b0d5d6d2f99f568dcde316fcbf23b2446db))
* **web:** 加「凭什么可信」证据面板（Lean对账/Kani证明/evidence门禁/三端同源） ([#26](https://github.com/qiaopengjun5162/factseal/issues/26)) ([2fd7d99](https://github.com/qiaopengjun5162/factseal/commit/2fd7d99d54cc1d32375d9330c0e7e64e11a2c3b9))
* **web:** 加守卫台（命令/数据流/文件实时 WASM 判定），演示更全 ([#18](https://github.com/qiaopengjun5162/factseal/issues/18)) ([cb118f1](https://github.com/qiaopengjun5162/factseal/commit/cb118f18f3af95734afa18fb6fd701e1852c2513))
* **web:** 加策略台（policy.toml -&gt; WASM policy_parse 解析展示） ([#19](https://github.com/qiaopengjun5162/factseal/issues/19)) ([8b2500f](https://github.com/qiaopengjun5162/factseal/commit/8b2500f54a47d78464f30e3c449b7dd2a0f5ca26))
* **web:** 叙事化首屏（AI 想干什么 → 一拦一放 → 一张可复核发票） ([#25](https://github.com/qiaopengjun5162/factseal/issues/25)) ([4408a03](https://github.com/qiaopengjun5162/factseal/commit/4408a03b6f20a64dd91db4742fedd2942f03117e))
* **web:** 看板接入权威评估明细与风险，反映真实未就绪原因 ([#53](https://github.com/qiaopengjun5162/factseal/issues/53)) ([b455542](https://github.com/qiaopengjun5162/factseal/commit/b455542086a861ad14c9f76638a1b7ba950d7ad8))
* **web:** 策略页支持服务端版本列表 + 一键回滚 ([#31](https://github.com/qiaopengjun5162/factseal/issues/31)) ([d942974](https://github.com/qiaopengjun5162/factseal/commit/d94297429411a23d82697166993e59e12c06d05a))
* **web:** 重做前端为 Linear Aesthetic（深色玻璃/细线/微光/Bento 布局），演示级视觉 ([#15](https://github.com/qiaopengjun5162/factseal/issues/15)) ([d6ea0bd](https://github.com/qiaopengjun5162/factseal/commit/d6ea0bdb5fcf5cdaea1a782b8c1f1d9279527770))
* **workflow:** WorkflowGuard HTTP 端点 /workflow/check（鉴权+逐步落库+整体收据） ([#41](https://github.com/qiaopengjun5162/factseal/issues/41)) ([ab465a8](https://github.com/qiaopengjun5162/factseal/commit/ab465a8374142f1c9b6d25d9540caea111d4d838))
* **workflow:** WorkflowGuard 核心（多步逐步判定+聚合+逐步审计链+整体收据） ([#40](https://github.com/qiaopengjun5162/factseal/issues/40)) ([eb00c73](https://github.com/qiaopengjun5162/factseal/commit/eb00c7354ada38b65f336e0ca9d7f321ce4789dc))
* **xtask:** 业务 P0/P1 风险登记与注入样例（勾选 5.4） ([#64](https://github.com/qiaopengjun5162/factseal/issues/64)) ([34502ce](https://github.com/qiaopengjun5162/factseal/commit/34502ce2b0c55d89d45184ba80676923a6c03d74))
* **xtask:** 外部材料读取与判定（勾选 4.3） ([#57](https://github.com/qiaopengjun5162/factseal/issues/57)) ([01a3b3d](https://github.com/qiaopengjun5162/factseal/commit/01a3b3de8b24864746be49f994df17e7e468c2b9))
* **xtask:** 快照密钥扫描 fail-closed（勾选 8.3） ([#59](https://github.com/qiaopengjun5162/factseal/issues/59)) ([a95034d](https://github.com/qiaopengjun5162/factseal/commit/a95034dfa53203596c0d263d1637864eaf5ee768))
* **xtask:** 真实 CI/分支保护核验并修复多 run 误取（勾选 4.1/4.2） ([#62](https://github.com/qiaopengjun5162/factseal/issues/62)) ([fd2d507](https://github.com/qiaopengjun5162/factseal/commit/fd2d50725c6441491491c945d0ec48a22624b3a1))
* **xtask:** 运行期证据读取与判定（勾选 4.4） ([#58](https://github.com/qiaopengjun5162/factseal/issues/58)) ([57e8c5e](https://github.com/qiaopengjun5162/factseal/commit/57e8c5e12a13326f1fdbafd7f71d2e9202d621fa))
* 鉴真·合规闸门完整交付（P0–P5 + 参赛文档与真实截图） ([#46](https://github.com/qiaopengjun5162/factseal/issues/46)) ([c937fe8](https://github.com/qiaopengjun5162/factseal/commit/c937fe81116c6497eb2ae84d1e3a6ccf2fb910e5))


### Bug Fixes

* **ci:** wasm 产物入库 + cargo fmt 规范化 + just install-hooks ([#37](https://github.com/qiaopengjun5162/factseal/issues/37)) ([2af8e15](https://github.com/qiaopengjun5162/factseal/commit/2af8e15c296c07a8bfc2f8b8fd723881a11012f8))
* **gates:** 工具链 1.101 三条既存红——fmt/proof/provenance + 失败 annotation ([#82](https://github.com/qiaopengjun5162/factseal/issues/82)) ([3e6298e](https://github.com/qiaopengjun5162/factseal/commit/3e6298efd441aba992189073842a301ee5b00815))
* **security:** gates 拒绝危险命令模式（fail-closed）+ CODEOWNERS 保护门禁文件 ([#77](https://github.com/qiaopengjun5162/factseal/issues/77)) ([57d1a27](https://github.com/qiaopengjun5162/factseal/commit/57d1a273b16ac670b8815f38f0cbf943ad3e01fd))
* **storage:** SQLite store i64→u32 改 fail-closed 转换（修 3 个 Medium 类型截断） ([#78](https://github.com/qiaopengjun5162/factseal/issues/78)) ([59585e8](https://github.com/qiaopengjun5162/factseal/commit/59585e8945112e9789b2ea8213bf89ab87901f71))
* **web:** 修复发票区中文乱码，引导与默认提示白话化，提升可用性 ([#74](https://github.com/qiaopengjun5162/factseal/issues/74)) ([24c745f](https://github.com/qiaopengjun5162/factseal/commit/24c745f1e4b9075857b1a0bb901a654a93aadfca))
* **xtask:** worktree_dirty 按状态字符解析，修复 trim 导致首行误判 ([#70](https://github.com/qiaopengjun5162/factseal/issues/70)) ([21f8846](https://github.com/qiaopengjun5162/factseal/commit/21f88468e2c9b0d5420cf431a1df1ab6860ad6dc))
* **xtask:** worktree_dirty 排除评估生成物与未跟踪资料目录 ([#69](https://github.com/qiaopengjun5162/factseal/issues/69)) ([421f83a](https://github.com/qiaopengjun5162/factseal/commit/421f83a748c9e67c1a1225d828d76a9fdff8092c))

## [Unreleased]
### Product experience
- 完成 P1/P2 Web 体验闭环：示例策略与 WASM 判定同源、经验索引关联代码/提交、反馈与隐私口径、`www` legacy 收敛、纯壳/CSP/SRI 门禁、reduced-motion、键盘/窄屏/双语引导。
- 新增独立 `scripts/ux_accept.sh` 与 `just ux-accept`；该验收脚本不加入 `gates.toml` 必过门禁。

验收记录模板见 [`docs/UX_ACCEPTANCE.md`](docs/UX_ACCEPTANCE.md)。

### Added
- 生产交付文档补齐：LICENSE、CHANGELOG、QUICKSTART、TROUBLESHOOTING、PERFORMANCE、API、OPERATIONS、MILESTONES。
- Capability 细粒度授权（主体×对象×读/建议/改 + 金额上限；交集防提权；P28/T18）。
- 工程工具全 Rust（scripts/*.py 归零）；`xtask` 新增 proof-check/md2docx/axiom-scan/kani-harnesses。
- 容器端到端实测（nginx TLS、SQLite/PG、探针免凭据、身份头剥离）与并发达标数据。
- 依赖治理：拆 `sqlx-core+sqlx-postgres`、`rusqlite 0.44`，`cargo audit` 0 项。

### Changed
- Lean 规格补负金额语义：新增全称定理 `negative_amount_reviews`（P6），其余 allow/block 定理加「非负金额」前提；
  parity 扩域到 **80 组**（含负金额），对账与 `rule_parity` 全过。
- README 证明台账、docx 与提交说明同步 80 组。
- CI 起 PostgreSQL service 并强制 `storage-parity`；本地无 PG 时 skip 明确标注「未验证，不计通过」（消除假绿）。

## [0.1.0] - 2026-12-20
### Added
- P0–P5 完整能力：判定 `decide`/`receipt[--json]`/`guard-cmd|flow|file`/`decide-policy`/`seal`/`verify`/`demo`；MCP 5 工具与 `integrate`；Web 三屏（策略/拦截/审计，Rust→WASM 纯壳）；服务端（axum + SQLite/PG + ReBAC 鉴权 + Ed25519 证据签名）；工作流 `WorkflowGuard`。
- 三端一致（CLI/MCP/Web-WASM）同判定同封签；审计链 + 封签 + 可复核收据。
- 三层验证网：单元/黄金/差分测试；Kani 有界证明；Lean 独立规格 + 50 组穷举对账；`proof-honesty` 反注水门禁。
- 部署与运维：Dockerfile、docker-compose（server/sqlite/可选 PG/nginx）、init/start/stop/upgrade/rollback 脚本、健康检查 `/healthz` `/readyz` `/metrics`。
- 等保 2.0 预评估报告 + 通信加密(TLS)/限流/身份头剥离整改 + 管理制度模板。

### Security
- 多轮安全加固：前端 XSS 转义 + SRI、`forbid(unsafe_code)` 全覆盖、常量时间比较、MCP `\uXXXX` 解析与 README isError fail-closed、`policytighten` 方向修正、`decide-policy` 非法金额拒绝、签名种子改环境变量、脚本 fail-open 修复、gates 指纹锁全字段、PRAGMA 白名单、sqlite `u32::try_from`、依赖 `ed25519-dalek 2→3`（修 curve25519 CVE）。
- 依赖：登记 libsqlite3 CVE 治理路径（`docs/SECURITY_DEPENDENCIES.md`）。

### Fixed
- 修复 `bench_http.sh`/`acceptance.sh` 鉴权模式与端点（`/healthz`）不一致，避免"假绿/假基准"。
- `docs/openapi.yaml` 端点与实现对齐（`/healthz`）。
