# 依赖安全台账（Dependency Security Ledger）

> 跟踪方式：`cargo audit`（RustSec advisory-db）｜最近核查：2026-12-20

## 一、已修复

| ID | 组件（旧） | 问题 | 修复 |
|---|---|---|---|
| RUSTSEC-2026-0620 | curve25519-dalek 4.1.3 | AVX-512 后端标量乘法错误 | 升级 `ed25519-dalek` 2.2 → **3.0**，间接 `curve25519-dalek` → **5.1.0**；`cargo audit` 已消除该项 |
| RUSTSEC-2026-0459（CVE-2026-119375） | libsqlite3-sys 0.30.1（bundled SQLite C） | Medium 6.8；需 `libsqlite3-sys ≥ 0.39` | `sqlx` 元包**无条件**依赖 `sqlx-sqlite`（锁 `<0.38`）。改为 `sqlx-core + sqlx-postgres`（pg 后端已实测），`sqlx-sqlite` 退出依赖图；`rusqlite` 升 **0.44** → `libsqlite3-sys 0.41`（bundled SQLite 已修）。`cargo audit` 现为 **0 项**；SQLite/PG/规模测试与 pg_it 全过 |

修复后 `cargo audit` **0 项**。签名与存储经 `crates/service` 全测试（54 项）、`pg_it` 3/3、百万级链测试验证。

## 二、待处理

无（`cargo audit` 0 项）。后续新增 advisory 时在此登记严重度、阻塞原因与治理路径，禁止用 `ignore` 静默吞掉。

> 复盘：原判断「需弃 sqlx 元包」正确，但要点是 **`sqlx 0.9` 元包无条件依赖 `sqlx-sqlite`**（不只是 feature），
> 而 `sqlx-sqlite` 与 `rusqlite` 都声明 `links="sqlite3"`，二进制只能链一份 → 必须拆包。
> 迁移加载随之从编译期 `migrate!` 改为运行时 `Migrator`：迁移目录由 `FACTSEAL_MIGRATIONS_DIR` 指定，
> 镜像内已 COPY 到 `/opt/factseal/migrations`；仓库内默认回退 `crates/service/migrations` 或 `migrations`。

## 三、复现与验证

```bash
cargo audit                 # 期望：0 vulnerabilities
cargo test -p factseal-service   # 签名 / 存储 / 服务全部通过
bash scripts/proof_honesty.sh    # 证明收据新鲜度（provenance 已随 Cargo.lock 重签）
```
