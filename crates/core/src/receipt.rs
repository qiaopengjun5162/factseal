//! 结构化判定收据（唯一权威）：CLI `receipt --json` 与 MCP `gate_receipt` 共用同一实现，
//! 保证"开出来的发票"结构一致、可跨端复核。所有字符串字段经完整 JSON 转义（含控制字符）。

use crate::gate::{Decision, OperationRequest};

/// 取判定的稳定标签（allow/block/review），供收据与三端共用。
pub fn decision_tag(d: &Decision) -> &'static str {
    match d {
        Decision::Allow => "allow",
        Decision::Block(_) => "block",
        Decision::Review(_) => "review",
    }
}

/// 完整 JSON 字符串转义（覆盖 " \ \b \f \n \r \t 及所有 <0x20 控制字符）。
/// 供 receipt / CLI / MCP / WASM 共用，全项目 JSON 转义唯一权威实现。
pub fn json_escape(s: &str) -> String {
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

/// 带引号的 JSON 字符串字面量（内部复用 json_escape）。
pub fn json_quote(s: &str) -> String {
    let mut o = String::from("\"");
    o.push_str(&json_escape(s));
    o.push('"');
    o
}

/// 生成结构化判定收据 JSON（CLI 与 MCP 共用，保证跨端结构一致、可复核）。
pub fn receipt_json(
    op: &OperationRequest,
    algo: &str,
    seal: &str,
    tag: &str,
    decision: &str,
) -> String {
    format!(
        "{{\"operation\":{{\"op\":\"{}\",\"amount_cents\":{},\"contains_pii\":{},\"channel\":\"{}\"}},\"verdict\":\"{}\",\"decision\":\"{}\",\"seal\":{{\"algo\":\"{}\",\"sha256\":\"{}\"}},\"proven\":[\"纯函数内核确定\",\"Kani 证内核 total\",\"Lean 独立规格+穷举对账\",\"封签 SHA-256 可复算\"],\"assumed\":[\"规则由合规官/法务给出\",\"执行前钩子被调用、AI 未绕过\"],\"not_covered\":[\"规则现实正确性\",\"工具链自身缺陷\"]}}",
        json_escape(op.kind.as_str()),
        op.amount_cents,
        op.contains_pii,
        json_escape(&op.channel),
        json_escape(tag),
        json_escape(decision),
        json_escape(algo),
        json_escape(seal)
    )
}

#[cfg(test)]
mod esc_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::gate::{OpKind, OperationRequest};

    #[test]
    fn escapes_control_and_quotes() {
        let op = OperationRequest {
            kind: OpKind::Refund,
            amount_cents: 1,
            contains_pii: false,
            channel: "a\u{1}b\"c\nd".to_string(),
        };
        let j = receipt_json(&op, "v1", "sha", "allow", "ALLOW");
        assert!(j.contains("\\u0001"), "控制字符应转义");
        assert!(j.contains("\\\""), "双引号应转义");
        assert!(!j.contains('\u{1}'), "不应残留裸控制字符");
    }
}
