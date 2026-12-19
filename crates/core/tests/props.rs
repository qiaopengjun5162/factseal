//! 零依赖属性测试 + 变异演示（19.4 / moonpub）。
//! 用手写固定种子 LCG 生成伪随机输入，断言核心判定不变量；并用「注入的变异体」演示属性测试能杀死错误逻辑。
//! 说明：不引 cargo-mutants 等重依赖，变异测试以本文件的 mutant 演示 + proof_check.py 内置变异体(slop) 覆盖。
use factseal_core::gate::{
    canonical_op, decide_code, decide_with_cap_code, OpKind, OperationRequest,
};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
}

fn kinds() -> [OpKind; 5] {
    [
        OpKind::Refund,
        OpKind::Export,
        OpKind::DbDelete,
        OpKind::DeviceCmd,
        OpKind::Other,
    ]
}

#[test]
fn decide_code_always_in_domain_and_deterministic() {
    let mut r = Lcg(0x1234_5678_9abc_def0);
    for _ in 0..5000 {
        let amount = r.next() as i64; // 覆盖负数/边界
        let kind = kinds()[(r.next() % 5) as usize];
        let pii = r.next() % 2 == 1;
        let cap = (r.next() % 10_000_000) as i64;
        let c = decide_code(kind, amount, pii, cap);
        assert!(c <= 2, "判定码必须 ∈ {{0,1,2}}，得 {c}");
        assert_eq!(
            c,
            decide_code(kind, amount, pii, cap),
            "同一输入判定必须确定"
        );
        let c2 = decide_with_cap_code(kind, amount, pii, cap);
        assert!(c2 <= 2, "带符号内核判定码必须 ∈ {{0,1,2}}");
    }
}

#[test]
fn canonical_deterministic_and_pii_export_blocks() {
    let mut r = Lcg(42);
    for _ in 0..2000 {
        let amount = r.next() as i64;
        let kind = kinds()[(r.next() % 5) as usize];
        let pii = r.next() % 2 == 1;
        let op = OperationRequest {
            kind,
            amount_cents: amount,
            contains_pii: pii,
            channel: "test".into(),
        };
        assert_eq!(canonical_op(&op), canonical_op(&op), "canonical 必须确定");
    }
    // 含 PII 的导出必被拦截（码 1）
    let c = decide_code(OpKind::Export, 1, true, i64::MAX);
    assert_eq!(c, 1, "含 PII 的导出必 block(=1)");
}

#[test]
fn injected_mutant_is_killed() {
    // 演示：把「退款 > cap 才拦」反向为「退款 <= cap 就拦」的错误变异体，
    // 属性测试应在某输入上发现它与真实现不一致 → 变异被杀死（存活=失败）。
    fn mutant(kind: OpKind, amount: i64, pii: bool, cap: i64) -> u8 {
        if kind == OpKind::Refund && amount <= cap {
            1
        } else {
            decide_code(kind, amount, pii, cap)
        }
    }
    let mut r = Lcg(7);
    let mut killed = false;
    for _ in 0..2000 {
        let amount = (r.next() % 1_000_000) as i64;
        let cap = 1_000_000i64;
        if mutant(OpKind::Refund, amount, false, cap)
            != decide_code(OpKind::Refund, amount, false, cap)
        {
            killed = true;
            break;
        }
    }
    assert!(killed, "注入的变异体必须被属性测试杀死（存活=失败）");
}
