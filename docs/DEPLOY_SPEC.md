# 鉴真·合规闸门 · 部署规格书（Deployment Specification）

> 版本：1.0 ｜ 适用：FactSeal Gate（OPC「AI+安全可信」）
> 结论摘要：**参赛演示不强制部署**（CLI + 本地静态 Web 即可完整演示三端）；本文档面向「需要在线 / 多租户服务端 / 落地可行性证明」的部署场景，给出可复现规格。

## 1. 部署定位

FactSeal 有三条交付形态，按需选择：

| 形态 | 组件 | 是否需「部署」 | 适用 |
|---|---|---|---|
| A. 本地演示 | CLI 二进制 + `web/` 静态 + WASM | 否（本地即跑） | 参赛演示、评审复现 |
| B. 单机服务 | `factseal-server`(HTTP) + SQLite 卷 | 是（docker-compose 一键） | 小团队/单机多租户 |
| C. 生产服务 | server + PostgreSQL + Nginx 反代 | 是（含 PG/RLS/TLS 网关） | 企业/多租户规模化 |

> 判定/封签/收据/审计链一律由同一份 Rust 核计算；Web 端为纯壳（JS 只渲染），无业务算法。

## 2. 系统架构与拓扑

```
            ┌──────────── AI 工具（Claude / Cursor / 码道）────────────┐
            │  执行前钩子 / MCP(stdio JSON-RPC)                        │
            └───────────────┬──────────────────────────────────────────┘
                            │  (不问即拒 / isError 拦截)
   浏览器 ──HTTP──► Nginx ──┼──► factseal-server(axum, :8099) ──► Storage
     ▲             │        │        │  decide / policy / audit / workflow
     │ 静态/WASM    │        │        └──► PostgreSQL(:5432) 或 SQLite(卷)
     └── web/ ──────┘        └── CLI(本地) ── core/evidence（同一判定核）
```

- 端口：`8099`（server HTTP）、`8080`（nginx 入口，可选）、`5432`（PostgreSQL，可选）
- 存储：默认生产 `postgres`（fail-closed），支持 `sqlite`（演示/小规模）、`auto`（可显式回退）

## 3. 前置条件

| 项 | 要求 |
|---|---|
| 容器部署 | Docker ≥ 24 + Docker Compose v2 |
| 二进制部署 | Rust 1.83+ 工具链；`cargo build --release` |
| 数据库 | PostgreSQL 16（生产）；或无（SQLite） |
| 反向代理 | Nginx 1.27（生产 TLS 终结，可选） |
| 凭据 | `FACTSEAL_CREDENTIALS` 指向凭据 JSON（仅摘要，`deploy/credentials.example.json` 为模板） |

## 4. 形态 A：本地演示（零部署，推荐用于参赛复现）

```bash
# 1) 构建并跑 CLI 判定（无需任何服务）
cargo build --release -p factseal-cli
./target/release/factseal decide refund 50000         # BLOCK
./target/release/factseal decide refund 5000          # ALLOW
./target/release/factseal demo                        # 一拦一放 + 审计链

# 2) 起本地静态 Web（纯壳，WASM 本地执行）
cd web && python3 -m http.server 8765
# 浏览器打开 http://127.0.0.1:8765
```
结论：**此形态无需服务器、无需数据库、断网可跑**。

## 5. 形态 B：Docker Compose 单机服务

```bash
# 默认：server(sqlite 卷)
docker compose -f deploy/docker-compose.yml up -d

# + PostgreSQL
docker compose -f deploy/docker-compose.yml --profile pg up -d \
  ; DATABASE_URL=postgres://factseal:factseal@127.0.0.1:5432/factseal

# + Nginx 反代 / 静态（8080）
docker compose -f deploy/docker-compose.yml --profile nginx up -d
```
- 镜像：`deploy/Dockerfile`（多阶段，编译含 `pg` feature 同时支持 sqlite/postgres）。
- **生产请钉死镜像 digest**，避免漂移。
- 数据卷：`sqlite-data`（`/data/factseal.db`）、`pgdata`。

## 6. 形态 C：二进制直接部署

```bash
scripts/init.sh          # 准备数据目录 + 打印配置摘要（幂等）
scripts/start.sh         # 后台启动，写 PID 文件；已运行则幂等返回
scripts/stop.sh          # SIGTERM 优雅关闭 → 超时 SIGKILL → 端口兜底
scripts/upgrade.sh       # 备份二进制 → 停 → 重建 → 启（失败保持停机）
scripts/rollback.sh      # 恢复最近备份二进制 → 停 → 替换 → 启
```

## 7. 配置项（环境变量）

| 变量 | 说明 | 默认 |
|---|---|---|
| `FACTSEAL_STORAGE` | `postgres` / `sqlite` / `auto` | `postgres`（fail-closed） |
| `DATABASE_URL` | PostgreSQL 连接串 | — |
| `FACTSEAL_DB` | SQLite 文件路径 | `factseal.db` |
| `FACTSEAL_ADDR` | 监听地址 | `127.0.0.1:8099` |
| `FACTSEAL_ALLOW_SQLITE_FALLBACK` | `1` 允许 PG 失败回退 SQLite | 未设置（不回退） |
| `FACTSEAL_AUTH_MODE` | `credential` / `header` | `credential`（fail-closed） |
| `FACTSEAL_CREDENTIALS` | 凭据 JSON 路径（仅摘要） | — |
| `FACTSEAL_BACKUP_DIR` | 升级/回滚备份目录 | `.backups` |
| `FACTSEAL_PID_FILE` | PID 文件 | `.factseal.pid` |

## 8. 健康检查与可观测

- `GET /healthz`：存活探针。
- `GET /readyz`：就绪 = store 连通 + active 策略可加载；未就绪 `503`（含 `backend` 标注）。
- `GET /metrics`：Prometheus 文本（requests / circuit_open / short_circuit / storage_failures / breaker_state）。
- 韧性：请求级超时(10s→504)、语句级超时(3s→503)、固定窗口限流(429)、熔断(短路→503)；**所有失败路径 fail-closed，绝不返回 allow**。

## 9. 数据与迁移

- 迁移由启动时 `sqlx::migrate!("./migrations")` 自动执行（**只前向、幂等**）。
- 备份：升级前二进制与数据落入 `$FACTSEAL_BACKUP_DIR`。
- 行级安全（可选）：`psql "$DATABASE_URL" -f deploy/rls_optional.sql`（默认不启用；启用后每连接需 `SET app.tenant`）。

## 10. 认证与安全

- 默认凭据模式：`Authorization: Bearer <id>.<secret>`；身份取自凭据（`tenant/user=id`），**忽略 `x-tenant/x-user` 伪造头**。
- 失败：缺失/无效/撤销 → 401；无权限 → 403；写 `auth_failure`（不含 secret）。
- **生产禁用 `header` 模式**（仅本地/测试）。
- **必须在可信网关/反向代理（TLS 终结）之后部署**。

## 11. 发布准入与回滚（reviewed-commit + 三方绑定）

- 部署以 `deploy/manifest.local.json` 为单一事实源：`env/commit/artifact/artifact_sha256/storage/health/backup_dir/rollback`。
- `scripts/preflight.sh` 校验 `manifest.commit == HEAD`（reviewed-commit 准入）；`artifact_sha256` 由 release 填入并与 provenance/收据三方绑定。
- `scripts/preview`: DRY 彩排（生产零变更）→ `scripts/release.sh` 发布 → 读回校验 → 失败 `rollback.sh`。
- 只读 `monitor.sh` / `canary.sh` 观测。

## 12. 部署验收清单

- [ ] `/healthz` 返回 200；`/readyz` 返回 200 且 `backend` 符合预期
- [ ] `manifest.commit == HEAD`，`artifact_sha256` 与构建产物一致
- [ ] 未认证请求返回 401；跨租户不可见；写操作留审计链
- [ ] 断网运行期可跑（镜像运行期不依赖网络）
- [ ] `scripts/upgrade.sh` + `scripts/rollback.sh` 演练通过（失败可回滚）
- [ ] Nginx/TLS 已置于前置（生产）

## 13. 诚实边界（非目标）

- 形式化只保证「规则定好后实现忠实、执行无漏、代码健壮」；**不证规则本身合法**（归合规官/法务）。
- 本服务**不证**网关 / TLS / 防重放；须由可信反向代理承担。
- RLS 为第二道防线，**应用层 `WHERE tenant=...` 仍是必须项**。
- Kani 为**有界**模型检查；三端一致性以对账 + 黄金测试覆盖，非全输入空间穷举。
