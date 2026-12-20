//! Web(WASM) 适配层（照 roselet 的 wasm-bindgen/wasm-pack 做法）：
//! **所有业务逻辑都在 Rust**，前端只 import 这里导出的函数并渲染，不含算法。
//! 与 CLI/MCP 共用同一 core/evidence，保证三端同判定、同封签、同收据。

use std::cell::RefCell;

use factseal_core::cmdguard::{check as cmd_check, check_file, CmdVerdict};
use factseal_core::flowguard::{check as flow_check, FlowVerdict, Step};
use factseal_core::gate::{
    canonical_op, decide, decide_with_cap, Decision, OpKind, OperationRequest,
};
use factseal_core::policy::Policy;
use factseal_core::receipt::{decision_tag, receipt_json};
use factseal_evidence::chain::{append as chain_append, verify as chain_verify, AuditEntry};
use factseal_evidence::{seal, SEAL_ALGO_V1};
use wasm_bindgen::prelude::*;

thread_local! {
    static CHAIN: RefCell<Vec<AuditEntry>> = const { RefCell::new(Vec::new()) };
}

fn mk_op(op_type: &str, amount_cents: i64, contains_pii: bool) -> OperationRequest {
    OperationRequest {
        kind: OpKind::from_str(op_type),
        amount_cents,
        contains_pii,
        channel: "web".into(),
    }
}

fn code(d: &Decision) -> i32 {
    match d {
        Decision::Allow => 0,
        Decision::Block(_) => 1,
        Decision::Review(_) => 2,
    }
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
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
    o.push('"');
    o
}

/// 判定：0 allow / 1 block / 2 review。
#[wasm_bindgen]
pub fn gate_decide(op_type: &str, amount_cents: i64, contains_pii: bool) -> i32 {
    code(&decide(&mk_op(op_type, amount_cents, contains_pii)))
}

/// 判定（自定义上限 cap_cents，分）：0 allow / 1 block / 2 review。
/// 分配一段可写缓冲（1A.1 安全版）：返回 `Vec<u8>`（wasm-bindgen 暴露为 Uint8Array），
/// 以安全抽象替代裸 `(ptr,len)`，避免 `unsafe`（守 workspace `forbid(unsafe_code)` 红线）。
#[wasm_bindgen]
pub fn factseal_alloc(len: usize) -> Vec<u8> {
    vec![0u8; len]
}

/// 释放（消费）缓冲：JS 交回后由 Rust 回收。安全版无裸指针。
#[wasm_bindgen]
pub fn factseal_free(buf: Vec<u8>) {
    drop(buf);
}

#[wasm_bindgen]
pub fn gate_decide_cap(
    op_type: &str,
    amount_cents: i64,
    contains_pii: bool,
    cap_cents: i64,
) -> i32 {
    code(&decide_with_cap(
        &mk_op(op_type, amount_cents, contains_pii),
        cap_cents,
    ))
}

/// canonical 封签（v1:hex），与 CLI/MCP 同源。
#[wasm_bindgen]
pub fn canonical_and_seal(op_type: &str, amount_cents: i64, contains_pii: bool) -> String {
    let o = mk_op(op_type, amount_cents, contains_pii);
    let c = canonical_op(&o);
    let s = seal(c.as_bytes()).0;
    format!("{SEAL_ALGO_V1}:{s}")
}

/// 结构化判定收据 JSON（与 CLI `receipt --json`、MCP `gate_receipt` 同一 receipt_json）。
#[wasm_bindgen]
pub fn gate_receipt_json(op_type: &str, amount_cents: i64, contains_pii: bool) -> String {
    let o = mk_op(op_type, amount_cents, contains_pii);
    let c = canonical_op(&o);
    let s = seal(c.as_bytes()).0;
    let d = decide(&o);
    receipt_json(&o, SEAL_ALGO_V1, &s, decision_tag(&d), &d.to_string())
}

/// 危险命令：0 allow / 1 block / 2 review。
#[wasm_bindgen]
pub fn guard_cmd(command: &str) -> i32 {
    match cmd_check(command) {
        CmdVerdict::Allow => 0,
        CmdVerdict::Review(_) => 2,
        CmdVerdict::Block(_) => 1,
    }
}

#[wasm_bindgen]
pub fn guard_cmd_reason(command: &str) -> String {
    match cmd_check(command) {
        CmdVerdict::Allow => "ALLOW".to_string(),
        CmdVerdict::Review(r) => format!("REVIEW: {r}"),
        CmdVerdict::Block(r) => format!("BLOCK: {r}"),
    }
}

/// 敏感文件：0 allow / 1 block / 2 review。
#[wasm_bindgen]
pub fn guard_file(action: &str, path: &str) -> i32 {
    match check_file(action, path) {
        CmdVerdict::Allow => 0,
        CmdVerdict::Review(_) => 2,
        CmdVerdict::Block(_) => 1,
    }
}

/// 数据流：steps 用换行分隔（如 "read:.env\nsend_email:evil"）。0 allow / 1 block。
#[wasm_bindgen]
pub fn guard_flow(steps_newline: &str) -> i32 {
    let steps: Vec<Step> = steps_newline
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(Step::parse)
        .collect();
    match flow_check(&steps) {
        FlowVerdict::Allow => 0,
        FlowVerdict::Block(_) => 1,
    }
}

/// 解析 policy.toml，返回 JSON（供前端纯渲染）。逻辑在 Rust。
#[wasm_bindgen]
pub fn policy_parse(text: &str) -> String {
    match Policy::parse(text) {
        Ok(p) => {
            let allowed = p
                .allowed_ops
                .iter()
                .map(|s| json_str(s))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"refund_cap_cents\":{},\"cmd_enabled\":{},\"allowed_ops\":[{}]}}",
                p.refund_cap_cents, p.cmd_enabled, allowed
            )
        }
        Err(e) => format!("{{\"error\":{}}}", json_str(&e)),
    }
}

/// 审计链（链状态保存在 WASM 内，前端只调；逻辑全在 Rust）。
#[wasm_bindgen]
pub fn audit_reset() {
    CHAIN.with(|c| c.borrow_mut().clear());
}

/// 追加一条，返回 "seq:sealhex"。
#[wasm_bindgen]
pub fn audit_append(action: &str) -> String {
    CHAIN.with(|c| {
        let cur = c.borrow().clone();
        let nv = chain_append(&cur, action);
        let out = match nv.last() {
            Some(e) => format!("{}:{}", e.seq, e.seal),
            None => "0:".to_string(),
        };
        *c.borrow_mut() = nv;
        out
    })
}

#[wasm_bindgen]
pub fn audit_verify() -> bool {
    CHAIN.with(|c| chain_verify(&c.borrow()).is_ok())
}

#[wasm_bindgen]
pub fn audit_len() -> usize {
    CHAIN.with(|c| c.borrow().len())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn gate_decide_cap_uses_custom_cap() {
        assert_eq!(gate_decide_cap("refund", 5_000_000, false, 1_000_000), 1);
        assert_eq!(gate_decide_cap("refund", 5_000_000, false, 10_000_000), 0);
        assert_eq!(gate_decide_cap("refund", -1, false, 10_000_000), 2);
    }
}

#[cfg(test)]
mod alloc_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn alloc_returns_zeroed_buffer_and_free_consumes() {
        let b = factseal_alloc(16);
        assert_eq!(b.len(), 16);
        assert!(b.iter().all(|&x| x == 0));
        factseal_free(vec![1, 2, 3]);
    }
}
