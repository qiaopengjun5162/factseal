//! 凭据模型（3.1）：只保存 secret 的**摘要**（sha256 hex），绝不持久化明文；
//! 校验时对输入 secret 重新求摘要比对。
use factseal_evidence::seal;

/// 凭据记录（只含摘要）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub id: String,
    pub tenant: String,
    /// secret 的 sha256 摘要（十六进制），**不含明文**。
    pub secret_digest: String,
    pub created_at: String,
}

/// 计算 secret 摘要（sha256 hex，复用 evidence 的哈希实现；对同一输入确定）。
pub fn digest_secret(secret: &str) -> String {
    seal(secret.as_bytes()).0
}

/// 签发一条凭据：只保留摘要，丢弃明文。
pub fn issue(id: &str, tenant: &str, secret: &str) -> Credential {
    Credential {
        id: id.to_string(),
        tenant: tenant.to_string(),
        secret_digest: digest_secret(secret),
        created_at: String::new(),
    }
}

/// 校验 secret 是否匹配该凭据（常量时间非必需，这里比对摘要）。
pub fn verify(secret: &str, cred: &Credential) -> bool {
    digest_secret(secret) == cred.secret_digest
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn stores_digest_not_plaintext() {
        let c = issue("c1", "default", "s3cret-value");
        assert_eq!(c.secret_digest.len(), 64, "应为 sha256 十六进制");
        assert_ne!(c.secret_digest, "s3cret-value", "绝不存明文");
        assert!(!c.secret_digest.contains("s3cret"));
    }

    #[test]
    fn verify_matches_only_correct_secret() {
        let c = issue("c1", "default", "s3cret-value");
        assert!(verify("s3cret-value", &c));
        assert!(!verify("wrong", &c));
    }
}
