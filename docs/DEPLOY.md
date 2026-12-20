# 部署与运维（docs/DEPLOY.md）

## 1. 初始化

```bash
scripts/init.sh            # 准备数据目录 + 打印配置摘要（幂等）
```

## 2. 环境变量

| 变量 | 说明 | 默认 |
|---|---|---|
| `FACTSEAL_STORAGE` | 存储后端 `postgres`/`sqlite`/`auto` | `postgres`（fail-closed） |
| `DATABASE_URL` | PostgreSQL 连接串（postgres/auto） | — |
| `FACTSEAL_DB` | SQLite 文件路径（sqlite/回退） | `factseal.db` |
| `FACTSEAL_ADDR` | 监听地址 | `127.0.0.1:8099` |
| `FACTSEAL_ALLOW_SQLITE_FALLBACK` | `1` 时允许 postgres 失败回退 SQLite | 未设置 |
| `FACTSEAL_BACKUP_DIR` | 升级/回滚备份目录 | `.backups` |
| `FACTSEAL_PID_FILE` | PID 文件 | `.factseal.pid` |
| `FACTSEAL_RATE_LIMIT_PER_SEC` | 进程内入口限流（每进程每秒；超限 429） | `1000` |
| `FACTSEAL_CAPABILITIES` | Capability 授权 JSON（credential 模式必填；header/local 缺省为 permissive 并告警） | 未设置 |
| `FACTSEAL_MIGRATIONS_DIR` | PG 迁移目录（镜像内 `/opt/factseal/migrations`；本地回退 `crates/service/migrations`/`migrations`） | 自动探测 |

生产默认走 PostgreSQL；连接串缺失/不可连且未开回退 → **进程非零退出、`/readyz` 不通过**（绝不降级放行）。

## 3. 启停

```bash
scripts/start.sh   # 后台启动，写 PID 文件；已在运行则幂等返回
scripts/stop.sh    # SIGTERM 优雅关闭 → 超时 SIGKILL → lsof 端口兜底强杀
```

优雅关闭：收到 SIGTERM 后停止接收新请求、等待在途收尾、关闭连接池，避免半写留痕。

## 4. 升级 / 回滚

```bash
scripts/upgrade.sh   # 备份当前二进制 → 停止 → 重新构建 → 启动（构建失败则保持停机）
scripts/rollback.sh  # 恢复最近备份二进制 → 停止 → 替换 → 启动
```

升级前二进制按时间戳备份到 `$FACTSEAL_BACKUP_DIR`（默认 `.backups/`）。

## 5. 健康与指标

- `GET /healthz`：存活（**免凭据**，供探针使用）。
- `GET /readyz`：就绪 = store 连通 + active 策略可加载；未就绪 503，含 `backend` 标注（**免凭据**，供探针使用）。
- `GET /metrics`：Prometheus 文本（requests / circuit_open / short_circuit / storage_failures / breaker_state）；**需凭据**（credential 模式下无凭据 401），只应暴露给内部抓取端。

## 6. 故障韧性

- 请求级超时（10s→504）、存储语句级超时（3s→503）、固定窗口限流（超限 429）、熔断（连续失败打开→短路 503）。
- 所有失败路径 **fail-closed**，绝不返回 allow。

## 7. 认证与凭据（3.5）

- 环境变量：`FACTSEAL_AUTH_MODE=credential|header`（**默认 credential**，fail-closed）；`FACTSEAL_CREDENTIALS` 指向凭据 JSON（**仅摘要**）。
  compose 已默认 `credential` 并挂载 `deploy/credentials.example.json`（示例 secret=`changeme`，仅本地联调）；
  生产用 `FACTSEAL_CREDENTIALS_FILE=/path/to/prod-credentials.json` 覆盖，严禁使用示例凭据。
- 凭据文件格式：`deploy/credentials.example.json`（`id/tenant/secret_digest/revoked`）。**只提交 example**，真实 `deploy/credentials.json` 已被 .gitignore 忽略。
- 请求头：`Authorization: Bearer <id>.<secret>`（或 `<id>:<secret>`）；身份取自凭据（`tenant/user=id`），忽略 `x-tenant/x-user` 伪造头。
- 失败：缺失/无效/撤销凭据 → 401；已认证但无权限 → 403；写 `auth_failure`（不含 secret）。
- **生产禁用 `header` 模式**（仅本地/测试）；`header` 会打印 WARNING。摘要生成用 `credentials::digest_secret`（sha256）。
- 诚实边界：本服务不证网关/TLS/防重放；生产务必部署在可信网关/反向代理之后。

### 7.1 Capability 细粒度授权

- 文件：`FACTSEAL_CAPABILITIES` → JSON（示例 `deploy/capabilities.example.json`，compose 已挂载）。
- 模型：`subject × object × action`；object ∈ `audit|policy|decide|workflow|config`，
  action ∈ `read < suggest < modify`（读 / 建议 / 改）。
- **约束交集**：同 `(tenant, subject, object)` 的多条授权取**最严**（动作最小、`amount_ceiling_cents` 最小），
  多条授权不能并集提权。示例：同时给 `modify` 与 `read` → 实际按 `read` 生效。
- 端点映射：`GET /audit|/policy|/workflow/{id}|/config/{key}` = read；`POST /decide|/workflow/check` = suggest；
  `PUT /policy`、`/policy/rollback`、`PUT /config/{key}`、`/config/{key}/rollback` = modify。
- `amount_ceiling_cents` 只作用于带金额的请求（`/decide`）：超过上限 → **403**（不进入判定）。
- **fail-closed**：credential 模式缺该文件 → 启动失败；未知 object/action、空对象集、负上限 → 加载失败。
- 本地 `header` 模式为兼容默认 permissive（启动打印 WARNING）；**生产禁用**。

## 8. 容器部署（docker compose）

```bash
# 生产默认：server + PostgreSQL（credential + capability，挂载示例配置）
docker compose -f deploy/docker-compose.yml up -d
# 追加 nginx（TLS/限流/静态前端；证书放 deploy/certs）
docker compose -f deploy/docker-compose.yml --profile nginx up -d
# 本地/离线 SQLite 演示（不进生产编排）：用本地二进制或 scripts/start.sh
#   FACTSEAL_STORAGE=sqlite FACTSEAL_DB=/tmp/factseal.db ./target/debug/factseal-server
```

- 构建：多阶段 Dockerfile；运行镜像内含 `/opt/factseal/migrations`（PG 运行时加载），工具链与仓库对齐 `rust:1.100-slim`（传递依赖 `ar_archive_writer` 要求 edition2024 / Cargo ≥1.85，旧 1.83 镜像会直接构建失败）。
- `.dockerignore` 已把构建上下文从整仓（约 30G，含录屏/文档）收敛到源码级；**改动前请勿删除**。
- 实测（2026-12-20，本机 OrbStack）：`nginx -t` 通过；80→443 301；HTTP/2 + TLS1.2/1.3 + HSTS；
  `/healthz`、`/readyz` 无凭据 200；`/metrics` 无凭据 401；`Authorization: Bearer alice.changeme` 下 `/decide` 正确 block/allow；
  伪造 `X-Tenant/X-User` 经 nginx 剥离后 401；默认编排（PostgreSQL）下 `/readyz` 返回 `backend=postgres` 且 `/audit` `verified=true`；多实例（2 实例/6000 条链，seq 连续）见 `docs/PERFORMANCE.md` §2.6。
- 部署方加固与验收：见 `docs/DEPLOYER_HARDENING.md`（主机/网络/WAF/凭据/TLS/日志/备份/应急，需签字）。
- 证书：`deploy/certs/fullchain.pem` / `privkey.pem`（`*.pem` 已被 git 忽略，勿入库；生产用正式证书）。
