# 治理与发布流程（GOVERNANCE）

factseal 的工程治理纪律（借鉴 qintopia-agent-os / percolator-cli 结构，不搬其工具链）。

## 组件治理

- 组件清单：`registry/components.toml`（`./target/debug/factseal-xtask registry-check` 校验：字段/路径/依赖/id 唯一 + 包契约存在）。
- 包契约：`docs/PACKAGE_CONTRACT.md`（README + manifest + 测试证据 + 生产边界 + 退役）。
- 权威边界：`docs/BLAST_RADIUS.md`（每组件「能/不能破坏什么」；`./target/debug/factseal-xtask blast-radius` 校验与 registry 一致）。
- 变更路由：`docs/CHANGE_ROUTING.md`（改 X → 需同步的文档/门禁/证据）。

## 门禁（单一事实源）

- `gates.toml` 为唯一清单；本地 pre-commit、`just check`、CI 均经 `./target/debug/factseal-xtask gates` 派生（`./target/debug/factseal-xtask gates ci`）。
- `coverage.toml` 与 `gates.toml` **一一对应**（`./target/debug/factseal-xtask coverage-check`）。
- 证明门 `scripts/proof_honesty.sh`（15 步：无 sorry/公理、证据反注水、Expected/Kani、gaps、roadmap、reach、PO、coverage、provenance、promise-strength、blast-radius）。

## 发布与部署

- **细粒度授权（Capability）**：`subject × object × action(read<suggest<modify)` + `amount_ceiling_cents`；同对象多授权按交集（最严）生效，防并集提权；credential 模式缺配置拒启（`docs/DEPLOY.md` §7.1，证据 T18/P28）。
- **reviewed-commit 部署准入**：`./target/debug/factseal-xtask deploy-manifest --reviewed` 要求 `deploy/manifest.local.json.commit == HEAD`（`scripts/preflight.sh` 六闸强制）。
- **DRY 彩排**：`scripts/dry_run.sh <op>` 生成 `out/dry-run-report.txt`（生产零变更指纹）。
- **只读监控**：`scripts/monitor.sh`、`scripts/canary.sh`（仅 GET，不写审计）。
- **受保证产物**：`./target/debug/factseal-xtask provenance`（产物↔provenance↔receipt 三方绑定）；`scripts/release.sh` 产出 sha256。

## 提交与版本

- Conventional Commits（`feat:`/`fix:`/`docs:`/`chore:`/`test:`/`refactor:`）。
- 每完成一个任务即提交并合并（在 `main` 上即视为已合并）。
- 可选：Release Please 自动 changelog（`.release-please-config.json` + `.github/workflows/release-please.yml`），仅 CI 工具，不影响 cargo 零依赖构建。

## 诚实边界

- 只证「实现忠实（对规格）、执行无漏（强制闸门）、代码健壮（无 panic/溢出）」，**不证规则本身合法**。
- trusted base：Rust 工具链、Lean4/Lake、SHA-256、sqlx/rusqlite 与 DB 引擎语义。
- Blocked/Moot/Optional 项见 `docs/PHASE_DONE.md`，绝不虚勾。

## 借 qintopia-agent-os 结构映射（不搬 agent 运行时）

- **registry**：`registry/components.toml`（等价 qintopia 的机读索引；`./target/debug/factseal-xtask registry-check` 校验）。
- **allowed / forbidden 操作类**：factseal 以策略表达 —— `Policy.allowed_ops`（允许操作）+ `Policy.cmd_extra_deny`（额外禁用），并用 `core::policytighten::can_only_tighten` 限定低信任来源只收紧（见 `crates/core/src/policy.rs`）。
- **workflow**：多步编排由 `crates/service/src/workflow.rs`（WorkflowGuard）+ `/workflow/check` 覆盖（整体结论持久化/幂等 `workflow_run`）。
- **deploy smoke / rollback**：`scripts/{preflight,rollback,monitor,canary}.sh` + `deploy/DEPLOY.md`（preflight 六闸 + DRY 彩排 + 只读监控 + 回滚）。
- **不搬**：agent profile/memory/personality、Node/TS 工具链（`§5.18 X-QOS-1/X-QOS-2` 拒绝）。

## gates.lock 与供应链防护

- `gates.toml` 的 `cmd` 变更必须显式 `./target/debug/factseal-xtask gates --freeze` 重生成 `gates.lock`（内容指纹）；运行器在跑命令前校验指纹，**PR 静默改门禁命令会被拒**。
- 生产请对 `gates.toml`/`gates.lock`/`.github/workflows/ci.yml` 设 **CODEOWNERS** 保护，并在只读、无 secrets 的隔离 Runner 跑 PR 门禁；严禁 `pull_request_target` checkout 并执行 PR 代码。
- 认证模型：当前 `service` 用 zanzibar 授权（`x-tenant/x-user` 头）+ 可选凭据（`service::credentials`）；**生产必须由可信网关鉴权后注入身份**（或接入 `Authorization`+`credentials::verify`），禁止直连伪造头。
