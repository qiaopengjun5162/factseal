//! 百万级审计链规模测试（默认 `#[ignore]`，手动触发；不改 CI 时长）。
//!
//! 运行：
//!   FACTSEAL_CHAIN_SCALE=1000000 cargo test --release -p factseal-service --test chain_scale -- --ignored --nocapture
use std::time::Instant;

use factseal_evidence::chain;
use factseal_service::store::AuditStore;

#[test]
#[ignore = "规模测试（1M 行），手动触发：见文件头"]
fn chain_scale() {
    let n: usize = std::env::var("FACTSEAL_CHAIN_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1_000_000);
    let path = std::env::temp_dir().join(format!("factseal_chain_scale_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let store = AuditStore::open(path.to_str().unwrap()).unwrap();

    let actions: Vec<String> = (0..n).map(|i| format!("scale-test action #{i}")).collect();

    let t0 = Instant::now();
    let entries = store.append_many(&actions, "scale").unwrap();
    let append_s = t0.elapsed().as_secs_f64();
    assert_eq!(entries.len(), n);

    let t1 = Instant::now();
    let all = store.all_by_tenant("scale").unwrap();
    let read_s = t1.elapsed().as_secs_f64();
    assert_eq!(all.len(), n);

    let t2 = Instant::now();
    chain::verify(&all).unwrap();
    let verify_mem_s = t2.elapsed().as_secs_f64();

    let t3 = Instant::now();
    store.verify("scale").unwrap();
    let verify_db_s = t3.elapsed().as_secs_f64();

    let db_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    println!(
        "SCALE n={n} append_s={append_s:.3} read_s={read_s:.3} verify_mem_s={verify_mem_s:.3} \
         verify_db_s={verify_db_s:.3} db_bytes={db_bytes}"
    );
    let _ = std::fs::remove_file(&path);
}
