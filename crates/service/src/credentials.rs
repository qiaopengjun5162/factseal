//! 凭据模型与生命周期（3.1/3.3）：只保存 secret 的**摘要**（sha256 hex），绝不持久化明文；
//! 支持签发 / 撤销 / 轮换；并提供鉴权失败留痕所需的审计动作串。
use factseal_evidence::seal;

/// 凭据记录（只含摘要；`revoked` 标记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub id: String,
    pub tenant: String,
    /// secret 的 sha256 摘要（十六进制），**不含明文**。
    pub secret_digest: String,
    pub created_at: String,
    /// 是否已撤销（撤销后 verify 恒 false）。
    pub revoked: bool,
}

/// 计算 secret 摘要（sha256 hex，对同一输入确定）。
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
        revoked: false,
    }
}

/// 撤销凭据：标记 revoked（此后 verify 恒 false）。
pub fn revoke(mut cred: Credential) -> Credential {
    cred.revoked = true;
    cred
}

/// 轮换：更换 secret（重算摘要），并清除撤销标记（轮换即重新生效）。
pub fn rotate(mut cred: Credential, new_secret: &str) -> Credential {
    cred.secret_digest = digest_secret(new_secret);
    cred.revoked = false;
    cred
}

/// 校验 secret：未撤销且摘要匹配。
pub fn verify(secret: &str, cred: &Credential) -> bool {
    !cred.revoked && digest_secret(secret) == cred.secret_digest
}

/// 鉴权失败留痕动作串（供审计链 append；不含 secret/敏感信息）。
pub fn auth_failure_action(tenant: &str, user: &str) -> String {
    format!("auth_failure tenant={tenant} user={user}")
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
        assert!(!c.revoked);
    }

    #[test]
    fn verify_matches_only_correct_secret() {
        let c = issue("c1", "default", "s3cret-value");
        assert!(verify("s3cret-value", &c));
        assert!(!verify("wrong", &c));
    }

    #[test]
    fn revoke_disables_verification() {
        let c = revoke(issue("c1", "default", "s3cret"));
        assert!(!verify("s3cret", &c), "撤销后即使 secret 正确也应拒绝");
    }

    #[test]
    fn rotate_changes_secret_and_reactivates() {
        let c = revoke(issue("c1", "default", "old"));
        let c = rotate(c, "new");
        assert!(!verify("old", &c), "旧 secret 失效");
        assert!(verify("new", &c), "新 secret 生效且已恢复");
        assert!(!c.revoked);
    }

    #[test]
    fn auth_failure_action_no_secret() {
        let s = auth_failure_action("default", "mallory");
        assert!(s.contains("auth_failure"));
        assert!(s.contains("mallory"));
    }
}
