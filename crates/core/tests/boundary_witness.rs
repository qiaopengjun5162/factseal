//! 阈值边界见证（10.4 / assay 边界对账）：退款上限在 limit-1 / limit / limit+1 处
//! 的判定见证应为 allow / allow / block（即 block 见证 false/false/true），且带符号内核一致。
use factseal_core::gate::{decide_code, decide_with_cap_code, OpKind, DEFAULT_REFUND_CAP_CENTS};

#[test]
fn refund_cap_boundary_witnesses() {
    let cap = DEFAULT_REFUND_CAP_CENTS;
    let cases: [(i64, u8); 3] = [(cap - 1, 0), (cap, 0), (cap + 1, 1)];
    for (amount, want) in cases {
        assert_eq!(
            decide_code(OpKind::Refund, amount, false, cap),
            want,
            "decide_code refund@cap boundary amount={amount}"
        );
        assert_eq!(
            decide_with_cap_code(OpKind::Refund, amount, false, cap),
            want,
            "decide_with_cap_code refund@cap boundary amount={amount}"
        );
    }
}

#[test]
fn negative_amount_fail_closed_review() {
    assert_eq!(
        decide_with_cap_code(OpKind::Refund, -1, false, DEFAULT_REFUND_CAP_CENTS),
        2,
        "负金额 fail-closed 转 review(2)"
    );
}

#[test]
fn pii_export_boundary_independent_of_amount() {
    // 含 PII 导出在任何金额（含边界）均 block，与 cap 无关。
    let cap = DEFAULT_REFUND_CAP_CENTS;
    for amount in [cap - 1, cap, cap + 1, i64::MAX] {
        assert_eq!(
            decide_code(OpKind::Export, amount, true, cap),
            1,
            "PII export 必须 block，与金额无关 amount={amount}"
        );
    }
}
