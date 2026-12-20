# 等保 2.0 管理制度 / 运维规范 / 整改台账（FactSeal）

> 配套 `docs/DENGBAO_PRE_ASSESSMENT.md`（预评估报告）。本文件把等保 2.0「管理要求」落成可执行条目，并记录本次整改。

## 一、安全管理制度（建议由使用方盖章发布）
1. **总体方针**：明确安全目标、适用范围、责任主体；每年评审一次。
2. **安全策略**：访问控制策略、口令/凭据策略、审计策略、数据分级（审计/凭据摘要/策略文本）。
3. **操作规程**：日常巡检、变更、发布/回滚、备份恢复、应急处置各有书面流程（与 `scripts/{preflight,dry_run,release,rollback,monitor,canary}.sh` 对齐）。
4. **授权审批**：变更须经审批；重大变更走 `ops-change-safety`（manifest→preflight→DRY→读回→certify-strict）。
5. **审计留存**：审计日志/审计链至少留存 **≥6 个月**（三级建议 6 个月；二级 ≥6 个月）。

## 二、安全管理机构与人员
- 设安全负责人、系统管理员、审计管理员（三员分立，三级要求）；岗位职责与授权书面化。
- 人员：签署保密协议、定期安全培训、离职及时回收凭据（`deploy/credentials.json` 中 `revoked=true` 立即失效）。

## 三、安全建设与运维管理
- 建设：安全方案评审、产品选型记录、上线前安全测试（本项目含 `security_audit`/`proof_honesty`/`cargo audit`）。
- 运维：**变更管理**、**备份恢复**（`$FACTSEAL_BACKUP_DIR` + `scripts/rollback.sh`）、**漏洞管理**（`cargo audit`，见 `docs/SECURITY_DEPENDENCIES.md`）、**监控告警**（`/metrics` + `scripts/monitor.sh`/`canary.sh`）。
- 运维须在可信网关上启用 **TLS**，并将 `/metrics` 放内网/鉴权之后。

## 四、通信加密（TLS）落地
1. 获取证书（推荐 Let's Encrypt）：
   ```bash
   # 证书放到 deploy/certs/（已在 .gitignore，勿入库）
   # fullchain.pem + privkey.pem
   ```
   自签（仅测试）：
   ```bash
   mkdir -p deploy/certs
   openssl req -x509 -newkey rsa:2048 -nodes -days 90 \
     -keyout deploy/certs/privkey.pem -out deploy/certs/fullchain.pem \
     -subj "/CN=factseal.example.com"
   ```
2. nginx 已启用 443（TLSv1.2/1.3 + 强套件 + HSTS；HTTP 301 跳转）。容器端口 `8443:443`。
3. 部署前校验：`docker run --rm -v $PWD/deploy/nginx.conf:/etc/nginx/conf.d/default.conf:ro -v $PWD/deploy/certs:/etc/nginx/certs:ro nginx:1.27-alpine nginx -t`。

## 五、应急预案（要点）
- 预案场景：服务不可用、数据损坏、凭据泄露、审计链断裂、依赖高危漏洞。
- 处置：隔离 → 回滚（`rollback.sh`）→ 读回校验（`/readyz`、审计链 `verify`）→ 根因 → 复盘。
- 演练：至少每年一次（可用 `scripts/fault_drill.sh`）。

## 六、本次整改台账（预评估发现 → 处置）
| 发现 | 等保条款 | 处置 | 状态 |
|---|---|---|---|
| 通信明文（仅 HTTP:80） | 8.1.2.2 通信传输 | nginx 增 TLS(443)+强算法+HSTS+HTTP 跳转；compose 开 8443 | **已整改** |
| 认证暴力尝试缺边界限制 | 8.1.4.1 身份鉴别 | nginx `limit_req`(20r/s burst40)+`limit_conn`(50)；认证失败已写审计 | **已整改（边界层）** |
| 客户端可控身份头伪造 | 8.1.4.2 访问控制 | nginx 剥离 `X-Tenant`/`X-User`，仅信任认证层 | **已整改** |
| 部署运维/制度文档缺失 | 8.1.6–8.1.10 管理要求 | 本文件提供制度/机构/人员/建设/运维/应急模板 | **已补齐（待使用方盖章发布）** |
| libsqlite3 CVE | 8.1.4.4 漏洞管理 | 拆 `sqlx-core+sqlx-postgres` + `rusqlite 0.44`（libsqlite3-sys 0.41） | **已整改（`cargo audit` 0 项）** |
| Capability 细粒度授权不足 | 8.1.4.2 访问控制 | 主体×对象×读/建议/改 + 金额上限，交集语义；credential 缺配置拒启（P28/T18） | **已实现** |
| 缺 HIDS/WAF | 8.1.3/8.1.4 入侵防范 | 属**部署方**主机/网络层，建议加 EDR/WAF/IDS | **移交部署方** |
| postgres 默认口令 | 8.1.4.1 身份鉴别 | compose 默认 `factseal/factseal` 仅演示；生产须改强口令/密钥管理 | **部署前必改** |
