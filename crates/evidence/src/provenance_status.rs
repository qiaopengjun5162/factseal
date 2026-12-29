//! 溯源状态三级校验（未签名声明不得冒充凭证）。
//!
//! 文件只有未签名的 IPTC 声明、没有 C2PA 清单时，不得打出「C2PA 凭证」：
//! 状态按证据定级（无声明/未签名声明/容器存在/密码学验证），
//! 对外标签不得高于证据等级。纯校验，不解析文件、不执行验签。

use std::collections::BTreeSet;

/// 溯源证据等级（按证据定，不按标签定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenanceLevel {
    /// 无未签名声明、无容器。
    NoDeclaration,
    /// 只有未签名声明（如 IPTC），无清单容器。
    UnsignedDeclaration,
    /// 有清单容器（如 C2PA manifest）但签名未验证或签名者未声明。
    ContainerPresent,
    /// 有容器、签名已验证且签名者非空。
    CryptographicallyVerified,
}

/// 一条溯源记录的声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceClaim {
    /// 记录 id（文件/条目 id）。
    pub id: String,
    /// 对外标签：none / unsigned_declaration / c2pa_credential。
    pub declared_label: String,
    /// 是否有未签名声明（如 IPTC）。
    pub has_unsigned_declaration: bool,
    /// 是否有清单容器（如 C2PA manifest）。
    pub has_manifest_container: bool,
    /// 签名是否已验证（声明值，验证执行不在本模块）。
    pub signature_verified: bool,
    /// 签名者；未声明填空。
    pub signer: String,
}

/// 三级状态审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceStatusReport {
    /// 每条记录的证据等级（id -> 等级，按输入序）。
    pub levels: Vec<(String, ProvenanceLevel)>,
    /// 逐条问题（标签冒充、无容器声称验签、空/重复 id 等）。
    pub problems: Vec<String>,
}

impl ProvenanceStatusReport {
    /// 全部记录标签与证据等级相符且无问题才通过。
    pub fn ok(&self) -> bool {
        !self.levels.is_empty() && self.problems.is_empty()
    }

    /// 密码学验证档的条数（只有这一档可称凭证）。
    pub fn verified_count(&self) -> usize {
        self.levels
            .iter()
            .filter(|(_, l)| *l == ProvenanceLevel::CryptographicallyVerified)
            .count()
    }
}

/// IPTC 回归样本：只有未签名 IPTC 声明、无 C2PA 清单。
/// 标 `c2pa_credential` 必须被拒，标 `unsigned_declaration` 必须通过。
pub fn iptc_only_regression_sample(declared_label: &str) -> ProvenanceClaim {
    ProvenanceClaim {
        id: "iptc-only-sample".to_string(),
        declared_label: declared_label.to_string(),
        has_unsigned_declaration: true,
        has_manifest_container: false,
        signature_verified: false,
        signer: String::new(),
    }
}

fn level_of(c: &ProvenanceClaim, problems: &mut Vec<String>) -> ProvenanceLevel {
    if c.signature_verified && !c.has_manifest_container {
        problems.push(format!("{} 无清单容器却声称签名已验证，无从验签", c.id));
    }
    if c.has_manifest_container && c.signature_verified {
        if c.signer.trim().is_empty() {
            problems.push(format!(
                "{} 声称签名已验证但未声明签名者，降级为容器存在",
                c.id
            ));
            return ProvenanceLevel::ContainerPresent;
        }
        return ProvenanceLevel::CryptographicallyVerified;
    }
    if c.has_manifest_container {
        return ProvenanceLevel::ContainerPresent;
    }
    if c.has_unsigned_declaration {
        return ProvenanceLevel::UnsignedDeclaration;
    }
    ProvenanceLevel::NoDeclaration
}

/// 审计一组溯源声明的等级与标签纪律。
pub fn audit_provenance_status(claims: &[ProvenanceClaim]) -> ProvenanceStatusReport {
    let mut problems = Vec::new();
    let mut levels = Vec::new();
    if claims.is_empty() {
        problems.push("空记录集：缺证据不通过".to_string());
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for c in claims {
        if c.id.trim().is_empty() {
            problems.push("记录 id 为空".to_string());
            continue;
        }
        if !seen.insert(c.id.as_str()) {
            problems.push(format!("{} id 重复", c.id));
            continue;
        }
        let level = level_of(c, &mut problems);
        match c.declared_label.as_str() {
            "none" => {}
            "unsigned_declaration" => {
                if level == ProvenanceLevel::NoDeclaration {
                    problems.push(format!("{} 无任何声明却标未签名声明", c.id));
                }
            }
            "c2pa_credential" => {
                if level != ProvenanceLevel::CryptographicallyVerified {
                    problems.push(format!(
                        "{} 证据等级未达密码学验证却标 C2PA 凭证，标签不得冒充签名",
                        c.id
                    ));
                }
            }
            other => {
                problems.push(format!("{} 未知标签 {other}", c.id));
            }
        }
        levels.push((c.id.clone(), level));
    }
    ProvenanceStatusReport { levels, problems }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(id: &str, label: &str) -> ProvenanceClaim {
        ProvenanceClaim {
            id: id.into(),
            declared_label: label.into(),
            has_unsigned_declaration: false,
            has_manifest_container: false,
            signature_verified: false,
            signer: String::new(),
        }
    }

    #[test]
    fn iptc_only_mislabeled_as_credential_rejected() {
        let r = audit_provenance_status(&[iptc_only_regression_sample("c2pa_credential")]);
        assert!(!r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::UnsignedDeclaration);
        assert_eq!(r.verified_count(), 0);
    }

    #[test]
    fn iptc_only_labeled_unsigned_passes() {
        let r = audit_provenance_status(&[iptc_only_regression_sample("unsigned_declaration")]);
        assert!(r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::UnsignedDeclaration);
    }

    #[test]
    fn container_unverified_is_not_credential() {
        let mut c = claim("f1", "c2pa_credential");
        c.has_manifest_container = true;
        let r = audit_provenance_status(&[c]);
        assert!(!r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::ContainerPresent);
    }

    #[test]
    fn verified_with_signer_is_credential() {
        let mut c = claim("f1", "c2pa_credential");
        c.has_manifest_container = true;
        c.signature_verified = true;
        c.signer = "camera-vendor".into();
        let r = audit_provenance_status(&[c]);
        assert!(r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::CryptographicallyVerified);
        assert_eq!(r.verified_count(), 1);
    }

    #[test]
    fn verified_without_container_rejected() {
        let mut c = claim("f1", "unsigned_declaration");
        c.has_unsigned_declaration = true;
        c.signature_verified = true;
        c.signer = "someone".into();
        let r = audit_provenance_status(&[c]);
        assert!(!r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::UnsignedDeclaration);
    }

    #[test]
    fn verified_without_signer_downgraded() {
        let mut c = claim("f1", "c2pa_credential");
        c.has_manifest_container = true;
        c.signature_verified = true;
        let r = audit_provenance_status(&[c]);
        assert!(!r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::ContainerPresent);
        assert_eq!(r.problems.len(), 2);
    }

    #[test]
    fn no_declaration_cannot_claim_anything() {
        let r = audit_provenance_status(&[claim("f1", "unsigned_declaration")]);
        assert!(!r.ok());
        assert_eq!(r.levels[0].1, ProvenanceLevel::NoDeclaration);
        let r = audit_provenance_status(&[claim("f1", "none")]);
        assert!(r.ok());
    }

    #[test]
    fn unknown_label_empty_and_duplicate_rejected() {
        assert!(!audit_provenance_status(&[]).ok());
        let r = audit_provenance_status(&[claim("f1", "verified")]);
        assert!(!r.ok());
        let r = audit_provenance_status(&[claim("f1", "none"), claim("f1", "none")]);
        assert!(!r.ok());
        assert_eq!(r.levels.len(), 1);
    }
}
