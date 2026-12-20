# 性能指标（Performance）

> 原则：**只写实测数据**，不写愿景。数据为本地开发机实测，标注环境与方法；未测项如实标注为「待补」。

## 一、环境与方法
- 硬件：macOS（Apple Silicon），本地回环 `127.0.0.1`，无其他重负载任务。
- 构建：**release**（`cargo build --release`；两个基准脚本内部即按 release 构建 server）。
- 工具：
  - 单发延迟：`scripts/bench_http.sh N`（curl 逐请求打点，百分位用 `awk` 计算）。
  - 并发吞吐：`scripts/bench_load.sh N`（ApacheBench `-k` keep-alive；默认并发 1/8/32/64）。
  - 两者均以 `FACTSEAL_AUTH_MODE=header` + 身份 `default/alice` 打真实 `/decide`（非连接拒绝）。
  - 吞吐测试显式设 `FACTSEAL_RATE_LIMIT_PER_SEC=1000000`，否则默认 1000/s 入口限流会把压测打成 429（见 §2.3）。

## 二、实测数据（2026-12-20）

### 2.1 单发端到端（HTTP `/decide`）
| 场景 | 方法 | 结果 |
|---|---|---|
| 串行 200 次 | `scripts/bench_http.sh 200`（release, SQLite, 真实响应） | **p50 = 2.33 ms，p99 = 9.17 ms，max = 69.61 ms** |

> 同机多次运行 p50 在 1.9–2.4 ms 波动；max 受宿主后台任务影响，属本机噪声。

### 2.2 并发吞吐（release, SQLite 本地对照, n=5000, keep-alive）
| 并发 | RPS | p50 | p95 | p99 | max | 失败 |
|---|---|---|---|---|---|---|
| 1 | 1107.85 | 1 ms | 2 ms | 5 ms | 34 ms | 0 |
| 8 | 2086.93 | 4 ms | 5 ms | 9 ms | 32 ms | 0 |
| 32 | 2017.22 | 15 ms | 17 ms | 82 ms | 91 ms | 0 |
| 64 | 2381.28 | 25 ms | 33 ms | 68 ms | 73 ms | 0 |

> 说明：SQLite 仅作**本地对照**；**生产基线请看 §2.2.1 PostgreSQL**。
>
> 吞吐约 **2.0–2.4k RPS** 封顶：审计链是追加式哈希链，SQLite 路径单锁串行 + 每次 append 落盘（durability），
> 并发升高主要体现为排队（p50 上升），而非更大吞吐。这是安全性（链不并行）换来的确定行为。

### 2.2.1 PostgreSQL 并发吞吐（release, PG 17.12 本机, n=3000, credential+caps）
| 并发 | RPS | p50 | p95 | p99 | max | 失败 |
|---|---|---|---|---|---|---|
| 1 | 772.52 | 1 ms | 5 ms | 13 ms | 165 ms¹ | 0 |
| 8 | 1918.42 | 2 ms | 11 ms | 55 ms | 100 ms¹ | 0 |
| 32 | 3831.36 | 8 ms | 10 ms | 12 ms | 13 ms | 0 |
| 64 | 3597.94 | 17 ms | 21 ms | 26 ms | 28 ms | 0 |

> ¹ 首档含连接池/事务预热与单次长尾（本机噪声）；c=32 起稳定。每次 `/decide` 在 PG 事务内持
> advisory lock 追加审计链，并发上升后吞吐约 **3.6–3.8k RPS**，高于 SQLite 单实例（约 2.0–2.4k）；
> 运行结束 `/audit` 读回 **12000 条、verified=true**。复现：`bash scripts/bench_pg.sh 3000`。

### 2.3 入口限流（默认配置，fail-closed）
| 场景 | 方法 | 结果 |
|---|---|---|
| 默认 1000/s 限流 | `ab -n 2000 -c 16`（未提高限额） | **500×200 + 1500×429**（超限一律 429，不进入判定） |

> 结论：默认配置下压测不会「跑得更高」，只会更快撞到 429；容量评估必须先显式提高限额，
> 且生产要同时调 nginx `limit_req`（20r/s 每 IP）与应用层限额。

### 2.4 审计链规模（1 万 / 100 万）
| 场景 | 方法 | 结果 |
|---|---|---|
| HTTP 追加 1 万条 | `ab -n 10000 -c 16` → `/decide` | **2342 RPS**，p99 = 11 ms，0 失败 |
| HTTP 读回 + 链校验（1 万） | `GET /audit` | **200，29–33 ms**，响应 1.2 MB，`verified=true`，`count=10000` |
| 进程内批量追加 **100 万条** | `FACTSEAL_CHAIN_SCALE=1000000 cargo test --release -p factseal-service --test chain_scale -- --ignored` | 追加 **3.21 s（≈31.2 万条/s，单事务）**；读回 **0.28 s**；链校验（内存）**1.13 s**；`store.verify`（读+校验）**1.49 s**；SQLite 文件 **264.6 MB** |
| 2 万条基线（同法） | 同上，`=20000` | 追加 0.081 s；读回 0.006 s；校验 0.023 s；`store.verify` 0.029 s |
| **100 万条（PG，单事务批量）** | `bash scripts/bench_chain_pg.sh 1000000` | 追加 **14.08 s（≈7.1 万条/s，500 行/INSERT）**；读回 **1.17 s**；链校验 **1.14 s**；`store.verify` **2.15 s** |
| 2 万条基线（PG） | `=20000` | 追加 0.312 s；读回 0.024 s；校验 0.029 s；`store.verify` 0.051 s |

> 百万级数据走**进程内单事务批量**（`AuditStore::append_many`，语义与逐条 append 等价，有单测）；
> 若走 HTTP `/decide` 逐条追加，受每次落盘与哈希链串行限制，约 2.0–2.4k RPS（§2.2），100 万条约需 7–8 分钟。

### 2.6 多实例横向扩展（release, PG 17.12, 2 实例 × 3000, c=16）
| 实例 | RPS | p99 | 失败 |
|---|---|---|---|
| #1（:8090） | 1848.42 | 18 ms | 0 |
| #2（:8091） | 1851.23 | 18 ms | 0 |

> 两实例共享同一 PostgreSQL、并发写**同一租户**审计链：合计约 **3.7k RPS**，与单实例 c=32（3.8k）相当，
> 说明同租户链仍由 `pg_advisory_xact_lock` 串行（安全性换吞吐，符合设计）；跨租户可并行。
> 事后 `/audit` 读回 **6000 条、`verified=true`、`seq` 连续无重复**。复现：`bash scripts/multi_instance_it.sh 3000 16`。

### 2.5 其他已实测
- CLI `factseal decide`：200 次进程调用平均 **5.43 ms/次**（历史实测，绝大部分为进程启动开销；纯判定核为微秒级）。
- 判定内核：纯函数、零依赖，Kani 证明 total（无 panic/无溢出）。
- Web 本地判定：Rust→WASM 在浏览器执行，无网络往返；与 CLI/MCP 同封签。
- PostgreSQL（本机 PG 17.12）：`scripts/pg_it.sh` 3/3；容器内 `readyz backend=postgres`，`/decide` 返回 block，`/audit` verified=true；并发吞吐见 §2.2.1（0.8–3.8k RPS）。
- 多实例：见 §2.6（2 实例/6000 条链，seq 连续、verified）。
- 容器 TLS（`nginx` profile，自签证书）：80→443 301、HTTP/2 + TLSv1.2/1.3、HSTS；`/healthz` `/readyz` 免凭据 200、
  `/metrics` 与 `/decide` 无凭据 401；`Authorization: Bearer` 正常判定；伪造 `X-Tenant/X-User` 被 nginx 剥离后 401。

> 早期 `bench_http.sh` 曾因未设鉴权模式导致 server 未起，测到「连接拒绝」的 0.21 ms 假数据；**已修复**。

## 三、性能设计要点
- 判定核**零依赖纯函数**，无堆分配热点，Kani 证明无 panic/溢出 → 结论稳定、可预测。
- 服务端：请求超时 10s、语句超时 3s、入口限流（默认 1000/s，可 `FACTSEAL_RATE_LIMIT_PER_SEC` 调整）+ 熔断（fail-closed），保护尾延迟。
- 审计链追加式：SQLite 单连接（本地）/ PostgreSQL 事务 + advisory lock（多实例）。

## 四、明确不做 / 未覆盖（诚实标注）
- **HTTP 批量导入：明确不提供**（设计决定）。审计链是「谁做了什么」的凭据，若暴露批量写链 API，等于给外部伪造/污染审计的入口；
  生产回填/迁移只走运维通道（`PgStore::append_many` / 数据库迁移），并保留来源与变更记录。
  百万级性能因此以进程内批量路径（§2.4）给出，不作为对外吞吐承诺。
