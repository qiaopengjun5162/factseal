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

## 退出码

| 退出码 | 含义 |
|---:|---|
| `0` | 评估完成且状态为 `released` |
| `1` | 评估完成，但存在未就绪、unknown、stale 或 fail 项 |
| `2` | 参数错误或输出路径不在仓库内 |
| 其他非零 | 快照序列化、目录创建或原子写入失败 |

评估完成但返回 `1` 是 fail-closed 行为，不表示命令执行失败。快照中的 `status` 是发布阶段权威字段；任务清单百分比和发布清单百分比只描述进度，不能单独推导 `released`。

## 当前已知限制

本地命令不会伪造以下外部证据：GitHub required checks/分支保护、部署方 HIDS/WAF/强口令/集中日志签字、授权范围内第三方等保复测。缺少这些证据时快照会列出 `unknown` 和 P0 风险。`evidence.json`、`deploy/manifest.local.json`、`proofs/provenance.json` 的提交绑定不一致会标记为 `stale`。
