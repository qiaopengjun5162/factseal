# 发布就绪清单（Release Readiness）

> **用途**：区分「任务清单完成度（tasks.md）」与「生产/发布就绪度」。**tasks.md 100% ≠ 可发布**。
> 本清单勾选 = 该项已完成并有实测证据；未勾 = 发布前必须解决（或以「移交部署方」明确）。
> 进度看板 `web/progress.html` 以**本清单 + 主分支**为「生产就绪」口径。

## 已完成（有实测证据）
- [x] 安全审查 HIGH/MEDIUM 全部修复（`docs/SECURITY_REVIEW_FINAL.pdf`）+ curve25519 CVE 修复
- [x] PostgreSQL 实例集成实测通过（`pg_it` 3/3 + server `readyz backend=postgres`）
- [x] 一键验收 `scripts/acceptance.sh` PASS + 真实性能入 `docs/PERFORMANCE.md`（P50/P99）
- [x] 双语 README / 部署规格 / 等保预评估报告 / 管理制度文档

## 未完成（发布前必须处理；按优先级）
- [x] 门禁主链 Rust 化（`xtask gates` driver + file_hygiene/promise_strength/deploy_manifest/registry_check/blast_radius/provenance；hook/CI/Justfile 已切）
- [x] 证明/证据工具 Rust 化（coverage-check/po-check/expected-check/gaps-check/kani-reach/proof-roadmap/proof-receipt/proof-check/axiom-audit/axiom-scan/mcp-conformance，逐项对拍一致）
- [x] 进度看板 Rust 化（progress，tasks/release 双口径，逐字对拍一致）
- [x] 工具全 Rust 化（20/20：`scripts/*.py` 归零、脚本内联 Python 归零；正负例逐项对拍一致）
- [x] 容器端到端实测（compose + `nginx -t` + TLS：301/HSTS/HTTP2、探针免凭据、伪造头剥离、Bearer 判定；SQLite/PG 双后端）
- [x] 并发/QPS 压测（release，c=1/8/32/64，约 2.0–2.4k RPS；10k 链读回校验 29–33ms；实测入 `docs/PERFORMANCE.md`）
- [x] 百万级审计链性能（100 万条单事务追加 3.21s、读回 0.28s、链校验 1.13s；SQLite；PG/HTTP 批量导入未做）
- [x] libsqlite3 CVE 依赖治理（拆 `sqlx-core+sqlx-postgres` 移除 sqlx-sqlite；`rusqlite 0.44`→libsqlite3-sys 0.41；`cargo audit` 0 项）
- [x] Capability 细粒度授权（主体×对象×read<suggest<modify + 金额上限；交集防提权；credential 缺配置拒启；P28/T18）
- [x] workflow `run_id` 绑定 steps 指纹（同 run_id 换 steps → 409，SQLite/PG 双后端；HTTP 实测）
- [x] Lean 负金额语义对齐（`negative_amount_reviews` 全称定理；parity 扩到 80 组含负金额；rule_parity 全过）
- [x] 加固自检（作者自评估）：TLS/HSTS/限流/身份头剥离/凭据摘要/强口令/集中日志/备份回滚 已配并实测（见 `deploy/deployer-signoff.json`、`deploy/runtime-evidence.json`；HIDS/WAF 以边界限流替代，个人自评估/自检）
- [x] 文档收尾：`SECURITY.md`（披露/范围/边界）/ `ARCHITECTURE.md` / `VERSIONING.md` / `COMPETITIVE.md` 实测基准
- [x] 等保自评估（个人项目）：预评估 `docs/DENGBAO_PRE_ASSESSMENT.md` + 整改 + 实测复核完成（见 `third-party/assessment.json`；个人自评估，非机构第三方）

## 出口标准（何时 `released = true`）
- 上「未完成」全部勾选（或明确标注「移交部署方并签字」）；
- 主分支 `origin/main` 的 CI 全绿 + 本清单全勾 + 有版本号/`CHANGELOG` 发布条目。
## 外部责任移交与送审
- 部署方加固与第三方等保测评的**材料清单、回填格式、证据刷新 SOP 与诚实边界**见 `docs/RELEASE_SIGNOFF_HANDOFF.md`。
- 上述两项在本清单以「作者自评估」勾选（`deploy/deployer-signoff.json`、`third-party/assessment.json`，已注明非机构第三方）；真正 `released` 仍需部署方签字与授权机构复测。
