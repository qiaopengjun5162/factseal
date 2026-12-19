#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! 参考模型差分对账（借鉴 percolator 的 `reference_model_conformance`）：
//! 用**独立第二实现**（直接照 `lean/GateSpec.lean` 的规格语义重写，不复用 `decide_code`）
//! 与 Rust 门面逐一比对——穷举边界域 + 随机 fuzz + 策略白名单 2^5 全子集。
//!
//! 与 `rule_parity.rs`（Lean 生成 CSV ↔ Rust）互补：这里不依赖 Lean 工具链，
//! 在普通 `cargo test` / nextest 里就能抓住「实现与规格漂移」。

use factseal_core::gate::{
    canonical_op, decide, decide_code, decide_with_cap, decide_with_policy, Decision, OpKind,
    OperationRequest, DEFAULT_REFUND_CAP_CENTS,
};
use factseal_core::policy::Policy;

const ALL_KINDS: [OpKind; 5] = [
    OpKind::Refund,
    OpKind::Export,
    OpKind::DbDelete,
    OpKind::DeviceCmd,
    OpKind::Other,
];

/// 参考模型（照 Lean 规格写，与 `decide_code` 的实现结构刻意不同）。
/// 返回 0=allow 1=block 2=review；负金额 fail-closed 为 review（门面层语义）。
fn model_code(kind: OpKind, amount_cents: i64, contains_pii: bool, cap_cents: i64) -> u8 {
    if amount_cents < 0 {
        return 2;
    }
    match kind {
        OpKind::Refund => {
            if amount_cents > cap_cents {
                1
            } else {
                0
            }
        }
        OpKind::Export => {
            if contains_pii {
                1
            } else {
                0
            }
        }
        OpKind::DbDelete | OpKind::DeviceCmd => 0,
        OpKind::Other => 2,
    }
}

/// 策略层参考模型：白名单外一律 review，否则走基础模型。
fn model_policy_code(
    kind: OpKind,
    amount_cents: i64,
    contains_pii: bool,
    cap_cents: i64,
    allowed: &[OpKind],
) -> u8 {
    if !allowed.contains(&kind) {
        2
    } else {
        model_code(kind, amount_cents, contains_pii, cap_cents)
    }
}

fn tag_of(d: &Decision) -> u8 {
    match d {
        Decision::Allow => 0,
        Decision::Block(_) => 1,
        Decision::Review(_) => 2,
    }
}

fn op(kind: OpKind, amount_cents: i64, contains_pii: bool) -> OperationRequest {
    OperationRequest {
        kind,
        amount_cents,
        contains_pii,
        channel: "model".to_string(),
    }
}

/// 固定种子线性同余伪随机（零依赖、可复现；与 property_tests 同思路）。
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 1
    }
}

/// 边界金额：含 i64::MIN/MAX、上限前后一位。
fn boundary_amounts(cap: i64) -> [i64; 8] {
    [
        i64::MIN,
        -1,
        0,
        cap.saturating_sub(1),
        cap,
        cap.saturating_add(1),
        5_000_000,
        i64::MAX,
    ]
}

#[test]
fn exhaustive_boundary_grid_matches_model() {
    let caps = [0_i64, 1, 500_000, DEFAULT_REFUND_CAP_CENTS, i64::MAX];
    let mut checked = 0usize;
    for cap in caps {
        for amount in boundary_amounts(cap) {
            for pii in [false, true] {
                for kind in ALL_KINDS {
                    let o = op(kind, amount, pii);
                    let got = tag_of(&decide_with_cap(&o, cap));
                    let want = model_code(kind, amount, pii, cap);
                    assert_eq!(
                        got, want,
                        "实现与参考模型漂移 @ kind={kind:?} amount={amount} pii={pii} cap={cap}"
                    );
                    // 非负金额时，基础内核 decide_code 也必须与模型一致
                    if amount >= 0 {
                        assert_eq!(decide_code(kind, amount, pii, cap), want);
                    }
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 5 * 8 * 2 * 5);
}

#[test]
fn deterministic_fuzz_matches_model() {
    let mut rng = Rng(0xC0FF_EE12_3456_789A);
    for _ in 0..30_000 {
        let kind = ALL_KINDS[(rng.next() % 5) as usize];
        // 覆盖全 i64 域（含负数、极值）
        let amount = rng.next() as i64;
        let cap = (rng.next() % 4_000_000) as i64 - 100_000;
        let pii = rng.next().is_multiple_of(2);
        let got = tag_of(&decide_with_cap(&op(kind, amount, pii), cap));
        let want = model_code(kind, amount, pii, cap);
        assert_eq!(
            got, want,
            "fuzz 漂移 @ kind={kind:?} amount={amount} pii={pii} cap={cap}"
        );
    }
}

#[test]
fn policy_whitelist_all_2_pow_5_subsets_match_model() {
    let cap = DEFAULT_REFUND_CAP_CENTS;
    let amounts = [-1_i64, 0, 500_000, 1_000_001, 5_000_000];
    let mut checked = 0usize;
    for mask in 0..(1u32 << 5) {
        let allowed_kinds: Vec<OpKind> = ALL_KINDS
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, k)| *k)
            .collect();
        let policy = Policy {
            refund_cap_cents: cap,
            allowed_ops: allowed_kinds
                .iter()
                .map(|k| k.as_str().to_string())
                .collect(),
            ..Policy::default()
        };
        for kind in ALL_KINDS {
            for amount in amounts {
                for pii in [false, true] {
                    let got = tag_of(&decide_with_policy(&op(kind, amount, pii), &policy));
                    let want = model_policy_code(kind, amount, pii, cap, &allowed_kinds);
                    assert_eq!(
                        got, want,
                        "策略漂移 @ mask={mask:05b} kind={kind:?} amount={amount} pii={pii}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 32 * 5 * 5 * 2);
}

#[test]
fn negative_amount_never_allows_anywhere() {
    for kind in ALL_KINDS {
        for cap in [i64::MIN, -1, 0, DEFAULT_REFUND_CAP_CENTS, i64::MAX] {
            for amount in [i64::MIN, -1, -500_000] {
                assert_eq!(
                    tag_of(&decide_with_cap(&op(kind, amount, false), cap)),
                    2,
                    "负金额必须转人工复核"
                );
            }
        }
    }
}

#[test]
fn refund_block_is_upward_closed_in_amount() {
    let cap = DEFAULT_REFUND_CAP_CENTS;
    assert!(decide(&op(OpKind::Refund, cap, false)).is_allow());
    assert!(decide(&op(OpKind::Refund, cap + 1, false)).is_block());
    let mut rng = Rng(0x5EED);
    for _ in 0..5_000 {
        let lo = (rng.next() % 2_000_000) as i64;
        let hi = lo + (rng.next() % 2_000_000) as i64;
        let d_lo = decide(&op(OpKind::Refund, lo, false));
        let d_hi = decide(&op(OpKind::Refund, hi, false));
        if d_lo.is_block() {
            assert!(
                d_hi.is_block(),
                "退款拦截必须随金额单调（lo={lo}, hi={hi}）"
            );
        }
    }
}

#[test]
fn default_decide_uses_default_cap() {
    for kind in ALL_KINDS {
        for amount in [-1_i64, 0, 999_999, 1_000_000, 1_000_001, i64::MAX] {
            let o = op(kind, amount, false);
            assert_eq!(decide(&o), decide_with_cap(&o, DEFAULT_REFUND_CAP_CENTS));
        }
    }
}

#[test]
fn canonical_op_is_injective_on_judged_fields_and_channel_free() {
    use std::collections::HashMap;
    let mut seen: HashMap<String, (OpKind, i64, bool)> = HashMap::new();
    for kind in ALL_KINDS {
        for amount in [-1_i64, 0, 1, 1_000_000, 1_000_001, i64::MAX] {
            for pii in [false, true] {
                let s = canonical_op(&op(kind, amount, pii));
                // channel 不入封签
                let mut other_channel = op(kind, amount, pii);
                other_channel.channel = "web".to_string();
                assert_eq!(s, canonical_op(&other_channel));
                // 三元组一一映射（无碰撞）
                if let Some(prev) = seen.insert(s.clone(), (kind, amount, pii)) {
                    assert_eq!(prev, (kind, amount, pii), "canonical 碰撞：{s}");
                }
            }
        }
    }
    assert_eq!(seen.len(), 5 * 6 * 2);
}
