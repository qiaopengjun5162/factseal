#!/usr/bin/env bash
# CI Kani 真跑（12.3 防假绿）：一次跑全部 plain harness + function contracts（带 -Z function-contracts）。
# 任一条未验证成功 → 非零退出。未安装 kani → 显式 SKIP（不阻断离线），已安装则必须全绿。
set -u
cd "$(dirname "$0")/../crates/core" || exit 2
if ! command -v cargo >/dev/null 2>&1 || ! cargo kani --version >/dev/null 2>&1; then
  echo "[kani][skip] cargo-kani 未安装"
  exit 0
fi
HARNESSES="$(python3 -c "import json;d=json.load(open('kani-list.json'));print(' '.join(n for f,ns in d['harnesses'].items() if not f.endswith('proofs_contracts.rs') for n in ns))")"
ARGS=""
for h in $HARNESSES; do ARGS="$ARGS --harness $h"; done
echo "[kani] plain: $HARNESSES"
# shellcheck disable=SC2086
if ! cargo kani --tests $ARGS; then
  echo "[kani][FAIL] plain harnesses"
  exit 1
fi
echo "[kani] function contracts"
if ! cargo kani --tests -Z function-contracts --harness decide_code_contract --harness decide_with_cap_code_contract; then
  echo "[kani][FAIL] contracts"
  exit 1
fi
echo "[kani][ok] 全部 harness 验证成功"
