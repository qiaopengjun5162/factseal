//! 策略版本状态机（5.1）：`draft → proven → active → retired`。纯函数、零依赖。
//! 纪律：进入 proven/active 必须有 proof_ref（fail-closed），非法迁移一律拒绝。

/// 策略版本状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyStatus {
    /// 草稿。
    Draft,
    /// 已证明。
    Proven,
    /// 已生效（强制）。
    Active,
    /// 已退役。
    Retired,
}

impl PolicyStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            PolicyStatus::Draft => "draft",
            PolicyStatus::Proven => "proven",
            PolicyStatus::Active => "active",
            PolicyStatus::Retired => "retired",
        }
    }
}

/// 迁移事件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyEvent {
    /// 完成证明。
    Prove,
    /// 发布生效。
    Activate,
    /// 退役。
    Retire,
}

/// 迁移失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    /// 非法状态迁移。
    InvalidTransition,
    /// 缺 proof_ref（fail-closed）。
    MissingProof,
}

/// 纯状态迁移：进入 proven/active 需 `has_proof=true`，否则 `MissingProof`。
pub fn transition(
    from: PolicyStatus,
    event: PolicyEvent,
    has_proof: bool,
) -> Result<PolicyStatus, TransitionError> {
    use PolicyEvent::*;
    use PolicyStatus::*;
    match (from, event) {
        (Draft, Prove) => {
            if has_proof {
                Ok(Proven)
            } else {
                Err(TransitionError::MissingProof)
            }
        }
        (Proven, Activate) => {
            if has_proof {
                Ok(Active)
            } else {
                Err(TransitionError::MissingProof)
            }
        }
        (Active, Retire) => Ok(Retired),
        (_, _) => Err(TransitionError::InvalidTransition),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn happy_path_with_proof() {
        let s = transition(PolicyStatus::Draft, PolicyEvent::Prove, true).unwrap();
        assert_eq!(s, PolicyStatus::Proven);
        let s = transition(s, PolicyEvent::Activate, true).unwrap();
        assert_eq!(s, PolicyStatus::Active);
        let s = transition(s, PolicyEvent::Retire, false).unwrap();
        assert_eq!(s, PolicyStatus::Retired);
    }

    #[test]
    fn missing_proof_fails_closed() {
        assert_eq!(
            transition(PolicyStatus::Draft, PolicyEvent::Prove, false),
            Err(TransitionError::MissingProof)
        );
        assert_eq!(
            transition(PolicyStatus::Proven, PolicyEvent::Activate, false),
            Err(TransitionError::MissingProof)
        );
    }

    #[test]
    fn invalid_transitions_rejected() {
        assert_eq!(
            transition(PolicyStatus::Draft, PolicyEvent::Activate, true),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(
            transition(PolicyStatus::Retired, PolicyEvent::Activate, true),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(
            transition(PolicyStatus::Active, PolicyEvent::Prove, true),
            Err(TransitionError::InvalidTransition)
        );
    }
}
