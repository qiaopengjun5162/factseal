#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Golden 回归门禁（借鉴 chime 的 replay-gate）：固定一批"操作 -> 期望判定+封签"，
//! 任何改动导致判定漂移或封签漂移，这里都会红——保证"零退步"。
//!
//! 两段式（借鉴 tyrchen/tensa 的 golden-record / golden-check）：
//! - 默认：比对模式，逐条核对判定与封签，零退步否则失败。
//! - `FACTSEAL_GOLDEN_RECORD=1`：录制模式，按现有算子集重算并重写基准 CSV，
//!   避免手撸 CSV 抄错封签。

use std::fs;
use std::path::{Path, PathBuf};

use factseal_core::gate::{canonical_op, decide, Decision, OpKind, OperationRequest};
use factseal_evidence::seal;

const HEADER: &str = "op,amount_cents,contains_pii,expected_verdict,expected_seal_v1";

fn tag(d: &Decision) -> &'static str {
    match d {
        Decision::Allow => "allow",
        Decision::Block(_) => "block",
        Decision::Review(_) => "review",
    }
}

struct Case {
    op_type: String,
    amount_cents: i64,
    contains_pii: bool,
    exp_verdict: String,
    exp_seal: String,
}

fn golden_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/golden_decisions.csv")
}

fn load(path: &Path) -> Vec<Case> {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("缺 golden 基准 {}: {e}", path.display()));
    let mut cases = Vec::new();
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split(',').collect();
        assert_eq!(c.len(), 5, "golden 行格式错: {line}");
        cases.push(Case {
            op_type: c[0].to_string(),
            amount_cents: c[1].parse().expect("amount 非整数"),
            contains_pii: c[2].parse().expect("pii 非 bool"),
            exp_verdict: c[3].to_string(),
            exp_seal: c[4].to_string(),
        });
    }
    cases
}

fn eval(op_type: &str, amount_cents: i64, contains_pii: bool) -> (String, String) {
    let op = OperationRequest {
        kind: OpKind::from_str(op_type),
        amount_cents,
        contains_pii,
        channel: "golden".into(),
    };
    (
        tag(&decide(&op)).to_string(),
        seal(canonical_op(&op).as_bytes()).0,
    )
}

fn recording() -> bool {
    let on = std::env::var("FACTSEAL_GOLDEN_RECORD")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false);
    // 防绕过：CI 环境禁止录制重写基准，避免掩盖判定漂移。
    if on && std::env::var("CI").map(|v| !v.is_empty()).unwrap_or(false) {
        panic!("禁止在 CI 环境录制 golden 基准（FACTSEAL_GOLDEN_RECORD 被设置）");
    }
    on
}

#[test]
fn golden_decisions_never_regress() {
    let path = golden_path();
    let cases = load(&path);
    assert!(!cases.is_empty(), "golden 基准为空");

    if recording() {
        let mut out = String::from(HEADER);
        out.push('\n');
        for c in &cases {
            let (verdict, s) = eval(&c.op_type, c.amount_cents, c.contains_pii);
            out.push_str(&format!(
                "{},{},{},{},{}\n",
                c.op_type, c.amount_cents, c.contains_pii, verdict, s
            ));
        }
        fs::write(&path, out)
            .unwrap_or_else(|e| panic!("写 golden 基准失败 {}: {e}", path.display()));
        println!("golden 已录制：{} 条 -> {}", cases.len(), path.display());
        return;
    }

    let mut n = 0usize;
    for c in &cases {
        let (got_verdict, got_seal) = eval(&c.op_type, c.amount_cents, c.contains_pii);
        assert_eq!(
            got_verdict, c.exp_verdict,
            "判定漂移 @ {} {} pii={}",
            c.op_type, c.amount_cents, c.contains_pii
        );
        assert_eq!(
            got_seal, c.exp_seal,
            "封签漂移 @ {} {} pii={}",
            c.op_type, c.amount_cents, c.contains_pii
        );
        n += 1;
    }
    println!("golden 回归门禁通过：{n} 条判定+封签零退步");
}
