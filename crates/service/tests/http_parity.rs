//! 三端 + HTTP 一致性（20.2）：以 in-process axum `build_router` 调 `/v1/decide`，
//! 断言 HTTP 端返回的 verdict/seal 与单核 `core::decide` + `evidence::seal` 完全一致。
//! （CLI==core 由 golden 保证；本测试补齐 HTTP==core，从而三端+HTTP 同源。）
use std::sync::{Arc, Mutex};

use factseal_core::gate::{canonical_op, decide_with_policy, OpKind, OperationRequest};
use factseal_core::policy::Policy;
use factseal_core::receipt::decision_tag;
use factseal_evidence::{seal, SEAL_ALGO_V1};
use factseal_service::auth::Auth;
use factseal_service::credentials::{AuthMode, CredentialStore};
use factseal_service::observe::{Metrics, RateLimiter};
use factseal_service::resilience::{BreakerConfig, CircuitBreaker};
use factseal_service::server::{build_router, AppState};
use factseal_service::storage::SqliteStore;
use tower::ServiceExt;

#[tokio::test]
async fn http_decide_matches_core_kernel_and_seal() {
    let mut auth = Auth::new_default().unwrap();
    auth.grant("tenant:default#member@user:alice").unwrap();
    let state = AppState {
        storage: Arc::new(SqliteStore::open_in_memory().unwrap()),
        auth: Arc::new(auth),
        policy: Arc::new(Mutex::new(Policy::default())),
        breaker: Arc::new(Mutex::new(CircuitBreaker::new(BreakerConfig::default()))),
        metrics: Arc::new(Metrics::new()),
        limiter: Arc::new(RateLimiter::new(1000, 1)),
        creds: Arc::new(CredentialStore::empty()),
        caps: Arc::new(factseal_service::capability::CapabilityStore::permissive()),
        auth_mode: AuthMode::Header,
        backend: "sqlite".into(),
    };
    let app = build_router(state);

    for (amount, pii) in [(5_000_000i64, false), (1000, false), (0, true)] {
        let body =
            format!("{{\"op_type\":\"refund\",\"amount_cents\":{amount},\"contains_pii\":{pii}}}");
        let req = axum::http::Request::builder()
            .method("POST")
            .uri("/v1/decide")
            .header("content-type", "application/json")
            .header("x-tenant", "default")
            .header("x-user", "alice")
            .body(axum::body::Body::from(body))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), 200, "amount={amount}");
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        // 与单核一致（handler 用 channel="http"，用 Policy::default()）。
        let op = OperationRequest {
            kind: OpKind::Refund,
            amount_cents: amount,
            contains_pii: pii,
            channel: "http".into(),
        };
        let d = decide_with_policy(&op, &Policy::default());
        let s = seal(canonical_op(&op).as_bytes()).0;
        assert_eq!(
            v["verdict"],
            decision_tag(&d),
            "verdict 不一致 amount={amount}"
        );
        assert_eq!(
            v["seal"],
            format!("{SEAL_ALGO_V1}:{s}"),
            "seal 不一致 amount={amount}"
        );
    }
}
