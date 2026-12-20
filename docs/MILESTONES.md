# 里程碑与进度（Milestones & Progress）

> 进度以 `tasks.md` 勾选为**唯一事实源**；本页汇总阶段/证据/性能，随发布更新。仪表页：`web/progress.html`（读 `web/progress.json`）。

## 一、总体进度（2026-12-20）
- 任务清单：`done 162 / total 165`（其中 3 个 `[ ]` 为文档里的格式示例，**非真实任务**）→ 实质 **100%**。
- CI：`gates` 22 门（含 build/test/clippy/fmt/golden/guard-e2e/three-way/web-test/pure-shell/check-arch/storage-parity/proof-honesty/kani/lean-build/provenance/registry/promise-strength/blast-radius/manifest…）**全绿**。
- 证明：27 条承诺 / 57 条证据（Kani 20 / Lean 11 / parity 1 / test 17 / gate 8）；17 条 Lean 定理；`proof_honesty fail=0`。

## 二、阶段里程碑（git 主分支，线性）
| PR | 内容 |
|---|---|
| #37 | wasm 产物入库 + fmt 规范化 + hooks |
| #38 | Kani 工程化（runner + 清单/文档 + 诚实边界） |
| #39 | gitleaks + cargo-deny + CI fmt |
| #40–#41 | WorkflowGuard 核心 + `/workflow/check` 端点 |
| #42 | Storage 抽象（去每请求 open 连接） |
| #43 | 自动进度看板（tasks→progress.json→页面） |
| #44 | tasks 校正（消除滞后） |
| #45 | A1 PostgreSQL + 熔断/部署 + 单一门禁 + 证明工程化 |
| #46 | P0–P5 完整交付 + 参赛文档/截图 |
| #47 | 多轮安全加固 + 最终安全报告 |
| #48 | 等保 2.0 预评估 + TLS/限流整改 + 管理制度 |

## 三、性能（实测，详见 `docs/PERFORMANCE.md`）
- HTTP `/decide`：**p50 1.62ms / p99 2.09ms**（本地回环，100 次，真实 200）。
- CLI `decide`：~5.43ms/次（含进程启动）。
- 并发吞吐/QPS、百万级审计链查询：**待补（未测）**。

## 四、剩余 Roadmap（诚实，未完成就说未完成）
| 项 | 类型 | 说明 |
|---|---|---|
| libsqlite3 CVE 治理 | 依赖 | 弃 sqlx metapackage→sqlx-core/postgres + 升 rusqlite；需 PG 环境验证 |
| 并发/吞吐压测 | 性能 | 加 `bench_load.sh`（wrk/hey/k6），补 PERF 数据 |
| Capability 细粒度授权 | 功能 | 演进 policy/鉴权（对象+动作+约束交集） |
| HIDS/WAF/集中日志 | 部署方 | 主机/网络层，非应用 |
| Lean 负金额规格同步 | 证明工程 | 规格对齐 fail-closed（Review）+ 扩 parity 域 |
| workflow run_id 绑定 steps 指纹 | 架构 | 防同租户缓存复用绕过 |

## 五、出口标准（何时算"真完成"）
- [ ] 上述 Roadmap 中「依赖治理」「并发压测」完成并实测入表；
- [ ] docker 环境 `docker compose up` + `nginx -t` + TLS 实测通过；
- [x] PostgreSQL 实例下 `pg_it` 集成测试实跑通过（3/3）+ server 端到端 `readyz backend=postgres`；
- [ ] 第三方等保测评（授权范围）复测通过。
> 未满足以上，即仍处于「可交付、有已知边界」而非「生产完全体」。
