# 部署方加固与验收清单（Deployer Hardening）

> 用途：把发布清单中的「部署方加固」变成**可勾选、可举证、可签字**的移交单。
> 本清单**不由本仓库勾选完成**；须部署方按项实施，并在文末签字确认后，方可把
> `docs/RELEASE_READINESS.md` 对应项改为已完成（或标注「移交部署方并签字」）。
>
> 相关：`docs/DEPLOY.md`（部署）、`docs/OPERATIONS.md`（运维）、`docs/SECURITY.md`（安全边界）、
> `docs/COMPLIANCE_DENGBAO.md`（等保整改台账）。

## 0. 责任边界

- **本仓库负责**：应用层 fail-closed 行为、认证/授权（credential + Capability）、审计链与封签、
  探针最小暴露、限流/熔断、TLS 配置样例、容器编排样例、依赖 CVE 治理。
- **部署方负责**：主机/网络/身份基础设施、WAF/IDS/EDR、凭据与密钥托管、证书生命周期、
  日志集中与留存、备份容灾、时间同步、最小权限与变更流程。

## 1. 清单（每项须留证据）

### 1.1 主机与网络

| # | 要求 | 为什么 | 验证/证据 | 签字 |
|---|---|---|---|---|
| H1 | 仅暴露必要端口（443；管理面走堡垒机/VPN） | 缩小攻击面 | `ss -lntp` 输出仅 443/内网端口 | ☐ |
| H2 | 主机补丁与基线加固（SSH 禁密码登录、禁用 root 直登、审计日志开启） | 防口令爆破/横向移动 | `sshd -T` 关键项 + 基线扫描报告 | ☐ |
| H3 | 时间同步（NTP/chrony），偏差 < 1s | 审计时间线可信 | `chronyc tracking` / `timedatectl` | ☐ |
| H4 | 主机/容器 EDR/HIDS（如 osquery/auditd 或商用 EDR） | 入侵发现与留痕 | 告警演练截图/日志样例 | ☐ |

### 1.2 边界防护

| # | 要求 | 为什么 | 验证/证据 | 签字 |
|---|---|---|---|---|
| W1 | 前置 WAF（OWASP CRS 基线），拦截 SQLi/XSS/异常体 | 应用前再挡一层 | WAF 命中日志样例 | ☐ |
| W2 | 网络 IDS/IPS 与出站白名单 | 发现外联/横向 | 策略截图 + 演练记录 | ☐ |
| W3 | 两层限流核对：nginx `limit_req` 与应用 `FACTSEAL_RATE_LIMIT_PER_SEC` 按容量校准 | 防暴力与 DoS | `ab` 压测报告（429 边界） | ☐ |
| W4 | 客户端身份头在网关剥离（`X-Tenant`/`X-User`），身份仅来自认证层 | 防伪造越权 | 用伪造头请求返回 401/403 的抓包 | ☐ |

### 1.3 身份、凭据与授权

| # | 要求 | 为什么 | 验证/证据 | 签字 |
|---|---|---|---|---|
| A1 | `FACTSEAL_AUTH_MODE=credential`（生产禁用 `header`） | 身份不可伪造 | 启动日志无 WARNING；伪造头 401 | ☐ |
| A2 | 凭据文件替换示例值；`secret` 用 `credentials::digest_secret` 生成摘要；定期轮换/撤销 | 防示例凭据与长期密钥 | 凭据变更记录（不含明文） | ☐ |
| A3 | `FACTSEAL_CAPABILITIES` 按最小权限配置（读/建议/改分权；必要时 `amount_ceiling_cents`） | 防越权与并集提权 | 授权 JSON + 越权请求 403 证据 | ☐ |
| A4 | 数据库强口令/密钥托管（禁用 compose 默认 `factseal/factseal`） | 防默认口令 | `psql` 非默认口令连接 + 密钥托管截图 | ☐ |

### 1.4 TLS 与证书

| # | 要求 | 为什么 | 验证/证据 | 签字 |
|---|---|---|---|---|
| T1 | 正式 CA 证书（非自签），私钥仅部署机可读 | 通信加密可信 | `openssl s_client` 链完整；文件权限 600 | ☐ |
| T2 | TLS1.2/1.3 + 强套件 + HSTS（`nginx -t` 通过） | 等保通信传输 | `nginx -t`、`curl -I` 头 | ☐ |
| T3 | 证书到期监控与续期流程（≥30 天告警） | 防过期中断 | 监控规则/日历 | ☐ |

### 1.5 日志、监控与备份

| # | 要求 | 为什么 | 验证/证据 | 签字 |
|---|---|---|---|---|
| L1 | 集中日志（应用访问日志 + nginx + 主机审计），留存 ≥ 6 个月 | 等保审计与溯源 | 日志平台检索截图 | ☐ |
| L2 | `/metrics` 仅内网抓取；告警覆盖 5xx/429/熔断/存储失败 | 早发现故障与攻击 | Prometheus 规则 + 告警演练 | ☐ |
| L3 | 备份：数据库定期全量/增量 + 恢复演练（`docs/OPERATIONS.md` §3） | 防数据丢失 | 恢复演练记录（RTO/RPO） | ☐ |
| L4 | 审计链锚点外置（receipt/`head_seal` 存档），防整段截尾 | 链内自洽不防删尾（P20） | 锚点存档样例 | ☐ |

### 1.6 变更与应急

| # | 要求 | 为什么 | 验证/证据 | 签字 |
|---|---|---|---|---|
| C1 | 变更走 `scripts/preflight.sh` → `dry_run.sh` → `release.sh` → 读回校验 | fail-closed 发布 | 一次完整发布记录 | ☐ |
| C2 | `deploy/manifest.local.json` 的 `commit == HEAD`，产物 sha256 绑定 | 防错版/错产物 | `deploy-manifest --reviewed` 通过 | ☐ |
| C3 | 应急演练：回滚（`rollback.sh`）、熔断（503）、限流（429）、密钥泄漏处置 | 可恢复 | 演练报告 | ☐ |

## 2. 验收方式（建议命令）

```bash
# 应用层自查（仓库内）
./target/debug/factseal-xtask proof-check
./target/debug/factseal-xtask coverage-check
cargo audit
nginx -t -c /etc/nginx/nginx.conf

# 端到端（部署环境）
curl -fsS https://<host>/healthz
curl -fsS https://<host>/readyz
curl -sS -o /dev/null -w '%{http_code}\n' https://<host>/metrics        # 期望 401
curl -sS -o /dev/null -w '%{http_code}\n' \
  -X POST https://<host>/decide -H 'content-type: application/json' \
  -H 'authorization: Bearer <id>.<secret>' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}'  # 期望 200 block
```

## 3. 签字

| 角色 | 姓名 | 日期 | 结论（通过/整改项） |
|---|---|---|---|
| 部署方负责人 |  |  |  |
| 安全/合规复核 |  |  |  |
| 项目方（Paxon Qiao） |  |  |  |

> 签字前，本清单不构成「已完成」；`docs/RELEASE_READINESS.md` 对应项保持未勾选。
> 第三方等保测评（授权范围内复测）为独立外部流程，不因本清单签字而视为通过。
