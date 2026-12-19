/-!
鉴真·合规闸门的 Lean 独立规格：只写判定语义，不引用任何 Rust 代码。
它回答「规则该是什么」，由 `Parity.lean` 与 Rust `crates/core/src/gate.rs` 逐组合对账。
-/

namespace FactSeal.Gate

/-- 三态判定。 -/
inductive Verdict where
  | allow
  | block (reason : String)
  | review (reason : String)
deriving Repr, DecidableEq, BEq

/-- 操作类型（other = 未授权）。 -/
inductive OpType where
  | refund | export | dbDelete | deviceCmd | other
deriving Repr, DecidableEq, BEq

/-- 一道操作请求；channel 不参与判定，故意不入规格。 -/
structure Op where
  opType : OpType
  amountCents : Int
  containsPii : Bool
deriving Repr, DecidableEq

/-- 单笔退款上限（分）：规格自己的数字，与实现各自独立，由对账守一致。 -/
def refundCapCents : Int := 1000000

/-- 操作类型是否在授权白名单。 -/
def authorized : OpType → Bool
  | .refund => true
  | .export => true
  | .dbDelete => true
  | .deviceCmd => true
  | .other => false

/-- 判定规格：block 优先于 review 优先于 allow。 -/
def decide (op : Op) : Verdict :=
  if op.opType == OpType.refund && op.amountCents > refundCapCents then
    .block "refund over cap"
  else if op.opType == OpType.export && op.containsPii then
    .block "pii export"
  else if !authorized op.opType then
    .review "unauthorized op"
  else
    .allow

-- 具体实例（by decide 判定）：5 万拦、5 千放、PII 导出拦、未知操作复核
theorem demo_50k_blocks :
    decide ⟨.refund, (5000000 : Int), false⟩ = .block "refund over cap" := by decide

theorem demo_5k_allows :
    decide ⟨.refund, (500000 : Int), false⟩ = .allow := by decide

theorem demo_pii_export_blocks :
    decide ⟨.export, (0 : Int), true⟩ = .block "pii export" := by decide

theorem demo_unknown_reviews :
    decide ⟨.other, (0 : Int), false⟩ = .review "unauthorized op" := by decide

end FactSeal.Gate
