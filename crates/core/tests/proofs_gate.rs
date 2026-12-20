//! Kani 有界模型检查 harness（移植 `aeyakovenko/percolator` 的组织方式）：
//! 证明作为独立测试资产放在 `tests/proofs_*.rs`，由 `crates/core/kani-list.json` 登记、
//! `scripts/kani.sh` 逐条隔离运行并写入 `proofs/kani_results.tsv`。
//!
//! 只在 `cfg(kani)` 下编译（普通 `cargo test` / `nextest` 不计入）。
//! 分工（见 `docs/KANI.md`）：Kani 证**纯内核**的全称有界性质；
//! 封签/审计链/服务层/跨端一致性等大性质由 Lean 对账 + 属性测试 + 门禁兜底。

#![cfg(kani)]

use factseal_core::gate::{decide_code, decide_with_cap_code, OpKind};

/// 把任意 `u8` 映射到 5 种 `OpKind`（Kani 无枚举 `kani::any()`，用该映射覆盖全部变体）。
fn kind_from_u8(k: u8) -> OpKind {
    match k % 5 {
        0 => OpKind::Refund,
        1 => OpKind::Export,
        2 => OpKind::DbDelete,
        3 => OpKind::DeviceCmd,
        _ => OpKind::Other,
    }
}

/// 任意 kind / amount / pii / cap 下，`decide_code` 不 panic 且返回 0/1/2。
#[kani::proof]
fn proof_decide_code_in_range() {
    let kind = kind_from_u8(kani::any());
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    let code = decide_code(kind, amount, pii, cap);
    assert!(code == 0 || code == 1 || code == 2);
}

/// 用户承诺：退款金额高于上限，必被拦截（=1），与 cap 具体值无关。
#[kani::proof]
fn proof_refund_over_cap_blocks() {
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    kani::assume(amount > cap);
    assert_eq!(decide_code(OpKind::Refund, amount, pii, cap), 1);
}

/// 用户承诺：退款金额不超过上限，必放行（=0），与 PII 标记无关。
#[kani::proof]
fn proof_refund_within_cap_allows() {
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    kani::assume(amount <= cap);
    assert_eq!(decide_code(OpKind::Refund, amount, pii, cap), 0);
}

/// 用户承诺：导出含 PII，必被拦截（=1），与金额/上限无关。
#[kani::proof]
fn proof_pii_export_blocks() {
    let amount: i64 = kani::any();
    let cap: i64 = kani::any();
    assert_eq!(decide_code(OpKind::Export, amount, true, cap), 1);
}

/// 导出不含 PII，必放行（=0）。
#[kani::proof]
fn proof_clean_export_allows() {
    let amount: i64 = kani::any();
    let cap: i64 = kani::any();
    assert_eq!(decide_code(OpKind::Export, amount, false, cap), 0);
}

/// 未授权操作类型（other）必转人工复核（=2），与金额/PII/上限无关。
#[kani::proof]
fn proof_other_requires_review() {
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    assert_eq!(decide_code(OpKind::Other, amount, pii, cap), 2);
}

/// 数据库删除在规格域内放行（=0）。
#[kani::proof]
fn proof_db_delete_allows() {
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    assert_eq!(decide_code(OpKind::DbDelete, amount, pii, cap), 0);
}

/// 设备指令在规格域内放行（=0）。
#[kani::proof]
fn proof_device_cmd_allows() {
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    assert_eq!(decide_code(OpKind::DeviceCmd, amount, pii, cap), 0);
}

/// 带符号检查内核 total：任意输入返回 0/1/2。
#[kani::proof]
fn proof_decide_with_cap_code_in_range() {
    let kind = kind_from_u8(kani::any());
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    let code = decide_with_cap_code(kind, amount, pii, cap);
    assert!(code == 0 || code == 1 || code == 2);
}

/// 用户承诺：负金额绝不默认放行（必转人工复核 =2）。
#[kani::proof]
fn proof_negative_amount_never_allows() {
    let kind = kind_from_u8(kani::any());
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    kani::assume(amount < 0);
    assert_eq!(decide_with_cap_code(kind, amount, pii, cap), 2);
}

/// 门面内核一致性：非负金额时，带符号内核与基础内核结论相同。
#[kani::proof]
fn proof_cap_code_agrees_on_non_negative() {
    let kind = kind_from_u8(kani::any());
    let amount: i64 = kani::any();
    let pii: bool = kani::any();
    let cap: i64 = kani::any();
    kani::assume(amount >= 0);
    assert_eq!(
        decide_with_cap_code(kind, amount, pii, cap),
        decide_code(kind, amount, pii, cap)
    );
}

/// 操作类型字符串往返：`from_str(as_str(k)) == k`。
/// 注：逐别名举断言（5 个变体全覆盖）；不用符号化 `&str` 直接 match（符号字符串比较超出 CBMC 预算）。
#[kani::proof]
fn proof_opkind_roundtrip() {
    assert_eq!(OpKind::from_str(OpKind::Refund.as_str()), OpKind::Refund);
    assert_eq!(OpKind::from_str(OpKind::Export.as_str()), OpKind::Export);
    assert_eq!(
        OpKind::from_str(OpKind::DbDelete.as_str()),
        OpKind::DbDelete
    );
    assert_eq!(
        OpKind::from_str(OpKind::DeviceCmd.as_str()),
        OpKind::DeviceCmd
    );
    assert_eq!(OpKind::from_str(OpKind::Other.as_str()), OpKind::Other);
}

use factseal_core::policystate::{
    gate_active, transition, PolicyEvent, PolicyStatus, TransitionError,
};

fn status_of(u: u8) -> PolicyStatus {
    match u % 4 {
        0 => PolicyStatus::Draft,
        1 => PolicyStatus::Proven,
        2 => PolicyStatus::Active,
        _ => PolicyStatus::Retired,
    }
}

#[kani::proof]
fn proof_gate_active_requires_all_three_layers() {
    let st = status_of(kani::any());
    let has_ref = kani::any::<bool>();
    let pr: &str = if has_ref { "proof" } else { "" };
    let receipt = kani::any::<bool>();
    if let Ok(out) = gate_active(st, Some(pr), receipt) {
        assert_eq!(out, PolicyStatus::Active);
        assert!(st == PolicyStatus::Proven);
        assert!(has_ref);
        assert!(receipt);
    }
}

#[kani::proof]
fn proof_no_activate_without_proof() {
    let st = status_of(kani::any());
    if let Ok(out) = transition(st, PolicyEvent::Activate, false) {
        assert_ne!(out, PolicyStatus::Active);
    }
}

#[kani::proof]
fn proof_draft_prove_requires_proof() {
    assert_eq!(
        transition(PolicyStatus::Draft, PolicyEvent::Prove, false),
        Err(TransitionError::MissingProof)
    );
}

use factseal_core::deobfuscate::{b64_output_len_checked, hex_output_len_checked};
use factseal_core::merge::{merge_code, ALLOW, BLOCK, REVIEW};

#[kani::proof]
fn proof_merge_block_dominates() {
    let a: u8 = kani::any();
    let b: u8 = kani::any();
    kani::assume(a <= 2);
    kani::assume(b <= 2);
    let r = merge_code(a, b);
    assert!(r <= 2);
    assert!((r == BLOCK) == (a == BLOCK || b == BLOCK));
    if a == ALLOW && b == ALLOW {
        assert_eq!(r, ALLOW);
    }
    if (a == REVIEW || b == REVIEW) && a != BLOCK && b != BLOCK {
        assert_eq!(r, REVIEW);
    }
}

#[kani::proof]
fn proof_b64_len_no_overflow() {
    let n: usize = kani::any();
    let _ = b64_output_len_checked(n);
}

#[kani::proof]
fn proof_hex_len_no_overflow() {
    let n: usize = kani::any();
    let _ = hex_output_len_checked(n);
}
