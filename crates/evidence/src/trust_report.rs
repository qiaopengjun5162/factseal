//! 完整性与信任分开报（结论带判定器版本、policy 与信任快照日期）。
//!
//! 文件没被改过（integrity）和签名者可信（trust）是两件事，不能合成
//! 一个 trusted。结论必须记判定器名/版本、所选 policy 与信任快照日期；
//! 快照超过声明的最大年龄，结论降级为「按旧名单判定」；离线未联网
//! 核查时 freshness 只能是 unknown。纯校验，不解析文件、不执行验签、
//! 不维护信任名单。

use std::collections::BTreeSet;

/// 一条信任判定记录的声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustReportClaim {
    /// 记录 id（文件/条目 id）。
    pub id: String,
    /// 完整性：pass / fail / unknown。
    pub integrity: String,
    /// 信任：trusted / untrusted / unknown。
    pub trust: String,
    /// 对外结论：trusted / integrity_only / untrusted / unknown /
    /// stale_trust_snapshot。
    pub declared_conclusion: String,
    /// 判定器名；未声明填空。
    pub validator: String,
    /// 判定器版本；未声明填空。
    pub validator_version: String,
    /// 所选 policy；未声明填空。
    pub policy: String,
    /// 信任名单快照日期 YYYY-MM-DD。
    pub trust_snapshot_date: String,
    /// 判定日期 YYYY-MM-DD。
    pub evaluated_on: String,
    /// 快照最大可接受年龄（天），必须显式声明为正数。
    pub max_snapshot_age_days: i64,
    /// 是否联网核查过名单新鲜度。
    pub online_freshness_checked: bool,
    /// 新鲜度声明：fresh / stale / unknown。
    pub freshness: String,
}

/// 审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustReportAudit {
    /// 快照已过期被降级的条数。
    pub stale_count: usize,
    /// 逐条问题。
    pub problems: Vec<String>,
}

impl TrustReportAudit {
    /// 无问题才通过（空集在审计时已记问题）。
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// YYYY-MM-DD 转天数（Howard Hinnant civil 算法），非法返回 None。
fn parse_date(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return None;
    }
    let y: i64 = parts[0].parse().ok()?;
    let m: i64 = parts[1].parse().ok()?;
    let d: i64 = parts[2].parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || parts[0].len() != 4 {
        return None;
    }
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe)
}

/// 审计一组信任判定记录的分开报纪律。
pub fn audit_trust_report(claims: &[TrustReportClaim]) -> TrustReportAudit {
    let mut problems = Vec::new();
    let mut stale_count = 0usize;
    if claims.is_empty() {
        problems.push("空集：没有记录不得宣称审计通过".to_string());
    }
    let mut seen = BTreeSet::new();
    for c in claims {
        if c.id.trim().is_empty() {
            problems.push("空 id 记录".to_string());
            continue;
        }
        if !seen.insert(c.id.clone()) {
            problems.push(format!("{} 重复 id", c.id));
        }
        if !matches!(c.integrity.as_str(), "pass" | "fail" | "unknown") {
            problems.push(format!(
                "{} integrity 必须是 pass/fail/unknown 分开报，得到 {:?}",
                c.id, c.integrity
            ));
        }
        if !matches!(c.trust.as_str(), "trusted" | "untrusted" | "unknown") {
            problems.push(format!(
                "{} trust 必须是 trusted/untrusted/unknown 分开报，得到 {:?}",
                c.id, c.trust
            ));
        }
        if c.validator.trim().is_empty() || c.validator_version.trim().is_empty() {
            problems.push(format!("{} 判定器名与版本必须具名，缺一不可复现", c.id));
        }
        if c.policy.trim().is_empty() {
            problems.push(format!("{} 未声明所选 policy，结论不可复现", c.id));
        }
        if c.max_snapshot_age_days <= 0 {
            problems.push(format!(
                "{} max_snapshot_age_days 必须显式声明为正数",
                c.id
            ));
        }
        let snapshot = parse_date(&c.trust_snapshot_date);
        let evaluated = parse_date(&c.evaluated_on);
        let mut stale = false;
        match (snapshot, evaluated) {
            (Some(s), Some(e)) => {
                if s > e {
                    problems.push(format!(
                        "{} 信任快照日期 {} 晚于判定日期 {}",
                        c.id, c.trust_snapshot_date, c.evaluated_on
                    ));
                } else if c.max_snapshot_age_days > 0 && e - s > c.max_snapshot_age_days {
                    stale = true;
                    stale_count += 1;
                }
            }
            _ => problems.push(format!(
                "{} 信任快照日期与判定日期必须是合法 YYYY-MM-DD",
                c.id
            )),
        }
        if !c.online_freshness_checked && c.freshness == "fresh" {
            problems.push(format!(
                "{} 离线未联网核查却宣称 freshness=fresh，离线只能 unknown",
                c.id
            ));
        }
        if !matches!(c.freshness.as_str(), "fresh" | "stale" | "unknown") {
            problems.push(format!("{} freshness 值非法 {:?}", c.id, c.freshness));
        }
        match c.declared_conclusion.as_str() {
            "trusted" => {
                if stale {
                    problems.push(format!(
                        "{} 信任快照已过期，结论须降级为 stale_trust_snapshot（按旧名单判定），不得宣称 trusted",
                        c.id
                    ));
                }
                if c.integrity != "pass" || c.trust != "trusted" {
                    problems.push(format!(
                        "{} 宣称 trusted 但 integrity={} trust={}，结论高于证据",
                        c.id, c.integrity, c.trust
                    ));
                }
            }
            "stale_trust_snapshot" => {
                if !stale {
                    problems.push(format!(
                        "{} 宣称按旧名单判定但快照未过期，降级无据",
                        c.id
                    ));
                }
            }
            "integrity_only" => {
                if c.integrity != "pass" {
                    problems.push(format!(
                        "{} 宣称 integrity_only 但 integrity={}",
                        c.id, c.integrity
                    ));
                }
            }
            "untrusted" | "unknown" => {}
            other => problems.push(format!("{} 结论值非法 {:?}", c.id, other)),
        }
    }
    TrustReportAudit {
        stale_count,
        problems,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> TrustReportClaim {
        TrustReportClaim {
            id: "a".into(),
            integrity: "pass".into(),
            trust: "trusted".into(),
            declared_conclusion: "trusted".into(),
            validator: "encypher-c2pa".into(),
            validator_version: "1.11.1".into(),
            policy: "default".into(),
            trust_snapshot_date: "2026-09-24".into(),
            evaluated_on: "2026-12-28".into(),
            max_snapshot_age_days: 180,
            online_freshness_checked: false,
            freshness: "unknown".into(),
        }
    }

    #[test]
    fn fresh_snapshot_trusted_ok() {
        assert!(audit_trust_report(&[good()]).ok());
    }

    #[test]
    fn stale_snapshot_claiming_trusted_rejected() {
        let mut c = good();
        c.max_snapshot_age_days = 30;
        let r = audit_trust_report(&[c]);
        assert!(!r.ok() && r.stale_count == 1);
    }

    #[test]
    fn stale_snapshot_downgraded_ok() {
        let mut c = good();
        c.max_snapshot_age_days = 30;
        c.declared_conclusion = "stale_trust_snapshot".into();
        c.freshness = "stale".into();
        assert!(audit_trust_report(&[c]).ok());
    }

    #[test]
    fn downgrade_without_stale_rejected() {
        let mut c = good();
        c.declared_conclusion = "stale_trust_snapshot".into();
        assert!(!audit_trust_report(&[c]).ok());
    }

    #[test]
    fn missing_validator_version_or_policy_rejected() {
        let mut c = good();
        c.validator_version = String::new();
        assert!(!audit_trust_report(&[c]).ok());
        let mut c = good();
        c.policy = " ".into();
        assert!(!audit_trust_report(&[c]).ok());
    }

    #[test]
    fn offline_freshness_fresh_rejected() {
        let mut c = good();
        c.freshness = "fresh".into();
        assert!(!audit_trust_report(&[c]).ok());
    }

    #[test]
    fn integrity_pass_trust_unknown_not_trusted() {
        let mut c = good();
        c.trust = "unknown".into();
        assert!(!audit_trust_report(&[c.clone()]).ok());
        c.declared_conclusion = "integrity_only".into();
        assert!(audit_trust_report(&[c]).ok());
    }

    #[test]
    fn integrity_fail_not_trusted() {
        let mut c = good();
        c.integrity = "fail".into();
        assert!(!audit_trust_report(&[c]).ok());
    }

    #[test]
    fn snapshot_after_evaluation_rejected() {
        let mut c = good();
        c.trust_snapshot_date = "2027-01-01".into();
        assert!(!audit_trust_report(&[c]).ok());
    }

    #[test]
    fn empty_and_duplicate_rejected() {
        assert!(!audit_trust_report(&[]).ok());
        assert!(!audit_trust_report(&[good(), good()]).ok());
    }
}
