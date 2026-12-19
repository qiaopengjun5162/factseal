//! 追加式审计链：每条判定记录带前一条的封签，任一环被改则后续全对不上。
//!
//! 借鉴 yucun 的哈希链结构验证：单条记录自己证明自己没意义，链条的
//! prev_seal == 前一条 seal 才暴露篡改。纯函数、零依赖（哈希复用 crate::seal）。

use std::fmt;

use crate::seal;

/// 首条记录的前驱。
pub const GENESIS: &str = "GENESIS";

/// 审计链上的一条记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    pub seq: u32,
    pub prev_seal: String,
    pub action: String,
    pub seal: String,
}

/// 链条断点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    Empty,
    FirstSeqWrong { got: u32 },
    FirstPrevWrong { got: String },
    SeqGap { expected: u32, got: u32 },
    BrokenPrev { at_seq: u32 },
    SealMismatch { at_seq: u32 },
}

impl fmt::Display for ChainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChainError::Empty => write!(f, "审计链为空"),
            ChainError::FirstSeqWrong { got } => write!(f, "首条序号应为 1，实际 {got}"),
            ChainError::FirstPrevWrong { got } => write!(f, "首条前驱应为 GENESIS，实际 {got}"),
            ChainError::SeqGap { expected, got } => {
                write!(f, "序号跳号：期望 {expected}，实际 {got}")
            }
            ChainError::BrokenPrev { at_seq } => {
                write!(f, "第 {at_seq} 条前驱与前一条封签不符（前面被改过）")
            }
            ChainError::SealMismatch { at_seq } => {
                write!(f, "第 {at_seq} 条封签与内容不符（本条被改过）")
            }
        }
    }
}

impl std::error::Error for ChainError {}

/// 计算一条记录的封签 = sha256(`seq|prev_seal|action`)。
pub fn entry_seal(seq: u32, prev_seal: &str, action: &str) -> String {
    let canon = format!("{seq}|{prev_seal}|{action}");
    seal(canon.as_bytes()).0
}

/// 往链上追加一条记录（返回整条新链），自动接前一条封签。
pub fn append(chain: &[AuditEntry], action: &str) -> Vec<AuditEntry> {
    let mut out = chain.to_vec();
    let seq = out.len() as u32 + 1;
    let prev = out
        .last()
        .map(|e| e.seal.clone())
        .unwrap_or_else(|| GENESIS.to_string());
    let s = entry_seal(seq, &prev, action);
    out.push(AuditEntry {
        seq,
        prev_seal: prev,
        action: action.to_string(),
        seal: s,
    });
    out
}

/// 验证链结构与每条封签自洽，返回第一个断点。
pub fn verify(chain: &[AuditEntry]) -> Result<(), ChainError> {
    if chain.is_empty() {
        return Err(ChainError::Empty);
    }
    let mut prev = GENESIS.to_string();
    for (i, e) in chain.iter().enumerate() {
        let expected_seq = i as u32 + 1;
        if i == 0 && e.seq != 1 {
            return Err(ChainError::FirstSeqWrong { got: e.seq });
        }
        if e.seq != expected_seq {
            return Err(ChainError::SeqGap {
                expected: expected_seq,
                got: e.seq,
            });
        }
        if i == 0 && e.prev_seal != GENESIS {
            return Err(ChainError::FirstPrevWrong {
                got: e.prev_seal.clone(),
            });
        }
        if e.prev_seal != prev {
            return Err(ChainError::BrokenPrev { at_seq: e.seq });
        }
        if entry_seal(e.seq, &e.prev_seal, &e.action) != e.seal {
            return Err(ChainError::SealMismatch { at_seq: e.seq });
        }
        prev = e.seal.clone();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_and_verify_ok() {
        let c = append(&[], "init");
        let c = append(&c, "refund 5000 -> ALLOW");
        let c = append(&c, "refund 50000 -> BLOCK");
        assert_eq!(c.len(), 3);
        assert!(verify(&c).is_ok());
    }

    #[test]
    fn tamper_action_breaks_seal() {
        let mut c = append(&[], "a");
        c = append(&c, "b");
        c[0].action = "hacked".into();
        assert!(matches!(
            verify(&c),
            Err(ChainError::SealMismatch { at_seq: 1 })
        ));
    }

    #[test]
    fn delete_middle_detected() {
        let mut c = append(&[], "a");
        c = append(&c, "b");
        c = append(&c, "c");
        let c2 = vec![c[0].clone(), c[2].clone()];
        assert!(matches!(verify(&c2), Err(ChainError::SeqGap { .. })));
    }

    #[test]
    fn empty_is_error() {
        assert_eq!(verify(&[]), Err(ChainError::Empty));
    }

    #[test]
    fn broken_prev_detected() {
        let mut c = append(&[], "a");
        c = append(&c, "b");
        c[1].prev_seal = "WRONG".into();
        assert!(matches!(
            verify(&c),
            Err(ChainError::BrokenPrev { at_seq: 2 })
        ));
    }
}
