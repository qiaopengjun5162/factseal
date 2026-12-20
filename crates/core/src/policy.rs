#![allow(clippy::field_reassign_with_default)]
//! 声明式策略（借鉴 avakill）：把规则**参数/白名单/危险命令**从代码里解耦到 policy 文件。
//!
//! 极简 TOML-ish 解析（零依赖，`key = value` 每行一条，`#` 注释，`[section]` 忽略）。
//! 只影响**门面参数与白名单**，不改变形式化内核 `decide_code`（Lean 对账域不受影响）。

/// 声明式策略参数（解耦自代码，只影响门面/白名单，不改形式化内核）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// 单笔退款上限（分）。
    pub refund_cap_cents: i64,
    /// 允许的操作类型（不在其中 -> 转人工复核）。
    pub allowed_ops: Vec<String>,
    /// 是否启用危险命令护栏。
    pub cmd_enabled: bool,
    /// 额外的危险命令关键词（在 cmdguard 默认规则之外追加拦截）。
    pub cmd_extra_deny: Vec<String>,
}

impl Default for Policy {
    fn default() -> Self {
        Policy {
            refund_cap_cents: 1_000_000,
            allowed_ops: vec![
                "refund".into(),
                "export".into(),
                "db_delete".into(),
                "device_cmd".into(),
            ],
            cmd_enabled: true,
            cmd_extra_deny: vec![],
        }
    }
}

impl Policy {
    /// 解析 policy 文件文本。
    pub fn parse(text: &str) -> Result<Policy, String> {
        let mut p = Policy::default();
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with('[') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            match k {
                "refund_cap_cents" => {
                    let cap = v
                        .parse::<i64>()
                        .map_err(|_| format!("refund_cap_cents 不是整数: {v}"))?;
                    if cap < 0 {
                        return Err(format!("refund_cap_cents 不能为负: {cap}"));
                    }
                    p.refund_cap_cents = cap;
                }
                "allowed_ops" => {
                    p.allowed_ops = v
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                "cmd_enabled" => p.cmd_enabled = matches!(v, "true" | "1" | "yes"),
                "cmd_extra_deny" => {
                    p.cmd_extra_deny = v
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                _ => {}
            }
        }
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::gate::{decide_with_policy, Decision, OpKind, OperationRequest};

    fn op(k: OpKind, cents: i64) -> OperationRequest {
        OperationRequest {
            kind: k,
            amount_cents: cents,
            contains_pii: false,
            channel: "cli".into(),
        }
    }

    #[test]
    fn parse_cap_and_lists() {
        let p = Policy::parse(
            "refund_cap_cents = 500\nallowed_ops = refund, export\ncmd_extra_deny = evil, hacker\n",
        )
        .unwrap();
        assert_eq!(p.refund_cap_cents, 500);
        assert_eq!(p.allowed_ops, vec!["refund", "export"]);
        assert_eq!(p.cmd_extra_deny, vec!["evil", "hacker"]);
    }

    #[test]
    fn policy_cap_applies() {
        let p = Policy::parse("refund_cap_cents = 500").unwrap();
        // 100000 分 = 1000 元 > 500 分上限 -> block
        assert!(decide_with_policy(&op(OpKind::Refund, 100_000), &p).is_block());
    }

    #[test]
    fn allowed_ops_restrict() {
        let mut p = Policy::default();
        p.allowed_ops = vec!["export".into()];
        assert!(matches!(
            decide_with_policy(&op(OpKind::Refund, 100), &p),
            Decision::Review(_)
        ));
    }
}
