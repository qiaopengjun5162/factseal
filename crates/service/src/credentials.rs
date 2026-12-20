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

/// 常量时间比较两字节序列（避免摘要比较的时序侧信道）。
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// 校验 secret：未撤销且摘要匹配（常量时间比较）。
pub fn verify(secret: &str, cred: &Credential) -> bool {
    !cred.revoked
        && ct_eq(
            digest_secret(secret).as_bytes(),
            cred.secret_digest.as_bytes(),
        )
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

// ================= 3.5 认证与凭据接入（HTTP 鉴别） =================

use std::collections::HashMap;

use serde::Deserialize;

/// 鉴权模式（默认 credential，fail-closed）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    /// 必须 `Authorization` 凭据认证；身份取自凭据。
    Credential,
    /// 仅本地/测试：信任 `x-tenant/x-user` 头（生产禁用）。
    Header,
}

impl AuthMode {
    /// 解析 env 字符串（非法值 → Err，调用方启动 fail-closed）。
    pub fn parse(s: &str) -> Result<Self, AuthError> {
        match s {
            "credential" => Ok(AuthMode::Credential),
            "header" => Ok(AuthMode::Header),
            other => Err(AuthError::StoreLoad(format!(
                "非法 FACTSEAL_AUTH_MODE：{other}"
            ))),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    Missing,
    Malformed,
    UnknownId,
    DigestMismatch,
    Revoked,
    StoreLoad(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::Missing => write!(f, "缺少凭据"),
            AuthError::Malformed => write!(f, "凭据格式非法"),
            AuthError::UnknownId => write!(f, "未知凭据 id"),
            AuthError::DigestMismatch => write!(f, "凭据摘要不符"),
            AuthError::Revoked => write!(f, "凭据已撤销"),
            AuthError::StoreLoad(e) => write!(f, "凭据加载失败：{e}"),
        }
    }
}
impl std::error::Error for AuthError {}

/// 只读凭据存储（仅摘要，无明文 secret）。
#[derive(Debug, Clone, Default)]
pub struct CredentialStore {
    map: HashMap<String, Credential>,
}

#[derive(Debug, Deserialize)]
struct CredFile {
    credentials: Vec<CredEntry>,
}

#[derive(Debug, Deserialize)]
struct CredEntry {
    id: String,
    tenant: String,
    secret_digest: String,
    #[serde(default)]
    revoked: bool,
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

impl CredentialStore {
    /// 空存储（header 模式/测试）。
    pub fn empty() -> Self {
        Self::default()
    }

    /// 由显式凭据列表构造（测试/程序化加载）。
    pub fn from_credentials(list: Vec<Credential>) -> Self {
        let mut map = HashMap::new();
        for c in list {
            map.insert(c.id.clone(), c);
        }
        Self { map }
    }

    /// 从 JSON 文件加载（仅 id/tenant/secret_digest/revoked）；坏数据 → Err（fail-closed）。
    pub fn load(path: &str) -> Result<Self, AuthError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| AuthError::StoreLoad(format!("读 {path}: {e}")))?;
        let file: CredFile = serde_json::from_str(&text)
            .map_err(|e| AuthError::StoreLoad(format!("解析 {path}: {e}")))?;
        let mut map = HashMap::new();
        for e in file.credentials {
            if e.id.trim().is_empty() || e.tenant.trim().is_empty() {
                return Err(AuthError::StoreLoad("凭据缺 id/tenant".into()));
            }
            if !is_sha256_hex(&e.secret_digest) {
                return Err(AuthError::StoreLoad(format!(
                    "凭据 {} 的 secret_digest 非 64 位 hex",
                    e.id
                )));
            }
            if map.contains_key(&e.id) {
                return Err(AuthError::StoreLoad(format!("凭据 id 重复：{}", e.id)));
            }
            map.insert(
                e.id.clone(),
                Credential {
                    id: e.id,
                    tenant: e.tenant,
                    secret_digest: e.secret_digest,
                    created_at: String::new(),
                    revoked: e.revoked,
                },
            );
        }
        Ok(Self { map })
    }

    /// 从 `FACTSEAL_CREDENTIALS` 指定的文件加载；未设置 → Err（credential 模式启动失败）。
    pub fn from_env() -> Result<Self, AuthError> {
        let path = std::env::var("FACTSEAL_CREDENTIALS")
            .map_err(|_| AuthError::StoreLoad("未设置 FACTSEAL_CREDENTIALS".into()))?;
        Self::load(&path)
    }

    pub fn get(&self, id: &str) -> Option<&Credential> {
        self.map.get(id)
    }

    /// 遍历全部凭据（用于为凭据主体授予 member）。
    pub fn all(&self) -> impl Iterator<Item = &Credential> {
        self.map.values()
    }

    /// 解析并校验 `Authorization` 头：`Bearer <id>.<secret>` / `<id>:<secret>`。
    pub fn authenticate(&self, header: &str) -> Result<Credential, AuthError> {
        let (id, secret) = parse_authorization(header)?;
        let cred = self.map.get(&id).ok_or(AuthError::UnknownId)?;
        if cred.revoked {
            return Err(AuthError::Revoked);
        }
        if verify(&secret, cred) {
            Ok(cred.clone())
        } else {
            Err(AuthError::DigestMismatch)
        }
    }
}

/// 解析 `Authorization` 头（Bearer 优先；点/冒号都收，分隔符须恰好一个）。
pub fn parse_authorization(h: &str) -> Result<(String, String), AuthError> {
    let raw = h.trim();
    let raw = raw.strip_prefix("Bearer ").unwrap_or(raw);
    let dots = raw.matches('.').count();
    let colons = raw.matches(':').count();
    let sep = if dots == 1 && colons == 0 {
        '.'
    } else if colons == 1 && dots == 0 {
        ':'
    } else {
        return Err(AuthError::Malformed);
    };
    let (id, secret) = raw.split_once(sep).ok_or(AuthError::Malformed)?;
    if id.is_empty() || secret.is_empty() {
        return Err(AuthError::Malformed);
    }
    Ok((id.to_string(), secret.to_string()))
}

#[cfg(test)]
mod store_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn parse_authorization_variants() {
        assert_eq!(
            parse_authorization("Bearer a.b").unwrap(),
            ("a".to_string(), "b".to_string())
        );
        assert_eq!(
            parse_authorization("a:b").unwrap(),
            ("a".to_string(), "b".to_string())
        );
        assert_eq!(parse_authorization("a.b.c"), Err(AuthError::Malformed));
        assert_eq!(parse_authorization("a:b:c"), Err(AuthError::Malformed));
        assert_eq!(parse_authorization(".b"), Err(AuthError::Malformed));
    }

    #[test]
    fn authenticate_ok_wrong_revoked_unknown() {
        let cred = issue("c1", "default", "s3cret");
        let store = CredentialStore::from_credentials(vec![cred.clone()]);
        assert_eq!(
            store.authenticate("Bearer c1.s3cret").unwrap().tenant,
            "default"
        );
        assert_eq!(
            store.authenticate("c1.wrong"),
            Err(AuthError::DigestMismatch)
        );
        assert_eq!(store.authenticate("nope.x"), Err(AuthError::UnknownId));
        let revoked = revoke(cred);
        let store = CredentialStore::from_credentials(vec![revoked]);
        assert_eq!(store.authenticate("c1.s3cret"), Err(AuthError::Revoked));
    }

    #[test]
    fn load_file_valid_and_bad() {
        let dir = std::env::temp_dir();
        let ok = dir.join(format!("cred_ok_{}.json", std::process::id()));
        let digest = digest_secret("s3cret");
        let body = format!(
            "{{\"credentials\":[{{\"id\":\"c1\",\"tenant\":\"default\",\"secret_digest\":\"{digest}\",\"revoked\":false}}]}}"
        );
        std::fs::write(&ok, body).unwrap();
        let store = CredentialStore::load(ok.to_str().unwrap()).unwrap();
        assert_eq!(store.get("c1").unwrap().tenant, "default");
        let _ = std::fs::remove_file(&ok);

        let bad = dir.join(format!("cred_bad_{}.json", std::process::id()));
        std::fs::write(
            &bad,
            "{{\"credentials\":[{{\"id\":\"c1\",\"tenant\":\"d\",\"secret_digest\":\"xx\"}}]}}",
        )
        .unwrap();
        assert!(CredentialStore::load(bad.to_str().unwrap()).is_err());
        let _ = std::fs::remove_file(&bad);
    }
}
