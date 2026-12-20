#![cfg(feature = "pg")]
//! PG 百万级审计链规模测试（默认 `#[ignore]`；用 scripts/bench_chain_pg.sh 触发，脚本负责建库/删库）。
//!
//! 运行：
//!   FACTSEAL_PG_SCALE_URL=postgres://postgres@127.0.0.1:5432/factseal_scale \
//!   FACTSEAL_CHAIN_SCALE=1000000 \
//!   cargo test --release --features pg -p factseal-service --test chain_scale_pg -- --ignored --nocapture
use std::time::Instant;

use factseal_evidence::chain;
use factseal_service::storage::{PgStore, Storage};

#[tokio::test]
#[ignore = "规模测试（PG 1M 行），见文件头 / scripts/bench_chain_pg.sh"]
async fn chain_scale_pg() {
    let Some(url) = std::env::var("FACTSEAL_PG_SCALE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
    else {
        eprintln!("skip: 未设置 FACTSEAL_PG_SCALE_URL");
        return;
    };
    let n: usize = std::env::var("FACTSEAL_CHAIN_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1_000_000);
    let s = PgStore::connect(&url).await.expect("connect");
    let tenant = format!("scale{}", std::process::id());
    let actions: Vec<String> = (0..n).map(|i| format!("scale-test action #{i}")).collect();

    let t0 = Instant::now();
    let entries = s.append_many(&tenant, &actions).await.expect("append_many");
    let append_s = t0.elapsed().as_secs_f64();
    assert_eq!(entries.len(), n);

    let t1 = Instant::now();
    let all = s.all_by_tenant(&tenant).await.expect("all_by_tenant");
    let read_s = t1.elapsed().as_secs_f64();
    assert_eq!(all.len(), n);

    let t2 = Instant::now();
    chain::verify(&all).expect("verify");
    let verify_mem_s = t2.elapsed().as_secs_f64();

    let t3 = Instant::now();
    s.verify(&tenant).await.expect("store require");
    let verify_db_s = t3.elapsed().as_secs_f64();

    println!(
        "SCALE-PG n={n} append_s={append_s:.3} read_s={read_s:.3} \
         verify_mem_s={verify_mem_s:.3} verify_db_s={verify_db_s:.3}"
    );
}
