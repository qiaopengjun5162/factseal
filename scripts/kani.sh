#!/usr/bin/env bash
# Kani 有界模型检查 runner（移植 aeyakovenko/percolator 的 isolated_runner / contracts_runner 组织）。
#
# 与「一把梭 cargo kani」的差别：
#   1. 逐 harness 隔离运行 + 单独超时预算（一个超时/爆内存不拖垮整批）；
#   2. 每条前后清理孤儿 cbmc 进程（逃出 timeout 进程组的孤儿会污染下一条的测量）；
#   3. 先做一次不计时的 codegen 预热，冷编译不算进单条预算；
#   4. 结果落 proofs/kani_results.tsv（证明资产留档，factseal-xtask proof-check 会校验清单完整性）；
#   5. 已 PASS 的自动跳过（--force 重跑）。
#
# 用法：
#   bash scripts/kani.sh                 # 跑 crates/core/kani-list.json 里全部 harness
#   bash scripts/kani.sh --force         # 强制全部重跑
#   bash scripts/kani.sh --harness NAME  # 只跑一条（验证单条修复时用）
# 环境变量：KANI_BUDGET_S=300  CARGO_TARGET_DIR=/tmp/factseal-kani
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

BUDGET_S="${KANI_BUDGET_S:-300}"
FORCE=0
ONLY=""
while [ $# -gt 0 ]; do
  case "$1" in
    --force) FORCE=1 ;;
    --harness) shift; ONLY="${1:-}" ;;
    *) BUDGET_S="$1" ;;
  esac
  shift
done

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/factseal-kani}"
LIST="crates/core/kani-list.json"
RESULT="proofs/kani_results.tsv"
LOGDIR="${CARGO_TARGET_DIR}/kani-logs"
mkdir -p proofs "$LOGDIR"
[ -f "$RESULT" ] || printf 'harness\tstatus\twall_s\tcommit\tkani_version\n' > "$RESULT"

KANI_VER="$(cargo kani --version 2>/dev/null | head -1 | awk '{for(i=1;i<=NF;i++) if($i ~ /^[0-9]/){print $i; exit}}')"
KANI_VER="${KANI_VER:-unknown}"
COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo none)"

# 从清单抽 harness（每行一条）；macOS 自带 bash 3.2 没有 mapfile，用临时文件逐行读。
# 解析走 Rust factseal-xtask（kani-harnesses），不依赖 Python。
TMP_LIST="${LOGDIR}/harnesses.txt"
( unset CARGO_TARGET_DIR; cargo build -q -p factseal-xtask ) || { echo "[kani][FAIL] 无法构建 factseal-xtask"; exit 2; }
./target/debug/factseal-xtask kani-harnesses > "$TMP_LIST" || { echo "[kani][FAIL] 解析 kani-list.json 失败"; exit 2; }

cleanup_kani() {
  pkill -9 -x cbmc 2>/dev/null || true
  pkill -9 -f 'kani-driver' 2>/dev/null || true
}

run_budget() { # run_budget <secs> <cmd...>
  local secs="$1"; shift
  if command -v timeout >/dev/null 2>&1; then
    timeout --kill-after=15 "$secs" "$@"
  else
    # macOS 无 timeout 时的兜底：perl alarm 到点发 SIGALRM
    perl -e 'alarm shift; exec @ARGV or die "exec: $!"' "$secs" "$@"
  fi
}

# 预热 codegen（不计时）；失败不阻断（老版本 Kani 可能没有 --only-codegen）
if [ -z "$ONLY" ]; then
  echo "[warmup] cargo kani --only-codegen ..."
  cargo kani -p factseal-core --tests --only-codegen >"${LOGDIR}/warmup.log" 2>&1 || true
fi

pass=0; fail=0; skip=0; total=0
while IFS= read -r h; do
  [ -z "$h" ] && continue
  if [ -n "$ONLY" ] && [ "$h" != "$ONLY" ]; then continue; fi
  case "$h" in *[!A-Za-z0-9_]*) echo "[kani][skip] 非法 harness 名: $h"; continue ;; esac
  total=$((total + 1))
  if [ "$FORCE" -eq 0 ] && [ -z "$ONLY" ] && awk -F'\t' -v h="$h" '$1==h && $2=="PASS"{f=1} END{exit !f}' "$RESULT"; then
    echo "[skip] $h (已 PASS；--force 可重跑)"
    skip=$((skip + 1)); continue
  fi
  cleanup_kani
  logf="${LOGDIR}/${h}.log"
  start=$(date +%s)
  run_budget "$BUDGET_S" cargo kani -p factseal-core --tests --harness "$h" --output-format terse > "$logf" 2>&1
  ec=$?
  wall=$(( $(date +%s) - start ))
  if grep -q "VERIFICATION:- SUCCESSFUL" "$logf"; then
    status="PASS"; pass=$((pass + 1))
  elif [ "$ec" -eq 124 ] || [ "$ec" -eq 142 ] || [ "$ec" -eq 137 ] || [ "$wall" -ge "$BUDGET_S" ]; then
    status="TIMEOUT"; fail=$((fail + 1))
  else
    status="FAIL($ec)"; fail=$((fail + 1))
  fi
  # 覆盖该 harness 的旧记录，再追加新结果
  if [ -f "$RESULT" ]; then
    awk -F'\t' -v h="$h" '$1!=h' "$RESULT" > "${RESULT}.tmp" && mv "${RESULT}.tmp" "$RESULT"
  fi
  printf '%s\t%s\t%s\t%s\t%s\n' "$h" "$status" "$wall" "$COMMIT" "$KANI_VER" >> "$RESULT"
  printf '[%s] %s -> %s (%ss)\n' "$(date +%H:%M:%S)" "$h" "$status" "$wall"
  cleanup_kani
done < "$TMP_LIST"

echo "----- results (proofs/kani_results.tsv) -----"
column -t -s $'\t' "$RESULT" 2>/dev/null || cat "$RESULT"
echo "--------------------------------------------"
echo "kani: total=$total pass=$pass fail=$fail skip=$skip"
[ "$fail" -eq 0 ]
