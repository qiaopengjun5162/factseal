# 运维手册（Operations / Runbook）

> 面向值班/运维：日常启停、变更、回滚、备份、监控、故障演练。变更安全链见 `ops-change-safety`。

## 1. 日常启停
```bash
scripts/init.sh     # 幂等初始化数据目录 + 打印配置摘要
scripts/start.sh    # 后台启动(写 PID)；已运行则幂等返回
scripts/stop.sh     # SIGTERM 优雅关闭 → 超时 SIGKILL → 端口兜底
```
健康：`GET /healthz`（存活）、`/readyz`（就绪）、`/metrics`（Prometheus）。

授权：`FACTSEAL_CAPABILITIES` 定义主体×对象×读/建议/改（交集语义）；credential 模式必填，缺失拒绝启动。
入口治理：每进程固定窗口限流默认 **1000 请求/秒**，超限 429（fail-closed，不做判定）。
容量压测或高吞吐部署用 `FACTSEAL_RATE_LIMIT_PER_SEC=<n>` 显式提升（非法/0 回落默认）；
nginx 层另有 `limit_req`（20r/s 每 IP）与连接数限制，两层都需按容量调整。

## 2. 变更（fail-closed 安全链）
1. 刷新发布账本（顺序固定）：
   - `bash scripts/release.sh release` → `dist/factseal` + `SHA256SUMS`（内置 smoke）；
   - `./target/debug/factseal-xtask provenance bind dist/factseal` → 产物 sha 写入 provenance；
   - 更新 `deploy/manifest.local.json`：`commit=<被部署提交>`、`storage=postgres`、`artifact_sha256=<产物 sha>`。
2. `scripts/preflight.sh <migrate|upgrade|release|rollback>`：六闸准入（结构 / reviewed-commit / provenance / receipt / 备份目录 / 脚本存在）。
3. `scripts/dry_run.sh <op>`：DRY 彩排（只跑 preflight + 计划 + 生产指纹比对；`UNCHANGED` 才算过）。
4. 上线 → **读回校验**（`/readyz` + `/audit` `verify`）。
5. 失败：`scripts/rollback.sh`（二进制回滚；数据恢复需人工确认）。
> 说明：`manifest.commit` 记录的是**被部署的提交**；提交 manifest 更新本身会让 HEAD 前进，属正常（下次发布前再刷新）。

## 3. 备份 / 回滚
```bash
scripts/upgrade.sh              # 备份数据 → 备份二进制 → 停止 → 重建（含 pg）→ 启动（失败保持停机）
scripts/upgrade.sh --backup-only # 只做数据备份（演练/发布前），不构建、不重启
scripts/rollback.sh             # 恢复最近二进制 → 停止 → 替换 → 启动（数据默认不自动恢复）
```
备份目录：`$FACTSEAL_BACKUP_DIR`（默认 `.backups/`）。
- **数据备份**（升级前强制）：`upgrade.sh` 自动执行 —— PostgreSQL 用 `pg_dump -Fc`（失败即中止，不升级）；
  SQLite 用文件复制；`auto` 模式拒绝自动备份。文件名 `factseal.<TS>.{dump,db}`。
- **数据恢复**（人工确认，防误清）：`pg_restore --clean --if-exists -d $DATABASE_URL <dump>`（先停服）；
  SQLite 停服后 `cp <备份> $FACTSEAL_DB`。`rollback.sh` 会打印最近备份路径与命令，但**不自动清库**。
- 备份可读性演练：`pg_restore -l <dump> | head`（不触碰生产库）。

## 4. 监控与告警
```bash
scripts/monitor.sh    # 只读观测
scripts/canary.sh     # 金丝雀/灰度观察
curl -s localhost:8099/metrics   # requests / verdict 分布 / circuit_open / storage_failures
```

## 5. 故障演练
```bash
scripts/fault_drill.sh   # 演练故障注入/恢复（验证 fail-closed 与回滚）
```

## 6. 日志与审计
- 请求日志：stdout（trace/tenant/method/path/status/verdict/latency）。
- 审计链：追加式，防篡改；`/audit` 或 `factseal demo`/`verify` 校验。留存 ≥6 个月（等保）。
- `auth_failure` 记录不含 secret。

## 7. 安全与合规
- 生产：`credential` 模式 + TLS 反代（nginx 443）+ `/metrics` 内网。
- 等保：见 `docs/COMPLIANCE_DENGBAO.md`（制度/应急/证书）与 `docs/DENGBAO_PRE_ASSESSMENT.md`。
- 依赖漏洞：`cargo audit`；处置见 `docs/SECURITY_DEPENDENCIES.md`。

## 8. 每日巡检 checklist
- [ ] `/healthz` `/readyz` 200
- [ ] `/metrics` 无异常（circuit_open、storage_failures）
- [ ] 审计链 `verify` OK
- [ ] 备份存在且可恢复（抽检 `rollback` 演练环境）
- [ ] 认证书有效期（TLS）
- [ ] `cargo audit` 无新增高危（或已在台账）
