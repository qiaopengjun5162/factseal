//! 溯源审计校验（引用先对账）。
//!
//! 交付前逐条对账：悬空引用与编号缺口拦截并点名，
//! 无来源断言隔离到 Unverified，不混入已验证结论。
//! 纯校验，不抓取、不判定来源内容真伪。

use std::collections::BTreeSet;

/// 一条断言及其引用的来源编号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    /// 断言 id。
    pub id: String,
    /// 引用的来源编号列表；空表示无来源。
    pub citations: Vec<u32>,
}

/// 来源表一条：编号 + 出处。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// 来源编号（从 1 起连续）。
    pub number: u32,
    /// 出处（URL/文献标识等），不得为空。
    pub source: String,
}

/// 溯源审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceReport {
    /// 已验证断言 id（至少一条有效引用且无悬空）。
    pub verified: Vec<String>,
    /// 无来源断言 id（隔离区，不计已验证）。
    pub unverified: Vec<String>,
    /// 逐条问题（悬空引用、编号缺口/重复、空出处等）。
    pub problems: Vec<String>,
}

impl ProvenanceReport {
    /// 可交付当且仅当无对账问题（Unverified 已隔离可随附）。
    pub fn ready_to_deliver(&self) -> bool {
        self.problems.is_empty()
    }

    /// 宣称「全部已验证」当且仅当无问题且 Unverified 为空。
    pub fn fully_verified(&self) -> bool {
        self.problems.is_empty() && self.unverified.is_empty() && !self.verified.is_empty()
    }
}

/// 审计一组断言与来源表。
pub fn audit_provenance(claims: &[Claim], references: &[Reference]) -> ProvenanceReport {
    let mut problems = Vec::new();
    if claims.is_empty() {
        problems.push("空断言集：缺证据不通过".to_string());
    }
    let numbers = check_references(references, &mut problems);
    let (verified, unverified) = check_claims(claims, &numbers, &mut problems);
    check_unused(references, claims, &mut problems);
    ProvenanceReport {
        verified,
        unverified,
        problems,
    }
}

/// 来源表对账：编号从 1 连续、无重复、无 0 号、出处非空。
fn check_references(references: &[Reference], problems: &mut Vec<String>) -> BTreeSet<u32> {
    let mut numbers = BTreeSet::new();
    for r in references {
        if r.number == 0 {
            problems.push("来源编号为 0，编号须从 1 起".to_string());
            continue;
        }
        if !numbers.insert(r.number) {
            problems.push(format!("来源编号 {} 重复", r.number));
        }
        if r.source.trim().is_empty() {
            problems.push(format!("来源 {} 出处为空", r.number));
        }
    }
    if let Some(max) = numbers.iter().next_back() {
        for n in 1..=*max {
            if !numbers.contains(&n) {
                problems.push(format!("来源编号缺口：缺 {}", n));
            }
        }
    }
    numbers
}

/// 断言对账：悬空引用拦截点名，无来源隔离 Unverified。
fn check_claims(
    claims: &[Claim],
    numbers: &BTreeSet<u32>,
    problems: &mut Vec<String>,
) -> (Vec<String>, Vec<String>) {
    let mut verified = Vec::new();
    let mut unverified = Vec::new();
    let mut seen = BTreeSet::new();
    for c in claims {
        if c.id.trim().is_empty() {
            problems.push("断言 id 为空".to_string());
            continue;
        }
        if !seen.insert(c.id.clone()) {
            problems.push(format!("断言 {} 重复", c.id));
            continue;
        }
        if c.citations.is_empty() {
            unverified.push(c.id.clone());
            continue;
        }
        let dangling: Vec<u32> = c
            .citations
            .iter()
            .copied()
            .filter(|n| !numbers.contains(n))
            .collect();
        if dangling.is_empty() {
            verified.push(c.id.clone());
        } else {
            for n in dangling {
                problems.push(format!("断言 {} 悬空引用来源 {}", c.id, n));
            }
        }
    }
    (verified, unverified)
}

/// 未被引用的来源点名（来源表注水也是对账失败）。
fn check_unused(references: &[Reference], claims: &[Claim], problems: &mut Vec<String>) {
    let cited: BTreeSet<u32> = claims
        .iter()
        .flat_map(|c| c.citations.iter().copied())
        .collect();
    for r in references {
        if r.number != 0 && !cited.contains(&r.number) {
            problems.push(format!("来源 {} 未被任何断言引用", r.number));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(id: &str, citations: &[u32]) -> Claim {
        Claim {
            id: id.into(),
            citations: citations.to_vec(),
        }
    }

    fn reference(number: u32) -> Reference {
        Reference {
            number,
            source: format!("src-{}", number),
        }
    }

    #[test]
    fn clean_audit_fully_verified() {
        let r = audit_provenance(
            &[claim("a", &[1]), claim("b", &[1, 2])],
            &[reference(1), reference(2)],
        );
        assert!(r.ready_to_deliver());
        assert!(r.fully_verified());
        assert_eq!(r.verified.len(), 2);
    }

    #[test]
    fn dangling_citation_blocked_and_named() {
        let r = audit_provenance(&[claim("a", &[1, 9])], &[reference(1)]);
        assert!(!r.ready_to_deliver());
        assert!(r.verified.is_empty());
        assert!(r.problems.iter().any(|p| p.contains("悬空引用来源 9")));
    }

    #[test]
    fn numbering_gap_and_duplicate_blocked() {
        let r = audit_provenance(
            &[claim("a", &[1, 3])],
            &[reference(1), reference(3), reference(3)],
        );
        assert!(!r.ready_to_deliver());
        assert!(r.problems.iter().any(|p| p.contains("缺 2")));
        assert!(r.problems.iter().any(|p| p.contains("编号 3 重复")));
    }

    #[test]
    fn unsourced_claim_isolated_unverified() {
        let r = audit_provenance(&[claim("a", &[1]), claim("b", &[])], &[reference(1)]);
        assert!(r.ready_to_deliver());
        assert!(!r.fully_verified());
        assert_eq!(r.unverified, vec!["b".to_string()]);
        assert_eq!(r.verified, vec!["a".to_string()]);
    }

    #[test]
    fn zero_number_and_empty_source_blocked() {
        let r = audit_provenance(
            &[claim("a", &[1])],
            &[
                reference(0),
                Reference {
                    number: 1,
                    source: " ".into(),
                },
            ],
        );
        assert!(!r.ready_to_deliver());
        assert_eq!(r.problems.len(), 2);
    }

    #[test]
    fn empty_claims_and_duplicate_id_rejected() {
        assert!(!audit_provenance(&[], &[]).ready_to_deliver());
        let r = audit_provenance(&[claim("a", &[1]), claim("a", &[1])], &[reference(1)]);
        assert!(!r.ready_to_deliver());
        assert!(r.problems.iter().any(|p| p.contains("断言 a 重复")));
    }

    #[test]
    fn unused_reference_named() {
        let r = audit_provenance(&[claim("a", &[1])], &[reference(1), reference(2)]);
        assert!(!r.ready_to_deliver());
        assert!(r.problems.iter().any(|p| p.contains("来源 2 未被")));
    }
}
