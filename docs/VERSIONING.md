# 版本与兼容（Versioning）

## 1. 语义化版本（SemVer）

- 包/二进制版本：`Cargo.toml` 的 `workspace.package.version`（当前 `0.1.0`）。
- `0.y.z` 阶段：`y` 递增表示**不兼容**的公开接口/行为变更；`z` 递增表示兼容修复。
- 发布必须同时更新 `CHANGELOG.md`，并让 `origin/main` 的 CI 全绿、`docs/RELEASE_READINESS.md` 全勾。

## 2. 封签算法版本（seal algo）

- 封签串前缀即算法版本：`v1:<sha256-hex>`。
- **未知版本必须拒绝**：解析封签时遇到未识别版本返回 `Err`，**不得**静默退回 `v1`（性质 P17，有测试）。
- 引入 `v2` 时：新增解析分支 + 保持 `v1` 可验证；旧消费方遇到 `v2` 应拒绝而非猜测。
- 封签字段集合变更属于**行为不兼容**变更：需升 `y`，并同步 `crates/evidence`、`docs/PROOF_CHAIN.md`、收据说明。

## 3. 策略（policy）版本

- 策略保存返回递增版本号；激活需通过三层门禁（`draft → prove → activate`，缺 `proof_ref`/未绑定 receipt 不得 active）。
- `policy.toml` 字段增删视为**不兼容**变更；读取方对未知字段的策略应失败（fail-closed），不做宽松忽略。

## 4. HTTP API

- 版本化路径：`/v1/decide`、`/v1/audit`、`/v1/policy`…；`/decide`、`/audit` 等为兼容别名（保留，勿用于新集成）。
- 兼容承诺：同一 `v1` 下不删除端点、不更改响应字段语义；新增字段允许。
- 破坏性变更：引入 `/v2/`，旧路径至少保留一个次版本周期，并在 `CHANGELOG.md` 标注移除计划。

## 5. 存储与迁移

- 迁移脚本：`crates/service/migrations/`（按序执行，幂等）。
- 升级前必须备份（`docs/OPERATIONS.md` §3）；`upgrade.sh` 失败保持停机，不降级放行。
- SQLite/PostgreSQL 必须保持**同语义**（追加顺序、封签字节一致）；由 `storage_parity` 门禁与 `pg_it` 实测把关。
- 不提供自动回滚迁移：回滚用备份恢复（`rollback.sh`）。

## 6. 工程工具/门禁接口

- `gates.toml` 变更 `cmd` 必须显式重冻结 `gates.lock`（指纹）；静默改动会被门禁拒绝。
- `proofs/proof-receipt.json` 的 `policy_version` 为证明策略版本；改动 core/evidence/规则/manifest/工具后须重签，否则 `verify` 判 stale。
- `factseal-xtask` 子命令名保持稳定；重命名需同步脚本、文档与 `coverage.toml` 负向样本。

## 7. 兼容性红线（不承诺）

- 不承诺跨大版本的封签/收据**互验**（旧新算法可共存读取，但语义比较以同算法版本为前提）。
- 不承诺未在 `docs/PERFORMANCE.md` 标注的容量/延迟指标（未测即不承诺）。
