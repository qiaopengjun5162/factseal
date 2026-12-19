//! 鉴真·合规闸门 服务端二进制。
//! env：
//!   FACTSEAL_ADDR  监听地址（默认 127.0.0.1:8099）
//!   FACTSEAL_STORAGE  postgres|sqlite|auto（默认 postgres，fail-closed）
//!   DATABASE_URL   postgres 连接串（postgres/auto 模式）
//!   FACTSEAL_DB    SQLite 文件路径（sqlite 模式 / auto 回退，默认 factseal.db）
//!   FACTSEAL_ALLOW_SQLITE_FALLBACK=1  允许 postgres 失败时回退 SQLite
#[tokio::main]
async fn main() {
    let addr = std::env::var("FACTSEAL_ADDR").unwrap_or_else(|_| "127.0.0.1:8099".to_string());
    eprintln!("factseal-server listening on {addr}");
    if let Err(e) = factseal_service::server::serve(&addr).await {
        eprintln!("server error: {e}");
        std::process::exit(1);
    }
}
