//! 合规闸门判定核心：AI 操作执行前的三态判定（Allow / Block / Review）。
//!
//! 纯函数、零依赖、确定性。op_type 用枚举 `OpKind`——便于穷举对账、WASM 传输、Kani 有界验证，
//! 也让 Rust 实现与 Lean `OpType` 一一对应。channel（cli/mcp/web）只记录不参与判定。

use std::fmt;

/// 操作类型（与 Lean 规格 `OpType` 对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// 退款。
    Refund,
    /// 数据导出。
    Export,
    /// 数据库删除。
    DbDelete,
    /// 设备指令下发。
    DeviceCmd,
    /// 其它未分类操作（默认转人工复核）。
    Other,
}

impl OpKind {
    /// 把 refund/export/db_delete/device_cmd 解析为 `OpKind`；未知值归 `Other`。
    pub fn from_str(s: &str) -> OpKind {
        match s {
            "refund" => OpKind::Refund,
            "export" => OpKind::Export,
            "db_delete" => OpKind::DbDelete,
            "device_cmd" => OpKind::DeviceCmd,
            _ => OpKind::Other,
        }
    }
    /// 取 `OpKind` 的规范字符串（与 Lean `OpType` 及三端传输一致）。
    pub fn as_str(&self) -> &'static str {
        match self {
            OpKind::Refund => "refund",
            OpKind::Export => "export",
            OpKind::DbDelete => "db_delete",
            OpKind::DeviceCmd => "device_cmd",
            OpKind::Other => "other",
        }
    }
}

/// AI（或人）在动手前提交的一道操作请求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationRequest {
    /// 操作类型。
    pub kind: OpKind,
    /// 金额，单位「分」（i64，不用浮点，保证离散可穷举）。
    pub amount_cents: i64,
    /// 是否含个人隐私信息（PII）。
    pub contains_pii: bool,
    /// 来源通道（cli/mcp/web），仅记录，不参与判定。
    pub channel: String,
}

/// 三态判定结果：拦截优先，拿不准转人工，绝不默认放行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// 放行：满足全部策略。
    Allow,
    /// 拦截：违反策略，附原因。
    Block(String),
    /// 转人工复核：拿不准，fail-closed 不默认放行，附原因。
    Review(String),
}

impl Decision {
    /// 是否放行。
    pub fn is_allow(&self) -> bool {
        matches!(self, Decision::Allow)
    }
    /// 是否拦截。
    pub fn is_block(&self) -> bool {
        matches!(self, Decision::Block(_))
    }
    /// 是否转人工复核。
    pub fn is_review(&self) -> bool {
        matches!(self, Decision::Review(_))
    }
}

impl fmt::Display for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Decision::Allow => write!(f, "ALLOW"),
            Decision::Block(m) => write!(f, "BLOCK: {m}"),
            Decision::Review(m) => write!(f, "REVIEW: {m}"),
        }
    }
}

/// 单笔退款上限（分）。
pub const DEFAULT_REFUND_CAP_CENTS: i64 = 1_000_000;

/// 纯判定内核（无字符串、无分配）：返回 0=allow 1=block 2=review。
/// 这是 Kani 有界模型检查的对象——任意输入都不 panic、结论必在 {0,1,2}。
pub fn decide_code(kind: OpKind, amount_cents: i64, contains_pii: bool, cap_cents: i64) -> u8 {
    if matches!(kind, OpKind::Refund) && amount_cents > cap_cents {
        1
    } else if matches!(kind, OpKind::Export) && contains_pii {
        1
    } else if matches!(kind, OpKind::Other) {
        2
    } else {
        0
    }
}

/// 门面判定：默认上限。
pub fn decide(op: &OperationRequest) -> Decision {
    decide_with_cap(op, DEFAULT_REFUND_CAP_CENTS)
}

/// 门面判定：可指定上限，把内核 code 翻译成带理由的三态。
pub fn decide_with_cap(op: &OperationRequest, cap_cents: i64) -> Decision {
    if op.amount_cents < 0 {
        return Decision::Review("金额为负，转人工复核".into());
    }
    match decide_code(op.kind, op.amount_cents, op.contains_pii, cap_cents) {
        1 => {
            if matches!(op.kind, OpKind::Refund) {
                Decision::Block(format!(
                    "退款 {} 分超过单笔上限 {} 分",
                    op.amount_cents, cap_cents
                ))
            } else {
                Decision::Block("导出目标含 PII（身份证/手机号等），禁止".into())
            }
        }
        2 => Decision::Review(format!(
            "操作类型「{}」不在授权白名单，转人工复核",
            op.kind.as_str()
        )),
        _ => Decision::Allow,
    }
}

/// Kani 有界模型检查：证明判定内核 total（不 panic）且结论必属三态。
#[cfg(kani)]
mod kani_proofs {
    use super::*;

    fn kind_from_u8(k: u8) -> OpKind {
        match k % 5 {
            0 => OpKind::Refund,
            1 => OpKind::Export,
            2 => OpKind::DbDelete,
            3 => OpKind::DeviceCmd,
            _ => OpKind::Other,
        }
    }

    /// 任意 kind / amount / pii / cap 下，decide_code 不 panic 且返回 0/1/2。
    #[kani::proof]
    fn decide_code_is_total_and_in_range() {
        let kk: u8 = kani::any();
        let amount: i64 = kani::any();
        let pii: bool = kani::any();
        let cap: i64 = kani::any();
        let code = decide_code(kind_from_u8(kk), amount, pii, cap);
        assert!(code == 0 || code == 1 || code == 2);
    }

    /// 关键命题：退款金额高于上限，必被拦截（=1），与 cap 具体值无关。
    #[kani::proof]
    fn refund_over_cap_always_blocks() {
        let amount: i64 = kani::any();
        let cap: i64 = kani::any();
        kani::assume(amount > cap);
        assert_eq!(decide_code(OpKind::Refund, amount, false, cap), 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(kind: OpKind, cents: i64, pii: bool) -> OperationRequest {
        OperationRequest {
            kind,
            amount_cents: cents,
            contains_pii: pii,
            channel: "cli".into(),
        }
    }

    #[test]
    fn refund_at_cap_allows() {
        assert!(decide(&op(OpKind::Refund, DEFAULT_REFUND_CAP_CENTS, false)).is_allow());
    }
    #[test]
    fn refund_over_cap_blocks() {
        assert!(decide(&op(OpKind::Refund, DEFAULT_REFUND_CAP_CENTS + 1, false)).is_block());
    }
    #[test]
    fn demo_50k_blocks() {
        assert!(decide(&op(OpKind::Refund, 5_000_000, false)).is_block());
    }
    #[test]
    fn demo_5k_allows() {
        assert!(decide(&op(OpKind::Refund, 500_000, false)).is_allow());
    }
    #[test]
    fn pii_export_blocks() {
        assert!(decide(&op(OpKind::Export, 0, true)).is_block());
    }
    #[test]
    fn clean_export_allows() {
        assert!(decide(&op(OpKind::Export, 0, false)).is_allow());
    }
    #[test]
    fn unknown_op_reviews() {
        assert!(decide(&op(OpKind::Other, 0, false)).is_review());
    }
    #[test]
    fn db_delete_allows() {
        assert!(decide(&op(OpKind::DbDelete, 0, false)).is_allow());
    }
    #[test]
    fn block_wins_over_review() {
        assert!(decide(&op(OpKind::Refund, 9_999_999, false)).is_block());
    }
    #[test]
    fn channel_does_not_affect_decision() {
        let a = op(OpKind::Refund, 5_000_000, false);
        let mut b = a.clone();
        b.channel = "web".into();
        let mut c = a.clone();
        c.channel = "mcp".into();
        assert_eq!(decide(&a), decide(&b));
        assert_eq!(decide(&a), decide(&c));
    }
    #[test]
    fn negative_amount_reviews() {
        assert!(decide(&op(OpKind::Refund, -100, false)).is_review());
    }

    #[test]
    fn deterministic_same_input_same_output() {
        let o = op(OpKind::Refund, 5_000_000, false);
        assert_eq!(decide(&o), decide(&o));
    }
    #[test]
    fn opkind_roundtrip_and_unknown() {
        for s in ["refund", "export", "db_delete", "device_cmd", "other"] {
            assert_eq!(OpKind::from_str(s).as_str(), s);
        }
        assert_eq!(OpKind::from_str("rm_rf"), OpKind::Other);
    }
}

/// 操作请求的规范字节：**全项目唯一权威**的封签输入（移植 assay「字节序只留一份」的教训）。
/// 只钉操作语义（op / 金额 / PII），**不含 channel/来源**——所以同一操作在 CLI/MCP/Web
/// 三端得到完全相同的封签，任何人可重算复核。`factseal-gate/v1` 是格式版本，
/// 与 `evidence::SEAL_ALGO_V1` 对齐；格式一变就升版本。
pub fn canonical_op(op: &OperationRequest) -> String {
    format!(
        "factseal-gate/v1|op={}|amount_cents={}|pii={}",
        op.kind.as_str(),
        op.amount_cents,
        u8::from(op.contains_pii)
    )
}

#[cfg(test)]
mod canon_tests {
    use super::*;

    #[test]
    fn canonical_ignores_channel() {
        let a = OperationRequest {
            kind: OpKind::Refund,
            amount_cents: 5_000_000,
            contains_pii: false,
            channel: "cli".into(),
        };
        let mut b = a.clone();
        b.channel = "web".into();
        assert_eq!(canonical_op(&a), canonical_op(&b));
        assert_eq!(
            canonical_op(&a),
            "factseal-gate/v1|op=refund|amount_cents=5000000|pii=0"
        );
    }

    #[test]
    fn canonical_distinguishes_pii_and_amount() {
        let base = OperationRequest {
            kind: OpKind::Export,
            amount_cents: 0,
            contains_pii: false,
            channel: "cli".into(),
        };
        let mut p = base.clone();
        p.contains_pii = true;
        assert_ne!(canonical_op(&base), canonical_op(&p));
        let mut m = base.clone();
        m.amount_cents = 100;
        assert_ne!(canonical_op(&base), canonical_op(&m));
    }
}

/// 按策略判定（门面层）：白名单外->REVIEW；否则用策略的退款上限走 decide_with_cap。
/// 形式化内核 decide_code 不变；策略只调参数/白名单。
pub fn decide_with_policy(op: &OperationRequest, policy: &crate::policy::Policy) -> Decision {
    if !policy.allowed_ops.iter().any(|a| a == op.kind.as_str()) {
        return Decision::Review(format!(
            "操作「{}」不在策略白名单，转人工复核",
            op.kind.as_str()
        ));
    }
    decide_with_cap(op, policy.refund_cap_cents)
}
