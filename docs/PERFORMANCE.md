# 性能指标（Performance）

> 原则：**只写实测数据**，不写愿景。数据为本地开发机实测，标注环境与方法；并发/吞吐等未测项如实标注为「待补」。

## 一、环境与方法
- 硬件：macOS（Apple Silicon），本地回环 `127.0.0.1`。
- 构建：`cargo build --release --offline`。
- 测量工具：项目脚本 `scripts/bench_http.sh`（HTTP）、CLI 进程 spawn 计时（Python `subprocess`）。

## 二、实测数据（2026-12-20）

| 场景 | 方法 | 结果 |
|---|---|---|
| HTTP `/decide` 端到端 | `scripts/bench_http.sh 100`（release server, SQLite, 身份 default/alice，**200 真实响应**） | **p50 = 1.62 ms，p99 = 2.09 ms，max = 2.54 ms** |
| CLI `factseal decide` | 200 次进程调用（含进程启动） | 平均 **5.43 ms/次**（其中绝大部分为进程启动开销；纯判定核为微秒级） |
| 判定内核 | 纯函数，Kani 证明 total（无 panic/无溢出） | 微秒级（无 I/O、零依赖） |
| Web 本地判定 | Rust→WASM 在浏览器执行 | 无网络往返；与 CLI/MCP 同封签 |

> 早期 `bench_http.sh` 因未设鉴权模式导致 server 未起，测到的是「连接拒绝」的 0.21ms 假数据；**已修复**（设 `FACTSEAL_AUTH_MODE=header` + 有效身份 `default/alice` + `/decide`），上表为修复后的真实数据。

## 三、性能设计要点
- 判定核**零依赖纯函数**，无堆分配热点，Kani 证明无 panic/溢出 → 结论稳定、可预测。
- 服务端：请求超时 10s、语句超时 3s、限流 + 熔断（fail-closed），保护尾延迟。
- 审计链追加式，SQLite 单连接（本地）/ PostgreSQL 事务 + advisory lock（多实例）。

## 四、待补（诚实标注）
- **并发吞吐（QPS）与 N 并发下的 P99**：尚未做并发压测（需 wrk/hey 或 k6，且需明确硬件/网络条件）。
- **大审计链（百万级）查询/校验延迟**：未测。
- **PostgreSQL 后端**：✅ **已实测**（`bash scripts/pg_it.sh`）——pg_it 3/3（迁移幂等/并发 20 append 无重无洞/PG-SQLite 封签逐字节一致/workflow 幂等+租户隔离）；server `readyz backend=postgres`，`/decide`≈2ms、`/audit`≈1ms（本地 PG 17.12）。

> 如需，我可加 `scripts/bench_load.sh`（并发压测）并补充上表；数据须实测后填入，不预填猜测值。
