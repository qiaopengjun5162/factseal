# 协作与分支/发布规范（factseal）

> 目标：**main 永远可发布**，开发在短命分支上，门禁全绿才合，合完打 tag 发布。**不建长期 develop 分支**（单人/小团队里它是负担：两条合并流、易漂移、易冲突）。

## 1. 分支模型（trunk-based 轻量）
- `main`：稳定、随时可发布、随时可打 tag。
- `feat/<area>-<desc>`：新功能（如 `feat/p1-store-audit`）。
- `fix/<area>-<desc>`、`docs/<area>`、`refactor/<area>`、`test/<area>`。
- **每个任务一个短命分支**；完成即 PR 合并、删除分支。
- 不建 `develop`：单人/小团队用"feature→PR→main"即可。**只有当出现"多人多版本并行维护"时才考虑 `develop`+`release/*`**。

## 2. 工作流
1. 开工前同步：`git fetch origin && git checkout main && git pull`。
2. 建分支：`git checkout -b feat/<area>-<desc>`。
3. 小步提交（Conventional Commits）：`feat|fix|docs|refactor|test|chore(scope): ...`；提交信息注明**复用/移植来源**（见 `docs/DEV_PRINCIPLES.md`）。
4. 推送并提 PR：`git push -u origin <branch>` → `gh pr create`。PR 描述写清：做什么、**影响的 TCB 面**（内核/封签/规格/门禁）、复用来源、验收方式。
5. 合并前必须本地全绿：`just check`（含 evidence 门禁：tests/golden/lean-parity/three-way-e2e/guard-e2e/web-test/pure-shell）。
6. 合并：squash merge 回 `main`，删分支。
7. 发布：main 上 `git tag -a vX.Y.Z` + `git push origin vX.Y.Z` + `gh release create`。

## 3. 多人协作 / 防冲突
- **各自 `feat/*` 分支 + PR**，不要多人共用一个 `dev` 分支（会互相踩）。
- 小 PR、短分支、勤 `rebase main`；同一大文件/同一 crate 改动前，先在 PR/频道说一声。
- 按 **crate/目录** 划分归属，减少同文件冲突（本仓库天然按 `crates/*` 分）。
- 看对方进度：`gh pr list`、`git log origin/main --oneline`、`gh pr view <n>`。
- 第二人加入后：加 `CODEOWNERS`（按 `crates/core`、`lean/`、`crates/evidence` 等指定评审人），TCB 面（内核/封签/Lean/Kani/gates）必须有评审。

## 4. 当前 GitHub 限制（诚实）
- 私有**免费**仓库**不支持 branch protection**（需 GitHub Pro 或转 public）。
- 因此 main 的"禁直推/必须 PR/CI 必须绿"目前**靠约定 + 本地/CI 门禁兜底**，不是服务器强制。
- 解决选项：① 黑客松/展示需要 → 把仓库转 **public**（同时可启 branch protection）；② 升级 Pro；③ 接受"约定 + evidence 门禁"作为门。

## 5. 红线
- 合并前 `evidence` 门禁必须全绿；TCB 面（判定内核/封签/Lean 规格/Kani/门禁脚本）改动需显式人工确认。
- 核心 crate 零依赖、三端一致、封签唯一权威、前端纯壳、生产代码零 panic/unwrap（见 DEV_PRINCIPLES）。

## 6. 提交前格式化（shared-hooks）

格式化配置不在本仓各写一份：`hk.pkl` 引用共享仓
[qiaopengjun5162/shared-hooks](https://github.com/qiaopengjun5162/shared-hooks)
的 tag（当前 v0.1.0），只格式化本次提交的暂存文件，未暂存改动原样保留。
首次克隆：`mise install`（hk 版本见 `mise.toml`）+ `just install-hooks`。
本仓用原生 `.githooks`（core.hooksPath），pre-commit 先跑 `hk run pre-commit`
再跑 gates；不要再 `hk install`，会被 hooksPath 遮蔽。CI required checks 不撤：
云端 API 推送不跑本地钩子。

## 8. 反馈渠道与处理流程

- **主渠道**：GitHub Issues（`bug` / `feature` / `question` 三类模板；见 `.github/ISSUE_TEMPLATE/`）。
- **邮件**：`mailto` 占位（地址 TBD；暂以 Issues 为准）。
- **应用内**：Web 首页「复制诊断信息」——本地生成、**不含敏感数据**、不上传（见 `docs/PRIVACY.md`）。

处理流程：受理 → 分类（bug/feature/question）→ 回复或转「经验库 / FAQ / 已知限制」→ 关闭并记录结论。
**不承诺硬 SLA**，仅公开上述流程。提交前请脱敏（勿贴密钥/凭据/PII）。

归属规则：技术排障 → `docs/TROUBLESHOOTING.md`；理解/流程/隐私 → `docs/FAQ.md`；工程取舍/踩坑 → `docs/EXPERIENCE.md`。
