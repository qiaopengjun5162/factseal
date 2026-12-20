# ops-change-safety

> 作者 / Author: **Paxon Qiao** · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · 仓库 / Repo: [factseal](https://github.com/qiaopengjun5162/factseal)

为「会改变运行状态」的运维动作建立 **fail-closed 安全链**：部署 manifest 单一事实源 → preflight 多闸 → DRY 彩排（生产零变更证据）→ 执行 → 读回校验 → 只读 monitor/canary；并以 **certify-strict** 把「产物 sha256 ↔ 构建来源 provenance ↔ 证明收据」三方绑定。

## 何时使用
- 数据库迁移 / 服务升级 / 发布 / 回滚 前，想要硬性准入而不是口头确认。
- 要求“reviewed commit + 产物摘要 + 证明收据”三方一致才允许发布。
- 想在动生产前先 DRY 彩排并留下“生产零变更”证据。
- 想用只读 monitor/canary 做 permissionless 巡检。

## 组成
| 环节 | 产物/脚本 | 作用 |
|---|---|---|
| manifest | `deploy/manifest.json` | 单一事实源：commit/artifact/sha256/storage/addr/health/backup/rollback |
| preflight | `scripts/preflight.sh <op>` | 六闸 fail-closed 准入（migrate\|upgrade\|release\|rollback） |
| DRY | `scripts/dry_run.sh <op>` | 零变更彩排 + 报告 |
| certify | `scripts/provenance.py verify` / `release.sh --certify-strict` | 产物↔来源↔收据 三方绑定 |
| monitor | `scripts/monitor.sh <base>` | 只读 GET 健康/就绪/告警 |
| canary | `scripts/canary.sh <base>` | 只读看 readyz + alerts |

## fail-closed 原则
- 任一门禁失败或“无法判定”→ 中止，绝不默认放行。
- `manifest.commit != HEAD`（未评审）→ 拒绝部署。
- certify 不匹配 / 无收据 → 拒绝发布（debug 可显式标注放行）。
- 动作后读回不符 → 立即回滚。
- 对 manifest/preflight/certify/CI 设 CODEOWNERS；隔离 Runner 执行。

## 资源
- `references/playbook.md`（样例与脚本骨架）

## 许可
见 `LICENSE.txt`。
