# 发布就绪 · 外部责任移交与送审索引（Signoff Handoff）

> 目的：把发布清单中两项「外部责任项」——**部署方加固**与**第三方等保测评**——的已有材料、责任边界、回填格式与证据刷新流程，收敛成可交接的一页索引。
> 相关：`docs/RELEASE_READINESS.md`（发布清单）｜`docs/RELEASE_ASSESS.md`（评估语义）｜`docs/DEPLOYER_HARDENING.md`（加固清单）｜`docs/DENGBAO_PRE_ASSESSMENT.md`（等保预评估）｜`docs/COMPLIANCE_DENGBAO.md`（制度/整改台账）。

## 0. 责任边界与诚实声明

- **本仓库已完成（含作者自评估）**：应用层 fail-closed、认证/授权（credential + Capability）、审计链与封签、TLS 配置样例、限流/熔断、依赖 CVE 治理、部署规格、加固自检、等保预评估与整改台账。
- **部署方负责（需真实签字）**：主机/网络/身份基础设施、WAF/IDS/EDR/HIDS、凭据与密钥托管、证书生命周期、集中日志与留存、备份容灾、时间同步、最小权限与变更流程。
- **第三方负责（需授权机构）**：等保 2.0 正式测评（含主动扫描/渗透，须在明确授权范围内进行）。
- **诚实声明**：本仓库内 `deploy/deployer-signoff.json`、`third-party/assessment.json` 为**作者自评估占位**；`docs/DENGBAO_PRE_ASSESSMENT.md` 已明确「自评估 ≠ 第三方测评结论」。评估器不代签、不代测，缺失外部证据时保持 `unknown`。

## 1. 部署方加固移交包

| 内容 | 文件 | 说明 |
|---|---|---|
| 加固清单（H1–C3，含证据列与签字表） | `docs/DEPLOYER_HARDENING.md` | 按项实施并留证据，文末签字 |
| 待回填签字单 | `deploy/deployer-signoff.json`（模板 `deployer-signoff.example.json`） | `conclusion=pass`、`scope=production`、`commit=候选SHA`、`signer`/`date` |
| 运行期实测（10 项） | `deploy/runtime-evidence.json`（模板 `runtime-evidence.example.json`） | `postgres_fail_closed`…`failure_drill` 全 `pass` |
| 部署规格/检查清单 | `deploy/deployment-spec.md`、`deploy/PRE_DEPLOY_CHECKLIST.md` | 云资源、应用配置、验收标准 |

- **验收命令**：见 `docs/DEPLOYER_HARDENING.md` §2（`proof-check` / `coverage-check` / `cargo audit` / `nginx -t` / 健康探针 / `decide` 冒烟）。
- **使评估识别**：部署方签字后，将 `deployer-signoff.json` 与 `runtime-evidence.json` 的 `commit` 改为**候选提交 SHA**（可短前缀，评估以 `head.starts_with(commit)` 匹配）。

## 2. 第三方等保送审包

| 材料 | 文件 |
|---|---|
| 等保预评估报告（控制项符合性 / 整改 / 结论） | `docs/DENGBAO_PRE_ASSESSMENT.md`（及 `.pdf`） |
| 管理制度 / 机构 / 人员 / 运维 / 应急模板 + 整改台账 | `docs/COMPLIANCE_DENGBAO.md` |
| 安全审查报告（HIGH/MEDIUM 修复） | `docs/SECURITY_REVIEW_FINAL.pdf`（及 ROUND1/2） |
| 依赖漏洞治理 | `docs/SECURITY_DEPENDENCIES.md`（`cargo audit` 0 项） |
| 性能实测基准 | `docs/PERFORMANCE.md` |
| 运行期实测 | `deploy/runtime-evidence.json` |

- **测评范围/授权**：明确授权目标、时间窗、是否含主动扫描/渗透；预评估已声明不做未授权扫描。
- **通过后回填**：`third-party/assessment.json` —— `conclusion=pass`、`scope=production`、`commit=候选SHA`、`org`/`report_id`/`date`（模板 `third-party/assessment.example.json`）。

## 3. 证据刷新与绑定 SOP（让面板如实反映当前候选）

> `released` 是「在某候选提交上即时评估」的**瞬时快照**：任何后续提交都会使其过期，须在最终候选上重跑。下列证据快照为可重复生成物。

1. **本地门禁证据**：`just evidence`（跑必过门禁 → `evidence.json` / `web/evidence.json`）。
2. **产物与 provenance 绑定**：
   ```bash
   bash scripts/release.sh release
   ./target/debug/factseal-xtask provenance write
   ./target/debug/factseal-xtask provenance bind --artifact dist/factseal
   ```
3. **回填候选 SHA**：把 `deploy/manifest.local.json`、`deploy/runtime-evidence.json`、`deploy/deployer-signoff.json`、`third-party/assessment.json` 的 `commit` 更新为**当前候选 HEAD**（`manifest` 用完整 SHA 且与 `provenance` 一致；外部证据可短前缀）。
4. **刷新看板与评估**：`just progress` → `./target/debug/factseal-xtask release-assess --scope production`（在线核验 CI/分支保护需 `gh auth`）。
5. **校验**：`./target/debug/factseal-xtask deploy-manifest --reviewed`（`manifest.commit == HEAD`）；`web/release-assessment.json` 的 `status` 为权威发布口径。

## 4. 当前状态（诚实快照）

- 发布清单 `docs/RELEASE_READINESS.md`：18/18 勾选，其中上述两项为「作者自评估」并已注明非机构第三方。
- 面板 `released=false` 的根因：外部签字/测评尚未真实取得 + 证据快照 `commit` 绑定落后于最新 HEAD（`stale`）。这是 fail-closed 的诚实状态，不以任务/清单百分比推导 `released`。
- 真正达成 `released=true` 需：① 部署方在目标环境实施并签字 ② 授权机构等保复测通过 ③ 在最终候选提交上按 §3 重跑评估。
