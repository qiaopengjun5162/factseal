//! PostgreSQL 端到端测试（需真实 PG 实例）。
//! 运行时读取环境变量 FACTSEAL_PG_TEST_URL；未设置则跳过（不阻断离线测试）。
//! 运行：FACTSEAL_PG_TEST_URL=postgres://USER:PASS@127.0.0.1:5432/factseal
//!       cargo test -p factseal-service --features pg --test pg_it
//! 需先以 --features pg 编译（PgStore 仅在 pg feature 下存在）。
#![cfg(feature = "pg")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use factseal_service::storage::{PgStore, SqliteStore, Storage, WorkflowRunRow};

fn url() -> Option<String> {
    std::env::var("FACTSEAL_PG_TEST_URL")
        .ok()
        .filter(|s| !s.is_empty())
}

fn tag(suffix: &str) -> String {
    format!("t_{}_{}", std::process::id(), suffix)
}

#[tokio::test]
async fn migrate_idempotent_concurrent_append_verify() {
    let Some(url) = url() else {
        eprintln!("skip: 未设置 FACTSEAL_PG_TEST_URL");
        return;
    };
    let tenant = tag("chain");
    // 迁移幂等：重复 connect（每次都会 run migrate）。
    let s = Arc::new(PgStore::connect(&url).await.expect("connect"));
    let _s2 = PgStore::connect(&url).await.expect("connect idempotent");

    // 并发 append 20：advisory lock 保证同租户链头串行。
    let mut set = Vec::new();
    for i in 0..20 {
        let s = s.clone();
        let t = tenant.clone();
        set.push(tokio::spawn(async move {
            s.append(&t, &format!("op {i}")).await
        }));
    }
    for h in set {
        h.await.unwrap().unwrap();
    }
    let all = s.all_by_tenant(&tenant).await.unwrap();
    assert_eq!(all.len(), 20, "并发 append 后记录数应为 20");
    let seqs: Vec<u32> = all.iter().map(|e| e.seq).collect();
    assert_eq!(seqs, (1..=20).collect::<Vec<u32>>(), "seq 应无重复无空洞");
    s.verify(&tenant).await.unwrap();
}

#[tokio::test]
async fn double_backend_seal_parity() {
    let Some(url) = url() else {
        eprintln!("skip: 未设置 FACTSEAL_PG_TEST_URL");
        return;
    };
    let tenant = tag("parity");
    let pg = PgStore::connect(&url).await.expect("connect");
    let sq = SqliteStore::open_in_memory().unwrap();
    let action = "refund 5000 -> allow";
    let pg_entry = pg.append(&tenant, action).await.unwrap();
    let sq_entry = sq.append(&tenant, action).await.unwrap();
    // 同输入、同起始（每租户 seq 从 1 起）→ 封签逐字节一致。
    assert_eq!(pg_entry.seq, sq_entry.seq);
    assert_eq!(pg_entry.prev_seal, sq_entry.prev_seal);
    assert_eq!(
        pg_entry.seal, sq_entry.seal,
        "PG 与 SQLite 封签应逐字节一致"
    );
}

#[tokio::test]
async fn workflow_run_idempotent_and_tenant_isolated() {
    let Some(url) = url() else {
        eprintln!("skip: 未设置 FACTSEAL_PG_TEST_URL");
        return;
    };
    let tenant = tag("wf");
    let s = PgStore::connect(&url).await.expect("connect");
    let row = WorkflowRunRow {
        tenant: tenant.clone(),
        workflow_run_id: "run-1".into(),
        overall_verdict: "running".into(),
        receipt_json: "{}".into(),
        workflow_seal: "v1:abc".into(),
        steps_fingerprint: "fp".into(),
        anchor_len: 0,
        anchor_head: "GENESIS".into(),
        created_at: String::new(),
    };
    s.put_workflow_run(&row).await.unwrap();
    let mut done = row.clone();
    done.overall_verdict = "block".into();
    done.anchor_len = 2;
    s.put_workflow_run(&done).await.unwrap();
    let got = s.get_workflow_run(&tenant, "run-1").await.unwrap().unwrap();
    assert_eq!(got.overall_verdict, "block");
    assert_eq!(got.anchor_len, 2);
    // 跨租户天然 None。
    assert!(s
        .get_workflow_run(&format!("{}_other", tenant), "run-1")
        .await
        .unwrap()
        .is_none());
}
