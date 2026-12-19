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

- `GET /healthz`：存活。
- `GET /readyz`：就绪 = store 连通 + active 策略可加载；未就绪 503，含 `backend` 标注。
- `GET /metrics`：Prometheus 文本（requests / circuit_open / short_circuit / storage_failures / breaker_state）。

## 6. 故障韧性

- 请求级超时（10s→504）、存储语句级超时（3s→503）、固定窗口限流（超限 429）、熔断（连续失败打开→短路 503）。
- 所有失败路径 **fail-closed**，绝不返回 allow。

## 7. 认证与凭据（3.5）

- 环境变量：`FACTSEAL_AUTH_MODE=credential|header`（**默认 credential**，fail-closed）；`FACTSEAL_CREDENTIALS` 指向凭据 JSON（**仅摘要**）。
- 凭据文件格式：`deploy/credentials.example.json`（`id/tenant/secret_digest/revoked`）。**只提交 example**，真实 `deploy/credentials.json` 已被 .gitignore 忽略。
- 请求头：`Authorization: Bearer <id>.<secret>`（或 `<id>:<secret>`）；身份取自凭据（`tenant/user=id`），忽略 `x-tenant/x-user` 伪造头。
- 失败：缺失/无效/撤销凭据 → 401；已认证但无权限 → 403；写 `auth_failure`（不含 secret）。
- **生产禁用 `header` 模式**（仅本地/测试）；`header` 会打印 WARNING。摘要生成用 `credentials::digest_secret`（sha256）。
- 诚实边界：本服务不证网关/TLS/防重放；生产务必部署在可信网关/反向代理之后。
