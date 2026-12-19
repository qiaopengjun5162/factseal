//! 脱敏导出（4.4）：给定某租户审计链，生成**脱敏**导出条目 + **逐项校验清单(manifest)**。
//! 只读、纯构造（不落库），复用 `core::redact` 与 `evidence::chain::verify`。

use factseal_core::redact::redact;
use factseal_evidence::chain::{self, AuditEntry};

/// 导出中的单条记录（action 已脱敏）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportItem {
    pub seq: u32,
    pub action: String,
    pub seal: String,
    /// 该条在链上结构有效（由整体 verify 保证）。
    pub verified: bool,
}

/// 导出清单：整体锚点 + 链一致性 + 逐项清单。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportManifest {
    pub tenant: String,
    pub count: usize,
    pub anchor_len: u32,
    pub anchor_head: String,
    pub chain_ok: bool,
    pub items: Vec<ExportItem>,
}

/// 构造脱敏导出与校验清单。
pub fn build_export(tenant: &str, chain: &[AuditEntry]) -> ExportManifest {
    let chain_ok = chain.is_empty() || chain::verify(chain).is_ok();
    let items = chain
        .iter()
        .map(|e| ExportItem {
            seq: e.seq,
            action: redact(&e.action),
            seal: e.seal.clone(),
            verified: chain_ok,
        })
        .collect();
    let (anchor_len, anchor_head) = chain
        .last()
        .map(|e| (e.seq, e.seal.clone()))
        .unwrap_or((0, chain::GENESIS.to_string()));
    ExportManifest {
        tenant: tenant.to_string(),
        count: chain.len(),
        anchor_len,
        anchor_head,
        chain_ok,
        items,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::store::AuditStore;

    #[test]
    fn export_redacts_and_verifies() {
        let s = AuditStore::open_in_memory().unwrap();
        s.append("refund 5000 13800138000 -> allow", "default")
            .unwrap();
        s.append("refund 50000 -> block", "default").unwrap();
        let chain = s.all_by_tenant("default").unwrap();
        let m = build_export("default", &chain);
        assert_eq!(m.count, 2);
        assert!(m.chain_ok, "链应通过校验");
        assert_eq!(m.items.len(), 2);
        assert!(m.items.iter().all(|i| i.verified));
        // 脱敏：导出的 action 不含原始手机号。
        assert!(!m.items.iter().any(|i| i.action.contains("13800138000")));
        assert_eq!(m.anchor_len, 2);
        assert_eq!(m.anchor_head, chain[1].seal);
    }

    #[test]
    fn empty_chain_exports_genesis_anchor() {
        let m = build_export("t", &[]);
        assert_eq!(m.count, 0);
        assert!(m.chain_ok);
        assert_eq!(m.anchor_len, 0);
        assert_eq!(m.anchor_head, chain::GENESIS.to_string());
    }
}
