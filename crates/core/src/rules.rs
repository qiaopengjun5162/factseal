//! 数据化危险命令规则库（13.1/13.4）：零依赖、自写极简 TOML 子集解析；坏数据 fail-closed。
//! 仅支持 `[[rule]]` 段，键：id / needle / verdict(block|review)。嵌入 `rules-data/commands.toml`。

use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 规则动作：拦截或复核。
pub enum RuleVerdict {
    /// 拦截。
    Block,
    /// 复核。
    Review,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// 一条数据化规则。
pub struct Rule {
    /// 规则 id。
    pub id: String,
    /// 触发子串。
    pub needle: String,
    /// 动作。
    pub verdict: RuleVerdict,
}

fn build(
    id: Option<String>,
    needle: Option<String>,
    verdict: Option<String>,
) -> Result<Rule, String> {
    let id = id.ok_or("rule 缺 id")?;
    let needle = needle.ok_or("rule 缺 needle")?;
    if needle.is_empty() {
        return Err(format!("rule {id}: needle 为空"));
    }
    let verdict = match verdict.as_deref() {
        Some("block") => RuleVerdict::Block,
        Some("review") => RuleVerdict::Review,
        Some(other) => return Err(format!("rule {id}: 非法 verdict {other}")),
        None => return Err(format!("rule {id}: 缺 verdict")),
    };
    Ok(Rule {
        id,
        needle,
        verdict,
    })
}

/// 解析极简 TOML 子集：`[[rule]]` + `id = "..."` + `needle = "..."` + `verdict = "block|review"`。
pub fn parse_rules(src: &str) -> Result<Vec<Rule>, String> {
    let mut rules = Vec::new();
    let mut cur: Option<(Option<String>, Option<String>, Option<String>)> = None;
    for (n, line) in src.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t == "[[rule]]" {
            if let Some(c) = cur.take() {
                rules.push(build(c.0, c.1, c.2)?);
            }
            cur = Some((None, None, None));
            continue;
        }
        let Some(c) = cur.as_mut() else {
            return Err(format!("第 {} 行：字段出现在 [[rule]] 之前", n + 1));
        };
        let (k, v) = t
            .split_once('=')
            .ok_or_else(|| format!("第 {} 行：非法行 `{t}`", n + 1))?;
        let v = v.trim().trim_matches('"').to_string();
        match k.trim() {
            "id" => c.0 = Some(v),
            "needle" => c.1 = Some(v),
            "verdict" => c.2 = Some(v),
            other => return Err(format!("第 {} 行：未知键 `{other}`", n + 1)),
        }
    }
    if let Some(c) = cur.take() {
        rules.push(build(c.0, c.1, c.2)?);
    }
    if rules.is_empty() {
        return Err("规则库为空".to_string());
    }
    Ok(rules)
}

static EMBEDDED: OnceLock<Result<Vec<Rule>, String>> = OnceLock::new();

/// 加载嵌入规则库（首次解析后缓存）。坏数据返回 Err（调用方 fail-closed）。
pub fn embedded() -> &'static Result<Vec<Rule>, String> {
    EMBEDDED.get_or_init(|| parse_rules(include_str!("../../../rules-data/commands.toml")))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn parses_good_rules() {
        let src = "[[rule]]\nid = \"R1\"\nneedle = \"shutdown\"\nverdict = \"block\"\n";
        let r = parse_rules(src).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, "R1");
        assert_eq!(r[0].verdict, RuleVerdict::Block);
    }

    #[test]
    fn rejects_bad_rules() {
        assert!(parse_rules("").is_err());
        assert!(parse_rules("[[rule]]\nid = \"R\"\nneedle = \"x\"\n").is_err()); // 缺 verdict
        assert!(parse_rules("[[rule]]\nid = \"R\"\nneedle = \"x\"\nverdict = \"nuke\"\n").is_err());
        assert!(parse_rules("foo = \"bar\"\n").is_err()); // 字段在段之前
    }

    #[test]
    fn embedded_rules_parse_ok() {
        assert!(embedded().is_ok(), "嵌入规则库必须可解析");
    }
}
