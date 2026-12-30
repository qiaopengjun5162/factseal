//! 离线逐字引用审计（mekiki 分工移植）。
//!
//! 离线检查只读、不联网：引用必须逐字出现在原文中才算核实；
//! 对不上停在未核实，不许模型补齐。在线标识核验单独走另一条
//! 通道，离线结果不得冒充在线结论。

/// 核查通道：离线与在线严格分离。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Offline,
    Online,
}

/// 声明的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claimed {
    Verified,
    Unverified,
}

/// 一条引用核查记录。
#[derive(Debug, Clone)]
pub struct QuoteCheck {
    pub id: String,
    pub quote: String,
    pub source_text: String,
    pub lane: Lane,
    pub claimed: Claimed,
    /// 执行时是否联网。离线通道必须为 false。
    pub network_used: bool,
    /// 执行时是否只读。离线通道必须为 true。
    pub read_only: bool,
    /// 引用或原文是否经模型补齐/改写。补齐过的不得称核实。
    pub model_completed: bool,
}

/// 逐条校验，返回全部问题（空表示通过）。
pub fn validate(checks: &[QuoteCheck]) -> Vec<String> {
    let mut errors = Vec::new();
    if checks.is_empty() {
        errors.push("引用核查集为空".to_string());
        return errors;
    }
    let mut seen: Vec<&str> = Vec::new();
    for c in checks {
        if c.id.trim().is_empty() {
            errors.push("存在空 id 的核查记录".to_string());
            continue;
        }
        if seen.contains(&c.id.as_str()) {
            errors.push(format!("核查 id 重复: {}", c.id));
        }
        seen.push(c.id.as_str());
        if c.quote.trim().is_empty() {
            errors.push(format!("{}: 引用为空", c.id));
        }
        if c.source_text.trim().is_empty() {
            errors.push(format!("{}: 原文为空，无从逐字核对", c.id));
        }
        if c.lane == Lane::Offline {
            if c.network_used {
                errors.push(format!("{}: 离线通道联网，通道混杂", c.id));
            }
            if !c.read_only {
                errors.push(format!("{}: 离线通道非只读", c.id));
            }
        }
        // 逐字核对：引用必须是原文的精确子串，不做模糊/语义匹配。
        let verbatim = !c.quote.is_empty() && c.source_text.contains(c.quote.as_str());
        if c.claimed == Claimed::Verified {
            if c.lane != Lane::Offline {
                errors.push(format!("{}: 在线结果不得记入离线审计结论", c.id));
            }
            if !verbatim {
                errors.push(format!("{}: 引用对不上原文，只能停在未核实", c.id));
            }
            if c.model_completed {
                errors.push(format!("{}: 模型补齐过的引用不得称核实", c.id));
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> QuoteCheck {
        QuoteCheck {
            id: "q1".into(),
            quote: "结论必须能被验证".into(),
            source_text: "他说：结论必须能被验证，验证必须能失败。".into(),
            lane: Lane::Offline,
            claimed: Claimed::Verified,
            network_used: false,
            read_only: true,
            model_completed: false,
        }
    }

    #[test]
    fn verbatim_offline_passes() {
        assert!(validate(&[ok()]).is_empty());
    }

    #[test]
    fn mismatch_claimed_verified_rejected() {
        let mut c = ok();
        c.quote = "结论必须能被证明".into();
        assert!(!validate(&[c]).is_empty());
    }

    #[test]
    fn mismatch_unverified_ok() {
        let mut c = ok();
        c.quote = "结论必须能被证明".into();
        c.claimed = Claimed::Unverified;
        assert!(validate(&[c]).is_empty());
    }

    #[test]
    fn offline_network_rejected() {
        let mut c = ok();
        c.network_used = true;
        assert!(!validate(&[c]).is_empty());
    }

    #[test]
    fn offline_not_read_only_rejected() {
        let mut c = ok();
        c.read_only = false;
        assert!(!validate(&[c]).is_empty());
    }

    #[test]
    fn model_completed_verified_rejected() {
        let mut c = ok();
        c.model_completed = true;
        assert!(!validate(&[c]).is_empty());
    }

    #[test]
    fn online_verified_not_in_offline_audit() {
        let mut c = ok();
        c.lane = Lane::Online;
        c.network_used = true;
        assert!(!validate(&[c]).is_empty());
    }

    #[test]
    fn empty_and_duplicate_rejected() {
        assert!(!validate(&[]).is_empty());
        assert!(!validate(&[ok(), ok()]).is_empty());
        let mut c = ok();
        c.quote = "  ".into();
        c.claimed = Claimed::Unverified;
        assert!(!validate(&[c]).is_empty());
    }
}
