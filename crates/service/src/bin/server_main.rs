//! 鉴真·合规闸门 服务端二进制。env: FACTSEAL_DB(默认 factseal.db) / FACTSEAL_ADDR(默认 127.0.0.1:8099)。
#[tokio::main]
async fn main() {
    let db = std::env::var("FACTSEAL_DB").unwrap_or_else(|_| "factseal.db".to_string());
    let addr = std::env::var("FACTSEAL_ADDR").unwrap_or_else(|_| "127.0.0.1:8099".to_string());
    eprintln!("factseal-server listening on {addr} (db={db})");
    if let Err(e) = factseal_service::server::serve(&db, &addr).await {
        eprintln!("server error: {e}");
        std::process::exit(1);
    }
}
