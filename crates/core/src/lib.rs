//! factseal-core · 纯判定层
//!
//! 这一层只认「声明」，不碰 IO、网络、文件系统。
//! 同样的输入必须给同样的结论 —— 方便被单测、被穷举、被第三方复核。

#![forbid(unsafe_code)]

pub mod cmdguard;
pub mod deobfuscate;
pub mod flowguard;
pub mod gate;
pub mod media;
pub mod merge;
pub mod policy;
pub mod policystate;
pub mod policytighten;
pub mod receipt;
pub mod redact;
pub mod rules;

// 一、数据集体检：声明字段数 vs 实际列数（原有能力）
// ============================================================

/// 一条待核验的「声明」：对方自己说有几个字段，实际给了什么样例。
#[derive(Debug, Clone)]
pub struct Claim {
    /// 声明里写明的字段名（顺序即列序）。
    pub declared_fields: Vec<String>,
    /// 实际拿到的样例行（每行是一组单元格）。
    pub sample_rows: Vec<Vec<String>>,
}

/// 单条规则的判定结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// 通过。
    Pass,
    /// 不通过，附原因。
    Fail(String),
    /// 无法评价（缺权威源等）——显式留白，而不是给 0 分。
    NotEvaluated(String),
}

/// 一条规则的产出。
#[derive(Debug, Clone)]
pub struct Finding {
    /// 规则标识。
    pub rule: &'static str,
    /// 该规则给出的判定。
    pub verdict: Verdict,
}

/// 判定规则：纯函数，给定 Claim 返回 Verdict，不做副作用。
pub trait Rule {
    /// 规则的稳定标识（用于结果归因）。
    fn id(&self) -> &'static str;
    /// 对一条声明求值，返回判定（不得有副作用）。
    fn eval(&self, claim: &Claim) -> Verdict;
}

/// 规则一：样例不能为空（平台只给表头也算空）。
#[derive(Debug)]
pub struct SampleNotEmpty;

impl Rule for SampleNotEmpty {
    fn id(&self) -> &'static str {
        "sample_not_empty"
    }
    fn eval(&self, claim: &Claim) -> Verdict {
        if claim.sample_rows.is_empty() {
            Verdict::Fail("样例为空（平台可能只返回了表头）".into())
        } else {
            Verdict::Pass
        }
    }
}

/// 规则二：声明字段数必须与样例行实际的列数一致。
#[derive(Debug)]
pub struct FieldCountMatch;

impl Rule for FieldCountMatch {
    fn id(&self) -> &'static str {
        "field_count_match"
    }
    fn eval(&self, claim: &Claim) -> Verdict {
        if claim.sample_rows.is_empty() {
            return Verdict::NotEvaluated("没有样例行，列数无从核对".into());
        }
        let declared = claim.declared_fields.len();
        let mut mismatch = Vec::new();
        for (i, row) in claim.sample_rows.iter().enumerate() {
            if row.len() != declared {
                mismatch.push(format!("第 {} 行有 {} 列", i + 1, row.len()));
            }
        }
        if mismatch.is_empty() {
            Verdict::Pass
        } else {
            Verdict::Fail(format!(
                "声明 {} 列，实测列数不一致：{}",
                declared,
                mismatch.join("；")
            ))
        }
    }
}

/// 默认规则集。以后加规则只在这里登记一次。
pub fn default_rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(SampleNotEmpty), Box::new(FieldCountMatch)]
}

/// 对一条声明跑完整规则集。
pub fn run(rules: &[Box<dyn Rule>], claim: &Claim) -> Vec<Finding> {
    rules
        .iter()
        .map(|r| Finding {
            rule: r.id(),
            verdict: r.eval(claim),
        })
        .collect()
}

// ============================================================
// 二、AI 输出审计：回答里的每个数字，必须在原始材料里找得到
// ============================================================

/// 审计输入：AI 的一段回答 + 它声称依据的原始材料。
#[derive(Debug, Clone)]
pub struct Audit {
    /// AI 的回答文本。
    pub answer: String,
    /// 它声称依据的原始材料。
    pub source: String,
}

/// 审计规则：纯函数，给定 Audit 返回 Verdict。
pub trait AuditRule {
    /// 规则的稳定标识。
    fn id(&self) -> &'static str;
    /// 对一次审计输入求值（不得有副作用）。
    fn eval(&self, audit: &Audit) -> Verdict;
}

/// 从文本里抽取数字 token：支持小数点与千分位逗号（382、57.3、24,397）。
#[allow(clippy::if_same_then_else)]
fn extract_numbers(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else if (c == '.' || c == ',')
            && !cur.is_empty()
            && i + 1 < chars.len()
            && chars[i + 1].is_ascii_digit()
        {
            cur.push(c);
        } else if (c == '+' || c == '-')
            && cur.is_empty()
            && i + 1 < chars.len()
            && chars[i + 1].is_ascii_digit()
        {
            // 保留前导正负号，使 "-382" 与 "382" 成为不同 token（防符号反转幻觉漏检）。
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    // 去掉千分位逗号，便于与原文比对。
    out.into_iter().map(|s| s.replace(',', "")).collect()
}

/// 规则三：没有原始材料，就无从核对。
#[derive(Debug)]
pub struct SourceNotEmpty;

impl AuditRule for SourceNotEmpty {
    fn id(&self) -> &'static str {
        "source_not_empty"
    }
    fn eval(&self, audit: &Audit) -> Verdict {
        if audit.source.trim().is_empty() {
            Verdict::Fail("没有可比对的原始材料".into())
        } else {
            Verdict::Pass
        }
    }
}

/// 规则四：回答里每个数字都必须能在原始材料里找到，否则判为疑似幻觉。
#[derive(Debug)]
pub struct NumbersGroundedInSource;

impl AuditRule for NumbersGroundedInSource {
    fn id(&self) -> &'static str {
        "numbers_grounded_in_source"
    }
    fn eval(&self, audit: &Audit) -> Verdict {
        let numbers = extract_numbers(&audit.answer);
        if numbers.is_empty() {
            return Verdict::NotEvaluated("回答里没有可核验的数字".into());
        }
        // 按完整数字 token 精确比对：避免 "382" 被原文 "3821" 的子串满足（幻觉检测绕过）。
        let source_numbers: std::collections::HashSet<String> =
            extract_numbers(&audit.source).into_iter().collect();
        let missing: Vec<String> = numbers
            .into_iter()
            .filter(|n| !source_numbers.contains(n))
            .collect();
        if missing.is_empty() {
            Verdict::Pass
        } else {
            Verdict::Fail(format!(
                "{} 个数字在原文中找不到（疑似幻觉）：{}",
                missing.len(),
                missing.join("、")
            ))
        }
    }
}

/// 默认审计规则集。
pub fn default_audit_rules() -> Vec<Box<dyn AuditRule>> {
    vec![Box::new(SourceNotEmpty), Box::new(NumbersGroundedInSource)]
}

/// 对一条 AI 输出跑完整审计规则集。
pub fn run_audit(rules: &[Box<dyn AuditRule>], audit: &Audit) -> Vec<Finding> {
    rules
        .iter()
        .map(|r| Finding {
            rule: r.id(),
            verdict: r.eval(audit),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn claim(fields: &[&str], rows: Vec<Vec<&str>>) -> Claim {
        Claim {
            declared_fields: fields.iter().map(|s| s.to_string()).collect(),
            sample_rows: rows
                .into_iter()
                .map(|r| r.into_iter().map(|s| s.to_string()).collect())
                .collect(),
        }
    }

    fn audit(answer: &str, source: &str) -> Audit {
        Audit {
            answer: answer.to_string(),
            source: source.to_string(),
        }
    }

    #[test]
    fn empty_sample_fails() {
        let c = claim(&["id", "name"], vec![]);
        assert!(matches!(SampleNotEmpty.eval(&c), Verdict::Fail(_)));
    }

    #[test]
    fn matching_field_count_passes() {
        let c = claim(&["id", "name"], vec![vec!["1", "alice"], vec!["2", "bob"]]);
        assert_eq!(FieldCountMatch.eval(&c), Verdict::Pass);
    }

    #[test]
    fn mismatched_field_count_fails() {
        let c = claim(&["id", "name"], vec![vec!["1", "alice", "extra"]]);
        assert!(matches!(FieldCountMatch.eval(&c), Verdict::Fail(_)));
    }

    #[test]
    fn not_evaluated_when_no_rows() {
        let c = claim(&["id"], vec![]);
        assert!(matches!(FieldCountMatch.eval(&c), Verdict::NotEvaluated(_)));
    }

    #[test]
    fn run_produces_one_finding_per_rule() {
        let c = claim(&["id", "name"], vec![vec!["1", "alice"]]);
        let findings = run(&default_rules(), &c);
        assert_eq!(findings.len(), 2);
    }

    #[test]
    fn grounded_numbers_pass() {
        let a = audit("该表共 5 行，2 个字段", "共 5 行数据，字段数 2");
        assert_eq!(NumbersGroundedInSource.eval(&a), Verdict::Pass);
    }

    #[test]
    fn hallucinated_number_fails() {
        let a = audit(
            "该数据集共有 382 条记录，覆盖率 95.2%",
            "本数据集为空，仅含表头。",
        );
        let v = NumbersGroundedInSource.eval(&a);
        match v {
            Verdict::Fail(msg) => {
                assert!(msg.contains("382"), "应标出 382，实际：{msg}");
                assert!(msg.contains("95.2"), "应标出 95.2，实际：{msg}");
            }
            other => panic!("应判 Fail，实际：{other:?}"),
        }
    }

    #[test]
    fn thousand_separator_is_normalized() {
        let a = audit("共 24,397 条", "总记录数 24397 条");
        assert_eq!(NumbersGroundedInSource.eval(&a), Verdict::Pass);
    }

    #[test]
    fn no_numbers_is_not_evaluated() {
        let a = audit("这段回答没有任何数字", "原文");
        assert!(matches!(
            NumbersGroundedInSource.eval(&a),
            Verdict::NotEvaluated(_)
        ));
    }

    #[test]
    fn empty_source_fails() {
        let a = audit("共 382 条", "");
        assert!(matches!(SourceNotEmpty.eval(&a), Verdict::Fail(_)));
    }

    #[test]
    fn run_audit_produces_one_finding_per_rule() {
        let a = audit("共 5 条", "共 5 条");
        assert_eq!(run_audit(&default_audit_rules(), &a).len(), 2);
    }
    #[test]
    fn number_substring_does_not_satisfy() {
        // 回归：answer 的 382 不应被原文 3821 的子串满足（曾用 contains 子串匹配误判通过）
        let a = audit("共 382 条", "总计 3821 条");
        assert!(matches!(NumbersGroundedInSource.eval(&a), Verdict::Fail(_)));
    }
}

#[cfg(test)]
mod num_sign_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn keeps_leading_sign_distinct() {
        assert_eq!(extract_numbers("-382"), vec!["-382"]);
        assert_eq!(extract_numbers("382"), vec!["382"]);
        assert_ne!(extract_numbers("-382"), extract_numbers("382"));
    }
}
