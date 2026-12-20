//! `Storage` 的 PostgreSQL 实现（sqlx，运行时 `query/query_as`，编译期不连库）。
//! 链/封签语义全部复用 `factseal_evidence::chain`，DB 只落盘不重算；
//! 同租户 `append` 用事务级 advisory lock 串行化链头读-算-写，`PRIMARY KEY(tenant,seq)` 双保险。

use std::time::Duration;

use factseal_core::redact::redact;
use factseal_evidence::chain::{self, AuditEntry};
use sqlx_core::migrate::Migrator;
use sqlx_core::query::query;
use sqlx_core::query_as::query_as;
use sqlx_core::query_scalar::query_scalar;
use sqlx_core::sql_str::AssertSqlSafe;
use sqlx_postgres::{PgPool, PgPoolOptions};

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
                    query("SET statement_timeout = 3000")
                        .execute(conn)
                        .await?;
                    Ok(())
                })
            })
            .connect(url)
            .await?;
        let dir = migrations_dir();
        Migrator::new(dir.as_path())
            .await
            .map_err(|e| StoreError::Internal(format!("migrate load ({}): {e}", dir.display())))?
            .run(&pool)
            .await
            .map_err(|e| StoreError::Internal(format!("migrate: {e}")))?;
        Ok(Self { pool })
    }

    /// 轻量连通性探测（供 `/readyz` / factory 探活）。
    pub async fn ping(&self) -> Result<(), StoreError> {
        query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
}

/// i64->u32 读取转换：越界（数据损坏/负值）即 fail-closed，禁止 `as` 静默回绕。
fn u32_of(v: i64) -> Result<u32, StoreError> {
    u32::try_from(v)
        .map_err(|_| StoreError::Internal(format!("DB 列越界 i64->u32（疑似数据损坏）：{v}")))
}

/// 迁移目录：优先 `FACTSEAL_MIGRATIONS_DIR`（镜像内由 Dockerfile 指定），
/// 否则依运行目录回退 `crates/service/migrations`（仓库根）或 `migrations`（crate 根/测试）。
fn migrations_dir() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("FACTSEAL_MIGRATIONS_DIR") {
        return std::path::PathBuf::from(p);
    }
    for cand in ["crates/service/migrations", "migrations"] {
        let p = std::path::Path::new(cand);
        if p.is_dir() {
            return p.to_path_buf();
        }
    }
    std::path::PathBuf::from("crates/service/migrations")
}

#[async_trait::async_trait]
impl Storage for PgStore {
    async fn append(&self, tenant: &str, action: &str) -> Result<AuditEntry, StoreError> {
        let action = redact(action);
        let mut tx = self.pool.begin().await?;
        // 同租户链头串行：事务级 advisory lock（提交/回滚自动释放）。
        query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(tenant)
            .execute(&mut *tx)
            .await?;
        let row: Option<(i64, String)> =
            query_as("SELECT seq, seal FROM audit WHERE tenant = $1 ORDER BY seq DESC LIMIT 1")
                .bind(tenant)
                .fetch_optional(&mut *tx)
                .await?;
        let (last, prev) = match row {
            Some((s, se)) => (u32_of(s)?, se),
            None => (0, chain::GENESIS.to_string()),
        };
        let seq = last + 1;
        let seal = chain::entry_seal(seq, &prev, &action);
        query(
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
        let row: Option<(i64, String)> =
            query_as("SELECT seq, seal FROM audit WHERE tenant = $1 ORDER BY seq DESC LIMIT 1")
                .bind(tenant)
                .fetch_optional(&self.pool)
                .await?;
        Ok(match row {
            Some((s, se)) => (u32_of(s)?, se),
            None => (0, chain::GENESIS.to_string()),
        })
    }

    async fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError> {
        let rows: Vec<(i64, String, String, String)> = query_as(
            "SELECT seq, prev_seal, action, seal FROM audit WHERE tenant = $1 ORDER BY seq ASC",
        )
        .bind(tenant)
        .fetch_all(&self.pool)
        .await?;
        let mut v = Vec::with_capacity(rows.len());
        for (seq, prev_seal, action, seal) in rows {
            v.push(AuditEntry {
                seq: u32_of(seq)?,
                prev_seal,
                action,
                seal,
            });
        }
        Ok(v)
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
            query_scalar("SELECT COALESCE(MAX(version),0)+1 FROM policy WHERE tenant = $1")
                .bind(tenant)
                .fetch_one(&self.pool)
                .await?;
        query(
            "INSERT INTO policy(tenant,version,toml,proof_ref,created_at) VALUES($1,$2,$3,$4,now()::text)",
        )
        .bind(tenant)
        .bind(next)
        .bind(toml)
        .bind(proof_ref)
        .execute(&self.pool)
        .await?;
        Ok(u32_of(next)?)
    }

    async fn current_policy(
        &self,
        tenant: &str,
    ) -> Result<Option<(u32, String, String)>, StoreError> {
        let row: Option<(i64, String, String)> = query_as(
            "SELECT version, toml, proof_ref FROM policy WHERE tenant = $1 ORDER BY version DESC LIMIT 1",
        )
        .bind(tenant)
        .fetch_optional(&self.pool)
        .await?;
        Ok(match row {
            Some((v, t, p)) => Some((u32_of(v)?, t, p)),
            None => None,
        })
    }

    async fn policy_versions(
        &self,
        tenant: &str,
    ) -> Result<Vec<(u32, String, String)>, StoreError> {
        let rows: Vec<(i64, String, String)> = query_as(
            "SELECT version, created_at, proof_ref FROM policy WHERE tenant = $1 ORDER BY version DESC",
        )
        .bind(tenant)
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for (ver, c, p) in rows {
            out.push((u32_of(ver)?, c, p));
        }
        Ok(out)
    }

    async fn policy_toml(&self, tenant: &str, version: u32) -> Result<Option<String>, StoreError> {
        let row: Option<(String,)> =
            query_as("SELECT toml FROM policy WHERE tenant = $1 AND version = $2")
                .bind(tenant)
                .bind(version as i64)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(t,)| t))
    }

    async fn put_workflow_run(&self, run: &WorkflowRunRow) -> Result<(), StoreError> {
        query(
            "INSERT INTO workflow_run(tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,steps_fingerprint,anchor_len,anchor_head,created_at)
             VALUES($1,$2,$3,$4,$5,$6,$7,$8,now()::text)
             ON CONFLICT (tenant, workflow_run_id) DO UPDATE SET
                overall_verdict   = EXCLUDED.overall_verdict,
                receipt_json      = EXCLUDED.receipt_json,
                workflow_seal     = EXCLUDED.workflow_seal,
                steps_fingerprint = EXCLUDED.steps_fingerprint,
                anchor_len        = EXCLUDED.anchor_len,
                anchor_head       = EXCLUDED.anchor_head",
        )
        .bind(&run.tenant)
        .bind(&run.workflow_run_id)
        .bind(&run.overall_verdict)
        .bind(&run.receipt_json)
        .bind(&run.workflow_seal)
        .bind(&run.steps_fingerprint)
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
        let row: Option<(String, String, String, String, String, String, i64, String, String)> = query_as(
            "SELECT tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,steps_fingerprint,anchor_len,anchor_head,created_at
             FROM workflow_run WHERE tenant = $1 AND workflow_run_id = $2",
        )
        .bind(tenant)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some((
                tenant,
                workflow_run_id,
                overall_verdict,
                receipt_json,
                workflow_seal,
                steps_fingerprint,
                anchor_len,
                anchor_head,
                created_at,
            )) => Ok(Some(WorkflowRunRow {
                tenant,
                workflow_run_id,
                overall_verdict,
                receipt_json,
                workflow_seal,
                steps_fingerprint,
                anchor_len: u32_of(anchor_len)?,
                anchor_head,
                created_at,
            })),
            None => Ok(None),
        }
    }

    async fn save_config(
        &self,
        tenant: &str,
        key: &str,
        value: &str,
        updated_by: &str,
    ) -> Result<u32, StoreError> {
        let next: i64 = query_scalar(
            "SELECT COALESCE(MAX(version),0)+1 FROM config WHERE tenant=$1 AND key=$2",
        )
        .bind(tenant)
        .bind(key)
        .fetch_one(&self.pool)
        .await?;
        query(
            "INSERT INTO config(tenant,key,version,value,updated_by,created_at) VALUES($1,$2,$3,$4,$5,now()::text)",
        )
        .bind(tenant)
        .bind(key)
        .bind(next)
        .bind(value)
        .bind(updated_by)
        .execute(&self.pool)
        .await?;
        Ok(u32_of(next)?)
    }

    async fn config_current(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Option<(u32, String)>, StoreError> {
        let row: Option<(i64, String)> = query_as(
            "SELECT version,value FROM config WHERE tenant=$1 AND key=$2 ORDER BY version DESC LIMIT 1",
        )
        .bind(tenant)
        .bind(key)
        .fetch_optional(&self.pool)
        .await?;
        Ok(match row {
            Some((v, val)) => Some((u32_of(v)?, val)),
            None => None,
        })
    }

    async fn config_history(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Vec<(u32, String, String, String)>, StoreError> {
        let rows: Vec<(i64, String, String, String)> = query_as(
            "SELECT version,value,updated_by,created_at FROM config WHERE tenant=$1 AND key=$2 ORDER BY version DESC",
        )
        .bind(tenant)
        .bind(key)
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for (ver, val, u, c) in rows {
            out.push((u32_of(ver)?, val, u, c));
        }
        Ok(out)
    }

    async fn config_version_value(
        &self,
        tenant: &str,
        key: &str,
        version: u32,
    ) -> Result<Option<String>, StoreError> {
        let row: Option<(String,)> =
            query_as("SELECT value FROM config WHERE tenant=$1 AND key=$2 AND version=$3")
                .bind(tenant)
                .bind(key)
                .bind(version as i64)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(v,)| v))
    }
}

impl PgStore {
    /// 批量追加（单事务 + 租户 advisory lock）：语义与逐条 `append` 等价，用于回填/迁移/规模测试。
    /// 每 500 行一条多值 INSERT，减少 round-trip；同租户仍串行，跨租户可并行。
    pub async fn append_many(
        &self,
        tenant: &str,
        actions: &[String],
    ) -> Result<Vec<AuditEntry>, StoreError> {
        const BATCH: usize = 500;
        let mut tx = self.pool.begin().await?;
        query("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)")
            .bind(tenant)
            .execute(&mut *tx)
            .await?;
        let row: Option<(i64, String)> =
            query_as("SELECT seq, seal FROM audit WHERE tenant = $1 ORDER BY seq DESC LIMIT 1")
                .bind(tenant)
                .fetch_optional(&mut *tx)
                .await?;
        let (mut seq, mut prev) = match row {
            Some((s, se)) => (u32_of(s)?, se),
            None => (0, chain::GENESIS.to_string()),
        };
        let mut out: Vec<AuditEntry> = Vec::with_capacity(actions.len());
        for chunk in actions.chunks(BATCH) {
            let mut rows: Vec<(u32, String, String, String)> = Vec::with_capacity(chunk.len());
            for action in chunk {
                let action = redact(action);
                seq = seq
                    .checked_add(1)
                    .ok_or_else(|| StoreError::Internal("audit seq 溢出".into()))?;
                let seal = chain::entry_seal(seq, &prev, &action);
                rows.push((seq, prev.clone(), action.clone(), seal.clone()));
                out.push(AuditEntry {
                    seq,
                    prev_seal: prev.clone(),
                    action,
                    seal: seal.clone(),
                });
                prev = seal;
            }
            let mut sql = String::from(
                "INSERT INTO audit(tenant,seq,prev_seal,action,seal,created_at) VALUES ",
            );
            for i in 0..rows.len() {
                if i > 0 {
                    sql.push(',');
                }
                let b = i * 5;
                sql.push_str(&format!(
                    "(${},${},${},${},${},now()::text)",
                    b + 1,
                    b + 2,
                    b + 3,
                    b + 4,
                    b + 5
                ));
            }
            let mut q = query(AssertSqlSafe(sql));
            for (s, p, a, se) in &rows {
                q = q.bind(tenant).bind(*s as i64).bind(p).bind(a).bind(se);
            }
            q.execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(out)
    }
}
