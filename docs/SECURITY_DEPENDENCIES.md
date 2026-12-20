# 依赖安全台账（Dependency Security Ledger）

> 跟踪方式：`cargo audit`（RustSec advisory-db）｜最近核查：2026-12-20

## 一、已修复

| ID | 组件（旧） | 问题 | 修复 |
|---|---|---|---|
| RUSTSEC-2026-0620 | curve25519-dalek 4.1.3 | AVX-512 后端标量乘法错误 | 升级 `ed25519-dalek` 2.2 → **3.0**，间接 `curve25519-dalek` → **5.1.0**；`cargo audit` 已消除该项 |

修复后 `cargo audit` 仅剩 1 项（见下）。签名功能经 `crates/service` 全部测试（52 项）验证不受影响。

## 二、待处理（受上游 / 架构约束）

| ID | 组件 | 严重度 | 阻塞原因 | 治理路径 | 当前缓解 |
|---|---|---|---|---|---|
| CVE-2026-119375 (RUSTSEC-2026-0459) | libsqlite3-sys 0.30.1（bundled SQLite C） | Medium (6.8) | 需 `libsqlite3-sys ≥ 0.39`；但 `sqlx 0.9`（含 `sqlx-sqlite`）锁定 `< 0.38`，`rusqlite` 新版需 `≥ 0.41`；二者 `links="sqlite3"` **无法在同一 binary 共存**（当前能共存是因为同为 0.30.1） | 弃用 `sqlx` metapackage，改用 `sqlx-core` + `sqlx-postgres` 独立依赖以**移除 sqlx-sqlite**，再升 `rusqlite 0.44`；需专门验证 PG / 迁移 / `--offline` 构建 | SQLite 仅用于单机/演示后端（**生产用 PostgreSQL**）；服务端不执行不可信 SQL；该 CVE 需特定构造输入触发 |

> 已核实：`sqlx` 上游最新仅 `0.9.1`，暂无支持 `libsqlite3-sys ≥ 0.41` 的版本；因此该项在当前 `rusqlite + sqlx` 组合下无法通过单纯升级消除，属**依赖治理**范畴。

## 三、复现与验证

```bash
cargo audit                 # 期望：仅剩 CVE-2026-119375 (libsqlite3-sys)
cargo test -p factseal-service   # 签名 / 存储 / 服务全部通过
bash scripts/proof_honesty.sh    # 证明收据新鲜度（provenance 已随 Cargo.lock 重签）
```
