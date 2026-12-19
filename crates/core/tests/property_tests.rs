#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! 零依赖属性测试（手写 LCG 伪随机 + 固定种子）：验证判定内核的值域、确定性、单调性。
//! 与 Kani(有界模型检查)、Lean(独立规格对账) 互补——这里用大量随机样本兜住常见回归。

use factseal_core::gate::{
    canonical_op, decide, decide_code, OpKind, OperationRequest, DEFAULT_REFUND_CAP_CENTS,
};

/// 固定种子的线性同余伪随机（可复现）。
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed)
    }
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 1
    }
}

fn kinds() -> [OpKind; 5] {
    [
        OpKind::Refund,
        OpKind::Export,
        OpKind::DbDelete,
        OpKind::DeviceCmd,
        OpKind::Other,
    ]
}

fn rand_op(rng: &mut Rng) -> OperationRequest {
    let k = kinds()[(rng.next() % 5) as usize];
    let amount = (rng.next() % 4_000_000) as i64 - 500_000; // -50万 .. 350万 分
    let pii = rng.next() % 2 == 0;
    OperationRequest {
        kind: k,
        amount_cents: amount,
        contains_pii: pii,
        channel: "prop".to_string(),
    }
}

#[test]
fn decide_code_always_in_range() {
    let mut rng = Rng::new(0xFAC7_5EA1);
    for _ in 0..20_000 {
        let op = rand_op(&mut rng);
        let c = decide_code(
            op.kind,
            op.amount_cents,
            op.contains_pii,
            DEFAULT_REFUND_CAP_CENTS,
        );
        assert!(c <= 2, "code 必须 ∈{{0,1,2}}，实际 {c}");
    }
}

#[test]
fn decide_is_deterministic() {
    let mut rng = Rng::new(42);
    for _ in 0..10_000 {
        let op = rand_op(&mut rng);
        assert_eq!(decide(&op), decide(&op), "同输入必须同输出");
    }
}

#[test]
fn refund_over_cap_always_blocks() {
    let mut rng = Rng::new(7);
    for _ in 0..10_000 {
        let extra = (rng.next() % 1_000_000) as i64 + 1; // 1 .. 100万
        let op = OperationRequest {
            kind: OpKind::Refund,
            amount_cents: DEFAULT_REFUND_CAP_CENTS + extra,
            contains_pii: false,
            channel: "prop".to_string(),
        };
        assert!(decide(&op).is_block(), "退款超上限必拦截");
    }
}

#[test]
fn pii_export_always_blocks() {
    let mut rng = Rng::new(99);
    for _ in 0..5_000 {
        let amt = rng.next() as i64;
        let op = OperationRequest {
            kind: OpKind::Export,
            amount_cents: amt,
            contains_pii: true,
            channel: "prop".to_string(),
        };
        assert!(decide(&op).is_block(), "导出含 PII 必拦截");
    }
}

#[test]
fn canonical_is_deterministic() {
    let mut rng = Rng::new(123);
    for _ in 0..10_000 {
        let op = rand_op(&mut rng);
        assert_eq!(canonical_op(&op), canonical_op(&op), "规范字节必须确定");
    }
}
