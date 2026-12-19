//! 存储工厂：依 env 构造 `Arc<dyn Storage>` + 启动探测（fail-closed）。
//!
//! 决策（design §2.12.3）：`FACTSEAL_STORAGE=postgres|sqlite|auto`（默认 postgres）。
//! - `postgres`：读 `DATABASE_URL` → 建池 → `SELECT 1` → migrate；任一步失败且未开回退 → **启动失败**（绝不放行/降级）。
//! - `sqlite`：直接用 `FACTSEAL_DB`（默认 factseal.db）本地 SQLite。
//! - `auto`：先试 PG，失败则显式回退 SQLite。
//! - `FACTSEAL_ALLOW_SQLITE_FALLBACK=1`：仅此开关允许 postgres 模式失败时回退，并在日志/健康端点标注后端。

use std::sync::Arc;

use super::{SqliteStore, Storage};

/// 返回（存储实现，后端标识）。
pub type Built = (Arc<dyn Storage>, String);

pub async fn build() -> Result<Built, String> {
    let mode = std::env::var("FACTSEAL_STORAGE").unwrap_or_else(|_| "postgres".to_string());
    let allow_fallback = std::env::var("FACTSEAL_ALLOW_SQLITE_FALLBACK")
        .ok()
        .as_deref()
        == Some("1");
    let sqlite_path = std::env::var("FACTSEAL_DB").unwrap_or_else(|_| "factseal.db".to_string());

    match mode.as_str() {
        "sqlite" => open_sqlite(&sqlite_path),
        "postgres" => match open_pg().await {
            Ok(s) => Ok((s, "postgres".to_string())),
            Err(e) => {
                if allow_fallback {
                    eprintln!("[storage] postgres 不可用（{e}），按显式开关回退 sqlite");
                    open_sqlite(&sqlite_path)
                } else {
                    Err(format!(
                        "postgres 不可用且未开启回退（设 FACTSEAL_ALLOW_SQLITE_FALLBACK=1 才允许）：{e}"
                    ))
                }
            }
        },
        "auto" => match open_pg().await {
            Ok(s) => Ok((s, "postgres".to_string())),
            Err(e) => {
                eprintln!("[storage] postgres 不可用（{e}），auto 模式回退 sqlite");
                open_sqlite(&sqlite_path)
            }
        },
        other => Err(format!(
            "未知 FACTSEAL_STORAGE={other}（应为 postgres|sqlite|auto）"
        )),
    }
}

fn open_sqlite(path: &str) -> Result<Built, String> {
    let store = SqliteStore::open(path).map_err(|e| e.to_string())?;
    Ok((Arc::new(store), "sqlite".to_string()))
}

#[cfg(feature = "pg")]
async fn open_pg() -> Result<Arc<dyn Storage>, String> {
    let url = std::env::var("DATABASE_URL").map_err(|_| "缺少 DATABASE_URL".to_string())?;
    let store = super::PgStore::connect(&url)
        .await
        .map_err(|e| e.to_string())?;
    store.ping().await.map_err(|e| e.to_string())?;
    Ok(Arc::new(store))
}

#[cfg(not(feature = "pg"))]
async fn open_pg() -> Result<Arc<dyn Storage>, String> {
    Err("postgres 后端未编译（需以 --features pg 构建）".to_string())
}
