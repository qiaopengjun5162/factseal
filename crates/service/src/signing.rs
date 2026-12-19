//! 证据签名（Ed25519，服务层）。可对 receipt/证据包签名，防"有写权限者整链/整包伪造"。
//! 核心 core/evidence 仍零依赖，签名只在此适配层。密钥由部署方提供（本模块接收 seed，不擅自生成/持久化）。

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

pub struct EvidenceSigner {
    key: SigningKey,
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}
fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    let b = s.as_bytes();
    let mut v = Vec::with_capacity(b.len() / 2);
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char).to_digit(16)?;
        let lo = (b[i + 1] as char).to_digit(16)?;
        v.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Some(v)
}

impl EvidenceSigner {
    /// 用 32 字节种子构造（生产密钥由 KMS/env 提供，不入库）。
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            key: SigningKey::from_bytes(&seed),
        }
    }
    pub fn public_key_hex(&self) -> String {
        to_hex(&self.key.verifying_key().to_bytes())
    }
    /// 对消息签名，返回 hex。
    pub fn sign_hex(&self, msg: &[u8]) -> String {
        to_hex(&self.key.sign(msg).to_bytes())
    }
}

/// 用公钥(hex)验证签名(hex)。
pub fn verify_hex(public_key_hex: &str, msg: &[u8], sig_hex: &str) -> bool {
    let pk: [u8; 32] = match from_hex(public_key_hex).and_then(|v| v.try_into().ok()) {
        Some(x) => x,
        None => return false,
    };
    let vk = match VerifyingKey::from_bytes(&pk) {
        Ok(k) => k,
        Err(_) => return false,
    };
    let sig_bytes: [u8; 64] = match from_hex(sig_hex).and_then(|v| v.try_into().ok()) {
        Some(x) => x,
        None => return false,
    };
    let sig = Signature::from_bytes(&sig_bytes);
    vk.verify(msg, &sig).is_ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn sign_verify_roundtrip_and_tamper() {
        let s = EvidenceSigner::from_seed([7u8; 32]);
        let pk = s.public_key_hex();
        let sig = s.sign_hex(b"receipt-json-blob");
        assert!(verify_hex(&pk, b"receipt-json-blob", &sig));
        // 篡改消息 -> 验签失败
        assert!(!verify_hex(&pk, b"receipt-json-BLOB", &sig));
        // 篡改签名 -> 失败
        let bad = format!("{sig}00");
        assert!(!verify_hex(&pk, b"receipt-json-blob", &bad));
    }
}
