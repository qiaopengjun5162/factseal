//! `Storage` 的 SQLite 实现：包装底层同步 `AuditStore`，在异步契约下用 `spawn_blocking` 桥接，
//! **锁不跨 `.await`**（阻塞闭包内持锁完成全部同步读写后再返回）。

use std::sync::{Arc, Mutex};
use std::time::Duration;

use factseal_evidence::chain::AuditEntry;

use super::{Storage, StoreError, WorkflowRunRow};
use crate::store::AuditStore;

/// 语句级超时（18.2 E2）：单次存储调用上限，须 < 请求级超时；超时即 fail-closed。
const STATEMENT_TIMEOUT: Duration = Duration::from_secs(3);

pub struct SqliteStore {
    inner: Arc<Mutex<AuditStore>>,
}

impl SqliteStore {
    pub fn open(path: &str) -> Result<Self, StoreError> {
        Ok(Self {
            inner: Arc::new(Mutex::new(AuditStore::open(path)?)),
        })
    }
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Ok(Self {
            inner: Arc::new(Mutex::new(AuditStore::open_in_memory()?)),
        })
    }
    /// 从已构造的底层 store 接管（供既有调用方平滑迁移）。
    pub fn from_store(store: AuditStore) -> Self {
        Self {
            inner: Arc::new(Mutex::new(store)),
        }
    }

    /// 在阻塞线程池执行同步 rusqlite 访问；`Arc` 克隆进入闭包，锁只在同步闭包内持有。
    async fn blocking<T, F>(&self, f: F) -> Result<T, StoreError>
    where
        T: Send + 'static,
        F: FnOnce(&AuditStore) -> Result<T, StoreError> + Send + 'static,
    {
        let inner = self.inner.clone();
        let handle = tokio::task::spawn_blocking(move || {
            let g = inner.lock().unwrap_or_else(|p| p.into_inner());
            f(&g)
        });
        match tokio::time::timeout(STATEMENT_TIMEOUT, handle).await {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => Err(StoreError::Internal(format!("spawn_blocking join: {e}"))),
            Err(_) => Err(StoreError::Unavailable(
                "sqlite 语句级超时（storage 不可用，fail-closed）".to_string(),
            )),
        }
    }
}

#[async_trait::async_trait]
impl Storage for SqliteStore {
    async fn append(&self, tenant: &str, action: &str) -> Result<AuditEntry, StoreError> {
        let (t, a) = (tenant.to_string(), action.to_string());
        self.blocking(move |s| s.append(&a, &t)).await
    }
    async fn head(&self, tenant: &str) -> Result<(u32, String), StoreError> {
        let t = tenant.to_string();
        self.blocking(move |s| s.head_of(&t)).await
    }
    async fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError> {
        let t = tenant.to_string();
        self.blocking(move |s| s.all_by_tenant(&t)).await
    }
    async fn verify(&self, tenant: &str) -> Result<(), StoreError> {
        let t = tenant.to_string();
        self.blocking(move |s| s.verify(&t)).await
    }
    async fn save_policy(
        &self,
        tenant: &str,
        toml: &str,
        proof_ref: &str,
    ) -> Result<u32, StoreError> {
        let (t, to, pr) = (tenant.to_string(), toml.to_string(), proof_ref.to_string());
        self.blocking(move |s| s.save_policy(&t, &to, &pr)).await
    }
    async fn current_policy(
        &self,
        tenant: &str,
    ) -> Result<Option<(u32, String, String)>, StoreError> {
        let t = tenant.to_string();
        self.blocking(move |s| s.current_policy(&t)).await
    }
    async fn policy_versions(
        &self,
        tenant: &str,
    ) -> Result<Vec<(u32, String, String)>, StoreError> {
        let t = tenant.to_string();
        self.blocking(move |s| s.policy_versions(&t)).await
    }
    async fn policy_toml(&self, tenant: &str, version: u32) -> Result<Option<String>, StoreError> {
        let t = tenant.to_string();
        self.blocking(move |s| s.policy_toml(&t, version)).await
    }
    async fn put_workflow_run(&self, run: &WorkflowRunRow) -> Result<(), StoreError> {
        let r = run.clone();
        self.blocking(move |s| s.put_workflow_run(&r)).await
    }
    async fn get_workflow_run(
        &self,
        tenant: &str,
        id: &str,
    ) -> Result<Option<WorkflowRunRow>, StoreError> {
        let (t, i) = (tenant.to_string(), id.to_string());
        self.blocking(move |s| s.get_workflow_run(&t, &i)).await
    }
    async fn save_config(
        &self,
        tenant: &str,
        key: &str,
        value: &str,
        updated_by: &str,
    ) -> Result<u32, StoreError> {
        let (t, k, v, u) = (
            tenant.to_string(),
            key.to_string(),
            value.to_string(),
            updated_by.to_string(),
        );
        self.blocking(move |s| s.save_config(&t, &k, &v, &u)).await
    }
    async fn config_current(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Option<(u32, String)>, StoreError> {
        let (t, k) = (tenant.to_string(), key.to_string());
        self.blocking(move |s| s.config_current(&t, &k)).await
    }
    async fn config_history(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Vec<(u32, String, String, String)>, StoreError> {
        let (t, k) = (tenant.to_string(), key.to_string());
        self.blocking(move |s| s.config_history(&t, &k)).await
    }
    async fn config_version_value(
        &self,
        tenant: &str,
        key: &str,
        version: u32,
    ) -> Result<Option<String>, StoreError> {
        let (t, k) = (tenant.to_string(), key.to_string());
        self.blocking(move |s| s.config_version_value(&t, &k, version))
            .await
    }
}
