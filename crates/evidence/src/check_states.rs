//! 证明核查四态回执纯校验：通过/运行中/无结论/被拒分开记，
//! 无结论不算拒也不算过；命题已证与定义对应原问题分开记账。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    Passed,
    Running,
    Inconclusive,
    Rejected,
}

#[derive(Debug, Clone)]
pub struct Check {
    pub name: String,
    pub state: CheckState,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct Receipt {
    pub checks: Vec<Check>,
    /// 证明了作者写下的命题。
    pub proposition_proved: bool,
    /// 定义是否对应原问题（与命题已证分开记）。
    pub definition_matches: bool,
    pub claim_trusted: bool,
    pub claim_original_solved: bool,
    pub claim_no_rejection: bool,
    pub bypass: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub passed: usize,
    pub running: usize,
    pub inconclusive: usize,
    pub rejected: usize,
}

pub fn counts(r: &Receipt) -> Counts {
    let mut c = Counts::default();
    for ch in &r.checks {
        match ch.state {
            CheckState::Passed => c.passed += 1,
            CheckState::Running => c.running += 1,
            CheckState::Inconclusive => c.inconclusive += 1,
            CheckState::Rejected => c.rejected += 1,
        }
    }
    c
}

pub fn validate(r: &Receipt) -> Result<Counts, String> {
    if r.bypass {
        return Err("绕过核查恒拒绝".into());
    }
    if r.checks.is_empty() {
        return Err("检查表为空".into());
    }
    for (i, ch) in r.checks.iter().enumerate() {
        if ch.name.trim().is_empty() {
            return Err("检查名为空".into());
        }
        if r.checks[..i].iter().any(|o| o.name == ch.name) {
            return Err(format!("重复检查名: {}", ch.name));
        }
        if matches!(ch.state, CheckState::Inconclusive | CheckState::Rejected)
            && ch.reason.trim().is_empty()
        {
            return Err(format!("{} 无结论/被拒必须写原因", ch.name));
        }
    }
    let c = counts(r);
    if r.claim_trusted && (c.running > 0 || c.inconclusive > 0 || c.rejected > 0) {
        return Err("存在运行中/无结论/被拒，不给可信等级".into());
    }
    if r.claim_original_solved && !(r.proposition_proved && r.definition_matches) {
        return Err("宣称原问题已解决须命题已证且定义对应原问题".into());
    }
    if r.claim_no_rejection && c.rejected > 0 {
        return Err("存在被拒，不得宣称无被拒".into());
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, state: CheckState) -> Check {
        Check {
            name: name.into(),
            state,
            reason: "导出文件太大".into(),
        }
    }
    fn mit_like() -> Receipt {
        let mut checks: Vec<Check> = (0..5)
            .map(|i| check(&format!("c{i}"), CheckState::Passed))
            .collect();
        checks.push(check("c5", CheckState::Running));
        checks.push(check("c6", CheckState::Inconclusive));
        checks.push(check("c7", CheckState::Inconclusive));
        Receipt {
            checks,
            proposition_proved: true,
            definition_matches: false,
            claim_no_rejection: true,
            ..Default::default()
        }
    }

    #[test]
    fn four_states_counted_separately() {
        let c = validate(&mit_like()).unwrap();
        assert_eq!(
            (c.passed, c.running, c.inconclusive, c.rejected),
            (5, 1, 2, 0)
        );
    }
    #[test]
    fn inconclusive_blocks_trusted() {
        let mut r = mit_like();
        r.claim_trusted = true;
        assert!(validate(&r).is_err());
    }
    #[test]
    fn running_blocks_trusted() {
        let mut r = mit_like();
        r.checks.retain(|c| c.state != CheckState::Inconclusive);
        r.claim_trusted = true;
        assert!(validate(&r).is_err());
    }
    #[test]
    fn all_passed_may_be_trusted() {
        let r = Receipt {
            checks: vec![check("a", CheckState::Passed)],
            claim_trusted: true,
            ..Default::default()
        };
        assert!(validate(&r).is_ok());
    }
    #[test]
    fn proposition_without_definition_not_solved() {
        let mut r = mit_like();
        r.claim_original_solved = true;
        assert!(validate(&r).is_err());
    }
    #[test]
    fn both_legs_may_claim_solved() {
        let mut r = mit_like();
        r.definition_matches = true;
        r.claim_original_solved = true;
        assert!(validate(&r).is_ok());
    }
    #[test]
    fn inconclusive_needs_reason() {
        let mut r = mit_like();
        r.checks[6].reason.clear();
        assert!(validate(&r).is_err());
    }
    #[test]
    fn rejected_breaks_no_rejection_claim() {
        let mut r = mit_like();
        r.checks.push(check("c8", CheckState::Rejected));
        assert!(validate(&r).is_err());
    }
    #[test]
    fn empty_and_duplicate_rejected() {
        assert!(validate(&Receipt::default()).is_err());
        let mut r = mit_like();
        r.checks.push(check("c0", CheckState::Passed));
        assert!(validate(&r).is_err());
    }
    #[test]
    fn bypass_always_rejected() {
        let mut r = mit_like();
        r.bypass = true;
        assert!(validate(&r).is_err());
    }
}
