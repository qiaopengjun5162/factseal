//! 鉴权与多租户（ReBAC，复用 `simple-zanzibar` 的 ZanzibarService）。
//! 0.2.1 真实 API：`ZanzibarService::new / add_dsl / write_tuple / check`。

use simple_zanzibar::model::{Object, Relation, RelationTuple, User};
use simple_zanzibar::ZanzibarService;

/// 默认 schema（多租户 + 资源 + 角色）：租户 admin/member；资源 owner/viewer。
pub const DEFAULT_SCHEMA: &str = r#"
namespace tenant {
    relation admin {}
    relation member {}
}
namespace resource {
    relation owner {}
    relation viewer {
        rewrite union(this, computed_userset(relation: "owner"))
    }
}
"#;

pub struct Auth {
    service: ZanzibarService,
    grants: Vec<String>,
}

fn parse_relationship(s: &str) -> Result<RelationTuple, String> {
    // 形如 "resource:r1#owner@user:alice"
    let (left, user_s) = s.split_once('@').ok_or("关系串缺少 @")?;
    let (obj_s, rel) = left.split_once('#').ok_or("关系串缺少 #")?;
    let (obj_type, obj_id) = obj_s.split_once(':').ok_or("对象缺少 :")?;
    let (user_type, user_id) = user_s.split_once(':').ok_or("用户缺少 :")?;
    if user_type != "user" {
        return Err("仅支持 user:<id>".into());
    }
    Ok(RelationTuple::new(
        Object::new(obj_type, obj_id),
        Relation::new(rel),
        User::user_id(user_id),
    ))
}

impl Auth {
    pub fn new(dsl: &str) -> Result<Self, String> {
        let mut service = ZanzibarService::new();
        service.add_dsl(dsl).map_err(|e| e.to_string())?;
        Ok(Self {
            service,
            grants: Vec::new(),
        })
    }

    pub fn new_default() -> Result<Self, String> {
        Self::new(DEFAULT_SCHEMA)
    }

    /// 授予关系，如 `resource:r1#owner@user:alice`。
    pub fn grant(&mut self, relationship: &str) -> Result<(), String> {
        let t = parse_relationship(relationship)?;
        self.service.write_tuple(t).map_err(|e| e.to_string())?;
        self.grants.push(relationship.to_string());
        Ok(())
    }

    /// 已授予的授权关系（供 /v1/credentials 只读展示）。
    pub fn grants(&self) -> &[String] {
        &self.grants
    }

    /// 判定 user 对 obj 是否有 relation 权限（跨命名空间/union 由 zanzibar 解析）。
    pub fn can(
        &self,
        obj_type: &str,
        obj_id: &str,
        relation: &str,
        user: &str,
    ) -> Result<bool, String> {
        let o = Object::new(obj_type, obj_id);
        let r = Relation::new(relation);
        let u = User::user_id(user);
        self.service.check(&o, &r, &u).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn owner_is_viewer_via_union() {
        let mut a = Auth::new_default().unwrap();
        a.grant("resource:r1#owner@user:alice").unwrap();
        assert!(a.can("resource", "r1", "viewer", "alice").unwrap());
        assert!(!a.can("resource", "r1", "viewer", "bob").unwrap_or(false));
    }
}
