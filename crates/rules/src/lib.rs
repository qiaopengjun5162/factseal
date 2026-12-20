//! 规则骨架（2.5）：策略状态/版本/规则类型，供 5.x 逐步填充。
//! 零依赖；对外以 `rule_class` 区分「形式化可证」与「启发式模式」两类规则。
#![forbid(unsafe_code)]

/// 策略版本状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyStatus {
    Draft,
    Proven,
    Active,
    Retired,
}

/// 规则类别：形式化（可证/可对账）vs 启发式（模式匹配）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleClass {
    Formal,
    Heuristic,
}

/// 策略版本（骨架）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyVersion {
    pub version: u32,
    pub status: PolicyStatus,
}

/// 一条规则（骨架）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub class: RuleClass,
    pub note: String,
}

impl Rule {
    /// 对外暴露规则类别（供调用方区分形式化/启发式）。
    pub fn rule_class(&self) -> RuleClass {
        self.class
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn rule_class_distinguishes_formal_and_heuristic() {
        let f = Rule {
            id: "R1".into(),
            class: RuleClass::Formal,
            note: "可证".into(),
        };
        let h = Rule {
            id: "R2".into(),
            class: RuleClass::Heuristic,
            note: "模式".into(),
        };
        assert_eq!(f.rule_class(), RuleClass::Formal);
        assert_eq!(h.rule_class(), RuleClass::Heuristic);
        assert_ne!(f.rule_class(), h.rule_class());
    }

    #[test]
    fn policy_version_skeleton() {
        let pv = PolicyVersion {
            version: 1,
            status: PolicyStatus::Draft,
        };
        assert_eq!(pv.status, PolicyStatus::Draft);
    }
}
