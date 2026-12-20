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

/-- 判定规格：负金额 fail-closed 为 review（优先于一切操作类型）；
    其余按操作类型分派，block 优先于 review 优先于 allow。
    与 Rust `decide_with_cap_code` 对齐（`amount_cents < 0 -> 2`）。
    好处：一般定理可直接按构造子化简，不依赖 derived `BEq` 的化简细节。 -/
def decide (op : Op) : Verdict :=
  if op.amountCents < 0 then .review "negative amount"
  else
    match op.opType with
    | .refund => if op.amountCents > refundCapCents then .block "refund over cap" else .allow
    | .export => if op.containsPii then .block "pii export" else .allow
    | .dbDelete => .allow
    | .deviceCmd => .allow
    | .other => .review "unauthorized op"

-- 具体实例（by decide 判定）：5 万拦、5 千放、PII 导出拦、未知操作复核
theorem demo_50k_blocks :
    decide ⟨.refund, (5000000 : Int), false⟩ = .block "refund over cap" := by decide

theorem demo_5k_allows :
    decide ⟨.refund, (500000 : Int), false⟩ = .allow := by decide

theorem demo_pii_export_blocks :
    decide ⟨.export, (0 : Int), true⟩ = .block "pii export" := by decide

theorem demo_unknown_reviews :
    decide ⟨.other, (0 : Int), false⟩ = .review "unauthorized op" := by decide

-- ============================================================
-- 一般定理（→ 对应 roles/promises 里的「用户承诺」；不再只是点样例）
-- 借鉴 aeyakovenko/percolator-antt 的「用户承诺」写法：每条承诺是一个全称命题，
-- 并由 Parity + rule_parity.rs 与 Rust 实现逐组合对账。
-- 规格域：金额为非负整数（`0 ≤ amount`）；负金额一律 review（见 negative_amount_reviews），
-- 与 Rust 门面 `decide_with_cap` 及内核 `decide_with_cap_code` 对齐。
-- ============================================================

/-- 承诺 P1：退款金额高于上限，必拦截（与 PII 标记无关）。 -/
theorem refund_over_cap_blocks (amount : Int) (pii : Bool)
    (h : amount > refundCapCents) :
    decide ⟨.refund, amount, pii⟩ = .block "refund over cap" := by
  have hcap : 0 ≤ refundCapCents := by decide
  have hn : ¬ amount < 0 := by omega
  unfold decide
  rw [if_neg hn, if_pos h]

/-- 承诺 P1 的补：退款金额（非负）不超过上限，必放行（与 PII 标记无关）。 -/
theorem refund_within_cap_allows (amount : Int) (pii : Bool)
    (h0 : 0 ≤ amount) (h : amount ≤ refundCapCents) :
    decide ⟨.refund, amount, pii⟩ = .allow := by
  have hn : ¬ amount < 0 := by omega
  have hnot : ¬ amount > refundCapCents := by omega
  unfold decide
  rw [if_neg hn, if_neg hnot]

/-- 承诺 P6：负金额（畸形输入）一律 review（fail-closed，绝不默认放行）。 -/
theorem negative_amount_reviews (t : OpType) (amount : Int) (pii : Bool)
    (h : amount < 0) :
    decide ⟨t, amount, pii⟩ = .review "negative amount" := by
  unfold decide
  rw [if_pos h]

/-- 承诺 P2：导出含 PII，必拦截（非负金额；负金额已由 P6 覆盖）。 -/
theorem pii_export_blocks (amount : Int) (h0 : 0 ≤ amount) :
    decide ⟨.export, amount, true⟩ = .block "pii export" := by
  have hn : ¬ amount < 0 := by omega
  unfold decide
  rw [if_neg hn]
  simp

/-- 承诺 P2 的补：导出不含 PII，必放行（非负金额）。 -/
theorem clean_export_allows (amount : Int) (h0 : 0 ≤ amount) :
    decide ⟨.export, amount, false⟩ = .allow := by
  have hn : ¬ amount < 0 := by omega
  unfold decide
  rw [if_neg hn]
  simp

/-- 承诺 P3：未授权操作类型（other）必转人工复核（非负金额）。 -/
theorem other_requires_review (amount : Int) (pii : Bool) (h0 : 0 ≤ amount) :
    decide ⟨.other, amount, pii⟩ = .review "unauthorized op" := by
  have hn : ¬ amount < 0 := by omega
  unfold decide
  rw [if_neg hn]

/-- 授权白名单内的 dbDelete 必放行（非负金额）。 -/
theorem db_delete_allows (amount : Int) (pii : Bool) (h0 : 0 ≤ amount) :
    decide ⟨.dbDelete, amount, pii⟩ = .allow := by
  have hn : ¬ amount < 0 := by omega
  unfold decide
  rw [if_neg hn]

/-- 授权白名单内的 deviceCmd 必放行（非负金额）。 -/
theorem device_cmd_allows (amount : Int) (pii : Bool) (h0 : 0 ≤ amount) :
    decide ⟨.deviceCmd, amount, pii⟩ = .allow := by
  have hn : ¬ amount < 0 := by omega
  unfold decide
  rw [if_neg hn]



-- ============================================================
-- 危险命令核心分支：归约为 Bool 事实（10.1 / assay FiresSpec）。
-- 只写 Bool 语义，不引 Rust；由 Parity 事实维度穷举 + rule_parity.rs 与实现逐组合对账。
-- ============================================================

/-- 危险命令的布尔事实。 -/
structure CmdFacts where
  catastrophicRm : Bool
  pipeToShell : Bool
  secretRead : Bool
  gitDestructive : Bool
deriving Repr, DecidableEq, BEq

/-- 任意危险事实命中。 -/
def ruleHits (f : CmdFacts) : Bool :=
  f.catastrophicRm || f.pipeToShell || f.secretRead || f.gitDestructive

/-- 命令判定规格：危险事实命中即拦截（按事实优先级给原因），否则放行。 -/
def verdictOf (f : CmdFacts) : Verdict :=
  if f.catastrophicRm then .block "catastrophic-rm"
  else if f.pipeToShell then .block "pipe-to-shell"
  else if f.secretRead then .block "secret-read"
  else if f.gitDestructive then .block "git-destructive"
  else .allow

theorem catastrophic_rm_blocks (f : CmdFacts) (h : f.catastrophicRm = true) :
    verdictOf f = .block "catastrophic-rm" := by simp [verdictOf, h]

theorem pipe_to_shell_blocks (f : CmdFacts) (h1 : f.catastrophicRm = false)
    (h2 : f.pipeToShell = true) : verdictOf f = .block "pipe-to-shell" := by
  simp [verdictOf, h1, h2]

theorem secret_read_blocks (f : CmdFacts) (h1 : f.catastrophicRm = false)
    (h2 : f.pipeToShell = false) (h3 : f.secretRead = true) :
    verdictOf f = .block "secret-read" := by simp [verdictOf, h1, h2, h3]

theorem git_destructive_blocks (f : CmdFacts) (h1 : f.catastrophicRm = false)
    (h2 : f.pipeToShell = false) (h3 : f.secretRead = false)
    (h4 : f.gitDestructive = true) : verdictOf f = .block "git-destructive" := by
  simp [verdictOf, h1, h2, h3, h4]

theorem clean_cmd_allows (f : CmdFacts) (h1 : f.catastrophicRm = false)
    (h2 : f.pipeToShell = false) (h3 : f.secretRead = false)
    (h4 : f.gitDestructive = false) : verdictOf f = .allow := by
  simp [verdictOf, h1, h2, h3, h4]


/-- 激活三层门禁的规格：proven ∧ proofRef ∧ receiptBound 三者齐备才可 active（与 Kani 性质对偶）。 -/
def canActivate (proven proofRef receiptBound : Bool) : Bool :=
  proven && proofRef && receiptBound

theorem canActivate_requires_all (p r c : Bool) (h : canActivate p r c = true) :
    p = true ∧ r = true ∧ c = true := by
  simp only [canActivate, Bool.and_eq_true] at h
  exact ⟨h.1.1, h.1.2, h.2⟩

end FactSeal.Gate
