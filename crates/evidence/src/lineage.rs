//! 来源谱系独立性校验（同源假印证防护）。
//!
//! 多个模型/转述引用同一原始出处时，相似结论不算多方印证：
//! 按来源谱系算独立性，同一共同祖先只计一票，并标出共同祖先供复核。
//! 纯校验，不抓取、不判定内容真伪。

use std::collections::BTreeMap;

/// 一条证据的来源声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceClaim {
    /// 证据 id（模型名/转述者/条目 id）。
    pub id: String,
    /// 直接引用来源 id。
    pub cites: String,
    /// 追溯到的原始出处 id（共同祖先候选）；未知填空。
    pub root: String,
}

/// 谱系审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageReport {
    /// 独立票数（不同 root 的个数）。
    pub independent_votes: usize,
    /// 共同祖先 -> 共享它的证据 id 列表（仅 >1 条的组）。
    pub shared_ancestors: Vec<(String, Vec<String>)>,
    /// 逐条问题（缺 root、root==自身循环、空 id 等）。
    pub problems: Vec<String>,
}

impl LineageReport {
    /// 可宣称「多方印证」当且仅当独立票数 >=2 且无问题。
    pub fn corroborated(&self) -> bool {
        self.independent_votes >= 2 && self.problems.is_empty()
    }
}

/// 审计一组来源声明。
pub fn audit_lineage(claims: &[SourceClaim]) -> LineageReport {
    let mut problems = Vec::new();
    if claims.is_empty() {
        problems.push("空证据集：缺证据不通过".to_string());
    }
    let mut by_root: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in claims {
        if c.id.trim().is_empty() {
            problems.push("证据 id 为空".to_string());
            continue;
        }
        if c.root.trim().is_empty() {
            problems.push(format!("{} 未声明原始出处，不得计独立票", c.id));
            continue;
        }
        if c.root == c.id {
            problems.push(format!("{} 原始出处指向自身，谱系循环", c.id));
            continue;
        }
        by_root
            .entry(c.root.clone())
            .or_default()
            .push(c.id.clone());
    }
    let shared_ancestors: Vec<(String, Vec<String>)> = by_root
        .iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(root, ids)| (root.clone(), ids.clone()))
        .collect();
    LineageReport {
        independent_votes: by_root.len(),
        shared_ancestors,
        problems,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(id: &str, root: &str) -> SourceClaim {
        SourceClaim {
            id: id.into(),
            cites: "x".into(),
            root: root.into(),
        }
    }

    #[test]
    fn same_root_counts_one_vote() {
        let r = audit_lineage(&[
            claim("m1", "src-a"),
            claim("m2", "src-a"),
            claim("m3", "src-a"),
        ]);
        assert_eq!(r.independent_votes, 1);
        assert!(!r.corroborated());
        assert_eq!(r.shared_ancestors.len(), 1);
        assert_eq!(r.shared_ancestors[0].0, "src-a");
    }

    #[test]
    fn distinct_roots_corroborate() {
        let r = audit_lineage(&[claim("m1", "src-a"), claim("m2", "src-b")]);
        assert_eq!(r.independent_votes, 2);
        assert!(r.corroborated());
        assert!(r.shared_ancestors.is_empty());
    }

    #[test]
    fn missing_root_not_counted() {
        let r = audit_lineage(&[claim("m1", "src-a"), claim("m2", "")]);
        assert_eq!(r.independent_votes, 1);
        assert!(!r.corroborated());
        assert_eq!(r.problems.len(), 1);
    }

    #[test]
    fn empty_and_self_loop_rejected() {
        assert!(!audit_lineage(&[]).corroborated());
        let r = audit_lineage(&[claim("m1", "m1"), claim("m2", "src-b")]);
        assert!(!r.corroborated());
        assert_eq!(r.problems.len(), 1);
    }
}
