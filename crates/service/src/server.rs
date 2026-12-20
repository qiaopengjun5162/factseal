//! HTTP 服务端（axum）：权威判定 + 鉴权 + 策略持久化/版本/回滚 + 审计 + WorkflowGuard。
//! AppState 持 `Arc<dyn Storage>`（异步契约）；`backend` 标注当前存储后端。
//!
//! 9.2/18.2/18.5：统一 `ApiError`→`IntoResponse`（错误恒非 allow）、请求级超时(504)、
//! panic 兜底(500)、SIGTERM 优雅关闭、固定窗口限流(429)、熔断准入(短路→503 绝不 allow)、指标。
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Path, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use factseal_core::gate::{canonical_op, decide_with_policy, OpKind, OperationRequest};
use factseal_core::policy::Policy;
use factseal_core::receipt::{decision_tag, receipt_json};
use factseal_evidence::{seal, SEAL_ALGO_V1};
use serde::{Deserialize, Serialize};
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::cors::CorsLayer;

use crate::alerts::{evaluate, AlertConfig, MetricsSnapshot};
use crate::auth::Auth;
use crate::capability::{Action, CapabilityStore, CapsObject};
use crate::credentials::{AuthMode, CredentialStore};
use crate::observe::{Metrics, RateLimiter};
use crate::resilience::{Admission, BreakerConfig, CircuitBreaker, CircuitState};
use crate::storage::{SqliteStore, Storage, StoreError};
use crate::workflow::{self, WorkflowStep};

/// 请求级超时（18.2）：须大于语句级超时（storage 3s）；超时返回 504，绝不 allow。
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// 统一 API 错误（9.2 / E13）：经 `IntoResponse` 映射标准状态码；错误响应**不含 verdict、恒非 allow**。
#[derive(Debug)]
pub enum ApiError {
    Unauthorized,
    Forbidden,
    BadRequest,
    /// run_id 复用但 steps 不同（幂等键冲突）：409，绝不返回旧结论。
    Conflict,
    NotFound,
    TooManyRequests,
    Unavailable,
    Timeout,
    Internal,
}

impl ApiError {
    pub fn status(&self) -> StatusCode {
        match self {
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden => StatusCode::FORBIDDEN,
            ApiError::BadRequest => StatusCode::BAD_REQUEST,
            ApiError::Conflict => StatusCode::CONFLICT,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            ApiError::Timeout => StatusCode::GATEWAY_TIMEOUT,
            ApiError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let code = self.status();
        let reason = code.canonical_reason().unwrap_or("error");
        (code, Json(serde_json::json!({ "error": reason }))).into_response()
    }
}

impl From<StoreError> for ApiError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::Unavailable(_) => ApiError::Unavailable,
            StoreError::Chain(_) | StoreError::Db(_) | StoreError::Internal(_) => {
                ApiError::Internal
            }
            #[cfg(feature = "pg")]
            StoreError::Sqlx(_) => ApiError::Internal,
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub storage: Arc<dyn Storage>,
    pub auth: Arc<Auth>,
    pub policy: Arc<Mutex<Policy>>,
    pub breaker: Arc<Mutex<CircuitBreaker>>,
    pub metrics: Arc<Metrics>,
    pub limiter: Arc<RateLimiter>,
    pub creds: Arc<CredentialStore>,
    /// Capability 细粒度授权（对象 × 读/建议/改 × 约束交集）。
    pub caps: Arc<CapabilityStore>,
    pub auth_mode: AuthMode,
    /// 当前存储后端标识（`sqlite` / `postgres`），供健康/就绪端点标注。
    pub backend: String,
}

// ---- 熔断准入 / 成败记录（18.5：短路一律 fail-closed，绝不 allow）----
fn breaker_gate(st: &AppState) -> Result<(), ApiError> {
    let now = Instant::now();
    let adm = st
        .breaker
        .lock()
        .map_err(|_| ApiError::Internal)?
        .allow(now);
    if let Admission::ShortCircuit(_) = adm {
        st.metrics
            .short_circuit_total
            .fetch_add(1, Ordering::Relaxed);
        st.metrics.breaker_state.store(1, Ordering::Relaxed);
        return Err(ApiError::Unavailable);
    }
    Ok(())
}

fn record_success(st: &AppState) {
    if let Ok(mut b) = st.breaker.lock() {
        b.on_success(Instant::now());
    }
    st.metrics.breaker_state.store(0, Ordering::Relaxed);
}

fn record_failure(st: &AppState) {
    st.metrics
        .storage_failures_total
        .fetch_add(1, Ordering::Relaxed);
    let mut opened = false;
    if let Ok(mut b) = st.breaker.lock() {
        b.on_failure(Instant::now());
        opened = matches!(b.state(), CircuitState::Open);
    }
    if opened {
        st.metrics
            .circuit_open_total
            .fetch_add(1, Ordering::Relaxed);
        st.metrics.breaker_state.store(1, Ordering::Relaxed);
    }
}

/// 入口治理中间件（9.2）：限流(429) + 租户/鉴权(403) 下沉到中间件链，失败一律 fail-closed。
async fn governance_mw(State(st): State<AppState>, mut req: Request, next: Next) -> Response {
    // 存活/就绪探针不参与凭据认证（探针无法携带凭据）；其余端点认证先于限流。
    let is_probe = matches!(req.uri().path(), "/healthz" | "/readyz");
    // 认证先于限流（3.5）：credential 模式先校验 Authorization，身份取自凭据并覆盖写回头。
    if st.auth_mode == AuthMode::Credential && !is_probe {
        let header = req
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        match st.creds.authenticate(header) {
            Ok(cred) => {
                let t = axum::http::HeaderValue::from_str(&cred.tenant);
                let u = axum::http::HeaderValue::from_str(&cred.id);
                match (t, u) {
                    (Ok(t), Ok(u)) => {
                        req.headers_mut().remove("x-tenant");
                        req.headers_mut().remove("x-user");
                        req.headers_mut().insert("x-tenant", t);
                        req.headers_mut().insert("x-user", u);
                    }
                    _ => {
                        let _ = st
                            .storage
                            .append("__auth__", "auth_failure invalid credential")
                            .await;
                        return StatusCode::UNAUTHORIZED.into_response();
                    }
                }
            }
            Err(_) => {
                let _ = st
                    .storage
                    .append("__auth__", "auth_failure invalid credential")
                    .await;
                return StatusCode::UNAUTHORIZED.into_response();
            }
        }
    }
    if !st.limiter.check() {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({ "error": "too_many_requests" })),
        )
            .into_response();
    }
    let path = req.uri().path().to_string();
    if path.ends_with("/decide") || path.ends_with("/workflow/check") {
        let (tenant, user) = tenant_user(req.headers());
        match st.auth.can("tenant", &tenant, "member", &user) {
            Ok(true) => {}
            _ => {
                let user_s: String = user.chars().filter(|c| !c.is_control()).collect();
                let _ = st
                    .storage
                    .append(&tenant, &format!("auth_failure user={user_s}"))
                    .await;
                return StatusCode::FORBIDDEN.into_response();
            }
        }
    }
    next.run(req).await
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
#[derive(Debug, Deserialize)]
pub struct ConfigPut {
    pub value: String,
    #[serde(default)]
    pub updated_by: String,
}
#[derive(Debug, Deserialize)]
pub struct ConfigRollback {
    pub version: u32,
    #[serde(default)]
    pub updated_by: String,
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
    #[serde(default)]
    pub run_id: Option<String>,
}

/// 细粒度能力校验：不足 → 403（fail-closed，绝不返回判定结果）。
fn require_cap(
    st: &AppState,
    tenant: &str,
    user: &str,
    obj: CapsObject,
    act: Action,
    amount: Option<i64>,
) -> Result<(), ApiError> {
    if st.caps.check(tenant, user, obj, act, amount) {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

pub fn tenant_user(h: &HeaderMap) -> (String, String) {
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

pub async fn healthz() -> &'static str {
    "ok"
}

/// Prometheus 指标导出（18.5 埋点）。
pub async fn metrics_handler(State(st): State<AppState>) -> String {
    st.metrics.to_prometheus()
}

/// 告警评估端点（6.4）：基于当前指标快照输出触发的告警。
pub async fn alerts_handler(State(st): State<AppState>) -> Json<serde_json::Value> {
    let m = &st.metrics;
    let snap = MetricsSnapshot {
        allow: m.verdict_allow.load(Ordering::Relaxed),
        block: m.verdict_block.load(Ordering::Relaxed),
        review: m.verdict_review.load(Ordering::Relaxed),
        storage_failures: m.storage_failures_total.load(Ordering::Relaxed),
        proof_failures: m.proof_failures_total.load(Ordering::Relaxed),
        hook_alive: m.hook_alive.load(Ordering::Relaxed),
        breaker_open: m.breaker_state.load(Ordering::Relaxed) == 1,
    };
    let alerts: Vec<&str> = evaluate(&snap, &AlertConfig::default())
        .iter()
        .map(|a| a.as_str())
        .collect();
    Json(serde_json::json!({ "alerts": alerts }))
}

/// 请求级超时中间件（18.2）：超时返回 504（fail-closed，绝不落到 allow）。
async fn timeout_504(req: Request, next: Next) -> Response {
    match tokio::time::timeout(REQUEST_TIMEOUT, next.run(req)).await {
        Ok(resp) => resp,
        Err(_) => {
            let body = serde_json::json!({ "error": "gateway_timeout" });
            (StatusCode::GATEWAY_TIMEOUT, Json(body)).into_response()
        }
    }
}

/// 结构化访问日志中间件（6.2）：trace/tenant/verdict/latency，脱敏（不记录请求体）。
static REQ_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
async fn access_log(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let start = Instant::now();
    let trace = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string())
        .unwrap_or_else(|| format!("req-{}", REQ_ID.fetch_add(1, Ordering::Relaxed)));
    let tenant = req
        .headers()
        .get("x-tenant")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default")
        .to_string();
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let mut resp = next.run(req).await;
    let status = resp.status().as_u16();
    let verdict = resp
        .headers()
        .get("x-factseal-verdict")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string();
    if let Ok(hv) = axum::http::HeaderValue::from_str(&trace) {
        resp.headers_mut().insert("x-request-id", hv);
    }
    let ms = start.elapsed().as_millis();
    st.metrics.observe_latency(ms as u64);
    st.metrics.record_status(status);
    eprintln!(
        "{{\"trace\":\"{trace}\",\"tenant\":\"{tenant}\",\"method\":\"{method}\",\"path\":\"{path}\",\"status\":{status},\"verdict\":\"{verdict}\",\"latency_ms\":{ms}}}"
    );
    resp
}

/// 凭据/授权关系（9.3：只读展示当前授权，便于运维核对）。
pub async fn credentials_handler(State(st): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "credentials": st.auth.grants() }))
}

/// 就绪探针：store 连通性 + active 策略可加载；未就绪返回 503（fail-closed，不进入判定）。
pub async fn readyz(State(st): State<AppState>) -> (StatusCode, Json<serde_json::Value>) {
    let store_ok = st.storage.head("__readiness__").await.is_ok();
    let policy_ok = st.policy.lock().is_ok();
    let ready = store_ok && policy_ok;
    st.metrics
        .hook_alive
        .store(if ready { 1 } else { 0 }, Ordering::Relaxed);
    let code = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        code,
        Json(serde_json::json!({
            "status": if ready { "ready" } else { "not_ready" },
            "backend": st.backend,
            "store": store_ok,
            "policy": policy_ok,
        })),
    )
}

pub async fn decide_handler(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<DecideReq>,
) -> Result<(HeaderMap, Json<DecideResp>), ApiError> {
    if !st.limiter.check() {
        return Err(ApiError::TooManyRequests);
    }
    st.metrics.requests_total.fetch_add(1, Ordering::Relaxed);
    let (tenant, user) = tenant_user(&headers);
    match st.auth.can("tenant", &tenant, "member", &user) {
        Ok(true) => {}
        Ok(false) | Err(_) => return Err(ApiError::Forbidden),
    }
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Decide,
        Action::Suggest,
        Some(req.amount_cents),
    )?;
    breaker_gate(&st)?;
    let op = OperationRequest {
        kind: OpKind::from_str(&req.op_type),
        amount_cents: req.amount_cents,
        contains_pii: req.contains_pii,
        channel: "http".into(),
    };
    let d = {
        let p = st.policy.lock().map_err(|_| ApiError::Internal)?;
        decide_with_policy(&op, &p)
    };
    let canon = canonical_op(&op);
    let s = seal(canon.as_bytes()).0;
    let tag = decision_tag(&d);
    st.metrics.record_verdict(tag);
    let receipt = receipt_json(&op, SEAL_ALGO_V1, &s, tag, &d.to_string());
    match st
        .storage
        .append(
            &tenant,
            &format!("{} {} -> {}", op.kind.as_str(), op.amount_cents, tag),
        )
        .await
    {
        Ok(_) => record_success(&st),
        Err(e) => {
            record_failure(&st);
            return Err(ApiError::from(e));
        }
    }
    let mut hdrs = HeaderMap::new();
    if let Ok(hv) = axum::http::HeaderValue::from_str(tag) {
        hdrs.insert("x-factseal-verdict", hv);
    }
    Ok((
        hdrs,
        Json(DecideResp {
            verdict: tag.to_string(),
            decision: d.to_string(),
            seal: format!("{SEAL_ALGO_V1}:{s}"),
            receipt,
        }),
    ))
}

pub async fn audit_handler(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(&st, &tenant, &user, CapsObject::Audit, Action::Read, None)?;
    let entries = st
        .storage
        .all_by_tenant(&tenant)
        .await
        .map_err(ApiError::from)?;
    let verified = st.storage.verify(&tenant).await.is_ok();
    let items: Vec<serde_json::Value> = entries
        .iter()
        .map(|e| serde_json::json!({"seq":e.seq,"seal":e.seal,"action":e.action}))
        .collect();
    let head = st.storage.head(&tenant).await.ok();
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

pub async fn get_policy(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<PolicyView>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(&st, &tenant, &user, CapsObject::Policy, Action::Read, None)?;
    let ver = st
        .storage
        .current_policy(&tenant)
        .await
        .map_err(ApiError::from)?
        .map(|(v, _, _)| v)
        .unwrap_or(0);
    let p = st.policy.lock().map_err(|_| ApiError::Internal)?;
    Ok(Json(view_of(ver, &p)))
}

pub async fn put_policy(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PolicyPut>,
) -> Result<Json<PolicyView>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Policy,
        Action::Modify,
        None,
    )?;
    let p = Policy::parse(&body.toml).map_err(|_| ApiError::BadRequest)?;
    if body.proof_ref.trim().is_empty() {
        return Err(ApiError::BadRequest);
    }
    let ver = st
        .storage
        .save_policy(&tenant, &body.toml, &body.proof_ref)
        .await
        .map_err(ApiError::from)?;
    *st.policy.lock().map_err(|_| ApiError::Internal)? = p.clone();
    Ok(Json(view_of(ver, &p)))
}

pub async fn policy_versions(
    State(st): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(&st, &tenant, &user, CapsObject::Policy, Action::Read, None)?;
    let vs = st
        .storage
        .policy_versions(&tenant)
        .await
        .map_err(ApiError::from)?;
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
    headers: HeaderMap,
    Json(body): Json<RollbackReq>,
) -> Result<Json<PolicyView>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Policy,
        Action::Modify,
        None,
    )?;
    let toml = st
        .storage
        .policy_toml(&tenant, body.version)
        .await
        .map_err(ApiError::from)?
        .ok_or(ApiError::NotFound)?;
    let p = Policy::parse(&toml).map_err(|_| ApiError::Internal)?;
    let ver = st
        .storage
        .save_policy(&tenant, &toml, &format!("rollback<-v{}", body.version))
        .await
        .map_err(ApiError::from)?;
    *st.policy.lock().map_err(|_| ApiError::Internal)? = p.clone();
    Ok(Json(view_of(ver, &p)))
}

/// steps 指纹（sha256 hex）：幂等键 run_id 必须与 steps 绑定，防止「换 steps 复用旧 run_id」绕过。
fn steps_fingerprint(steps: &[WorkflowStepReq]) -> String {
    let joined = steps
        .iter()
        .map(|x| {
            format!(
                "{}|{}|{}|{}",
                x.label, x.op_type, x.amount_cents, x.contains_pii
            )
        })
        .collect::<Vec<_>>()
        .join("#");
    seal(joined.as_bytes()).0
}

pub async fn workflow_check(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<WorkflowReq>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !st.limiter.check() {
        return Err(ApiError::TooManyRequests);
    }
    st.metrics.requests_total.fetch_add(1, Ordering::Relaxed);
    let (tenant, user) = tenant_user(&headers);
    match st.auth.can("tenant", &tenant, "member", &user) {
        Ok(true) => {}
        Ok(false) | Err(_) => return Err(ApiError::Forbidden),
    }
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Workflow,
        Action::Suggest,
        None,
    )?;
    breaker_gate(&st)?;
    let policy = st.policy.lock().map_err(|_| ApiError::Internal)?.clone();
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
    let fp = steps_fingerprint(&body.steps);
    let run_id = match body.run_id.clone() {
        Some(id) if !id.trim().is_empty() => id,
        _ => format!("wf-{}", &fp[..16]),
    };
    // 幂等（22.5）：同 (tenant, run_id) 已存结论则直接返回，不重复追加。
    if let Some(row) = st
        .storage
        .get_workflow_run(&tenant, &run_id)
        .await
        .map_err(ApiError::from)?
    {
        // 幂等必须与 steps 绑定：同一 run_id 换 steps 一律 409（fail-closed）。
        if row.steps_fingerprint != fp {
            return Err(ApiError::Conflict);
        }
        return Ok(Json(serde_json::json!({
            "run_id": run_id, "verdict": row.overall_verdict, "overall_seal": row.workflow_seal,
            "receipt": row.receipt_json, "stored": true,
        })));
    }
    let chain_in = st
        .storage
        .all_by_tenant(&tenant)
        .await
        .map_err(ApiError::from)?;
    let (res, _ch) = workflow::run(&tenant, &wsteps, &policy, &chain_in);
    st.metrics.record_verdict(res.verdict.tag());
    for (so, sr) in wsteps.iter().zip(res.steps.iter()) {
        if sr.verdict != "SKIPPED" {
            match st
                .storage
                .append(
                    &tenant,
                    &format!("{} {} -> {}", so.label, so.op_type, sr.verdict),
                )
                .await
            {
                Ok(_) => record_success(&st),
                Err(e) => {
                    record_failure(&st);
                    return Err(ApiError::from(e));
                }
            }
        }
    }
    let (anchor_len, anchor_head) = match &res.anchor {
        Some(a) => (a.len, a.head_seal.clone()),
        None => (0, "GENESIS".to_string()),
    };
    let row = crate::storage::WorkflowRunRow {
        tenant: tenant.clone(),
        workflow_run_id: run_id.clone(),
        overall_verdict: res.verdict.tag().to_string(),
        receipt_json: res.receipt.clone(),
        workflow_seal: res.overall_seal.clone(),
        steps_fingerprint: fp.clone(),
        anchor_len,
        anchor_head,
        created_at: String::new(),
    };
    st.storage
        .put_workflow_run(&row)
        .await
        .map_err(ApiError::from)?;
    let steps_json: Vec<serde_json::Value> = res
        .steps
        .iter()
        .map(|x| serde_json::json!({"seq":x.seq,"label":x.label,"verdict":x.verdict,"seal":x.seal}))
        .collect();
    Ok(Json(serde_json::json!({
        "run_id": run_id, "verdict": res.verdict.tag(), "overall_seal": res.overall_seal, "receipt": res.receipt, "steps": steps_json,
        "anchor": res.anchor.map(|a| serde_json::json!({"len": a.len, "head_seal": a.head_seal})),
        "stored": false,
    })))
}

/// 取已存工作流整体结论（22.6）：`GET /workflow/{run_id}`，跨租户天然 404。
pub async fn get_workflow(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(run_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Workflow,
        Action::Read,
        None,
    )?;
    match st
        .storage
        .get_workflow_run(&tenant, &run_id)
        .await
        .map_err(ApiError::from)?
    {
        Some(row) => Ok(Json(serde_json::json!({
            "run_id": row.workflow_run_id, "verdict": row.overall_verdict, "overall_seal": row.workflow_seal,
            "receipt": row.receipt_json, "anchor": {"len": row.anchor_len, "head_seal": row.anchor_head},
            "created_at": row.created_at,
        }))),
        None => Err(ApiError::NotFound),
    }
}

fn actor_of(updated_by: String) -> String {
    if updated_by.is_empty() {
        "anonymous".to_string()
    } else {
        updated_by
    }
}

/// 取某键当前配置（6.1）。
pub async fn get_config(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(&st, &tenant, &user, CapsObject::Config, Action::Read, None)?;
    match st
        .storage
        .config_current(&tenant, &key)
        .await
        .map_err(ApiError::from)?
    {
        Some((version, value)) => Ok(Json(
            serde_json::json!({"key": key, "version": version, "value": value}),
        )),
        None => Err(ApiError::NotFound),
    }
}

/// 写入新配置版本（6.1：版本化 + 审计留痕）。
pub async fn put_config(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<ConfigPut>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Config,
        Action::Modify,
        None,
    )?;
    let actor = actor_of(body.updated_by);
    let ver = st
        .storage
        .save_config(&tenant, &key, &body.value, &actor)
        .await
        .map_err(ApiError::from)?;
    st.storage
        .append(&tenant, &format!("config {key}=v{ver} by {actor}"))
        .await
        .map_err(ApiError::from)?;
    Ok(Json(
        serde_json::json!({"key": key, "version": ver, "value": body.value}),
    ))
}

/// 配置历史版本（6.1）。
pub async fn config_versions(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(&st, &tenant, &user, CapsObject::Config, Action::Read, None)?;
    let h = st
        .storage
        .config_history(&tenant, &key)
        .await
        .map_err(ApiError::from)?;
    let items: Vec<serde_json::Value> = h
        .into_iter()
        .map(|(version, value, updated_by, created_at)| {
            serde_json::json!({"version": version, "value": value, "updated_by": updated_by, "created_at": created_at})
        })
        .collect();
    Ok(Json(serde_json::json!({"key": key, "versions": items})))
}

/// 回滚到指定历史版本（6.1：追加新版本，审计留痕）。
pub async fn config_rollback(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<ConfigRollback>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (tenant, user) = tenant_user(&headers);
    require_cap(
        &st,
        &tenant,
        &user,
        CapsObject::Config,
        Action::Modify,
        None,
    )?;
    let value = st
        .storage
        .config_version_value(&tenant, &key, body.version)
        .await
        .map_err(ApiError::from)?
        .ok_or(ApiError::NotFound)?;
    let actor = actor_of(body.updated_by);
    let ver = st
        .storage
        .save_config(&tenant, &key, &value, &actor)
        .await
        .map_err(ApiError::from)?;
    st.storage
        .append(
            &tenant,
            &format!("config {key}=v{ver} rollback<-v{} by {actor}", body.version),
        )
        .await
        .map_err(ApiError::from)?;
    Ok(Json(
        serde_json::json!({"key": key, "version": ver, "value": value}),
    ))
}

/// 以 SQLite 后端构造 Router（既有签名保留，供单测/本地二进制使用）。
pub fn build(db_path: &str) -> Result<Router, String> {
    let storage: Arc<dyn Storage> =
        Arc::new(SqliteStore::open(db_path).map_err(|e| e.to_string())?);
    build_with_storage(storage, "sqlite")
}

/// 以注入的存储后端构造 Router（供 factory / 测试选择后端）。
/// 中间件洋葱（外→内）：CORS → 请求级超时(504) → panic 兜底(500) → 业务 handler。
pub fn build_with_storage(storage: Arc<dyn Storage>, backend: &str) -> Result<Router, String> {
    // 默认 header 模式（本地/测试/后向兼容）；生产由 serve() 走 credential。
    build_with_storage_auth(
        storage,
        backend,
        Arc::new(CredentialStore::empty()),
        AuthMode::Header,
    )
}

/// 入口限流阈值（每进程每秒）：`FACTSEAL_RATE_LIMIT_PER_SEC` 可显式提升；非法/0 回落默认 1000。
/// 超限一律 429（fail-closed，不做判定）；容量压测需显式提高，避免把 429 误读成吞吐。
fn rate_limit_per_sec() -> u32 {
    std::env::var("FACTSEAL_RATE_LIMIT_PER_SEC")
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(1000)
}

/// 带认证模式构造 Router（credential/header）；credential 模式为凭据主体授予 member。
pub fn build_with_storage_auth(
    storage: Arc<dyn Storage>,
    backend: &str,
    creds: Arc<CredentialStore>,
    auth_mode: AuthMode,
) -> Result<Router, String> {
    let mut auth = Auth::new_default()?;
    auth.grant("tenant:default#member@user:alice")?;
    auth.grant("tenant:default#member@user:bob")?;
    auth.grant("tenant:other#member@user:bob")?;
    for c in creds.all() {
        let _ = auth.grant(&format!("tenant:{}#member@user:{}", c.tenant, c.id));
    }
    let policy = Policy::default();
    let caps = Arc::new(CapabilityStore::load(auth_mode).map_err(|e| e.to_string())?);
    let state = AppState {
        storage,
        auth: Arc::new(auth),
        policy: Arc::new(Mutex::new(policy)),
        breaker: Arc::new(Mutex::new(CircuitBreaker::new(BreakerConfig::default()))),
        metrics: Arc::new(Metrics::new()),
        limiter: Arc::new(RateLimiter::new(rate_limit_per_sec(), 1)),
        creds,
        caps,
        auth_mode,
        backend: backend.to_string(),
    };
    Ok(build_router(state))
}

/// 由给定 AppState 组装 Router（供测试注入自定义 state）。
/// 中间件洋葱（外→内）：CORS → observe(access_log) → timeout(504) → rate-limit → panic 兜底 → handler。
pub fn build_router(state: AppState) -> Router {
    let base: Router<AppState> = Router::new()
        .route("/health", get(health))
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/metrics", get(metrics_handler))
        .route("/alerts", get(alerts_handler))
        .route("/credentials", get(credentials_handler))
        .route("/decide", post(decide_handler))
        .route("/audit", get(audit_handler))
        .route("/policy", get(get_policy).put(put_policy))
        .route("/policy/versions", get(policy_versions))
        .route("/policy/rollback", post(rollback))
        .route("/workflow/check", post(workflow_check))
        .route("/workflow/:run_id", get(get_workflow))
        .route("/config/:key", get(get_config).put(put_config))
        .route("/config/:key/versions", get(config_versions))
        .route("/config/:key/rollback", post(config_rollback));
    let v1 = base.clone();
    let gov = state.clone();
    let log = state.clone();
    base.nest("/v1", v1)
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(middleware::from_fn_with_state(gov, governance_mw))
        .layer(middleware::from_fn(timeout_504))
        .layer(middleware::from_fn_with_state(log, access_log))
        .layer(CatchPanicLayer::new())
}

pub async fn serve(addr: &str) -> std::io::Result<()> {
    let (storage, backend) = crate::storage::factory::build()
        .await
        .map_err(std::io::Error::other)?;
    eprintln!("[factseal-server] storage backend = {backend}");
    let mode_str = std::env::var("FACTSEAL_AUTH_MODE").unwrap_or_else(|_| "credential".to_string());
    let auth_mode = AuthMode::parse(&mode_str).map_err(|e| std::io::Error::other(e.to_string()))?;
    let creds = match auth_mode {
        AuthMode::Credential => {
            Arc::new(CredentialStore::from_env().map_err(|e| std::io::Error::other(e.to_string()))?)
        }
        AuthMode::Header => {
            eprintln!("[factseal-server] WARNING auth_mode=header（仅本地/测试；生产禁用）");
            Arc::new(CredentialStore::empty())
        }
    };
    let app = build_with_storage_auth(storage, &backend, creds, auth_mode)
        .map_err(std::io::Error::other)?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
}

/// 优雅关闭信号：SIGINT(Ctrl-C) 或 SIGTERM。
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    eprintln!("[factseal-server] shutdown signal received (graceful)");
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::storage::WorkflowRunRow;
    use crate::store::AuditStore;
    use axum::http::HeaderValue;
    use factseal_evidence::chain::AuditEntry;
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
        let store = SqliteStore::open(db).unwrap();
        AppState {
            storage: Arc::new(store),
            auth: Arc::new(a),
            policy: Arc::new(Mutex::new(Policy::default())),
            breaker: Arc::new(Mutex::new(CircuitBreaker::new(BreakerConfig::default()))),
            metrics: Arc::new(Metrics::new()),
            limiter: Arc::new(RateLimiter::new(rate_limit_per_sec(), 1)),
            creds: Arc::new(crate::credentials::CredentialStore::empty()),
            caps: Arc::new(CapabilityStore::permissive()),
            auth_mode: crate::credentials::AuthMode::Header,
            backend: "sqlite".into(),
        }
    }
    fn headers(u: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("x-tenant", HeaderValue::from_static("default"));
        h.insert("x-user", HeaderValue::from_str(u).unwrap());
        h
    }
    fn decide_req(amount: i64) -> DecideReq {
        DecideReq {
            op_type: "refund".into(),
            amount_cents: amount,
            contains_pii: false,
        }
    }

    #[tokio::test]
    async fn auth_member_allowed_nonmember_403() {
        let db = temp_db();
        let st = state(&db);
        let ok = decide_handler(
            State(st.clone()),
            headers("alice"),
            Json(decide_req(5_000_000)),
        )
        .await;
        let (_, Json(resp)) = ok.unwrap();
        assert_eq!(resp.verdict, "block");
        let denied = decide_handler(State(st), headers("mallory"), Json(decide_req(100))).await;
        assert!(matches!(denied, Err(ApiError::Forbidden)));
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn policy_versions_rollback_persist() {
        let db = temp_db();
        let st = state(&db);
        let v1 = put_policy(
            State(st.clone()),
            headers("alice"),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 7000000\nallowed_ops = refund,export\n".into(),
                proof_ref: "p1".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(v1.0.version, 1);
        let v2 = put_policy(
            State(st.clone()),
            headers("alice"),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 2000000\nallowed_ops = refund\n".into(),
                proof_ref: "p2".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(v2.0.version, 2);
        let vs = policy_versions(State(st.clone()), headers("alice"))
            .await
            .unwrap();
        assert_eq!(vs.0["versions"].as_array().unwrap().len(), 2);
        let rb = rollback(
            State(st.clone()),
            headers("alice"),
            Json(RollbackReq { version: 1 }),
        )
        .await
        .unwrap();
        assert_eq!(rb.0.version, 3);
        assert_eq!(rb.0.refund_cap_cents, 7_000_000);
        let cur = get_policy(State(st), headers("alice")).await.unwrap();
        assert_eq!(cur.0.version, 3);
        let store = AuditStore::open(&db).unwrap();
        let (cv, _, _) = store.current_policy("default").unwrap().unwrap();
        assert_eq!(cv, 3);
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn audit_filters_by_tenant() {
        let db = temp_db();
        let st = state(&db);
        decide_handler(State(st.clone()), headers("alice"), Json(decide_req(5000)))
            .await
            .ok();
        let mut hb = HeaderMap::new();
        hb.insert("x-tenant", HeaderValue::from_static("other"));
        hb.insert("x-user", HeaderValue::from_str("bob").unwrap());
        decide_handler(State(st.clone()), hb, Json(decide_req(100)))
            .await
            .ok();
        let a = audit_handler(State(st.clone()), headers("alice"))
            .await
            .unwrap();
        assert_eq!(a.0["count"], 1);
        let mut ho = HeaderMap::new();
        ho.insert("x-tenant", HeaderValue::from_static("other"));
        ho.insert("x-user", HeaderValue::from_str("bob").unwrap());
        let b = audit_handler(State(st), ho).await.unwrap();
        assert_eq!(b.0["count"], 1);
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn workflow_check_three_steps_blocks() {
        let db = temp_db();
        let st = state(&db);
        let body = WorkflowReq {
            run_id: None,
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
        let store = AuditStore::open(&db).unwrap();
        assert_eq!(store.all_by_tenant("default").unwrap().len(), 2);
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn capability_read_only_cannot_decide_or_modify_policy() {
        let db = temp_db();
        let mut st = state(&db);
        st.caps = Arc::new(
            CapabilityStore::from_json(
                r#"{"capabilities":[{"subject":"alice","tenant":"default","objects":["audit"],"action":"read"}]}"#,
            )
            .unwrap(),
        );
        let r = audit_handler(State(st.clone()), headers("alice"))
            .await
            .unwrap();
        assert_eq!(
            r.0["count"].as_u64(),
            Some(0),
            "只读可看审计（空链 count=0）"
        );
        let r = decide_handler(State(st.clone()), headers("alice"), Json(decide_req(100))).await;
        assert!(
            matches!(r, Err(ApiError::Forbidden)),
            "无 decide 授权应 403"
        );
        let r = put_policy(
            State(st),
            headers("alice"),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 1000000\n".into(),
                proof_ref: "proof-x".into(),
            }),
        )
        .await;
        assert!(matches!(r, Err(ApiError::Forbidden)), "只读不得改策略");
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn capability_amount_ceiling_is_enforced() {
        let db = temp_db();
        let mut st = state(&db);
        st.caps = Arc::new(
            CapabilityStore::from_json(
                r#"{"capabilities":[{"subject":"alice","tenant":"default","objects":["decide"],"action":"suggest","amount_ceiling_cents":100000}]}"#,
            )
            .unwrap(),
        );
        let ok = decide_handler(State(st.clone()), headers("alice"), Json(decide_req(1000))).await;
        assert!(ok.is_ok(), "上限内应放行");
        let bad = decide_handler(State(st), headers("alice"), Json(decide_req(5_000_000))).await;
        assert!(matches!(bad, Err(ApiError::Forbidden)), "超额应 403");
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn workflow_run_id_reuse_with_different_steps_conflicts() {
        let db = temp_db();
        let st = state(&db);
        let step = |amount: i64| WorkflowStepReq {
            label: "退款".into(),
            op_type: "refund".into(),
            amount_cents: amount,
            contains_pii: false,
        };
        let first = WorkflowReq {
            run_id: Some("client-fixed".into()),
            steps: vec![step(1000)],
        };
        let r = workflow_check(State(st.clone()), headers("alice"), Json(first))
            .await
            .unwrap();
        assert_eq!(r.0["verdict"], "allow");

        let second = WorkflowReq {
            run_id: Some("client-fixed".into()),
            steps: vec![step(5_000_000)],
        };
        let r = workflow_check(State(st.clone()), headers("alice"), Json(second)).await;
        assert!(
            matches!(r, Err(ApiError::Conflict)),
            "换 steps 复用 run_id 必须 409"
        );

        let third = WorkflowReq {
            run_id: Some("client-fixed".into()),
            steps: vec![step(1000)],
        };
        let r = workflow_check(State(st), headers("alice"), Json(third))
            .await
            .unwrap();
        assert_eq!(r.0["stored"], true, "同 steps 重放应幂等命中");
        assert_eq!(r.0["verdict"], "allow");
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn policy_requires_proof_ref() {
        let db = temp_db();
        let st = state(&db);
        let bad = put_policy(
            State(st.clone()),
            headers("alice"),
            Json(PolicyPut {
                toml: "[gate]\nrefund_cap_cents = 1000000\n".into(),
                proof_ref: "".into(),
            }),
        )
        .await;
        assert!(matches!(bad, Err(ApiError::BadRequest)));
        let ok = put_policy(
            State(st),
            headers("alice"),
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
    async fn readyz_and_healthz() {
        let db = temp_db();
        let st = state(&db);
        assert_eq!(healthz().await, "ok");
        let (code, body) = readyz(State(st)).await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(body.0["backend"], "sqlite");
        assert_eq!(body.0["status"], "ready");
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn rate_limit_returns_429() {
        let db = temp_db();
        let mut st = state(&db);
        st.limiter = Arc::new(RateLimiter::new(2, 60));
        let r1 = decide_handler(State(st.clone()), headers("alice"), Json(decide_req(100))).await;
        let r2 = decide_handler(State(st.clone()), headers("alice"), Json(decide_req(100))).await;
        let r3 = decide_handler(State(st), headers("alice"), Json(decide_req(100))).await;
        assert!(r1.is_ok() && r2.is_ok());
        assert!(matches!(r3, Err(ApiError::TooManyRequests)));
        assert_eq!(
            ApiError::TooManyRequests.status(),
            StatusCode::TOO_MANY_REQUESTS
        );
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn config_version_rollback_and_audit() {
        let db = temp_db();
        let st = state(&db);
        let p1 = put_config(
            State(st.clone()),
            headers("alice"),
            Path("rate_limit".into()),
            Json(ConfigPut {
                value: "100".into(),
                updated_by: "alice".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(p1.0["version"], 1);
        let p2 = put_config(
            State(st.clone()),
            headers("alice"),
            Path("rate_limit".into()),
            Json(ConfigPut {
                value: "200".into(),
                updated_by: "alice".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(p2.0["version"], 2);
        let vs = config_versions(
            State(st.clone()),
            headers("alice"),
            Path("rate_limit".into()),
        )
        .await
        .unwrap();
        assert_eq!(vs.0["versions"].as_array().unwrap().len(), 2);
        let rb = config_rollback(
            State(st.clone()),
            headers("alice"),
            Path("rate_limit".into()),
            Json(ConfigRollback {
                version: 1,
                updated_by: "alice".into(),
            }),
        )
        .await
        .unwrap();
        assert_eq!(rb.0["version"], 3);
        assert_eq!(rb.0["value"], "100");
        let cur = get_config(
            State(st.clone()),
            headers("alice"),
            Path("rate_limit".into()),
        )
        .await
        .unwrap();
        assert_eq!(cur.0["value"], "100");
        // 审计：两次写 + 回滚均在审计链留痕
        let store = AuditStore::open(&db).unwrap();
        assert!(store.all_by_tenant("default").unwrap().len() >= 3);
        let _ = std::fs::remove_file(db);
    }

    #[test]
    fn openapi_spec_valid_and_covers_routes() {
        let spec: serde_json::Value =
            serde_json::from_str(include_str!("../openapi.json")).unwrap();
        assert_eq!(spec["openapi"], "3.0.3");
        let paths = spec["paths"].as_object().unwrap();
        for p in [
            "/v1/decide",
            "/v1/audit",
            "/v1/policies",
            "/v1/credentials",
            "/v1/config/{key}",
        ] {
            assert!(paths.contains_key(p), "openapi 缺路径 {p}");
        }
    }

    // 故障演练（18.4）：存储持续失败 → 熔断打开 → 后续短路 fail-closed，全程零 allow 泄漏。
    struct FailingStore;
    #[async_trait::async_trait]
    impl Storage for FailingStore {
        async fn append(&self, _t: &str, _a: &str) -> Result<AuditEntry, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn head(&self, _t: &str) -> Result<(u32, String), StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn all_by_tenant(&self, _t: &str) -> Result<Vec<AuditEntry>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn verify(&self, _t: &str) -> Result<(), StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn save_policy(&self, _t: &str, _toml: &str, _p: &str) -> Result<u32, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn current_policy(
            &self,
            _t: &str,
        ) -> Result<Option<(u32, String, String)>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn policy_versions(
            &self,
            _t: &str,
        ) -> Result<Vec<(u32, String, String)>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn policy_toml(&self, _t: &str, _v: u32) -> Result<Option<String>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn put_workflow_run(&self, _r: &WorkflowRunRow) -> Result<(), StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn get_workflow_run(
            &self,
            _t: &str,
            _id: &str,
        ) -> Result<Option<WorkflowRunRow>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn save_config(
            &self,
            _t: &str,
            _k: &str,
            _v: &str,
            _u: &str,
        ) -> Result<u32, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn config_current(
            &self,
            _t: &str,
            _k: &str,
        ) -> Result<Option<(u32, String)>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn config_history(
            &self,
            _t: &str,
            _k: &str,
        ) -> Result<Vec<(u32, String, String, String)>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
        async fn config_version_value(
            &self,
            _t: &str,
            _k: &str,
            _v: u32,
        ) -> Result<Option<String>, StoreError> {
            Err(StoreError::Unavailable("down".into()))
        }
    }

    #[tokio::test]
    async fn fault_drill_breaker_opens_and_never_allows() {
        let mut a = Auth::new_default().unwrap();
        a.grant("tenant:default#member@user:alice").unwrap();
        let st = AppState {
            storage: Arc::new(FailingStore),
            auth: Arc::new(a),
            policy: Arc::new(Mutex::new(Policy::default())),
            breaker: Arc::new(Mutex::new(CircuitBreaker::new(BreakerConfig::default()))),
            metrics: Arc::new(Metrics::new()),
            limiter: Arc::new(RateLimiter::new(rate_limit_per_sec(), 1)),
            creds: Arc::new(crate::credentials::CredentialStore::empty()),
            caps: Arc::new(CapabilityStore::permissive()),
            auth_mode: crate::credentials::AuthMode::Header,
            backend: "failing".into(),
        };
        // 阈值 5：前 5 次因存储失败返回 503，第 6 次熔断短路同样 fail-closed。
        for _ in 0..5 {
            let r =
                decide_handler(State(st.clone()), headers("alice"), Json(decide_req(100))).await;
            assert!(matches!(r, Err(ApiError::Unavailable)));
        }
        assert_eq!(
            st.breaker.lock().unwrap().state(),
            CircuitState::Open,
            "连续失败达阈值后应打开熔断"
        );
        let r6 = decide_handler(State(st.clone()), headers("alice"), Json(decide_req(100))).await;
        assert!(
            matches!(r6, Err(ApiError::Unavailable)),
            "熔断短路仍 fail-closed"
        );
        // 短路：未再触发新的存储调用（storage_failures 停在 5）、short_circuit 计数增加。
        assert_eq!(st.metrics.storage_failures_total.load(Ordering::Relaxed), 5);
        assert!(st.metrics.short_circuit_total.load(Ordering::Relaxed) >= 1);
        // 零 allow：6 次调用全部为 Err，从未返回 Ok(Json)。
    }
}
