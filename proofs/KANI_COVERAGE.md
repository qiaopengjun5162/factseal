# Kani 覆盖 / 可达性 gap map

| 指标 | 值 |
|---|---|
| 源码 pub fn 总数 | 37 |
| 在证据中出现的 | 10 |
| 未出现的（可达性待审候选） | 27 |

> 启发式线索，非精确调用图。未出现者需人工判断是否有 harness/测试覆盖。

待审候选（前 30）：

- `b64_output_len_checked`
- `can_only_tighten`
- `check_file`
- `check_from`
- `check_with_rules`
- `decide_with_policy`
- `decision_tag`
- `default_audit_rules`
- `default_rules`
- `deobfuscate_bounded`
- `embedded`
- `has_metadata`
- `hex_output_len_checked`
- `is_allow`
- `is_block`
- `is_review`
- `json_escape`
- `json_quote`
- `merge_code`
- `parse`
- `parse_rules`
- `receipt_json`
- `redact`
- `redact_url`
- `run_audit`
- `strip_metadata`
- `transition`

<!-- reachability:begin -->
```json
{
  "public_fns": 37,
  "referenced": 10,
  "unreferenced_count": 27,
  "unreferenced": [
    "b64_output_len_checked",
    "can_only_tighten",
    "check_file",
    "check_from",
    "check_with_rules",
    "decide_with_policy",
    "decision_tag",
    "default_audit_rules",
    "default_rules",
    "deobfuscate_bounded",
    "embedded",
    "has_metadata",
    "hex_output_len_checked",
    "is_allow",
    "is_block",
    "is_review",
    "json_escape",
    "json_quote",
    "merge_code",
    "parse",
    "parse_rules",
    "receipt_json",
    "redact",
    "redact_url",
    "run_audit",
    "strip_metadata",
    "transition"
  ],
  "note": "启发式：源码 pub fn 名是否出现在 harness 名或 ledger 文本中；仅作可达性线索，非精确调用图"
}
```
<!-- reachability:end -->
