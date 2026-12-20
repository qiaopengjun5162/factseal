#!/usr/bin/env bash
# 形式化一键门禁（12.8 / R-SVMA-3）：无洞(sorry/admit)、无未登记公理、证据反注水、Lean 编译。
# fail-closed：任一步失败即非零退出（CI 红）。--selftest：注入一条 sorry，证明门禁能红。
# 注：全部步骤走 Rust factseal-xtask（无 Python 依赖；light_check = axiom-scan 静态扫描）。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build -q -p factseal-xtask 2>/dev/null || true
XT=./target/debug/factseal-xtask
MANIFEST="proof-manifest.json"
fail=0

light_check() {
  "$XT" axiom-scan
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
echo "== [2/16] 证据反注水 proof-check =="
$XT proof-check || fail=1
echo "== [3/16] 证据门禁自测（变异体必红） =="
$XT proof-check --selftest || fail=1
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
$XT proof-receipt verify || fail=1

echo "== [7/16] gaps 登记一致（INTRACTABLE ⊆ gaps） =="
$XT gaps-check || fail=1

echo "== [8/16] Expected Kani 一致性（UNVERIFIED 非通过） =="
$XT expected-check || fail=1
echo "== [9/16] 证明进度路线图新鲜度 =="
$XT proof-roadmap --check || fail=1

echo "== [10/16] Kani 可达性/覆盖报告新鲜度 =="
$XT kani-reach --check || fail=1

echo "== [11/16] panic/溢出 PO 清单一致 =="
$XT po-check || fail=1

echo "== [12/16] 门禁↔负向样本双向对账 =="
$XT coverage-check || fail=1

echo "== [13/16] 构建来源 provenance（产物↔provenance↔receipt） =="
$XT provenance verify || fail=1

echo "== [14/16] 承诺强度/方向标签 =="
$XT promise-strength || fail=1

echo "== [15/16] 组件 blast radius 权威边界 =="
$XT blast-radius || fail=1

echo "== [16/16] 定理级公理依赖审计（#print axioms ⊆ 核心白名单） =="
$XT axiom-audit || fail=1

echo "== 汇总：fail=$fail（期望 0；任何失败即 fail-closed） =="
[ "$fail" -eq 0 ]
