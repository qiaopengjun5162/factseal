# Expected Kani Results

本表登记每个 Kani harness 的**期望结论**（机读：`proofs/expected_kani.json`；校验：`./target/debug/factseal-xtask expected-check`）。

## 规则（fail-closed）

- `PASS`：必须在 `proofs/kani_results.tsv` 有 `PASS` 记录；**无记录 = UNVERIFIED，不通过**（绝不把超时/无结果当通过）。
- `INTRACTABLE`：超出求解器预算/当前不可证者，必须在 `proofs/gaps.json` 登记（`gapped-not-proved`）。

## 当前期望（engine 12 harness）

| harness | expected |
|---|---|
| proof_decide_code_in_range | PASS |
| proof_refund_over_cap_blocks | PASS |
| proof_refund_within_cap_allows | PASS |
| proof_pii_export_blocks | PASS |
| proof_clean_export_allows | PASS |
| proof_other_requires_review | PASS |
| proof_db_delete_allows | PASS |
| proof_device_cmd_allows | PASS |
| proof_decide_with_cap_code_in_range | PASS |
| proof_negative_amount_never_allows | PASS |
| proof_cap_code_agrees_on_non_negative | PASS |
| proof_opkind_roundtrip | PASS |

> 现有 12 harness 均已在 `kani_results.tsv` 记录 PASS；暂无 `INTRACTABLE` 项。若后续新增超出预算的 harness，须在 `expected_kani.json` 标 `INTRACTABLE` 并同步 `proofs/gaps.json`。
