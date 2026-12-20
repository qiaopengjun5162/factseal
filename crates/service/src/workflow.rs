//! WorkflowGuard 核心（服务层）：多步工作流**逐步**判定 + 聚合 + 逐步审计链 + 整体收据。
//!
//! 边界（spec 6.14）：**只判每步、整链留痕、出整体收据；不做编排调度**（谁先谁后/并行/重试归 Agent/CI）。
//! 复用 `core::gate` 三态、`evidence::chain`(链+Anchor)、`SessionFlow` 的"跨步累积"语义。

use factseal_core::gate::{canonical_op, decide_with_policy, Decision, OpKind, OperationRequest};
use factseal_core::policy::Policy;
use factseal_core::receipt::decision_tag;
use factseal_evidence::chain::{self, Anchor, AuditEntry};
use factseal_evidence::{seal, SEAL_ALGO_V1};

#[derive(Debug, Clone)]
pub struct WorkflowStep {
    pub label: String,
    pub op_type: String,
    pub amount_cents: i64,
    pub contains_pii: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowVerdict {
    Allow,
    Block(String),
    Review(String),
}
impl WorkflowVerdict {
    pub fn tag(&self) -> &'static str {
        match self {
            WorkflowVerdict::Allow => "allow",
            WorkflowVerdict::Block(_) => "block",
            WorkflowVerdict::Review(_) => "review",
        }
    }
}

#[derive(Debug, Clone)]
pub struct StepResult {
    pub seq: u32,
    pub label: String,
    pub verdict: String, // allow/block/review/SKIPPED
    pub decision: String,
    pub seal: String,
}

#[derive(Debug, Clone)]
pub struct WorkflowResult {
    pub verdict: WorkflowVerdict,
    pub steps: Vec<StepResult>,
    pub overall_seal: String,
    pub anchor: Option<Anchor>,
    pub receipt: String,
}

/// 执行一次工作流检查（严格按序；任一步 BLOCK -> 整条拦，后续步标 SKIPPED；REVIEW -> 整条暂停）。
/// 返回结果与追加后的审计链（调用方负责持久化）。

/// 完整 JSON 字符串转义（用于收据 steps 内不可信 label，防注入）。
fn jesc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{08}' => o.push_str("\\b"),
            '\u{0c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            _ => o.push(c),
        }
    }
    o
}

pub fn run(
    tenant: &str,
    steps: &[WorkflowStep],
    policy: &Policy,
    chain_in: &[AuditEntry],
) -> (WorkflowResult, Vec<AuditEntry>) {
    let mut ch = chain_in.to_vec();
    let mut results: Vec<StepResult> = Vec::new();
    let mut block: Option<String> = None;
    let mut review: Option<String> = None;
    let mut seals: Vec<String> = Vec::new();

    for s in steps {
        if block.is_some() {
            results.push(StepResult {
                seq: ch.last().map(|e| e.seq).unwrap_or(0),
                label: s.label.clone(),
                verdict: "SKIPPED".into(),
                decision: "前序步骤已拦截，未执行".into(),
                seal: String::new(),
            });
            continue;
        }
        let op = OperationRequest {
            kind: OpKind::from_str(&s.op_type),
            amount_cents: s.amount_cents,
            contains_pii: s.contains_pii,
            channel: "workflow".into(),
        };
        let d = decide_with_policy(&op, policy);
        let canon = canonical_op(&op);
        let sealv = seal(canon.as_bytes()).0;
        let tag = decision_tag(&d).to_string();
        ch = chain::append(
            &ch,
            &format!("[{}] {} {} -> {}", tenant, s.label, s.op_type, tag),
        );
        let seq = ch.last().map(|e| e.seq).unwrap_or(0);
        results.push(StepResult {
            seq,
            label: s.label.clone(),
            verdict: tag.clone(),
            decision: d.to_string(),
            seal: format!("{SEAL_ALGO_V1}:{sealv}"),
        });
        seals.push(format!("{}:{}", s.label, sealv));
        match d {
            Decision::Block(m) => {
                if block.is_none() {
                    block = Some(m);
                }
            }
            Decision::Review(m) => {
                if review.is_none() {
                    review = Some(m);
                }
            }
            Decision::Allow => {}
        }
    }

    let verdict = if let Some(b) = block {
        WorkflowVerdict::Block(b)
    } else if let Some(r) = review {
        WorkflowVerdict::Review(r)
    } else {
        WorkflowVerdict::Allow
    };

    let vtag = verdict.tag();
    let concat = seals.join("|");
    let overall = seal(format!("workflow/v1|{tenant}|{concat}|{vtag}").as_bytes()).0;
    let overall_seal = format!("{SEAL_ALGO_V1}:{overall}");
    let anchor = Anchor::of(&ch);

    let receipt = format!(
        "{{\"workflow\":\"{tenant}\",\"verdict\":\"{vtag}\",\"steps\":{},\"overall_seal\":\"{overall_seal}\",\"proven\":[\"每步判定由纯函数内核给出且与 /decide 同源\",\"逐步写入审计链并给出锚点\"],\"assumed\":[\"规则由合规官/法务给出\",\"编排器按序调用且不跳过闸门\"],\"not_covered\":[\"整条工作流的原子提交\",\"规则现实正确性\"]}}",
        results.iter().map(|r| format!("{{\"label\":\"{}\",\"verdict\":\"{}\"}}", jesc(&r.label), jesc(&r.verdict))).collect::<Vec<_>>().join(",")
    );

    (
        WorkflowResult {
            verdict,
            steps: results,
            overall_seal,
            anchor,
            receipt,
        },
        ch,
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn step(label: &str, op: &str, cents: i64, pii: bool) -> WorkflowStep {
        WorkflowStep {
            label: label.into(),
            op_type: op.into(),
            amount_cents: cents,
            contains_pii: pii,
        }
    }

    #[test]
    fn three_step_block_stops_chain() {
        let steps = vec![
            step("审批", "refund", 0, false),
            step("退款", "refund", 5_000_000, false),
            step("通知", "export", 0, false),
        ];
        let (r, ch) = run("default", &steps, &Policy::default(), &[]);
        assert!(matches!(r.verdict, WorkflowVerdict::Block(_)));
        assert_eq!(r.steps.len(), 3);
        assert_eq!(r.steps[0].verdict, "allow");
        assert_eq!(r.steps[1].verdict, "block");
        assert_eq!(r.steps[2].verdict, "SKIPPED");
        // 只执行了两步 -> 链只有 2 条
        assert_eq!(ch.len(), 2);
        assert!(r.overall_seal.starts_with("v1:"));
        assert!(r.anchor.is_some());
        assert!(r.receipt.contains("\"verdict\":\"block\""));
    }

    #[test]
    fn all_allow_passes() {
        let steps = vec![
            step("a", "refund", 5000, false),
            step("b", "export", 0, false),
        ];
        let (r, ch) = run("t", &steps, &Policy::default(), &[]);
        assert_eq!(r.verdict, WorkflowVerdict::Allow);
        assert_eq!(ch.len(), 2);
        assert!(r.steps.iter().all(|s| s.verdict == "allow"));
    }

    #[test]
    fn review_pauses_whole() {
        let steps = vec![step("未知", "other", 0, false)];
        let (r, _) = run("t", &steps, &Policy::default(), &[]);
        assert!(matches!(r.verdict, WorkflowVerdict::Review(_)));
    }
}
