//! 持久化审计存储（SQLite，rusqlite，同步底层）。
//! 链结构与校验复用 `factseal_evidence::chain`；数据库只负责持久化。
//!
//! **多租户**：`audit` 以 `(tenant, seq)` 复合主键，每租户一条独立链（seq 各自从 1 起）；
//! `policy` 以 `(tenant, version)` 复合主键；`workflow_run` 以 `(tenant, workflow_run_id)` 复合主键。

use factseal_core::redact::redact;
use factseal_evidence::chain::{self, AuditEntry};
use rusqlite::{params, Connection};

use crate::storage::{StoreError, WorkflowRunRow};

/// i64 → u32 的 fail-closed 转换：负值或越界直接报错，避免 SQLite 数据损坏/被篡改时
/// 用 `as u32` 静默回绕（与 PG 侧 `u32_of` 语义一致）。返回 `rusqlite::Result`，
/// 函数体与 `query_map` 闭包内都能用 `?`。
fn u32_of(v: i64) -> rusqlite::Result<u32> {
    u32::try_from(v).map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            0,
            rusqlite::types::Type::Integer,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("数据库整型 {v} 超出 u32 范围（fail-closed）"),
            )),
        )
    })
}

/// 审计库：追加式哈希链落 SQLite（底层同步实现，供 `storage::sqlite::SqliteStore` 阻塞桥接）。
pub struct AuditStore {
    conn: Connection,
}

impl AuditStore {
    pub fn open(path: &str) -> Result<Self, StoreError> {
        let s = Self {
            conn: Connection::open(path)?,
        };
        s.init()?;
        Ok(s)
    }
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let s = Self {
            conn: Connection::open_in_memory()?,
        };
        s.init()?;
        Ok(s)
    }
    fn init(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS audit(
                tenant TEXT NOT NULL,
                seq INTEGER NOT NULL,
                prev_seal TEXT NOT NULL,
                action TEXT NOT NULL,
                seal TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY(tenant, seq)
            );
            CREATE TABLE IF NOT EXISTS policy(
                tenant TEXT NOT NULL,
                version INTEGER NOT NULL,
                toml TEXT NOT NULL,
                proof_ref TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY(tenant, version)
            );
            CREATE TABLE IF NOT EXISTS workflow_run(
                tenant TEXT NOT NULL,
                workflow_run_id TEXT NOT NULL,
                overall_verdict TEXT NOT NULL,
                receipt_json TEXT NOT NULL,
                workflow_seal TEXT NOT NULL,
                steps_fingerprint TEXT NOT NULL DEFAULT '',
                anchor_len INTEGER NOT NULL,
                anchor_head TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY(tenant, workflow_run_id)
            );
            CREATE TABLE IF NOT EXISTS config(
                tenant TEXT NOT NULL,
                key TEXT NOT NULL,
                version INTEGER NOT NULL,
                value TEXT NOT NULL,
                updated_by TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY(tenant, key, version)
            );
            CREATE INDEX IF NOT EXISTS idx_audit_tenant_created ON audit(tenant, created_at);",
        )?;
        // 旧库补列（SQLite 不支持 ADD COLUMN IF NOT EXISTS）：指纹缺失时按空值落盘，读取端会判 409。
        if !self.has_column("workflow_run", "steps_fingerprint")? {
            self.conn.execute_batch(
                "ALTER TABLE workflow_run ADD COLUMN steps_fingerprint TEXT NOT NULL DEFAULT ''",
            )?;
        }
        Ok(())
    }

    fn has_column(&self, table: &str, col: &str) -> Result<bool, StoreError> {
        let mut st = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let mut rows = st.query([])?;
        while let Some(r) = rows.next()? {
            let name: String = r.get(1)?;
            if name == col {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// 追加一条操作留痕，自动接该租户链上一条封签（每租户独立 seq）。
    pub fn append(&self, action: &str, tenant: &str) -> Result<AuditEntry, StoreError> {
        let action = &redact(action); // PII 脱敏后再落库/封签
        let (last_seq, prev) = self.head_of(tenant)?;
        let seq = last_seq + 1;
        let seal = chain::entry_seal(seq, &prev, action);
        self.conn.execute(
            "INSERT INTO audit(tenant,seq,prev_seal,action,seal,created_at) VALUES(?1,?2,?3,?4,?5,datetime('now'))",
            params![tenant, seq as i64, &prev, action, &seal],
        )?;
        Ok(AuditEntry {
            seq,
            prev_seal: prev,
            action: action.to_string(),
            seal,
        })
    }

    /// 批量追加（单事务）：按顺序接链、一次提交；语义与逐条 `append` 等价。
    /// 用于回填/迁移/规模压测（避免逐条 fsync 把吞吐压到个位数）。
    pub fn append_many(
        &self,
        actions: &[String],
        tenant: &str,
    ) -> Result<Vec<AuditEntry>, StoreError> {
        let (mut seq, mut prev) = self.head_of(tenant)?;
        let tx = self.conn.unchecked_transaction()?;
        let mut out = Vec::with_capacity(actions.len());
        {
            let mut st = tx.prepare(
                "INSERT INTO audit(tenant,seq,prev_seal,action,seal,created_at)
                 VALUES(?1,?2,?3,?4,?5,datetime('now'))",
            )?;
            for action in actions {
                let action = redact(action);
                seq = seq
                    .checked_add(1)
                    .ok_or_else(|| StoreError::Internal("audit seq 溢出".into()))?;
                let seal = chain::entry_seal(seq, &prev, &action);
                st.execute(params![tenant, seq as i64, &prev, &action, &seal])?;
                out.push(AuditEntry {
                    seq,
                    prev_seal: prev,
                    action: action.to_string(),
                    seal: seal.clone(),
                });
                prev = seal;
            }
        }
        tx.commit()?;
        Ok(out)
    }

    /// 某租户链头（seq + seal）；空链返回 (0, GENESIS)。
    pub fn head_of(&self, tenant: &str) -> Result<(u32, String), StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT seq,seal FROM audit WHERE tenant=?1 ORDER BY seq DESC LIMIT 1")?;
        let mut rows = st.query(params![tenant])?;
        if let Some(r) = rows.next()? {
            let seq: i64 = r.get(0)?;
            let seal: String = r.get(1)?;
            let seq32 = u32::try_from(seq)
                .map_err(|_| StoreError::Internal(format!("audit seq 越界: {seq}")))?;
            Ok((seq32, seal))
        } else {
            Ok((0, chain::GENESIS.to_string()))
        }
    }

    /// 按租户查询整链（物理隔离：WHERE tenant，seq 升序）。
    pub fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT seq,prev_seal,action,seal FROM audit WHERE tenant=?1 ORDER BY seq ASC",
        )?;
        let it = st.query_map(params![tenant], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        let mut v = Vec::new();
        for row in it {
            let (seq_i, prev_seal, action, seal) = row?;
            let seq = u32::try_from(seq_i)
                .map_err(|_| StoreError::Internal(format!("audit seq 越界: {seq_i}")))?;
            v.push(AuditEntry {
                seq,
                prev_seal,
                action,
                seal,
            });
        }
        Ok(v)
    }

    /// 校验某租户整链一致性（复用 evidence::chain::verify）。
    pub fn verify(&self, tenant: &str) -> Result<(), StoreError> {
        let v = self.all_by_tenant(tenant)?;
        chain::verify(&v).map_err(StoreError::Chain)
    }
}

impl AuditStore {
    /// 追加一个策略版本（按租户独立递增），返回版本号。
    pub fn save_policy(
        &self,
        tenant: &str,
        toml: &str,
        proof_ref: &str,
    ) -> Result<u32, StoreError> {
        let next: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(version),0)+1 FROM policy WHERE tenant=?1",
            params![tenant],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO policy(tenant,version,toml,proof_ref,created_at) VALUES(?1,?2,?3,?4,datetime('now'))",
            params![tenant, next, toml, proof_ref],
        )?;
        Ok(next as u32)
    }
    /// 某租户当前(最新)策略：version, toml, proof_ref。
    pub fn current_policy(
        &self,
        tenant: &str,
    ) -> Result<Option<(u32, String, String)>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT version,toml,proof_ref FROM policy WHERE tenant=?1 ORDER BY version DESC LIMIT 1",
        )?;
        let mut rows = st.query(params![tenant])?;
        if let Some(r) = rows.next()? {
            Ok(Some((u32_of(r.get::<_, i64>(0)?)?, r.get(1)?, r.get(2)?)))
        } else {
            Ok(None)
        }
    }
    /// 某租户全部版本：version, created_at, proof_ref（倒序）。
    pub fn policy_versions(&self, tenant: &str) -> Result<Vec<(u32, String, String)>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT version,created_at,proof_ref FROM policy WHERE tenant=?1 ORDER BY version DESC",
        )?;
        let it = st.query_map(params![tenant], |r| {
            Ok((u32_of(r.get::<_, i64>(0)?)?, r.get(1)?, r.get(2)?))
        })?;
        let mut v = Vec::new();
        for e in it {
            v.push(e?);
        }
        Ok(v)
    }
    /// 取某租户指定版本策略 toml。
    pub fn policy_toml(&self, tenant: &str, version: u32) -> Result<Option<String>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT toml FROM policy WHERE tenant=?1 AND version=?2")?;
        let mut rows = st.query(params![tenant, version as i64])?;
        if let Some(r) = rows.next()? {
            Ok(Some(r.get(0)?))
        } else {
            Ok(None)
        }
    }
}

// ================= WorkflowGuard 整体结论持久化（幂等） =================
impl AuditStore {
    /// 幂等写入工作流整体结论：按 `(tenant, workflow_run_id)` upsert。
    /// **不重算 `workflow_seal`**（由业务层算好只落盘）；首次终态不被幂等重放改写由 handler 层 `get` 命中保障。
    pub fn put_workflow_run(&self, run: &WorkflowRunRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO workflow_run(tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,steps_fingerprint,anchor_len,anchor_head,created_at)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,datetime('now'))
             ON CONFLICT(tenant,workflow_run_id) DO UPDATE SET
                overall_verdict=excluded.overall_verdict,
                receipt_json=excluded.receipt_json,
                workflow_seal=excluded.workflow_seal,
                steps_fingerprint=excluded.steps_fingerprint,
                anchor_len=excluded.anchor_len,
                anchor_head=excluded.anchor_head",
            params![
                run.tenant,
                run.workflow_run_id,
                run.overall_verdict,
                run.receipt_json,
                run.workflow_seal,
                run.steps_fingerprint,
                run.anchor_len as i64,
                run.anchor_head
            ],
        )?;
        Ok(())
    }
    /// 取工作流整体结论；未命中 `Ok(None)`；跨租户天然 `None`（WHERE tenant）。
    pub fn get_workflow_run(
        &self,
        tenant: &str,
        id: &str,
    ) -> Result<Option<WorkflowRunRow>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT tenant,workflow_run_id,overall_verdict,receipt_json,workflow_seal,steps_fingerprint,anchor_len,anchor_head,created_at
             FROM workflow_run WHERE tenant=?1 AND workflow_run_id=?2",
        )?;
        let mut rows = st.query(params![tenant, id])?;
        if let Some(r) = rows.next()? {
            Ok(Some(WorkflowRunRow {
                tenant: r.get(0)?,
                workflow_run_id: r.get(1)?,
                overall_verdict: r.get(2)?,
                receipt_json: r.get(3)?,
                workflow_seal: r.get(4)?,
                steps_fingerprint: r.get(5)?,
                anchor_len: u32_of(r.get::<_, i64>(6)?)?,
                anchor_head: r.get(7)?,
                created_at: r.get(8)?,
            }))
        } else {
            Ok(None)
        }
    }
}

impl AuditStore {
    /// 追加一个配置版本（按租户+键独立递增），返回版本号。
    pub fn save_config(
        &self,
        tenant: &str,
        key: &str,
        value: &str,
        updated_by: &str,
    ) -> Result<u32, StoreError> {
        let next: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(version),0)+1 FROM config WHERE tenant=?1 AND key=?2",
            params![tenant, key],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO config(tenant,key,version,value,updated_by,created_at) VALUES(?1,?2,?3,?4,?5,datetime('now'))",
            params![tenant, key, next, value, updated_by],
        )?;
        Ok(next as u32)
    }
    /// 某租户+键当前(最新)配置：(version, value)。
    pub fn config_current(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Option<(u32, String)>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT version,value FROM config WHERE tenant=?1 AND key=?2 ORDER BY version DESC LIMIT 1",
        )?;
        let mut rows = st.query(params![tenant, key])?;
        if let Some(r) = rows.next()? {
            Ok(Some((u32_of(r.get::<_, i64>(0)?)?, r.get(1)?)))
        } else {
            Ok(None)
        }
    }
    /// 某租户+键全部历史：(version, value, updated_by, created_at)，倒序。
    pub fn config_history(
        &self,
        tenant: &str,
        key: &str,
    ) -> Result<Vec<(u32, String, String, String)>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT version,value,updated_by,created_at FROM config WHERE tenant=?1 AND key=?2 ORDER BY version DESC",
        )?;
        let it = st.query_map(params![tenant, key], |r| {
            Ok((
                u32_of(r.get::<_, i64>(0)?)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
            ))
        })?;
        let mut v = Vec::new();
        for e in it {
            v.push(e?);
        }
        Ok(v)
    }
    /// 取指定版本配置值。
    pub fn config_version_value(
        &self,
        tenant: &str,
        key: &str,
        version: u32,
    ) -> Result<Option<String>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT value FROM config WHERE tenant=?1 AND key=?2 AND version=?3")?;
        let mut rows = st.query(params![tenant, key, version as i64])?;
        if let Some(r) = rows.next()? {
            Ok(Some(r.get(0)?))
        } else {
            Ok(None)
        }
    }
}

impl AuditStore {
    /// 检索（4.3）：按租户、游标 `after_seq`、页大小 `limit` 顺序返回；
    /// 调用方以最后一条 `seq` 作为下一页游标（`after_seq`）。
    pub fn query_page(
        &self,
        tenant: &str,
        after_seq: u32,
        limit: usize,
    ) -> Result<Vec<AuditEntry>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT seq,prev_seal,action,seal FROM audit WHERE tenant=?1 AND seq>?2 ORDER BY seq ASC LIMIT ?3",
        )?;
        let it = st.query_map(params![tenant, after_seq as i64, limit as i64], |r| {
            Ok(AuditEntry {
                seq: u32_of(r.get::<_, i64>(0)?)?,
                prev_seal: r.get(1)?,
                action: r.get(2)?,
                seal: r.get(3)?,
            })
        })?;
        let mut v = Vec::new();
        for e in it {
            v.push(e?);
        }
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn append_and_verify() {
        let s = AuditStore::open_in_memory().unwrap();
        s.append("refund 5000 -> ALLOW", "default").unwrap();
        s.append("refund 50000 -> BLOCK", "default").unwrap();
        assert_eq!(s.all_by_tenant("default").unwrap().len(), 2);
        assert!(s.verify("default").is_ok());
        let (seq, seal) = s.head_of("default").unwrap();
        assert_eq!(seq, 2);
        assert_eq!(seal.len(), 64);
    }

    #[test]
    fn append_many_matches_sequential_semantics() {
        let s = AuditStore::open_in_memory().unwrap();
        let actions: Vec<String> = (1..=5).map(|i| format!("op {i}")).collect();
        let batch = s.append_many(&actions, "t").unwrap();
        assert_eq!(batch.len(), 5);
        assert_eq!(batch[4].seq, 5);
        assert!(s.verify("t").is_ok());
        let one = s.append("op 6", "t").unwrap();
        assert_eq!(one.seq, 6);
        assert_eq!(one.prev_seal, batch[4].seal);
        assert_eq!(s.all_by_tenant("t").unwrap().len(), 6);
    }

    #[test]
    fn tenants_have_independent_chains() {
        let s = AuditStore::open_in_memory().unwrap();
        s.append("a1", "t1").unwrap();
        s.append("b1", "t2").unwrap();
        s.append("a2", "t1").unwrap();
        assert_eq!(s.all_by_tenant("t1").unwrap().len(), 2);
        assert_eq!(s.all_by_tenant("t2").unwrap().len(), 1);
        // 每租户 seq 独立从 1 起，各自可 verify
        assert!(s.verify("t1").is_ok());
        assert!(s.verify("t2").is_ok());
    }

    #[test]
    fn workflow_run_idempotent_upsert() {
        let s = AuditStore::open_in_memory().unwrap();
        let row = WorkflowRunRow {
            tenant: "default".into(),
            workflow_run_id: "run-1".into(),
            overall_verdict: "running".into(),
            receipt_json: "{}".into(),
            workflow_seal: "v1:abc".into(),
            steps_fingerprint: "fp".into(),
            anchor_len: 0,
            anchor_head: "GENESIS".into(),
            created_at: String::new(),
        };
        s.put_workflow_run(&row).unwrap();
        let mut done = row.clone();
        done.overall_verdict = "block".into();
        done.anchor_len = 2;
        s.put_workflow_run(&done).unwrap();
        let got = s.get_workflow_run("default", "run-1").unwrap().unwrap();
        assert_eq!(got.overall_verdict, "block");
        assert_eq!(got.anchor_len, 2);
        assert!(s.get_workflow_run("other", "run-1").unwrap().is_none());
    }
}

#[cfg(test)]
mod query_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn cursor_pagination() {
        let s = AuditStore::open_in_memory().unwrap();
        for i in 0..5 {
            s.append(&format!("op {i}"), "t").unwrap();
        }
        let seqs = |v: &[AuditEntry]| v.iter().map(|e| e.seq).collect::<Vec<_>>();
        assert_eq!(seqs(&s.query_page("t", 0, 2).unwrap()), vec![1, 2]);
        assert_eq!(seqs(&s.query_page("t", 2, 2).unwrap()), vec![3, 4]);
        assert_eq!(seqs(&s.query_page("t", 4, 2).unwrap()), vec![5]);
        assert!(s.query_page("t", 5, 2).unwrap().is_empty());
    }
}
#[cfg(test)]
mod u32_of_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::u32_of;

    #[test]
    fn converts_in_range_rejects_negative_and_overflow() {
        assert_eq!(u32_of(0).unwrap(), 0);
        assert_eq!(u32_of(42).unwrap(), 42);
        assert_eq!(u32_of(u32::MAX as i64).unwrap(), u32::MAX);
        // fail-closed：负值与越界必须报错，而非静默回绕
        assert!(u32_of(-1).is_err());
        assert!(u32_of(u32::MAX as i64 + 1).is_err());
    }
}
