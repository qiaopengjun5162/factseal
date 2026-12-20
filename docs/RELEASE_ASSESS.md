# 发布就绪评估命令

`factseal-xtask release-assess` 按当前仓库证据生成一次发布就绪评估快照。它读取任务清单、发布清单、本地证据、部署 manifest 和 provenance，只读记录外部责任项，不代替 GitHub 分支保护核验、部署方签字或第三方测评。

## 用法

```bash
cargo run -p factseal-xtask -- release-assess
cargo run -p factseal-xtask -- release-assess --scope production --json web/release-assessment.json
cargo run -p factseal-xtask -- release-assess --offline
```

- `--scope` 可选值为 `local-demo`、`limited-trial`、`production`；省略时生成全阶段概览。
- `--json` 指定仓库内快照路径，默认是 `web/release-assessment.json`。
- `--offline` 不查询远端状态，并将 CI/分支保护标记为 `unknown`。
- 在线模式会通过本机 `gh` 只读查询 `origin` 对应仓库的分支保护、目标分支 Actions run 与候选 SHA 的 jobs；需要 `gh auth` 有效且具备读取权限。查询失败或候选 SHA 没有对应 run 时标记为 `unknown`。

## 退出码

| 退出码 | 含义 |
|---:|---|
| `0` | 评估完成且状态为 `released` |
| `1` | 评估完成，但存在未就绪、unknown、stale 或 fail 项 |
| `2` | 参数错误或输出路径不在仓库内 |
| 其他非零 | 快照序列化、目录创建或原子写入失败 |

评估完成但返回 `1` 是 fail-closed 行为，不表示命令执行失败。快照中的 `status` 是发布阶段权威字段；任务清单百分比和发布清单百分比只描述进度，不能单独推导 `released`。

## 当前已知限制

本地命令不会伪造以下外部证据：部署方 HIDS/WAF/强口令/集中日志签字、授权范围内第三方等保复测。缺少这些证据时快照会列出 `unknown` 和 P0 风险。GitHub 只读核验只覆盖分支保护配置及当前 HEAD 的 required jobs；候选 SHA 没有对应 CI 运行时仍为 `unknown`。`evidence.json`、`deploy/manifest.local.json`、`proofs/provenance.json` 的提交绑定不一致会标记为 `stale`。

## 本轮本地验证记录（2026-12-20）

- 阶段判定显式要求全部 P0 gate 为 `pass`；新增回归覆盖 P0 gate 为 `fail`、`unknown`、`stale` 时均阻止 production promotion。
- `cargo test -p factseal-xtask`：9 项通过；`cargo fmt --all -- --check` 与 `cargo build -p factseal-xtask` 通过。
- Offline release-assess snapshot assertions 通过：评估按预期退出码 `1`，快照状态未就绪；CI、部署方、第三方和运行期证据均为 `unknown`。这些断言不构成任何外部核验或目标环境验收证据。
- `git diff --check` 通过。

本轮未完成外部核验、浏览器验收、token scan 或材料未修改证明，也未逐项完成 Allow 泄漏、跨租户、审计链、CI 绕过、指纹错配和回滚失败等完整业务故障注入；不得将这些事项表述为已验证。

## 输入来源与兼容约定

| 输入 | 来源/责任方 | 缺失或失效处理 |
|---|---|---|
| 核心任务进度 | `.codeartsdoer/specs/compliance_gate/tasks.md`，项目方维护 | `unknown`，不按空清单计为通过 |
| 用户体验进度 | `.codeartsdoer/specs/product_experience/tasks.md`，项目方维护 | `unknown`，不按空清单计为通过 |
| 发布出口 | `docs/RELEASE_READINESS.md`，项目方与责任方维护 | 缺文件/无 checkbox 为 `unknown`；未勾项为 `fail` |
| 本地门禁证据 | `evidence.json`，项目方生成 | 缺失为 `unknown`；无效、未全绿为 `fail`；提交不符为 `stale` |
| 候选绑定 | `deploy/manifest.local.json`、`proofs/provenance.json`，项目方生成 | 缺失为 `unknown`；提交或产物摘要不一致为 `stale` |
| CI 与分支保护 | `origin` 对应 GitHub 仓库，只读 API | 离线、权限不足或候选 SHA 无 run/job 为 `unknown` |
| 部署加固签字 | 部署方提供适用环境的签字和运行记录 | 缺失为 `unknown`，评估器不代签 |
| 第三方复测 | 测评机构提供授权范围报告 | 缺失为 `unknown`，评估器不代测 |
| 本地演示复现 | `evidence.json:gates` 中 `tests`、`golden`、`three-way-e2e`、`guard-e2e`、`web-test`、`pure-shell`、`proof-honesty` | 任一缺失为 `unknown`，失败为 `fail`，不能判为本地演示可用 |
| 限范围试用闭环 | `evidence.json:gates` 中 `privacy-review`、`feedback-flow`、`failure-fallback`、`user-acceptance` | 任一缺失为 `unknown`，不能凭体验清单全勾升级试用 |

`web/progress.json` 保留旧 `tasks`、`release`、`groups`、`branch`、`commit`、`released`、`updated_at` 字段供既有看板读取。新增的 `readiness.status` 由独立评估快照产生，是看板显示的权威发布状态；旧 `released` 仅作兼容字段，不得从发布清单勾选数推导。

当前规则版本为 `release-readiness-v2`。评估器只在本地门禁证据与候选绑定均通过、且工作树干净时报告 `本地演示可用`。它不会仅凭任务清单全勾升级为限范围试用；目前缺少独立用户验收及 `privacy-review`、`feedback-flow`、`failure-fallback` 证据，因此试用阶段保持未获证明。生产发布复核与 `released` 仍需完整生产运行证据、真实 CI/分支保护核验和外部责任材料。
