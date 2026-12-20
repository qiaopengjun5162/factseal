//! 存储抽象（服务层）：**异步** `Storage` trait，容纳 SQLite（同步 rusqlite 经阻塞桥接）与
//! PostgreSQL（sqlx）。链/封签语义全部复用 `factseal_evidence`，数据库只落盘不重算。
//!
//! 演进说明（A0→A1）：A0 的同步 `Storage` 升级为 `#[async_trait]` 异步契约，并补齐 **tenant 维度**
//! 与 **workflow_run 整体结论读写**；SQLite 与 PG 共用同一领域类型与同一幂等语义。

use factseal_evidence::chain::AuditEntry;

mod sqlite;
pub use sqlite::SqliteStore;

pub mod factory;

mod legacy;
pub use legacy::{import_legacy, ImportReport};

#[cfg(feature = "pg")]
mod pg;
#[cfg(feature = "pg")]
pub use pg::PgStore;

/// 服务层统一存储错误。`Db` 承接 SQLite，`Sqlx` 承接 PostgreSQL，`Chain` 承接链校验失败，
/// `Internal` 承接阻塞桥接 join 等内部错误。
#[derive(Debug)]
pub enum StoreError {
    Db(rusqlite::Error),
    Chain(factseal_evidence::chain::ChainError),
    Internal(String),
    /// 存储不可用（语句级超时 / 连接失败 / 熔断打开）：**一律 fail-closed**，不得降级放行。
    Unavailable(String),
    #[cfg(feature = "pg")]
    Sqlx(sqlx_core::error::Error),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Db(e) => write!(f, "sqlite: {e}"),
            StoreError::Chain(e) => write!(f, "chain: {e}"),
            StoreError::Internal(e) => write!(f, "internal: {e}"),
            StoreError::Unavailable(e) => write!(f, "unavailable: {e}"),
            #[cfg(feature = "pg")]
            StoreError::Sqlx(e) => write!(f, "postgres: {e}"),
        }
    }
}
impl std::error::Error for StoreError {}
impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Db(e)
    }
}
#[cfg(feature = "pg")]
impl From<sqlx_core::error::Error> for StoreError {
    fn from(e: sqlx_core::error::Error) -> Self {
        StoreError::Sqlx(e)
    }
}

/// WorkflowGuard 整体结论领域类型（双后端共用同一形状；表见 migrations/0002_workflow_run.sql）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowRunRow {
    pub tenant: String,
    pub workflow_run_id: String,
    pub overall_verdict: String,
    pub receipt_json: String,
    pub workflow_seal: String,
    /// steps 指纹（sha256 hex）：run_id 复用但 steps 不同 → 409，防缓存复用绕过。
    pub steps_fingerprint: String,
    pub anchor_len: u32,
    pub anchor_head: String,
    pub created_at: String,
}

/// 统一存储契约（异步）。所有读写显式接收**由凭据推导**的 tenant，禁止全局跨租户默认读写。
#[async_trait::async_trait]
pub trait Storage: Send + Sync {
    // ---- 审计链 ----
    async fn append(&self, tenant: &str, action: &str) -> Result<AuditEntry, StoreError>;
    async fn head(&self, tenant: &str) -> Result<(u32, String), StoreError>;
    async fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError>;
    async fn verify(&self, tenant: &str) -> Result<(), StoreError>;

    // ---- 策略 ----
    async fn save_policy(
        &self,
        tenant: &str,
        toml: &str,
        proof_ref: &str,
    ) -> Result<u32, StoreError>;
    async fn current_policy(
        &self,
        tenant: &str,
    ) -> Result<Option<(u32, String, String)>, StoreError>;
    async fn policy_versions(&self, tenant: &str)
        -> Result<Vec<(u32, String, String)>, StoreError>;
    async fn policy_toml(&self, tenant: &str, version: u32) -> Result<Option<String>, StoreError>;

    // ---- 配置中心（6.1：版本化/审计/回滚） ----
    async fn save_config(
        &self,
        tenant: &str,
        key: &str,
        value: &str,
        updated_by: &str,
    ) -> Result<u32, StoreError>;
    async fn config_current(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Option<(u32, String)>, StoreError>;
    async fn config_history(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Vec<(u32, String, String, String)>, StoreError>;
    async fn config_version_value(
        &self,
        tenant: &str,
        key: &str,
        version: u32,
    ) -> Result<Option<String>, StoreError>;

    // ---- WorkflowGuard 整体结论（幂等） ----
    async fn put_workflow_run(&self, run: &WorkflowRunRow) -> Result<(), StoreError>;
    async fn get_workflow_run(
        &self,
        tenant: &str,
        id: &str,
    ) -> Result<Option<WorkflowRunRow>, StoreError>;
}
