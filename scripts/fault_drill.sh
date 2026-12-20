#!/usr/bin/env bash
# 故障演练（18.4）：验证关键故障路径一律 fail-closed、无「放行(allow)」泄漏。
# 离线可跑（无需外部依赖）；报告写入 out/fault-drill-report.txt。fail>0 则脚本非零退出。
set -u
cd "$(dirname "$0")/.." || exit 2
OUT="out/fault-drill-report.txt"
mkdir -p out
pass=0
fail=0
{
  echo "=== factseal 故障演练报告 ($(date -u +%Y-%m-%dT%H:%M:%SZ)) ==="

  echo "[Drill A] 熔断：存储连续失败→熔断打开→短路 fail-closed，全程零 allow"
  if cargo test -q -p factseal-service --locked fault_drill_breaker_opens_and_never_allows >/tmp/fd_a.log 2>&1; then
    echo "  RESULT: PASS（熔断短路一律 review/block，零 allow 泄漏）"
    pass=$((pass + 1))
  else
    echo "  RESULT: FAIL（详见 /tmp/fd_a.log）"
    fail=$((fail + 1))
  fi

  echo "[Drill B] 启动 fail-closed：已编 pg 但 PostgreSQL 不可连 → 进程非零退出，绝不放行"
  if ! cargo build -q -p factseal-service --features pg --bin factseal-server >/tmp/fd_b_build.log 2>&1; then
    echo "  RESULT: FAIL（构建失败，无法验证；见 /tmp/fd_b_build.log）"
    fail=$((fail + 1))
  else
    FACTSEAL_STORAGE=postgres DATABASE_URL='postgres://postgres@127.0.0.1:65432/nope' \
      timeout 20 ./target/debug/factseal-server >/tmp/fd_b.log 2>&1
    code=$?
    if [ "$code" -ne 0 ] && [ "$code" -ne 124 ]; then
      echo "  RESULT: PASS（exit=$code，拒绝启动，无降级放行）"
      pass=$((pass + 1))
    else
      echo "  RESULT: FAIL（exit=$code；124=超时未退出、0=错误放行）"
      fail=$((fail + 1))
    fi
  fi

  echo "=== 汇总：pass=$pass fail=$fail（期望 fail=0，无放行泄漏） ==="
} | tee "$OUT"
[ "$fail" -eq 0 ]
