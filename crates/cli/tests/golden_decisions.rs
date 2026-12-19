//! Golden 回归门禁（借鉴 chime 的 replay-gate）：固定一批"操作 -> 期望判定+封签"，
//! 任何改动导致判定漂移或封签漂移，这里都会红——保证"零退步"。

use std::fs;
use std::path::PathBuf;

use factseal_core::gate::{canonical_op, decide, Decision, OpKind, OperationRequest};
use factseal_evidence::seal;

fn tag(d: &Decision) -> &'static str {
    match d {
        Decision::Allow => "allow",
        Decision::Block(_) => "block",
        Decision::Review(_) => "review",
    }
}

#[test]
fn golden_decisions_never_regress() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/golden_decisions.csv");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("缺 golden 基准 {}: {e}", path.display()));
    let mut n = 0usize;
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split(',').collect();
        assert_eq!(c.len(), 5, "golden 行格式错: {line}");
        let op_type = c[0];
        let amount_cents: i64 = c[1].parse().expect("amount 非整数");
        let contains_pii: bool = c[2].parse().expect("pii 非 bool");
        let exp_verdict = c[3];
        let exp_seal = c[4];

        let op = OperationRequest {
            kind: OpKind::from_str(op_type),
            amount_cents,
            contains_pii,
            channel: "golden".into(),
        };
        let got_verdict = tag(&decide(&op));
        let got_seal = seal(canonical_op(&op).as_bytes()).0;

        assert_eq!(got_verdict, exp_verdict, "判定漂移 @ {op_type} {amount_cents} pii={contains_pii}");
        assert_eq!(got_seal, exp_seal, "封签漂移 @ {op_type} {amount_cents} pii={contains_pii}");
        n += 1;
    }
    assert!(n > 0, "golden 基准为空");
    println!("golden 回归门禁通过：{n} 条判定+封签零退步");
}
