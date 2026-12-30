//! 结论来源绑定校验（查不到留空）。
//!
//! 每条结论绑定来源状态：已核实才可填值，未核实/无来源必须留空，
//! 接口矛盾须回原始记录直查后才可定值。纯校验，不抓取、不判定真伪。

use std::collections::BTreeSet;

/// 来源状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceStatus {
    /// 已核实：值链回来源。
    Verified,
    /// 接口互相矛盾：须回原始记录直查。
    Contradictory,
    /// 未核实：必须留空。
    Unverified,
    /// 无来源：必须留空。
    Missing,
}

/// 一条结论的来源绑定声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundClaim {
    /// 结论 id。
    pub id: String,
    /// 值；留空为 None，空字符串不算留空。
    pub value: Option<String>,
    /// 来源状态。
    pub status: SourceStatus,
    /// 来源引用；矛盾直查后应为原始记录引用。
    pub source_ref: String,
    /// 是否已回原始记录直查（仅矛盾状态有意义）。
    pub primary_checked: bool,
}

/// 绑定审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingReport {
    /// 已核实条数。
    pub verified: usize,
    /// 留空条数（未核实/无来源/未决矛盾）。
    pub blank: usize,
    /// 未决矛盾条数（矛盾且未直查定值）。
    pub unresolved_contradictions: usize,
    /// 逐条问题。
    pub problems: Vec<String>,
}

impl BindingReport {
    /// 可交付当且仅当无问题；留空不阻塞，但未决矛盾已计数明示。
    pub fn deliverable(&self) -> bool {
        self.problems.is_empty()
    }
}

/// 审计一组结论的来源绑定。
pub fn audit_binding(claims: &[BoundClaim]) -> BindingReport {
    let mut problems = Vec::new();
    if claims.is_empty() {
        problems.push("空结论集：缺证据不通过".to_string());
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut verified = 0;
    let mut blank = 0;
    let mut unresolved = 0;
    for c in claims {
        if c.id.trim().is_empty() {
            problems.push("结论 id 为空".to_string());
            continue;
        }
        if !seen.insert(c.id.as_str()) {
            problems.push(format!("{} id 重复", c.id));
            continue;
        }
        let has_value = match &c.value {
            None => false,
            Some(v) if v.trim().is_empty() => {
                problems.push(format!("{} 空字符串冒充留空，留空须显式空值", c.id));
                continue;
            }
            Some(_) => true,
        };
        match c.status {
            SourceStatus::Verified => {
                if !has_value {
                    problems.push(format!("{} 标已核实却留空", c.id));
                } else if c.source_ref.trim().is_empty() {
                    problems.push(format!("{} 已核实缺来源引用", c.id));
                } else {
                    verified += 1;
                }
            }
            SourceStatus::Unverified | SourceStatus::Missing => {
                if has_value {
                    problems.push(format!("{} 未核实/无来源不得填值，查不到留空", c.id));
                } else {
                    blank += 1;
                }
            }
            SourceStatus::Contradictory => {
                if has_value && !c.primary_checked {
                    problems.push(format!("{} 接口矛盾未回原始记录直查不得定值", c.id));
                } else if has_value && c.source_ref.trim().is_empty() {
                    problems.push(format!("{} 矛盾直查定值必须引用原始记录", c.id));
                } else if has_value {
                    verified += 1;
                } else {
                    blank += 1;
                    unresolved += 1;
                }
            }
        }
    }
    BindingReport {
        verified,
        blank,
        unresolved_contradictions: unresolved,
        problems,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SourceStatus::*;

    fn claim(
        id: &str,
        value: Option<&str>,
        status: SourceStatus,
        source_ref: &str,
        primary_checked: bool,
    ) -> BoundClaim {
        BoundClaim {
            id: id.into(),
            value: value.map(String::from),
            status,
            source_ref: source_ref.into(),
            primary_checked,
        }
    }

    #[test]
    fn verified_with_source_passes() {
        let r = audit_binding(&[claim("a", Some("42"), Verified, "src-1", false)]);
        assert!(r.deliverable());
        assert_eq!(r.verified, 1);
    }

    #[test]
    fn unverified_must_stay_blank() {
        let filled = audit_binding(&[claim("a", Some("42"), Unverified, "", false)]);
        assert!(!filled.deliverable());
        let blank = audit_binding(&[
            claim("a", None, Unverified, "", false),
            claim("b", None, Missing, "", false),
        ]);
        assert!(blank.deliverable());
        assert_eq!(blank.blank, 2);
    }

    #[test]
    fn contradiction_needs_primary_check() {
        let unchecked = audit_binding(&[claim("a", Some("42"), Contradictory, "api-x", false)]);
        assert!(!unchecked.deliverable());
        let checked = audit_binding(&[claim(
            "a",
            Some("42"),
            Contradictory,
            "primary-record-1",
            true,
        )]);
        assert!(checked.deliverable());
        assert_eq!(checked.verified, 1);
        let unresolved = audit_binding(&[claim("a", None, Contradictory, "api-x", false)]);
        assert!(unresolved.deliverable());
        assert_eq!(unresolved.unresolved_contradictions, 1);
        assert_eq!(unresolved.blank, 1);
    }

    #[test]
    fn verified_without_source_rejected() {
        let r = audit_binding(&[claim("a", Some("42"), Verified, "", false)]);
        assert!(!r.deliverable());
    }

    #[test]
    fn empty_string_is_not_blank() {
        let r = audit_binding(&[claim("a", Some(""), Unverified, "", false)]);
        assert!(!r.deliverable());
    }

    #[test]
    fn duplicate_and_empty_rejected() {
        assert!(!audit_binding(&[]).deliverable());
        let r = audit_binding(&[
            claim("a", None, Missing, "", false),
            claim("a", None, Missing, "", false),
        ]);
        assert!(!r.deliverable());
    }
}
