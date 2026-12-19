//! 持久化审计存储（SQLite，rusqlite）。**链结构与校验复用 `factseal_evidence::chain`**，
//! 数据库只负责持久化，链的正确性仍由 evidence 保证（同源逻辑）。

use factseal_core::redact::redact;
use factseal_evidence::chain::{self, AuditEntry, ChainError};
use rusqlite::{params, Connection};

#[derive(Debug)]
pub enum StoreError {
    Db(rusqlite::Error),
    Chain(ChainError),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Db(e) => write!(f, "sqlite: {e}"),
            StoreError::Chain(e) => write!(f, "chain: {e}"),
        }
    }
}
impl std::error::Error for StoreError {}
impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Db(e)
    }
}

/// 审计库：追加式哈希链落 SQLite。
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
                seq INTEGER PRIMARY KEY,
                prev_seal TEXT NOT NULL,
                action TEXT NOT NULL,
                seal TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS policy(
                version INTEGER PRIMARY KEY,
                toml TEXT NOT NULL,
                proof_ref TEXT NOT NULL,
                created_at TEXT NOT NULL
            );",
        )?;
        // 兼容旧库：无 tenant 列则补列（已存在则忽略）
        let _ = self.conn.execute(
            "ALTER TABLE audit ADD COLUMN tenant TEXT NOT NULL DEFAULT 'default'",
            [],
        );
        Ok(())
    }

    /// 追加一条操作留痕，自动接上一条封签。
    pub fn append(&self, action: &str, tenant: &str) -> Result<AuditEntry, StoreError> {
        let action = &redact(action); // PII 脱敏后再落库/封签
        let (last_seq, prev) = self.head()?;
        let seq = last_seq + 1;
        let seal = chain::entry_seal(seq, &prev, action);
        self.conn.execute(
            "INSERT INTO audit(seq,prev_seal,action,seal,created_at,tenant) VALUES(?1,?2,?3,?4,datetime('now'),?5)",
            params![seq as i64, &prev, action, &seal, tenant],
        )?;
        Ok(AuditEntry {
            seq,
            prev_seal: prev,
            action: action.to_string(),
            seal,
        })
    }

    /// 链头（seq + seal）；空链返回 (0, GENESIS)。可作为"锚点"外置，防删尾。
    pub fn head(&self) -> Result<(u32, String), StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT seq,seal FROM audit ORDER BY seq DESC LIMIT 1")?;
        let mut rows = st.query([])?;
        if let Some(r) = rows.next()? {
            let seq: i64 = r.get(0)?;
            let seal: String = r.get(1)?;
            Ok((seq as u32, seal))
        } else {
            Ok((0, chain::GENESIS.to_string()))
        }
    }

    pub fn all(&self) -> Result<Vec<AuditEntry>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT seq,prev_seal,action,seal FROM audit ORDER BY seq ASC")?;
        let it = st.query_map([], |r| {
            Ok(AuditEntry {
                seq: r.get::<_, i64>(0)? as u32,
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

    /// 按租户查询（物理隔离：WHERE tenant）。
    pub fn all_by_tenant(&self, tenant: &str) -> Result<Vec<AuditEntry>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT seq,prev_seal,action,seal FROM audit WHERE tenant=?1 ORDER BY seq ASC",
        )?;
        let it = st.query_map(params![tenant], |r| {
            Ok(AuditEntry {
                seq: r.get::<_, i64>(0)? as u32,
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

    /// 校验整链一致性（复用 evidence::chain::verify）。
    pub fn verify(&self) -> Result<(), StoreError> {
        let v = self.all()?;
        chain::verify(&v).map_err(StoreError::Chain)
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
        assert_eq!(s.all().unwrap().len(), 2);
        assert!(s.verify().is_ok());
        let (seq, seal) = s.head().unwrap();
        assert_eq!(seq, 2);
        assert_eq!(seal.len(), 64);
    }
}

// ================= 策略持久化 / 版本 / 回滚 =================
impl AuditStore {
    /// 追加一个策略版本，返回版本号。
    pub fn save_policy(&self, toml: &str, proof_ref: &str) -> Result<u32, StoreError> {
        let next: i64 =
            self.conn
                .query_row("SELECT COALESCE(MAX(version),0)+1 FROM policy", [], |r| {
                    r.get(0)
                })?;
        self.conn.execute(
            "INSERT INTO policy(version,toml,proof_ref,created_at) VALUES(?1,?2,?3,datetime('now'))",
            params![next, toml, proof_ref])?;
        Ok(next as u32)
    }
    /// 当前(最新)策略：version, toml, proof_ref。
    pub fn current_policy(&self) -> Result<Option<(u32, String, String)>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT version,toml,proof_ref FROM policy ORDER BY version DESC LIMIT 1")?;
        let mut rows = st.query([])?;
        if let Some(r) = rows.next()? {
            Ok(Some((r.get::<_, i64>(0)? as u32, r.get(1)?, r.get(2)?)))
        } else {
            Ok(None)
        }
    }
    /// 全部版本：version, created_at, proof_ref（倒序）。
    pub fn policy_versions(&self) -> Result<Vec<(u32, String, String)>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT version,created_at,proof_ref FROM policy ORDER BY version DESC")?;
        let it = st.query_map([], |r| {
            Ok((r.get::<_, i64>(0)? as u32, r.get(1)?, r.get(2)?))
        })?;
        let mut v = Vec::new();
        for e in it {
            v.push(e?);
        }
        Ok(v)
    }
    /// 取指定版本策略 toml。
    pub fn policy_toml(&self, version: u32) -> Result<Option<String>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT toml FROM policy WHERE version=?1")?;
        let mut rows = st.query(params![version as i64])?;
        if let Some(r) = rows.next()? {
            Ok(Some(r.get(0)?))
        } else {
            Ok(None)
        }
    }
}
