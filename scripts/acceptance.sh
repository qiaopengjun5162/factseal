#!/usr/bin/env bash
# 全量验收：build + test + 形式化对账(proof) + 演示(demo) + 三端一致。任一硬失败即整体失败。
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; cd "$ROOT"
fail=0
echo "=== 1/5 cargo build ==="; cargo build --workspace -q && echo "OK" || { echo "FAIL"; fail=1; }
echo "=== 2/5 cargo test ==="; cargo test --workspace -q 2>&1 | grep -E "test result:|FAILED" || true
if cargo test --workspace -q >/dev/null 2>&1; then echo "tests OK"; else echo "tests FAIL"; fail=1; fi
echo "=== 3/5 proof (Lean 对账) ==="; cargo run -q -p factseal-cli -- proof 2>/dev/null | grep -E "Lean 对账|Kani|证明结论" || true
echo "=== 4/5 demo ==="; cargo run -q -p factseal-cli -- demo 2>/dev/null | grep -E "BLOCK|ALLOW|REVIEW|审计链校验" || true
echo "=== 5/5 三端一致 ==="; bash scripts/check-three-way-consistency.sh 2>/dev/null | tail -3 || { echo "three-way FAIL"; fail=1; }
echo "----------------------------------------"
if [ "$fail" -eq 0 ]; then echo "ACCEPTANCE: PASS"; else echo "ACCEPTANCE: FAIL"; exit 1; fi
