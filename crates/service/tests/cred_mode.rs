//! 3.5 凭据接入 HTTP 鉴别集成测试：credential 模式 401 + 身份取自凭据、忽略伪造头。
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::Request;
use factseal_core::policy::Policy;
use factseal_service::auth::Auth;
use factseal_service::credentials::{issue, AuthMode, CredentialStore};
use factseal_service::observe::{Metrics, RateLimiter};
use factseal_service::resilience::{BreakerConfig, CircuitBreaker};
use factseal_service::server::{build_router, AppState};
use factseal_service::storage::SqliteStore;
use tower::ServiceExt;

#[tokio::test]
async fn credential_mode_401_then_identity_ignores_spoof() {
    let mut auth = Auth::new_default().unwrap();
    auth.grant("tenant:default#member@user:alice").unwrap();
    let cred = issue("alice", "default", "s3cret");
    let creds = Arc::new(CredentialStore::from_credentials(vec![cred]));
    let state = AppState {
        storage: Arc::new(SqliteStore::open_in_memory().unwrap()),
        auth: Arc::new(auth),
        policy: Arc::new(Mutex::new(Policy::default())),
        breaker: Arc::new(Mutex::new(CircuitBreaker::new(BreakerConfig::default()))),
        metrics: Arc::new(Metrics::new()),
        limiter: Arc::new(RateLimiter::new(1000, 1)),
        creds,
        caps: Arc::new(factseal_service::capability::CapabilityStore::permissive()),
        auth_mode: AuthMode::Credential,
        backend: "sqlite".into(),
    };
    let app = build_router(state);
    let body = "{\"op_type\":\"refund\",\"amount_cents\":100,\"contains_pii\":false}";

    // 探针端点免凭据（部署/K8s 探针无法携带 Authorization）；/metrics 仍需认证。
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), 200, "credential 模式下 /healthz 不应要求凭据");
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), 401, "credential 模式下 /metrics 仍须认证");

    // 无 Authorization → 401（未认证）
    let req = Request::builder()
        .method("POST")
        .uri("/decide")
        .header("content-type", "application/json")
        .header("x-tenant", "default")
        .header("x-user", "alice")
        .body(Body::from(body))
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), 401, "无凭据必须 401（即便伪造了头）");

    // 有效凭据 + 伪造 x-tenant=other/x-user=alice → 身份取自凭据(default/alice) → 200
    // （若未忽略伪造头，则 other 下无 alice 成员 → 会 403）
    let req = Request::builder()
        .method("POST")
        .uri("/decide")
        .header("content-type", "application/json")
        .header("x-tenant", "other")
        .header("x-user", "alice")
        .header("authorization", "Bearer alice.s3cret")
        .body(Body::from(body))
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), 200, "有效凭据应通过且忽略伪造租户头");
}
