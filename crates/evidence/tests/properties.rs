#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! 证据层属性测试（借鉴 percolator 的 fuzz/属性测试兜底）：
//! 审计链「任一环被改必检出」、封签确定性/雪崩、版本拒绝。
//!
//! 诚实边界（写进测试而不是藏着）：
//! - `chain::verify` 只保证链**内部自洽**；把尾部整段截掉后剩余前缀仍能通过——
//!   防删尾靠 receipt/evidence 的锚点（chain_len + head_seal）与外部锚定，不靠本函数。

use factseal_evidence::chain::{append, entry_seal, verify, AuditEntry, ChainError, GENESIS};
use factseal_evidence::{seal, verify as verify_seal, verify_tagged, SEAL_ALGO_V1};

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

fn build_chain(n: usize, seed: u64) -> Vec<AuditEntry> {
    let mut rng = Rng(seed);
    let mut chain = Vec::new();
    for _ in 0..n {
        let action = format!("op-{}", rng.next() % 1_000_000);
        chain = append(&chain, &action);
    }
    chain
}

#[test]
fn random_chains_append_and_verify() {
    for seed in 1..=40u64 {
        let n = (seed as usize % 12) + 1;
        let chain = build_chain(n, seed * 0x9E37_79B9);
        assert!(verify(&chain).is_ok());
        assert_eq!(chain.len(), n);
        assert_eq!(chain[0].prev_seal, GENESIS);
        for i in 1..n {
            assert_eq!(chain[i].prev_seal, chain[i - 1].seal);
            assert_eq!(chain[i].seq as usize, i + 1);
        }
    }
}

#[test]
fn tampering_any_field_of_any_entry_is_detected() {
    for seed in 1..=20u64 {
        let mut chain = build_chain(6, seed * 7919);
        for i in 0..chain.len() {
            // 改 action
            let mut c = chain.clone();
            c[i].action.push('!');
            assert_eq!(
                verify(&c),
                Err(ChainError::SealMismatch { at_seq: c[i].seq }),
                "改 action 未被检出 @ {i}"
            );
            // 改 seal
            let mut c = chain.clone();
            c[i].seal = "0".repeat(64);
            assert_eq!(
                verify(&c),
                Err(ChainError::SealMismatch { at_seq: c[i].seq }),
                "改 seal 未被检出 @ {i}"
            );
            // 改 prev_seal
            let mut c = chain.clone();
            c[i].prev_seal = "f".repeat(64);
            assert!(verify(&c).is_err(), "改 prev_seal 未被检出 @ {i}");
        }
        // 删中间某条
        if chain.len() >= 3 {
            let mut c = chain.clone();
            c.remove(1);
            assert!(matches!(verify(&c), Err(ChainError::SeqGap { .. })));
        }
        // 改序号
        chain[0].seq = 2;
        assert!(matches!(
            verify(&chain),
            Err(ChainError::FirstSeqWrong { .. })
        ));
    }
}

#[test]
fn truncation_prefix_still_verifies_documented_boundary() {
    // 诚实边界：截尾后前缀仍自洽（需锚点/外部锚定防删尾）。
    let chain = build_chain(5, 42);
    for cut in 1..chain.len() {
        assert!(verify(&chain[..cut]).is_ok(), "前缀 {cut} 应自洽");
    }
}

#[test]
fn entry_seal_is_deterministic_and_avalanched() {
    let a = entry_seal(1, GENESIS, "refund 5000 -> ALLOW");
    let b = entry_seal(1, GENESIS, "refund 5000 -> ALLOW");
    let c = entry_seal(1, GENESIS, "refund 5001 -> ALLOW");
    assert_eq!(a, b);
    assert_ne!(a, c);
    assert_eq!(a.len(), 64);
}

#[test]
fn seal_matches_known_vectors_and_is_tamper_evident() {
    assert_eq!(
        seal(b"abc").as_str(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let data = b"factseal-evidence-property";
    let s = seal(data);
    assert!(verify_seal(data, &s));
    for i in 0..data.len() {
        let mut flipped = data.to_vec();
        flipped[i] ^= 0x01;
        assert!(!verify_seal(&flipped, &s), "翻转第 {i} 字节未被检出");
    }
}

#[test]
fn seal_algo_version_unknown_is_error_not_silent_pass() {
    let s = seal(b"payload");
    assert_eq!(
        verify_tagged(Some(SEAL_ALGO_V1), s.as_str(), b"payload"),
        Ok(true)
    );
    assert!(verify_tagged(Some("v999"), s.as_str(), b"payload").is_err());
    assert_eq!(verify_tagged(None, s.as_str(), b"payload"), Ok(true));
}
