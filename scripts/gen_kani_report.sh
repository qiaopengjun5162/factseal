#!/usr/bin/env bash
# 离线预跑存档（11.4）：把 Kani 结果台账汇总为可离线查看的报告 out/kani-report.txt。
set -u
cd "$(dirname "$0")/.." || exit 2
OUT="out/kani-report.txt"
mkdir -p out
{
  echo "=== factseal Kani 离线报告 ($(date -u +%Y-%m-%dT%H:%M:%SZ)) ==="
  echo
  echo "--- plain harness（proofs/kani_results.tsv）---"
  cat proofs/kani_results.tsv 2>/dev/null || echo "(缺)"
  echo
  echo "--- function contracts（proofs/kani_contracts.tsv）---"
  cat proofs/kani_contracts.tsv 2>/dev/null || echo "(缺)"
  echo
  echo "--- 汇总（按 status 计数，plain）---"
  awk -F'\t' 'NR>1 && $2!=""{c[$2]++} END{for (k in c) print k, c[k]}' proofs/kani_results.tsv 2>/dev/null
} | tee "$OUT"
echo "[kani-report] 写入 $OUT"
