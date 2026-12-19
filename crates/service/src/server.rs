//! HTTP 服务端（axum）：服务端权威判定 + 鉴权 + **策略持久化/版本/回滚** + 审计。
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use factseal_core::gate::{canonical_op, decide_with_policy, OpKind, OperationRequest};
use factseal_core::policy::Policy;
use factseal_core::receipt::{decision_tag, receipt_json};
use factseal_evidence::{seal, SEAL_ALGO_V1};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

use crate::auth::Auth;
use crate::store::AuditStore;
use crate::workflow::{self, WorkflowStep};

#[derive(Clone)]
pub struct AppState {
    pub db_path: Arc<String>,
    pub auth: Arc<Auth>,
    pub policy: Arc<Mutex<Policy>>,
}

#[derive(Debug, Deserialize)]
pub struct DecideReq {
    pub op_type: String,
    pub amount_cents: i64,
    pub contains_pii: bool,
}

#[derive(Debug, Serialize)]
pub struct DecideResp {
    pub verdict: String,
    pub decision: String,
    pub seal: String,
    pub receipt: String,
}

#[derive(Debug, Deserialize)]
pub struct PolicyPut {
    pub toml: String,
    #[serde(default)]
    pub proof_ref: String,
}

#[derive(Debug, Deserialize)]
pub struct RollbackReq {
    pub version: u32,
}

#[derive(Debug, Serialize)]
pub struct PolicyView {
    pub version: u32,
    pub refund_cap_cents: i64,
    pub cmd_enabled: bool,
    pub allowed_ops: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct VersionView {
    pub version: u32,
    pub created_at: String,
    pub proof_ref: String,
}

fn tenant_user(h: &HeaderMap) -> (String, String) {
    let get = |k: &str| {
        h.get(k)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string()
    };
    let mut t = get("x-tenant");
    if t.is_empty() {
        t = "default".to_string();
    }
    let mut u = get("x-user");
    if u.is_empty() {
        u = "anonymous".to_string();
    }
    (t, u)
}

pub async fn health() -> &'static str {
    "ok"
}

pub async fn decide_handler(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<DecideReq>,
) -> Result<Json<DecideResp>, StatusCode> {
    let (tenant, user) = tenant_user(&headers);
    match st.auth.can("tenant", &tenant, "member", &user) {
        Ok(true) => {}
        Ok(false) | Err(_) => return Err(StatusCode::FORBIDDEN),
    }
    let op = OperationRequest {
        kind: OpKind::from_str(&req.op_type),
        amount_cents: req.amount_cents,
        contains_pii: req.contains_pii,
        channel: "http".into(),
    };
    let d = {
        let p = st
            .policy
            .lock()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        decide_with_policy(&op, &p)
    };
    let canon = canonical_op(&op);
    let s = seal(canon.as_bytes()).0;
    let tag = decision_tag(&d);
    let receipt = receipt_json(&op, SEAL_ALGO_V1, &s, tag, &d.to_string());
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    store
        .append(
            &format!("{} {} -> {}", op.kind.as_str(), op.amount_cents, tag),
            &tenant,
        )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(DecideResp {
        verdict: tag.to_string(),
        decision: d.to_string(),
        seal: format!("{SEAL_ALGO_V1}:{s}"),
        receipt,
    }))
}

pub async fn audit_handler(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let (tenant, _) = tenant_user(&headers);
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let entries = store
        .all_by_tenant(&tenant)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let verified = store.verify().is_ok();
    let items: Vec<serde_json::Value> = entries
        .iter()
        .map(|e| serde_json::json!({"seq":e.seq,"seal":e.seal,"action":e.action}))
        .collect();
    let head = store.head().ok();
    Ok(Json(
        serde_json::json!({"tenant":tenant,"verified":verified,"count":entries.len(),
        "anchor": head.map(|(len,seal)| serde_json::json!({"len":len,"head_seal":seal})), "entries": items}),
    ))
}

fn view_of(version: u32, p: &Policy) -> PolicyView {
    PolicyView {
        version,
        refund_cap_cents: p.refund_cap_cents,
        cmd_enabled: p.cmd_enabled,
        allowed_ops: p.allowed_ops.clone(),
    }
}

pub async fn get_policy(State(st): State<AppState>) -> Result<Json<PolicyView>, StatusCode> {
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let ver = store
        .current_policy()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|(v, _, _)| v)
        .unwrap_or(0);
    let p = st
        .policy
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(view_of(ver, &p)))
}

pub async fn put_policy(
    State(st): State<AppState>,
    Json(body): Json<PolicyPut>,
) -> Result<Json<PolicyView>, StatusCode> {
    let p = Policy::parse(&body.toml).map_err(|_| StatusCode::BAD_REQUEST)?;
    // 发布门禁：必须声明证明引用（proof_ref），否则拒绝发布
    if body.proof_ref.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let ver = store
        .save_policy(&body.toml, &body.proof_ref)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    *st.policy
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? = p.clone();
    Ok(Json(view_of(ver, &p)))
}

pub async fn policy_versions(
    State(st): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let vs = store
        .policy_versions()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let items: Vec<VersionView> = vs
        .into_iter()
        .map(|(version, created_at, proof_ref)| VersionView {
            version,
            created_at,
            proof_ref,
        })
        .collect();
    Ok(Json(serde_json::json!({ "versions": items })))
}

pub async fn rollback(
    State(st): State<AppState>,
    Json(body): Json<RollbackReq>,
) -> Result<Json<PolicyView>, StatusCode> {
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let toml = store
        .policy_toml(body.version)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let p = Policy::parse(&toml).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let ver = store
        .save_policy(&toml, &format!("rollback<-v{}", body.version))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    *st.policy
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)? = p.clone();
    Ok(Json(view_of(ver, &p)))
}

#[derive(Debug, Deserialize)]
pub struct WorkflowStepReq {
    pub label: String,
    pub op_type: String,
    pub amount_cents: i64,
    pub contains_pii: bool,
}
#[derive(Debug, Deserialize)]
pub struct WorkflowReq {
    pub steps: Vec<WorkflowStepReq>,
}

pub async fn workflow_check(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<WorkflowReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let (tenant, user) = tenant_user(&headers);
    match st.auth.can("tenant", &tenant, "member", &user) {
        Ok(true) => {}
        Ok(false) | Err(_) => return Err(StatusCode::FORBIDDEN),
    }
    let policy = st
        .policy
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .clone();
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let chain_in = store
        .all_by_tenant(&tenant)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let wsteps: Vec<WorkflowStep> = body
        .steps
        .iter()
        .map(|x| WorkflowStep {
            label: x.label.clone(),
            op_type: x.op_type.clone(),
            amount_cents: x.amount_cents,
            contains_pii: x.contains_pii,
        })
        .collect();
    let (res, _ch) = workflow::run(&tenant, &wsteps, &policy, &chain_in);
    // 逐步落库（仅实际执行的步）
    for (so, sr) in wsteps.iter().zip(res.steps.iter()) {
        if sr.verdict != "SKIPPED" {
            store
                .append(
                    &format!("[{}] {} {} -> {}", tenant, so.label, so.op_type, sr.verdict),
                    &tenant,
                )
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
    }
    let steps_json: Vec<serde_json::Value> = res
        .steps
        .iter()
        .map(|x| {
            serde_json::json!({
                "seq": x.seq, "label": x.label, "verdict": x.verdict, "seal": x.seal
            })
        })
        .collect();
    Ok(Json(serde_json::json!({
        "verdict": res.verdict.tag(),
        "overall_seal": res.overall_seal,
        "receipt": res.receipt,
        "steps": steps_json,
        "anchor": res.anchor.map(|a| serde_json::json!({"len": a.len, "head_seal": a.head_seal})),
    })))
}

pub fn build(db_path: &str) -> Result<Router, String> {
    let mut auth = Auth::new_default()?;
    auth.grant("tenant:default#member@user:alice")?;
    auth.grant("tenant:default#member@user:bob")?;
    auth.grant("tenant:other#member@user:bob")?;
    // 启动从库加载最新策略
    let store = AuditStore::open(db_path).map_err(|e| e.to_string())?;
    let policy = match store.current_policy().map_err(|e| e.to_string())? {
        Some((_, toml, _)) => Policy::parse(&toml).unwrap_or_default(),
        None => Policy::default(),
    };
    let state = AppState {
        db_path: Arc::new(db_path.to_string()),
        auth: Arc::new(auth),
        policy: Arc::new(Mutex::new(policy)),
    };
    Ok(Router::new()
        .route("/health", get(health))
        .route("/decide", post(decide_handler))
        .route("/audit", get(audit_handler))
        .route("/policy", get(get_policy).put(put_policy))
        .route("/policy/versions", get(policy_versions))
        .route("/policy/rollback", post(rollback))
        .route("/workflow/check", post(workflow_check))
        .with_state(state)
        .layer(CorsLayer::permissive()))
}

pub async fn serve(db_path: &str, addr: &str) -> std::io::Result<()> {
    let app = build(db_path).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use axum::http::HeaderValue;
    use std::time::{SystemTime, UNIX_EPOCH};

    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    fn temp_db() -> String {
        let c = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("fsv_{}_{}_{}.db", std::process::id(), n, c))
            .to_string_lossy()
            .to_string()
    }
    fn state(db: &str) -> AppState {
        let mut a = Auth::new_default().unwrap();
        a.grant("tenant:default#member@user:alice").unwrap();
        a.grant("tenant:other#member@user:bob").unwrap();
        AppState {
            db_path: Arc::new(db.to_string()),
            auth: Arc::new(a),
            policy: Arc::new(Mutex::new(Policy::default())),
        }
    }
    fn headers(u: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("x-tenant", HeaderValue::from_static("default"));
        h.insert("x-user", HeaderValue::from_str(u).unwrap());
        h
    }

    #[tokio::test]
    async fn auth_member_allowed_nonmember_403() {
        let db = temp_db();
        let st = state(&db);
        let ok = decide_handler(
            State(st.clone()),
            headers("alice"),
            Json(DecideReq {
                op_type: "refund".into(),
                amount_cents: 5_000_000,
                contains_pii: false,
            }),
        )
        .await;
        assert_eq!(ok.unwrap().0.verdict, "block");
        let denied = decide_handler(
            State(st),
            headers("mallory"),
            Json(DecideReq {
                op_type: "refund".into(),
                amount_cents: 100,
                contains_pii: false,
            }),
        )
        .await;
        assert_eq!(denied.err(), Some(StatusCode::FORBIDDEN));
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn policy_versions_rollback_persist() {
        let db = temp_db();
        let st = state(&db);
        let v1 = put_policy(
            State(st.clone()),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 7000000\nallowed_ops = refund,export\n".into(),
                proof_ref: "p1".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(v1.0.version, 1);
        assert_eq!(v1.0.refund_cap_cents, 7_000_000);
        let v2 = put_policy(
            State(st.clone()),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 2000000\nallowed_ops = refund\n".into(),
                proof_ref: "p2".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(v2.0.version, 2);
        let vs = policy_versions(State(st.clone())).await.unwrap();
        assert_eq!(vs.0["versions"].as_array().unwrap().len(), 2);
        let rb = rollback(State(st.clone()), Json(RollbackReq { version: 1 }))
            .await
            .unwrap();
        assert_eq!(rb.0.version, 3);
        assert_eq!(rb.0.refund_cap_cents, 7_000_000);
        // 持久化：重新打开库读到 v3
        let store = AuditStore::open(&db).unwrap();
        let (cv, _, _) = store.current_policy().unwrap().unwrap();
        assert_eq!(cv, 3);
        let _ = std::fs::remove_file(db);
    }
    #[tokio::test]
    async fn audit_filters_by_tenant() {
        let db = temp_db();
        let st = state(&db);
        decide_handler(
            State(st.clone()),
            headers("alice"),
            Json(DecideReq {
                op_type: "refund".into(),
                amount_cents: 5000,
                contains_pii: false,
            }),
        )
        .await
        .ok();
        let mut hb = HeaderMap::new();
        hb.insert("x-tenant", HeaderValue::from_static("other"));
        hb.insert("x-user", HeaderValue::from_str("bob").unwrap());
        decide_handler(
            State(st.clone()),
            hb,
            Json(DecideReq {
                op_type: "refund".into(),
                amount_cents: 100,
                contains_pii: false,
            }),
        )
        .await
        .ok();
        let a = audit_handler(State(st.clone()), headers("alice"))
            .await
            .unwrap();
        assert_eq!(a.0["count"], 1);
        assert_eq!(a.0["tenant"], "default");
        let mut ho = HeaderMap::new();
        ho.insert("x-tenant", HeaderValue::from_static("other"));
        ho.insert("x-user", HeaderValue::from_str("bob").unwrap());
        let b = audit_handler(State(st), ho).await.unwrap();
        assert_eq!(b.0["count"], 1);
        assert_eq!(b.0["tenant"], "other");
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn policy_requires_proof_ref() {
        let db = temp_db();
        let st = state(&db);
        let bad = put_policy(
            State(st.clone()),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 1000000\n".into(),
                proof_ref: "".into(),
            }),
        )
        .await;
        assert_eq!(bad.err(), Some(StatusCode::BAD_REQUEST));
        let ok = put_policy(
            State(st),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 1000000\n".into(),
                proof_ref: "parity:50/50".into(),
            }),
        )
        .await;
        assert!(ok.is_ok());
        let _ = std::fs::remove_file(db);
    }
    #[tokio::test]
    async fn workflow_check_three_steps_blocks() {
        let db = temp_db();
        let st = state(&db);
        let body = WorkflowReq {
            steps: vec![
                WorkflowStepReq {
                    label: "审批".into(),
                    op_type: "refund".into(),
                    amount_cents: 0,
                    contains_pii: false,
                },
                WorkflowStepReq {
                    label: "退款".into(),
                    op_type: "refund".into(),
                    amount_cents: 5_000_000,
                    contains_pii: false,
                },
                WorkflowStepReq {
                    label: "通知".into(),
                    op_type: "export".into(),
                    amount_cents: 0,
                    contains_pii: false,
                },
            ],
        };
        let r = workflow_check(State(st.clone()), headers("alice"), Json(body))
            .await
            .unwrap();
        assert_eq!(r.0["verdict"], "block");
        assert_eq!(r.0["steps"][2]["verdict"], "SKIPPED");
        // 只落 2 条链
        let store = AuditStore::open(&db).unwrap();
        assert_eq!(store.all_by_tenant("default").unwrap().len(), 2);
        let _ = std::fs::remove_file(db);
    }
}
