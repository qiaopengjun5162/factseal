//! Storage 抽象（服务层）：审计链 + 策略持久化的统一接口。
//! A0：SQLite 实现（Async 留给 Postgres）；server 通过 `Arc<dyn Storage>` 注入，**不再每请求 open 连接**。

use std::sync::Mutex;

use factseal_evidence::chain::AuditEntry;

use crate::store::{AuditStore, StoreError};

pub trait Storage: Send + Sync {
    fn append(&self, action: &str, tenant: &str) -> Result<AuditEntry, StoreError>;
    fn head(&self) -> Result<(u32, String), StoreError>;
    fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError>;
    fn verify(&self) -> Result<(), StoreError>;

    fn save_policy(&self, toml: &str, proof_ref: &str) -> Result<u32, StoreError>;
    fn current_policy(&self) -> Result<Option<(u32, String, String)>, StoreError>;
    fn policy_versions(&self) -> Result<Vec<(u32, String, String)>, StoreError>;
    fn policy_toml(&self, version: u32) -> Result<Option<String>, StoreError>;
}

impl Storage for Mutex<AuditStore> {
    fn append(&self, action: &str, tenant: &str) -> Result<AuditEntry, StoreError> {
        self.lock()
            .unwrap_or_else(|p| p.into_inner())
            .append(action, tenant)
    }
    fn head(&self) -> Result<(u32, String), StoreError> {
        self.lock().unwrap_or_else(|p| p.into_inner()).head()
    }
    fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError> {
        self.lock()
            .unwrap_or_else(|p| p.into_inner())
            .all_by_tenant(tenant)
    }
    fn verify(&self) -> Result<(), StoreError> {
        self.lock().unwrap_or_else(|p| p.into_inner()).verify()
    }
    fn save_policy(&self, toml: &str, proof_ref: &str) -> Result<u32, StoreError> {
        self.lock()
            .unwrap_or_else(|p| p.into_inner())
            .save_policy(toml, proof_ref)
    }
    fn current_policy(&self) -> Result<Option<(u32, String, String)>, StoreError> {
        self.lock()
            .unwrap_or_else(|p| p.into_inner())
            .current_policy()
    }
    fn policy_versions(&self) -> Result<Vec<(u32, String, String)>, StoreError> {
        self.lock()
            .unwrap_or_else(|p| p.into_inner())
            .policy_versions()
    }
    fn policy_toml(&self, version: u32) -> Result<Option<String>, StoreError> {
        self.lock()
            .unwrap_or_else(|p| p.into_inner())
            .policy_toml(version)
    }
}
