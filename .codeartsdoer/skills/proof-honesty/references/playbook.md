# Playbook（样例与聚合步骤）

## proof-manifest.json
```json
{
  "allowed_core_axioms": ["propext", "Classical.choice", "Quot.sound"],
  "allowed_axioms": [],
  "allowed_trusted_extensions": ["native_decide", "bv_decide"]
}
```

## Expected 结果（JSON 片段）
```json
{ "harnesses": [
  { "name": "proof_x", "expected": "PASS" },
  { "name": "proof_hard", "expected": "INTRACTABLE" }
] }
```
规则：`PASS` 必须在结果台账有 PASS 行；**无记录 = UNVERIFIED（不通过）**；`INTRACTABLE` 必须在 `gaps.json` 登记。

## gaps.json
```json
{ "gaps": [ { "id": "G-…", "area": "…", "reason": "…", "impact": "…", "owner": "…", "fallback": "…" } ] }
```

## ProofReceipt（核心字段）
```json
{
  "policy_version": "1",
  "source_hash": "…", "rule_set_hash": "…", "manifest_hash": "…",
  "proof_tool_version": {"lean": "…", "kani": "…"},
  "proof_chain": [ … ],
  "simplifications": [ … ],
  "promise_strength": [ {"id":"P1","strength":"model","direction":"both"} ]
}
```
`verify`：上述绑定字段任一变化 → **stale，拒绝**。

## 聚合门禁（scripts/proof_honesty.sh 骨架）
```bash
fail=0
python3 scripts/check_no_sorry_axiom.py || fail=1     # 无 sorry/admit；axiom ⊆ allowed
python3 scripts/evidence_antislop.py --selftest || fail=1
python3 scripts/expected_check.py || fail=1           # UNVERIFIED=不通过
python3 scripts/gaps_check.py || fail=1               # INTRACTABLE ⊆ gaps
python3 scripts/roadmap_check.py || fail=1
python3 scripts/reach_check.py || fail=1
python3 scripts/po_check.py || fail=1
python3 scripts/axiom_audit.py || fail=1              # #print axioms ⊆ 核心白名单
python3 scripts/proof_receipt.py verify || fail=1     # 绑定/stale
python3 scripts/provenance.py verify || fail=1        # 三方绑定
python3 scripts/promise_strength_check.py || fail=1
python3 scripts/blast_radius_check.py || fail=1
[ "$fail" -eq 0 ]
```
纳入 `gates.toml` 的 `proof` gate（stage=ci, required=true）。

## #print axioms（Lean）
```lean
import YourSpec
#print axioms Your.Namespace.theorem_a
#print axioms Your.Namespace.theorem_b
```
输出 `'X' depends on axioms: [...]`；对每条断言集合 ⊆ 核心白名单 ∪ allowed。

## selftest（必须能红）
- 注入一个 `sorry` → 无 sorry 闸失败。
- 把某 harness 期望 PASS 但删其 PASS 记录 → expected 闸失败（UNVERIFIED）。
- 标 INTRACTABLE 但不登记 gap → gaps 闸失败。
- 改 `source_hash` → receipt verify stale。

## 诚实边界
- 只借“证明 + 收据 + 来源”三者对齐才算数；不证规则合法；不把 bounded/sampled 说成全称。
