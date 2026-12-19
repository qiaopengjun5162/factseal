//! 结构化判定收据（唯一权威）：CLI `receipt --json` 与 MCP `gate_receipt` 共用同一实现，
//! 保证"开出来的发票"结构一致、可跨端复核。

use crate::gate::{Decision, OperationRequest};

pub fn decision_tag(d: &Decision) -> &'static str {
    match d {
        Decision::Allow => "allow",
        Decision::Block(_) => "block",
        Decision::Review(_) => "review",
    }
}

pub fn receipt_json(
    op: &OperationRequest,
    algo: &str,
    seal: &str,
    tag: &str,
    decision: &str,
) -> String {
    let esc = |s: &str| {
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    };
    format!(
        "{{\"operation\":{{\"op\":\"{}\",\"amount_cents\":{},\"contains_pii\":{},\"channel\":\"{}\"}},\"verdict\":\"{}\",\"decision\":\"{}\",\"seal\":{{\"algo\":\"{}\",\"sha256\":\"{}\"}},\"proven\":[\"纯函数内核确定\",\"Kani 证内核 total\",\"Lean 独立规格+穷举对账\",\"封签 SHA-256 可复算\"],\"assumed\":[\"规则由合规官/法务给出\",\"执行前钩子被调用、AI 未绕过\"],\"not_covered\":[\"规则现实正确性\",\"工具链自身缺陷\"]}}",
        op.kind.as_str(),
        op.amount_cents,
        op.contains_pii,
        esc(&op.channel),
        tag,
        esc(decision),
        algo,
        seal
    )
}
