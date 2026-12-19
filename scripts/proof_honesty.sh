#!/usr/bin/env bash
# 形式化一键门禁（12.8 / R-SVMA-3）：无洞(sorry/admit)、无未登记公理、证据反注水、Lean 编译。
# fail-closed：任一步失败即非零退出（CI 红）。--selftest：注入一条 sorry，证明门禁能红。
set -u
cd "$(dirname "$0")/.." || exit 2
MANIFEST="proof-manifest.json"
fail=0

light_check() {
  python3 - "$MANIFEST" <<'PY'
import json, pathlib, re, sys
man = json.load(open(sys.argv[1], encoding="utf-8"))
allowed = set(man.get("allowed_axioms", []))
bad, unreg = [], []
for p in pathlib.Path("lean").rglob("*.lean"):
    if ".lake" in p.parts:
        continue
    text = p.read_text(encoding="utf-8", errors="replace")
    for i, line in enumerate(text.splitlines(), 1):
        if re.search(r"\b(sorry|admit)\b", line):
            bad.append(f"{p}:{i}: {line.strip()[:60]}")
    for m in re.finditer(r"^\s*axiom\s+([A-Za-z0-9_\u4e00-\u9fff]+)", text, re.M):
        if m.group(1) not in allowed:
            unreg.append(f"{p}: {m.group(1)}")
if bad:
    print("[honesty] Lean 源码含 sorry/admit：")
    for b in bad:
        print("   " + b)
if unreg:
    print("[honesty] 未登记 axiom（不在 manifest.allowed_axioms）：")
    for u in unreg:
        print("   " + u)
sys.exit(1 if (bad or unreg) else 0)
PY
}

if [ "${1:-}" = "--selftest" ]; then
  TMP="lean/__honesty_selftest.lean"
  printf 'theorem __honesty_bad : True := by\n  sorry\n' >"$TMP"
  if light_check >/tmp/honesty_self.log 2>&1; then
    echo "[selftest][FAIL] 未能检出注入的 sorry（门禁失效）"
    rm -f "$TMP"
    exit 1
  fi
  rm -f "$TMP"
  echo "[selftest][ok] 检出注入的 sorry → 门禁会红（fail-closed 生效）"
  exit 0
fi

echo "== [1/16] Lean 无 sorry/admit + axiom 白名单 =="
light_check || fail=1
echo "== [2/16] 证据反注水 proof_check =="
python3 scripts/proof_check.py || fail=1
echo "== [3/16] 证据门禁自测（变异体必红） =="
python3 scripts/proof_check.py --selftest || fail=1
echo "== [4/16] Lean 编译 =="
if command -v lake >/dev/null 2>&1; then
  (cd lean && lake build) || fail=1
else
  echo "  [skip] lake 未安装"
fi
echo "== [5/16] Kani 证明清单存在 =="
if [ -f crates/core/kani-list.json ]; then
  echo "  ok: crates/core/kani-list.json"
else
  echo "  缺 crates/core/kani-list.json"
  fail=1
fi

echo "== [6/16] 证明↔版本绑定（receipt 新鲜度） =="
python3 scripts/proof_receipt.py verify || fail=1

echo "== [7/16] gaps 登记一致（INTRACTABLE ⊆ gaps） =="
python3 scripts/gaps_check.py || fail=1

echo "== [8/16] Expected Kani 一致性（UNVERIFIED 非通过） =="
python3 scripts/expected_check.py || fail=1
echo "== [9/16] 证明进度路线图新鲜度 =="
python3 scripts/proof_roadmap.py --check || fail=1

echo "== [10/16] Kani 可达性/覆盖报告新鲜度 =="
python3 scripts/kani_reach.py --check || fail=1

echo "== [11/16] panic/溢出 PO 清单一致 =="
python3 scripts/po_check.py || fail=1

echo "== [12/16] 门禁↔负向样本双向对账 =="
python3 scripts/coverage_check.py || fail=1

echo "== [13/16] 构建来源 provenance（产物↔provenance↔receipt） =="
python3 scripts/provenance.py verify || fail=1

echo "== [14/16] 承诺强度/方向标签 =="
python3 scripts/promise_strength_check.py || fail=1

echo "== [15/16] 组件 blast radius 权威边界 =="
python3 scripts/blast_radius_check.py || fail=1

echo "== [16/16] 定理级公理依赖审计（#print axioms ⊆ 核心白名单） =="
python3 scripts/axiom_audit.py || fail=1

echo "== 汇总：fail=$fail（期望 0；任何失败即 fail-closed） =="
[ "$fail" -eq 0 ]
