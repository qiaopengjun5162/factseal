//! SDK 端到端 smoke：对运行中的 factseal-server 发一次 /v1/decide。
//! 用法：cargo run -p factseal-sdk --example smoke -- http://127.0.0.1:8099
use factseal_sdk::{DecideRequest, SdkClient, StdHttpTransport};

fn main() {
    let base = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "http://127.0.0.1:8099".to_string());
    let c = SdkClient::new(StdHttpTransport::new(), base, "default", "alice");
    match c.decide(&DecideRequest {
        op_type: "refund".into(),
        amount_cents: 100,
        contains_pii: false,
    }) {
        Ok(r) => println!("verdict={} seal={}", r.verdict, r.seal),
        Err(e) => {
            eprintln!("sdk error: {e}");
            std::process::exit(1);
        }
    }
}
