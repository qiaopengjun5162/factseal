//! Capability 细粒度授权（主体 × 对象 × 动作 × 约束交集）。
//!
//! 设计要点（等保 8.1.4.2 访问控制演进项）：
//! - 对象：审计 `audit` / 策略 `policy` / 判定 `decide` / 工作流 `workflow` / 配置 `config`；
//! - 动作：`Read` < `Suggest` < `Modify`（读 / 建议 / 改，分权）；
//! - **约束交集**：同一 `(tenant, subject, object)` 的多条授权按**最严**生效
//!   （动作取最小、金额上限取最小），多条授权不能并集提权；任一约束不满足即拒绝；
//! - 跨租户天然拒绝（tenant 必须精确匹配）；
//! - fail-closed：未知对象/动作、空对象集、非法 JSON、credential 模式缺配置 → 拒绝/启动失败。

use serde_json::Value;

use crate::credentials::AuthMode;

/// 动作偏序：Read < Suggest < Modify。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Read,
    Suggest,
    Modify,
}

impl Action {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "read" => Some(Action::Read),
            "suggest" => Some(Action::Suggest),
            "modify" => Some(Action::Modify),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Read => "read",
            Action::Suggest => "suggest",
            Action::Modify => "modify",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CapsObject {
    Audit,
    Policy,
    Decide,
    Workflow,
    Config,
}

impl CapsObject {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "audit" => Some(CapsObject::Audit),
            "policy" => Some(CapsObject::Policy),
            "decide" => Some(CapsObject::Decide),
            "workflow" => Some(CapsObject::Workflow),
            "config" => Some(CapsObject::Config),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            CapsObject::Audit => "audit",
            CapsObject::Policy => "policy",
            CapsObject::Decide => "decide",
            CapsObject::Workflow => "workflow",
            CapsObject::Config => "config",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capability {
    pub subject: String,
    pub tenant: String,
    pub objects: Vec<CapsObject>,
    pub action: Action,
    /// 约束：允许判定的最大金额（分）；仅作用于带金额的请求（如 /decide）。
    pub amount_ceiling_cents: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct CapabilityStore {
    caps: Vec<Capability>,
    /// 仅本地/header 模式在未配置时启用（生产/credential 模式必须显式配置）。
    permissive: bool,
}

fn req_str(v: &Value, key: &str, i: usize) -> Result<String, String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("capabilities[{i}] 缺 {key}（非空字符串）"))
}

impl CapabilityStore {
    /// 全放行（仅本地/header 兼容默认；会在启动时打印 WARNING）。
    pub fn permissive() -> Self {
        Self {
            caps: Vec::new(),
            permissive: true,
        }
    }

    pub fn is_permissive(&self) -> bool {
        self.permissive
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let v: Value =
            serde_json::from_str(text).map_err(|e| format!("capabilities JSON 解析失败: {e}"))?;
        let permissive = v
            .get("permissive")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let arr = v
            .get("capabilities")
            .and_then(Value::as_array)
            .ok_or("capabilities 缺 capabilities 数组")?;
        let mut caps = Vec::with_capacity(arr.len());
        for (i, c) in arr.iter().enumerate() {
            let subject = req_str(c, "subject", i)?;
            let tenant = req_str(c, "tenant", i)?;
            let action_raw = req_str(c, "action", i)?;
            let action = Action::parse(&action_raw)
                .ok_or_else(|| format!("capabilities[{i}] 非法 action `{action_raw}`"))?;
            let objs = c
                .get("objects")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("capabilities[{i}] 缺 objects 数组"))?;
            let mut objects = Vec::with_capacity(objs.len());
            for o in objs {
                let raw = o
                    .as_str()
                    .ok_or_else(|| format!("capabilities[{i}] objects 元素须为字符串"))?;
                let obj = CapsObject::parse(raw)
                    .ok_or_else(|| format!("capabilities[{i}] 非法 object `{raw}`"))?;
                objects.push(obj);
            }
            if objects.is_empty() {
                return Err(format!("capabilities[{i}] objects 不能为空"));
            }
            let ceiling = match c.get("amount_ceiling_cents") {
                None | Some(Value::Null) => None,
                Some(x) => {
                    let n = x.as_i64().ok_or_else(|| {
                        format!("capabilities[{i}] amount_ceiling_cents 须为整数")
                    })?;
                    if n < 0 {
                        return Err(format!("capabilities[{i}] amount_ceiling_cents 不能为负"));
                    }
                    Some(n)
                }
            };
            caps.push(Capability {
                subject,
                tenant,
                objects,
                action,
                amount_ceiling_cents: ceiling,
            });
        }
        Ok(Self { caps, permissive })
    }

    /// 加载：`FACTSEAL_CAPABILITIES` 指定文件；credential 模式缺失即失败（fail-closed）；
    /// header/local 模式缺失则 permissive 并打印 WARNING。
    pub fn load(auth_mode: AuthMode) -> Result<Self, String> {
        Self::load_with(auth_mode, std::env::var("FACTSEAL_CAPABILITIES").ok())
    }

    /// 可注入路径版本（单测用；`None` 等价未设置环境变量）。
    pub fn load_with(auth_mode: AuthMode, path: Option<String>) -> Result<Self, String> {
        if let Some(path) = path {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("读取 capabilities `{path}` 失败: {e}"))?;
            return Self::from_json(&text);
        }
        if auth_mode == AuthMode::Credential {
            return Err(
                "credential 模式缺 FACTSEAL_CAPABILITIES（fail-closed；示例见 deploy/capabilities.example.json）"
                    .into(),
            );
        }
        println!(
            "[factseal-server] WARNING: 未设置 FACTSEAL_CAPABILITIES，header/local 模式使用 permissive 能力（生产禁用）"
        );
        Ok(Self::permissive())
    }

    /// 判定：`(tenant, subject, object)` 的多条匹配授权取最严（动作最小、上限最小）；
    /// 无匹配授权、动作不足或金额超上限 → false。
    pub fn check(
        &self,
        tenant: &str,
        subject: &str,
        obj: CapsObject,
        need: Action,
        amount: Option<i64>,
    ) -> bool {
        if self.permissive {
            return true;
        }
        let mut matched = false;
        let mut effective: Option<Action> = None;
        let mut ceiling: Option<i64> = None;
        for c in &self.caps {
            if c.tenant != tenant || c.subject != subject || !c.objects.contains(&obj) {
                continue;
            }
            matched = true;
            effective = Some(effective.map_or(c.action, |a| a.min(c.action)));
            if let Some(x) = c.amount_ceiling_cents {
                ceiling = Some(ceiling.map_or(x, |y| y.min(x)));
            }
        }
        let Some(eff) = effective else {
            return false;
        };
        if !matched || need > eff {
            return false;
        }
        if let (Some(lim), Some(a)) = (ceiling, amount) {
            if a > lim {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn store(caps: &[&str]) -> CapabilityStore {
        let entries: Vec<String> = caps.iter().map(|c| c.to_string()).collect();
        let text = format!(
            "{{\"permissive\":false,\"capabilities\":[{}]}}",
            entries.join(",")
        );
        CapabilityStore::from_json(&text).unwrap()
    }

    #[test]
    fn read_only_cannot_modify_or_decide() {
        let s = store(&[
            r#"{"subject":"carol","tenant":"default","objects":["audit"],"action":"read"}"#,
        ]);
        assert!(s.check("default", "carol", CapsObject::Audit, Action::Read, None));
        assert!(!s.check("default", "carol", CapsObject::Audit, Action::Modify, None));
        assert!(!s.check("default", "carol", CapsObject::Decide, Action::Read, None));
    }

    #[test]
    fn overlapping_grants_intersect_not_union() {
        // 同时给 Modify 与 Read → 生效为 Read（交集，不能并集提权）
        let s = store(&[
            r#"{"subject":"alice","tenant":"t","objects":["policy"],"action":"modify"}"#,
            r#"{"subject":"alice","tenant":"t","objects":["policy"],"action":"read"}"#,
        ]);
        assert!(s.check("t", "alice", CapsObject::Policy, Action::Read, None));
        assert!(!s.check("t", "alice", CapsObject::Policy, Action::Suggest, None));
    }

    #[test]
    fn amount_ceiling_takes_min() {
        let s = store(&[
            r#"{"subject":"dave","tenant":"t","objects":["decide"],"action":"suggest","amount_ceiling_cents":5000}"#,
            r#"{"subject":"dave","tenant":"t","objects":["decide"],"action":"suggest","amount_ceiling_cents":1000}"#,
        ]);
        assert!(s.check("t", "dave", CapsObject::Decide, Action::Suggest, Some(1000)));
        assert!(!s.check("t", "dave", CapsObject::Decide, Action::Suggest, Some(1001)));
        // 无金额请求不受金额上限约束
        assert!(s.check("t", "dave", CapsObject::Decide, Action::Suggest, None));
    }

    #[test]
    fn cross_tenant_denied() {
        let s =
            store(&[r#"{"subject":"alice","tenant":"t1","objects":["audit"],"action":"modify"}"#]);
        assert!(!s.check("t2", "alice", CapsObject::Audit, Action::Read, None));
    }

    #[test]
    fn malformed_fails_closed() {
        assert!(CapabilityStore::from_json("{not json").is_err());
        assert!(CapabilityStore::from_json(r#"{"capabilities":[]}"#).is_ok());
        assert!(CapabilityStore::from_json(
            r#"{"capabilities":[{"subject":"a","tenant":"t","objects":["nope"],"action":"read"}]}"#
        )
        .is_err());
        assert!(CapabilityStore::from_json(
            r#"{"capabilities":[{"subject":"a","tenant":"t","objects":["audit"],"action":"admin"}]}"#
        )
        .is_err());
        assert!(CapabilityStore::from_json(
            r#"{"capabilities":[{"subject":"a","tenant":"t","objects":[],"action":"read"}]}"#
        )
        .is_err());
        let bad_ceiling = concat!(
            r#"{"capabilities":[{"subject":"a","tenant":"t","objects":["audit"],"#,
            r#""action":"read","amount_ceiling_cents":-1}]}"#
        );
        assert!(CapabilityStore::from_json(bad_ceiling).is_err());
    }

    #[test]
    fn credential_mode_requires_explicit_capabilities() {
        assert!(CapabilityStore::load_with(AuthMode::Credential, None).is_err());
        assert!(CapabilityStore::load_with(AuthMode::Header, None)
            .map(|s| s.is_permissive())
            .unwrap_or(false));
    }

    #[test]
    fn load_with_reads_file() {
        let path = std::env::temp_dir().join(format!("factseal_caps_{}.json", std::process::id()));
        std::fs::write(
            &path,
            r#"{"capabilities":[{"subject":"u","tenant":"t","objects":["audit"],"action":"read"}]}"#,
        )
        .unwrap();
        let s = CapabilityStore::load_with(
            AuthMode::Credential,
            Some(path.to_string_lossy().to_string()),
        )
        .unwrap();
        assert!(s.check("t", "u", CapsObject::Audit, Action::Read, None));
        assert!(!s.check("t", "u", CapsObject::Audit, Action::Modify, None));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn permissive_allows_everything() {
        let s = CapabilityStore::permissive();
        assert!(s.check(
            "any",
            "anyone",
            CapsObject::Policy,
            Action::Modify,
            Some(i64::MAX)
        ));
    }
}
