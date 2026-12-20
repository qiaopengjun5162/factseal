//! 低信任来源只收紧（5.5）：proposed 相对 current 只能**更严或相等**，任何放宽都返回 false。
//! 纯函数、零依赖。判定维度：退款上限（≤）、允许操作（子集）、危险命令护栏（不可关→开）、额外禁用（不得减少）。

use crate::policy::Policy;

/// `proposed` 相对 `current` 是否只收紧（不放松）。
pub fn can_only_tighten(current: &Policy, proposed: &Policy) -> bool {
    // 退款上限只能降不能升。
    let cap_ok = proposed.refund_cap_cents <= current.refund_cap_cents;
    // 允许操作只能是子集（不能新增）。
    let ops_ok = proposed
        .allowed_ops
        .iter()
        .all(|o| current.allowed_ops.contains(o));
    // 禁止「护栏开(true)→关(false)」的放宽；允许「关→开」的收紧。
    let cmd_ok = !(current.cmd_enabled && !proposed.cmd_enabled);
    // 额外禁用不能减少（只能追加，更严）。
    let deny_ok = current
        .cmd_extra_deny
        .iter()
        .all(|d| proposed.cmd_extra_deny.iter().any(|p| p == d));
    cap_ok && ops_ok && cmd_ok && deny_ok
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn base() -> Policy {
        Policy::default()
    }

    #[test]
    fn identical_is_allowed() {
        assert!(can_only_tighten(&base(), &base()));
    }

    #[test]
    fn tightening_is_allowed() {
        let mut tighter = base();
        tighter.refund_cap_cents -= 1000;
        tighter.allowed_ops.retain(|o| o != "export");
        tighter.cmd_extra_deny.push("shutdown".into());
        assert!(can_only_tighten(&base(), &tighter));
    }

    #[test]
    fn loosening_is_rejected() {
        let mut looser = base();
        looser.refund_cap_cents += 1;
        assert!(!can_only_tighten(&base(), &looser), "上限升高应被拒");

        let mut more_ops = base();
        more_ops.allowed_ops.push("rm_rf".into());
        assert!(!can_only_tighten(&base(), &more_ops), "新增允许操作应被拒");
    }

    #[test]
    fn cmd_tighten_allowed_loosen_rejected_and_deny_removal_rejected() {
        // 关→开（收紧护栏）应允许
        let mut cur = base();
        cur.cmd_enabled = false;
        let mut prop = cur.clone();
        prop.cmd_enabled = true;
        assert!(can_only_tighten(&cur, &prop), "护栏关→开(收紧)应允许");

        // 开→关（关闭护栏，放宽）应拒绝
        let cur2 = base();
        let mut prop2 = cur2.clone();
        prop2.cmd_enabled = false;
        assert!(!can_only_tighten(&cur2, &prop2), "护栏开→关(放宽)应拒绝");

        // 减少额外禁用应被拒
        let mut c3 = base();
        c3.cmd_extra_deny = vec!["a".into(), "b".into()];
        let mut p3 = c3.clone();
        p3.cmd_extra_deny = vec!["a".into()];
        assert!(!can_only_tighten(&c3, &p3), "减少额外禁用应被拒");
    }
}
