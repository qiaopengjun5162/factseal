//! `Storage` 的 PostgreSQL 实现（sqlx，运行时 `query/query_as`，编译期不连库）。
//! 链/封签语义全部复用 `factseal_evidence::chain`，DB 只落盘不重算；
//! 同租户 `append` 用事务级 advisory lock 串行化链头读-算-写，`PRIMARY KEY(tenant,seq)` 双保险。

use std::time::Duration;

use factseal_core::redact::redact;
use factseal_evidence::chain::{self, AuditEntry};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use super::{Storage, StoreError, WorkflowRunRow};

pub struct PgStore {
    pool: PgPool,
}

impl PgStore {
    /// 建立连接池（有界 + 超时）并执行前向幂等迁移。
    pub async fn connect(url: &str) -> Result<Self, StoreError> {
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .acquire_timeout(Duration::from_secs(5))
            // 语句级超时（18.2 E2）：每条语句上限 3s，超时由 PG 中止 → sqlx 错误 → fail-closed。
            .after_connect(|conn, _meta| {
                Box::pin(async move {
                    sqlx::query("SET statement_timeout = 3000")
                        .execute(conn)
                        .await?;
                    Ok(())
                })
            })
            .connect(url)
            .await?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|e| StoreError::Internal(format!("migrate: {e}")))?;
        Ok(Self { pool })
    }

    /// 轻量连通性探测（供 `/readyz` / factory 探活）。
    pub async fn ping(&self) -> Result<(), StoreError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl Storage for PgStore {
    async fn append(&self, tenant: &str, action: &str) -> Result<AuditEntry, StoreError> {
        let action = redact(action);
        let mut tx = self.pool.begin().await?;
        // 同租户链头串行：事务级 advisory lock（提交/回滚自动释放）。
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(tenant)
            .execute(&mut *tx)
            .await?;
        let row: Option<(i64, String)> = sqlx::query_as(
            "SELECT seq, seal FROM audit WHERE tenant = $1 ORDER BY seq DESC LIMIT 1",
        )
        .bind(tenant)
        .fetch_optional(&mut *tx)
        .await?;
        let (last, prev) = row
            .map(|(s, se)| (s as u32, se))
            .unwrap_or((0, chain::GENESIS.to_string()));
        let seq = last + 1;
        let seal = chain::entry_seal(seq, &prev, &action);
        sqlx::query(
            "INSERT INTO audit(tenant,seq,prev_seal,action,seal,created_at) VALUES($1,$2,$3,$4,$5,now()::text)",
        )
        .bind(tenant)
        .bind(seq as i64)
        .bind(&prev)
        .bind(&action)
        .bind(&seal)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(AuditEntry {
            seq,
            prev_seal: prev,
            action,
            seal,
        })
    }

    async fn head(&self, tenant: &str) -> Result<(u32, String), StoreError> {
        let row: Option<(i64, String)> = sqlx::query_as(
            "SELECT seq, seal FROM audit WHERE tenant = $1 ORDER BY seq DESC LIMIT 1",
        )
        .bind(tenant)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row
            .map(|(s, se)| (s as u32, se))
            .unwrap_or((0, chain::GENESIS.to_string())))
    }

    async fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError> {
        let rows: Vec<(i64, String, String, String)> = sqlx::query_as(
            "SELECT seq, prev_seal, action, seal FROM audit WHERE tenant = $1 ORDER BY seq ASC",
        )
        .bind(tenant)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(seq, prev_seal, action, seal)| AuditEntry {
                seq: seq as u32,
                prev_seal,
                action,
                seal,
            })
            .collect())
    }

    async fn verify(&self, tenant: &str) -> Result<(), StoreError> {
        let chain_rows = self.all_by_tenant(tenant).await?;
        chain::verify(&chain_rows).map_err(StoreError::Chain)
    }

    async fn save_policy(
        &self,
        tenant: &str,
        toml: &str,
        proof_ref: &str,
    ) -> Result<u32, StoreError> {
        let next: i64 =
            sqlx::query_scalar("SELECT COALESCE(MAX(version),0)+1 FROM policy WHERE tenant = $1")
                .bind(tenant)
                .fetch_one(&self.pool)
                .await?;
        sqlx::query(
            "INSERT INTO policy(tenant,version,toml,proof_ref,created_at) VALUES($1,$2,$3,$4,now()::text)",
        )
        .bind(tenant)
        .bind(next)
        .bind(toml)
        .bind(proof_ref)
        .execute(&self.pool)
        .await?;
        Ok(next as u32)
    }

    async fn current_policy(
        &self,
        tenant: &str,
    ) -> Result<Option<(u32, String, String)>, StoreError> {
        let row: Option<(i64, String, String)> = sqlx::query_as(
            "SELECT version, toml, proof_ref FROM policy WHERE tenant = $1 ORDER BY version DESC LIMIT 1",
        )
        .bind(tenant)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|(v, t, p)| (v as u32, t, p)))
    }

    async fn policy_versions(
        &self,
        tenant: &str,
    ) -> Result<Vec<(u32, String, String)>, StoreError> {
        let rows: Vec<(i64, String, String)> = sqlx::query_as(
            "SELECT version, created_at, proof_ref FROM policy WHERE tenant = $1 ORDER BY version DESC",
        )
        .bind(tenant)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|(v, c, p)| (v as u32, c, p)).collect())
    }

    async fn policy_toml(&self, tenant: &str, version: u32) -> Result<Option<String>, StoreError> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT toml FROM policy WHERE tenant = $1 AND version = $2")
                .bind(tenant)
                .bind(version as i64)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(t,)| t))
    }

    async fn put_workflow_run(&self, run: &WorkflowRunRow) -> Result<(), StoreError> {
        sqlx::query(
            "INSERT INTO workflow_run(tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,anchor_len,anchor_head,created_at)
             VALUES($1,$2,$3,$4,$5,$6,$7,now()::text)
             ON CONFLICT (tenant, workflow_run_id) DO UPDATE SET
                overall_verdict = EXCLUDED.overall_verdict,
                receipt_json    = EXCLUDED.receipt_json,
                workflow_seal   = EXCLUDED.workflow_seal,
                anchor_len      = EXCLUDED.anchor_len,
                anchor_head     = EXCLUDED.anchor_head",
        )
        .bind(&run.tenant)
        .bind(&run.workflow_run_id)
        .bind(&run.overall_verdict)
        .bind(&run.receipt_json)
        .bind(&run.workflow_seal)
        .bind(run.anchor_len as i64)
        .bind(&run.anchor_head)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_workflow_run(
        &self,
        tenant: &str,
        id: &str,
    ) -> Result<Option<WorkflowRunRow>, StoreError> {
        let row: Option<(String, String, String, String, String, i64, String, String)> = sqlx::query_as(
            "SELECT tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,anchor_len,anchor_head,created_at
             FROM workflow_run WHERE tenant = $1 AND workflow_run_id = $2",
        )
        .bind(tenant)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(
            |(
                tenant,
                workflow_run_id,
                overall_verdict,
                receipt_json,
                workflow_seal,
                anchor_len,
                anchor_head,
                created_at,
            )| {
                WorkflowRunRow {
                    tenant,
                    workflow_run_id,
                    overall_verdict,
                    receipt_json,
                    workflow_seal,
                    anchor_len: anchor_len as u32,
                    anchor_head,
                    created_at,
                }
            },
        ))
    }

    async fn save_config(
        &self,
        tenant: &str,
        key: &str,
        value: &str,
        updated_by: &str,
    ) -> Result<u32, StoreError> {
        let next: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(version),0)+1 FROM config WHERE tenant=$1 AND key=$2",
        )
        .bind(tenant)
        .bind(key)
        .fetch_one(&self.pool)
        .await?;
        sqlx::query(
            "INSERT INTO config(tenant,key,version,value,updated_by,created_at) VALUES($1,$2,$3,$4,$5,now()::text)",
        )
        .bind(tenant)
        .bind(key)
        .bind(next)
        .bind(value)
        .bind(updated_by)
        .execute(&self.pool)
        .await?;
        Ok(next as u32)
    }

    async fn config_current(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Option<(u32, String)>, StoreError> {
        let row: Option<(i64, String)> = sqlx::query_as(
            "SELECT version,value FROM config WHERE tenant=$1 AND key=$2 ORDER BY version DESC LIMIT 1",
        )
        .bind(tenant)
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|(v, val)| (v as u32, val)))
    }

    async fn config_history(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Vec<(u32, String, String, String)>, StoreError> {
        let rows: Vec<(i64, String, String, String)> = sqlx::query_as(
            "SELECT version,value,updated_by,created_at FROM config WHERE tenant=$1 AND key=$2 ORDER BY version DESC",
        )
        .bind(tenant)
        .bind(key)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(v, val, u, c)| (v as u32, val, u, c))
            .collect())
    }

    async fn config_version_value(
        &self,
        tenant: &str,
        key: &str,
        version: u32,
    ) -> Result<Option<String>, StoreError> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT value FROM config WHERE tenant=$1 AND key=$2 AND version=$3")
                .bind(tenant)
                .bind(key)
                .bind(version as i64)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(v,)| v))
    }
}
