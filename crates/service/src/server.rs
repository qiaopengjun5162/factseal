//! HTTP/OpenAPI 服务端（axum，**仅服务层**）。**权威判定在服务端**（前端/CLI/MCP 只发起），
//! 每次判定落审计库（复用 store + evidence::chain），响应返回判定+封签+收据。

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use factseal_core::gate::{canonical_op, decide, Decision, OpKind, OperationRequest};
use factseal_core::receipt::{decision_tag, receipt_json};
use factseal_evidence::{seal, SEAL_ALGO_V1};
use serde::{Deserialize, Serialize};

use crate::store::AuditStore;

#[derive(Clone)]
pub struct AppState {
    pub db_path: Arc<String>,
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

pub async fn health() -> &'static str {
    "ok"
}

pub async fn decide_handler(
    State(st): State<AppState>,
    Json(req): Json<DecideReq>,
) -> Result<Json<DecideResp>, StatusCode> {
    let op = OperationRequest {
        kind: OpKind::from_str(&req.op_type),
        amount_cents: req.amount_cents,
        contains_pii: req.contains_pii,
        channel: "http".into(),
    };
    let d = decide(&op);
    let canon = canonical_op(&op);
    let s = seal(canon.as_bytes()).0;
    let tag = decision_tag(&d);
    let receipt = receipt_json(&op, SEAL_ALGO_V1, &s, tag, &d.to_string());

    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    store
        .append(&format!("{} {} -> {}", op.kind.as_str(), op.amount_cents, tag))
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
) -> Result<Json<serde_json::Value>, StatusCode> {
    let store = AuditStore::open(&st.db_path).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let entries = store.all().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let verified = store.verify().is_ok();
    let items: Vec<serde_json::Value> = entries
        .iter()
        .map(|e| serde_json::json!({"seq": e.seq, "seal": e.seal, "action": e.action}))
        .collect();
    let head = store.head().ok();
    Ok(Json(serde_json::json!({
        "verified": verified,
        "count": entries.len(),
        "anchor": head.map(|(len, seal)| serde_json::json!({"len": len, "head_seal": seal})),
        "entries": items
    })))
}

pub fn build(db_path: &str) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/decide", post(decide_handler))
        .route("/audit", get(audit_handler))
        .with_state(AppState { db_path: Arc::new(db_path.to_string()) })
}

pub async fn serve(db_path: &str, addr: &str) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, build(db_path)).await
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_db() -> String {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("factseal_{}_{}.db", std::process::id(), n)).to_string_lossy().to_string()
    }

    #[tokio::test]
    async fn decide_then_audit() {
        let db = temp_db();
        let st = AppState { db_path: Arc::new(db.clone()) };
        let r = decide_handler(
            State(st.clone()),
            Json(DecideReq { op_type: "refund".into(), amount_cents: 5_000_000, contains_pii: false }),
        )
        .await
        .unwrap();
        assert_eq!(r.0.verdict, "block");
        assert!(r.0.seal.starts_with("v1:"));
        // 收据是合法 JSON
        let _: serde_json::Value = serde_json::from_str(&r.0.receipt).unwrap();

        let a = audit_handler(State(st)).await.unwrap();
        assert_eq!(a.0["verified"], serde_json::json!(true));
        assert_eq!(a.0["count"], serde_json::json!(1));

        let _ = std::fs::remove_file(db);
    }
}
