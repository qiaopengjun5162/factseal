# PostgreSQL 后端联调与部署（P1 MVP · A1）

## 1. 启动本地 PG

```bash
docker compose -f deploy/docker-compose.yml up -d
# 等待 healthy
docker compose -f deploy/docker-compose.yml ps
```

固定镜像 digest（生产）：将 `deploy/docker-compose.yml` 的 `image` 改为
`postgres@sha256:<digest>`，避免镜像漂移。

## 2. 连接串

```
DATABASE_URL=postgres://factseal:factseal@127.0.0.1:5432/factseal
```

迁移在进程启动时由 `PgStore::connect` 自动执行（`sqlx::migrate!("./migrations")`，
只前向、幂等）；也可手动一次性跑测试触发迁移。

## 3. 启动服务（默认 postgres，fail-closed）

```bash
FACTSEAL_STORAGE=postgres \
DATABASE_URL=postgres://factseal:factseal@127.0.0.1:5432/factseal \
FACTSEAL_ADDR=127.0.0.1:8099 \
cargo run -p factseal-service --features pg --bin factseal-server
```

- 无 `DATABASE_URL` 或连不上且未开启回退 → **启动失败、进程非零退出、`/readyz` 不通过**（绝不返回 allow）。
- 显式回退：`FACTSEAL_ALLOW_SQLITE_FALLBACK=1`（并在 `/healthz`、`/readyz` 的 `backend` 字段标注 `sqlite`）。

## 4. 本地 SQLite（离线/演示）

```bash
FACTSEAL_STORAGE=sqlite FACTSEAL_DB=/tmp/factseal.db FACTSEAL_ADDR=127.0.0.1:8099 \
cargo run -p factseal-service --bin factseal-server
```

## 5. 端到端测试（PG 门控）

无 PG 时自动跳过，不阻断离线测试：

```bash
FACTSEAL_PG_TEST_URL=postgres://factseal:factseal@127.0.0.1:5432/factseal \
cargo test -p factseal-service --features pg --test pg_it
```

覆盖：迁移幂等 + 并发 append 后 `verify`（seq 无重复无空洞）、PG↔SQLite 封签逐字节一致、
`workflow_run` 幂等 upsert 与跨租户隔离。

## 6. 健康探针

- `GET /healthz`：存活。
- `GET /readyz`：就绪 = store 连通 + active 策略可加载；未就绪 `503`，且返回 `backend` 标注当前后端。
## 7. 行级安全（RLS，可选加固，24.1）

`deploy/rls_optional.sql` 提供 RLS 纵深防御，**默认不启用**（不经 `sqlx::migrate!` 自动执行）：

```bash
psql "$DATABASE_URL" -f deploy/rls_optional.sql
```

启用后，每条连接须先 `SET app.tenant = '<tenant>'`（连接池场景用事务内 `SET LOCAL`），
否则 RLS 会把查询过滤为空。

**诚实边界**：RLS 只是第二道防线；应用层 `WHERE tenant = ...` 仍是必须项（本服务所有查询都已携带），
避免仅依赖数据库策略。跨租户隔离的权威保证来自凭据推导 + 应用层过滤 + RLS 三者叠加。
