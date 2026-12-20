# 工程经验索引（自动生成）

> 由 `factseal-xtask experience-index --write` 生成，**请勿手工修改**；改条目后重跑本命令。
> 条目总数：30；分类数：6。
> 新增条目：`.codeartsdoer/experience-reuse/experiences/<category>/<date>-<slug>.md`，frontmatter 参考 `.template.md`。

## 分类统计

| 分类 | 条目数 |
|---|---|
| agent-ops | 3 |
| architecture | 4 |
| build-env | 8 |
| coding-pattern | 6 |
| testing | 2 |
| workflow | 7 |

## agent-ops

- [Agent 编辑工具非幂等（追加/截断/回退）时的可靠整文件重写与校验策略](../.codeartsdoer/experience-reuse/experiences/agent-ops/2026-12-19-agent-file-rewrite-append-truncate-rollback.md)｜关键词：edit 工具追加、write 工具截断、duplicate key、unclosed delimiter｜severity：high｜tier：S
- [多会话/多 Agent 并行改同一仓库：先查 git、按 worktree/分支隔离，警惕未提交改动被他人 git add -A 卷入提交](../.codeartsdoer/experience-reuse/experiences/agent-ops/2026-12-20-parallel-agent-sessions-repo-conflict.md)｜关键词：多会话并行、多 Agent 同一仓库、tasks.md 勾选被覆盖、git add -A 卷入未提交文件｜severity：high｜tier：S
- [用 skill-creator 产出 skill 的三个必踩坑：description 的 YAML 块标量、文件末尾换行、__pycache__ 入库](../.codeartsdoer/experience-reuse/experiences/agent-ops/2026-12-20-skill-authoring-quick-validate-pitfalls.md)｜关键词：skill-creator、quick_validate、SKILL.md frontmatter、description 块标量｜severity：low｜tier：A

## architecture

- [形式化验证分层选型：先分清「验实现 / 验规格 / 验现实」三层，再决定用测试、Kani 还是 Lean](../.codeartsdoer/experience-reuse/experiences/architecture/2026-12-19-formal-verification-layer-capability-boundary.md)｜关键词：Kani、Lean4、有界模型检查、独立规格｜severity：high｜tier：S
- [「事中拦截」型安全闸门的设计原则：确定性三态判定、拦截优先、fail-closed、执行前钩子强制（不问即拒）](../.codeartsdoer/experience-reuse/experiences/architecture/2026-12-19-pre-execution-gate-fail-closed-design.md)｜关键词：pre-execution gate、allow/block/review、拦截优先、fail-closed｜severity：high｜tier：A
- [存储抽象从同步契约演进到异步契约：同一 Arc<dyn Storage> 容纳同步(rusqlite spawn_blocking)与异步(sqlx)后端](../.codeartsdoer/experience-reuse/experiences/architecture/2026-12-20-storage-trait-sync-to-async-migration.md)｜关键词：Storage trait、async_trait、对象安全、Arc dyn Storage｜severity：medium｜tier：A
- [工作流级合规闸门应「逐步判定 + 整链留痕 + 整体收据」，而非自建编排调度器](../.codeartsdoer/experience-reuse/experiences/architecture/2026-12-20-workflow-level-gate-not-orchestrator.md)｜关键词：WorkflowGuard、多步工作流、编排器 orchestrator、逐步判定｜severity：medium｜tier：A

## build-env

- [国内受限网络 / 离线环境搭建 Rust 形式化验证工具链：镜像装 cargo 工具、代理下 CBMC、Kani 沙箱 target 换可写目录](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-19-offline-rust-verification-toolchain-setup.md)｜关键词：rsproxy、sparse index、kani-verifier、cargo kani setup｜severity：high｜tier：S
- [锁定 Rust 工具链精确版本会触发 rustup 下载，破坏离线可构建——改锁已安装的 stable](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-19-rust-toolchain-pin-vs-offline-build.md)｜关键词：rust-toolchain.toml、channel、rustup toolchain list、syncing channel updates｜severity：medium｜tier：A
- [Rust 工作区硬化：forbid(unsafe_code) 的两个坑——#[no_mangle] FFI 边界与 lints 不可与 workspace 混用](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-19-rust-workspace-lints-forbid-unsafe.md)｜关键词：workspace.lints.rust、forbid unsafe_code、no_mangle、cannot override workspace.lints｜severity：high｜tier：A
- [命令行 screencapture 录制期间没有可视指示、也没有中间文件：用 pgrep 查状态、pkill -INT 优雅停止（禁用 -9）](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-20-cli-screen-recording-status-and-graceful-stop.md)｜关键词：screencapture 后台录制、录制状态查询、pgrep -fl screencapture、pkill -INT｜severity：medium｜tier：A
- [macOS 用 screencapture 命令行录制开发过程：先短测确认非黑屏，再后台录制、ffprobe 校验](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-20-macos-cli-screen-recording-screencapture.md)｜关键词：screencapture -v、命令行录屏、后台录制、Cmd+Shift+5｜severity：medium｜tier：A
- [macOS 隐私保护(TCC)阻止读取 App 容器/微信临时目录文件：readFile、pdftotext、cp 全报 Operation not permitted 的处理](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-20-macos-tcc-app-container-file-access.md)｜关键词：Operation not permitted、macOS TCC、WeChat 临时目录、Library Containers｜severity：medium｜tier：A
- [同时依赖 sqlx(postgres) 与 rusqlite 时 libsqlite3-sys 的 links="sqlite3" 版本冲突——sqlx meta crate 的可选 sqlite 后端仍参与解析](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-20-sqlx-rusqlite-libsqlite3-links-conflict.md)｜关键词：sqlx、rusqlite、libsqlite3-sys、links = "sqlite3｜severity：medium｜tier：A
- [无 python-docx / pandoc 时用 Python 标准库 zipfile 手写 WordprocessingML 零依赖离线生成 .docx，并用系统工具回读校验](../.codeartsdoer/experience-reuse/experiences/build-env/2026-12-20-zero-dep-offline-docx-generation.md)｜关键词：python-docx 缺失、pandoc 缺失、zipfile、WordprocessingML｜severity：medium｜tier：A

## coding-pattern

- [一份判定核心多 target（CLI/MCP/Web-WASM）跨端一致：canonical 字节序唯一权威 + 版本化封签 + e2e 三端断言](../.codeartsdoer/experience-reuse/experiences/coding-pattern/2026-12-19-single-core-multi-target-canonical-seal.md)｜关键词：canonical encode、SEAL_ALGO 版本号、verify 未知版本报错、一份核心多 target｜severity：high｜tier：S｜提交：ad7707c、bfffa36｜文件：crates/core/src/gate.rs、crates/web-wasm/src/lib.rs、web/index.html
- [检测/校验逻辑自身的假阴性陷阱：子串匹配、类型不匹配、静默兜底、非常量时间比较](../.codeartsdoer/experience-reuse/experiences/coding-pattern/2026-12-20-detection-logic-fail-open-pitfalls.md)｜关键词：子串匹配假阴性、exact token match、HashSet 成员判定、类型不匹配比较｜severity：high｜tier：S
- [手写字节级解析器把 UTF-8 逐字节 `as char` 破坏多字节字符——累积字节后 `String::from_utf8`](../.codeartsdoer/experience-reuse/experiences/coding-pattern/2026-12-20-handwritten-parser-utf8-byte-as-char.md)｜关键词：u8 as char、b as char、UTF-8 多字节、Latin-1 误解码｜severity：medium｜tier：A
- [追加式哈希审计链多租户化：每租户独立 seq + (tenant,seq) 复合主键，避免全局 seq 触发 verify 的 SeqGap](../.codeartsdoer/experience-reuse/experiences/coding-pattern/2026-12-20-hash-chain-multitenant-per-tenant-seq.md)｜关键词：追加式哈希链、审计链、多租户、每租户独立 seq｜severity：high｜tier：S
- [服务/CLI 不可信输入与信任边界的系统性安全硬化清单（DoS/注入/转义/身份冒充）](../.codeartsdoer/experience-reuse/experiences/coding-pattern/2026-12-20-untrusted-input-trust-boundary-hardening.md)｜关键词：不可信输入、JSON 解析深度上限、无界读取、CRLF 头注入｜severity：high｜tier：S
- [WASM 导出的 i64 参数在 JS 侧必须传 BigInt，否则抛 TypeError "Cannot convert ... to a BigInt"](../.codeartsdoer/experience-reuse/experiences/coding-pattern/2026-12-20-wasm-i64-export-js-bigint.md)｜关键词：wasm i64、BigInt、Cannot convert to a BigInt、wasm-bindgen｜severity：medium｜tier：A

## testing

- [Golden 基准的录制/比对两段式：环境变量开关重录，避免手改基线导致漂移](../.codeartsdoer/experience-reuse/experiences/testing/2026-12-19-golden-record-check-two-phase.md)｜关键词：golden 测试、录制比对两段式、环境变量开关、基线漂移｜severity：medium｜tier：A
- [快照/黄金基线的「录制模式」必须加防绕过守卫：CI 环境拒绝录制，避免掩盖漂移](../.codeartsdoer/experience-reuse/experiences/testing/2026-12-20-golden-record-ci-anti-bypass-guard.md)｜关键词：golden 录制模式、FACTSEAL_GOLDEN_RECORD、CI 环境拒绝录制、漂移被掩盖｜severity：medium｜tier：A

## workflow

- [从无关大型开源项目借鉴：抽方法论、按目标项目红线逐条过滤，而不是移植功能](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-19-adopting-practices-from-unrelated-oss.md)｜关键词：吸收借鉴移植、无关开源项目、工程方法论、目标项目红线｜severity：medium｜tier：A
- ["AI + 行业"命题的产品定义收敛法：AI 必须是执行主体、小切口一句话自检、拒绝反复抛选项矩阵](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-20-ai-product-definition-converge-small-cut.md)｜关键词：AI 是主角还是被审对象、小切口、谁-流程-风险点-拦截点一句话、换壳不换场景等于换皮｜severity：high｜tier：A
- [拆解超大函数的安全重构法：以「前后输出逐字对拍 + golden 红线」为正确性判据](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-20-behavior-preserving-refactor-output-diff.md)｜关键词：超长函数拆解、行为逐字不变、前后输出 diff、golden 零退步｜severity：medium｜tier：S
- [CI 门禁「红了还能合并 / CI 永远红 / pre-commit 形同虚设」的四类根因诊断与修复](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-20-ci-gate-why-red-still-merges.md)｜关键词：required_status_checks、enforce_admins、分支保护、CI 一直红｜severity：high｜tier：S
- [外部媒体/文章/仓库知识摄入：先查重再动手，退出码即决策，最后必须落「采纳/部分采纳/拒绝」判决](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-20-external-media-knowledge-intake-check-first.md)｜关键词：先查重再下载、vkh check 退出码、intake 档位、ASR 转写｜severity：medium｜tier：A
- [进度百分比必须有单一事实源并自动计算：手写估算与「任务清单滞后」都会让数字失真](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-20-progress-metric-single-source-of-truth.md)｜关键词：进度看板、完成度、单一事实源、自动统计｜severity：medium｜tier：A
- [形式化验证的「证明门禁工程化」：反注水、反假绿、无洞/无未登记公理、gaps 机读与变异体自测](../.codeartsdoer/experience-reuse/experiences/workflow/2026-12-20-proof-gate-anti-slop-fake-green.md)｜关键词：proof ledger、反注水、反假绿、sorry/admit｜severity：high｜tier：S

---

## 常见报错 → 经验（反查）

| 报错/现象 | 经验条目 |
|---|---|
| `sqlx` 与 `libsqlite3-sys` links 冲突 | build-env/2026-12-20-sqlx-rusqlite-libsqlite3-links-conflict |
| WASM i64 / BigInt 传参错误 | 检索关键词「WASM」「i64」「BigInt」 |
| 门禁/验收 fail-open（红却通过） | workflow/2026-12-20-ci-gate-why-red-still-merges |
| 并行会话互相覆盖 / git add -A 卷入 | agent-ops/2026-12-20-parallel-agent-sessions-repo-conflict |
| 进度口径不一致（tasks 100% ≠ 可发布） | workflow/2026-12-20-progress-metric-single-source-of-truth |

> 使用：按关键词在本文搜索，或直接 `Grep` experiences 目录；条目正文含问题/根因/方案/验证。

## 维护

- 新增/修改条目后运行 `just experience-index`（= `factseal-xtask experience-index --write`）重生成。
- CI/本地可用 `factseal-xtask experience-index --check` 检查索引是否陈旧（不一致即失败）。
- 条目正文须含四要素：问题现象 / 根因 / 解决方案 / 验证方式；可选 `related_commits`、`related_files`、`verification`。

## 条目模板（frontmatter 摘要）

```yaml
title: 一句话标题
category: <目录名>
nature: pitfall|pattern|decision
created_at: YYYY-MM-DDTHH:MM:SS
tags: [标签1, 标签2]
keywords: [关键词1, 关键词2]
severity: low|medium|high
tier: S|A|B
```

> 正文四段：`Scenario` / `Key Signals` / `Essence` / `Approach`（含验证）。
