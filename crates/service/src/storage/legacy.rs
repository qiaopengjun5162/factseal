//! 存量留痕导入器（24.2）：把**旧 SQLite 审计库**（旧 schema：全局 `seq`，可能已 ALTER 加 `tenant` 列）
//! 逐条重放到新的多租户存储，按租户重建独立链，并在结束后逐租户 `verify` 复校。
//!
//! 语义：不搬运旧 seal（旧链可能是全局 seq、跨租户交错甚至不完整）；只搬运 `action` 原文，
//! 由新存储按 `(tenant, seq)` 独立链重算封签，从而得到**自洽、可验证**的新链。

use rusqlite::Connection;

use super::StoreError;
use crate::store::AuditStore;

/// 导入结果：租户数 + 记录数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub tenants: usize,
    pub records: usize,
}

fn has_column(conn: &Connection, table: &str, col: &str) -> Result<bool, StoreError> {
    if table != "audit" {
        return Err(StoreError::Internal(format!(
            "非预期表名（仅允许 audit）：{table}"
        )));
    }
    let mut st = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = st.query([])?;
    while let Some(r) = rows.next()? {
        let name: String = r.get(1)?;
        if name == col {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 从 `legacy_path` 读取旧审计记录，逐条 `append` 到 `target`（新存储），并逐租户 `verify`。
/// 任一租户复校失败即返回错误（调用方应视为导入失败并回滚）。
pub fn import_legacy(legacy_path: &str, target: &AuditStore) -> Result<ImportReport, StoreError> {
    let conn = Connection::open(legacy_path)?;
    let has_tenant = has_column(&conn, "audit", "tenant")?;
    let sql = if has_tenant {
        "SELECT tenant, action FROM audit ORDER BY tenant ASC, seq ASC"
    } else {
        "SELECT 'default' AS tenant, action FROM audit ORDER BY seq ASC"
    };
    let mut st = conn.prepare(sql)?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;

    let mut order: Vec<String> = Vec::new();
    let mut records = 0usize;
    for row in rows {
        let (tenant, action) = row?;
        if order.last().map(|t| t != &tenant).unwrap_or(true) {
            order.push(tenant.clone());
        }
        target.append(&action, &tenant)?;
        records += 1;
    }
    // 全链复校：任一租户链不自洽即视为导入失败。
    for t in &order {
        target.verify(t)?;
    }
    Ok(ImportReport {
        tenants: order.len(),
        records,
    })
}

/// 从**文本留痕**导入（4.5 的 P0 文本路径）：每行 `action`，或 `tenant<TAB>action`；
/// 复用 `append` 重建每租户链并逐租户 `verify` 复校。
#[allow(dead_code)] // 4.5 文本导入的公共入口，当前仅测试调用；保留供迁移器/外部复用
pub fn import_text_log(text: &str, target: &AuditStore) -> Result<ImportReport, StoreError> {
    let mut order: Vec<String> = Vec::new();
    let mut records = 0usize;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (tenant, action) = match line.split_once('\t') {
            Some((t, a)) => (t.trim(), a.trim()),
            None => ("default", line),
        };
        if order.last().map(|t| t != tenant).unwrap_or(true) {
            order.push(tenant.to_string());
        }
        target.append(action, tenant)?;
        records += 1;
    }
    for t in &order {
        target.verify(t)?;
    }
    Ok(ImportReport {
        tenants: order.len(),
        records,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn legacy_db() -> String {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("fs_legacy_{}_{}.db", std::process::id(), n))
            .to_string_lossy()
            .to_string()
    }

    fn make_legacy(path: &str) {
        let c = Connection::open(path).unwrap();
        // 旧 schema：全局 seq 主键 + 已 ALTER 的 tenant 列；seal/prev 值故意不合法，验证「重建而非搬运」。
        c.execute_batch(
            "CREATE TABLE audit(
                seq INTEGER PRIMARY KEY,
                prev_seal TEXT NOT NULL,
                action TEXT NOT NULL,
                seal TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            ALTER TABLE audit ADD COLUMN tenant TEXT NOT NULL DEFAULT 'default';",
        )
        .unwrap();
        c.execute(
            "INSERT INTO audit(seq,prev_seal,action,seal,created_at,tenant) VALUES(1,'GENESIS','a1','x','t','A')",
            [],
        )
        .unwrap();
        c.execute(
            "INSERT INTO audit(seq,prev_seal,action,seal,created_at,tenant) VALUES(2,'x','b1','y','t','B')",
            [],
        )
        .unwrap();
        c.execute(
            "INSERT INTO audit(seq,prev_seal,action,seal,created_at,tenant) VALUES(3,'y','a2','z','t','A')",
            [],
        )
        .unwrap();
    }

    #[test]
    fn import_rebuilds_valid_per_tenant_chains() {
        let p = legacy_db();
        make_legacy(&p);
        let target = AuditStore::open_in_memory().unwrap();
        let rep = import_legacy(&p, &target).unwrap();
        assert_eq!(rep.records, 3);
        assert_eq!(rep.tenants, 2);
        // 每租户独立链重建且自洽（旧 seal 被丢弃重算）。
        assert!(target.verify("A").is_ok());
        assert!(target.verify("B").is_ok());
        assert_eq!(target.all_by_tenant("A").unwrap().len(), 2);
        assert_eq!(target.all_by_tenant("B").unwrap().len(), 1);
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn import_handles_missing_tenant_column_as_default() {
        let p = legacy_db();
        let c = Connection::open(&p).unwrap();
        c.execute_batch(
            "CREATE TABLE audit(seq INTEGER PRIMARY KEY, prev_seal TEXT NOT NULL, action TEXT NOT NULL, seal TEXT NOT NULL, created_at TEXT NOT NULL);",
        )
        .unwrap();
        c.execute(
            "INSERT INTO audit(seq,prev_seal,action,seal,created_at) VALUES(1,'GENESIS','x','s','t')",
            [],
        )
        .unwrap();
        drop(c);
        let target = AuditStore::open_in_memory().unwrap();
        let rep = import_legacy(&p, &target).unwrap();
        assert_eq!(rep.records, 1);
        assert_eq!(rep.tenants, 1);
        assert!(target.verify("default").is_ok());
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
mod text_import_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn import_text_two_tenants_and_verify() {
        let t = AuditStore::open_in_memory().unwrap();
        let text = "# audit log\nA\ta1\nA\ta2\nB\tb1\nplain_action\n";
        let rep = import_text_log(text, &t).unwrap();
        assert_eq!(rep.records, 4);
        assert_eq!(rep.tenants, 3);
        assert!(t.verify("A").is_ok());
        assert!(t.verify("B").is_ok());
        assert!(t.verify("default").is_ok());
    }
}
