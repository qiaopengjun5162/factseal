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
    /// 状态字符串（与策略版本协议一致）。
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

/// 激活三层门禁失败原因（5.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationError {
    /// 状态不是 proven。
    NotProven,
    /// 缺 proof_ref。
    MissingProofRef,
    /// 证明收据未绑定当前版本（stale）。
    ReceiptStale,
}

/// 激活三层门禁（5.3）：状态=Proven ∧ proof_ref 非空 ∧ receipt 绑定当前版本 → Active。
pub fn gate_active(
    status: PolicyStatus,
    proof_ref: Option<&str>,
    receipt_bound: bool,
) -> Result<PolicyStatus, ActivationError> {
    if status != PolicyStatus::Proven {
        return Err(ActivationError::NotProven);
    }
    if proof_ref.unwrap_or("").trim().is_empty() {
        return Err(ActivationError::MissingProofRef);
    }
    if !receipt_bound {
        return Err(ActivationError::ReceiptStale);
    }
    Ok(PolicyStatus::Active)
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

#[cfg(test)]
mod gate_active_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn three_layers_all_pass() {
        assert_eq!(
            gate_active(PolicyStatus::Proven, Some("lean+kani+parity"), true).unwrap(),
            PolicyStatus::Active
        );
    }

    #[test]
    fn missing_or_stale_rejected() {
        assert_eq!(
            gate_active(PolicyStatus::Proven, Some(""), true),
            Err(ActivationError::MissingProofRef)
        );
        assert_eq!(
            gate_active(PolicyStatus::Proven, None, true),
            Err(ActivationError::MissingProofRef)
        );
        assert_eq!(
            gate_active(PolicyStatus::Proven, Some("x"), false),
            Err(ActivationError::ReceiptStale)
        );
        assert_eq!(
            gate_active(PolicyStatus::Draft, Some("x"), true),
            Err(ActivationError::NotProven)
        );
    }
}
