#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! 合规规格（Lean GateSpec）↔ Rust 实现（core::gate）的穷举对账。
//! 表由 `lake exe parity` 生成（lean/parity_table.csv），本测试逐行用 Rust 重算比对。
//! 两者各自独立编写：规格只写 Bool 语义、不引用 Rust；这里逐组合核对，不一致即 bug。

use std::fs;
use std::path::PathBuf;

use factseal_core::gate::{decide, Decision, OpKind, OperationRequest};

fn verdict_tag(d: &Decision) -> &'static str {
    match d {
        Decision::Allow => "allow",
        Decision::Block(_) => "block",
        Decision::Review(_) => "review",
    }
}

#[test]
fn lean_spec_matches_rust_impl_on_all_domain_combos() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lean/parity_table.csv");
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => panic!(
            "缺对账表 {}：先 `cd lean && lake exe parity > parity_table.csv`（{e}）",
            path.display()
        ),
    };
    let mut checked = 0usize;
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        assert_eq!(parts.len(), 4, "表行格式不对: {line}");
        let op_type = parts[0];
        let amount_cents: i64 = parts[1].parse().expect("amount 非整数");
        let contains_pii: bool = parts[2].parse().expect("pii 非 bool");
        let lean_verdict = parts[3];

        let op = OperationRequest {
            kind: OpKind::from_str(op_type),
            amount_cents,
            contains_pii,
            channel: "parity".to_string(),
        };
        let rust_verdict = verdict_tag(&decide(&op));
        assert_eq!(
            rust_verdict, lean_verdict,
            "规格与实现不一致 @ op={op_type} amount={amount_cents} pii={contains_pii}: lean={lean_verdict} rust={rust_verdict}"
        );
        checked += 1;
    }
    assert!(checked > 0, "对账表为空");
    println!("对账通过：{checked} 组组合，Lean 规格 == Rust 实现");
}
