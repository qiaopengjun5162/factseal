//! Kani 函数契约 harness（11.5）：对内核 decide_code / decide_with_cap_code 证明契约
//! （返回值恒 ∈ {0,1,2}，即 total 且不 panic）。仅在 `cfg(kani)` 下编译。
#![cfg(kani)]

use factseal_core::gate::{decide_code, decide_with_cap_code, OpKind};

fn kind_from_u8(k: u8) -> OpKind {
    match k % 5 {
        0 => OpKind::Refund,
        1 => OpKind::Export,
        2 => OpKind::DbDelete,
        3 => OpKind::DeviceCmd,
        _ => OpKind::Other,
    }
}

#[kani::proof_for_contract(decide_code)]
fn decide_code_contract() {
    let k: u8 = kani::any();
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    let _ = decide_code(kind_from_u8(k), amount, pii, cap);
}

#[kani::proof_for_contract(decide_with_cap_code)]
fn decide_with_cap_code_contract() {
    let k: u8 = kani::any();
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    let _ = decide_with_cap_code(kind_from_u8(k), amount, pii, cap);
}
