#!/usr/bin/env bash
# 只读监控（18.6 / R-PCLI-6）：对运行中的服务 GET 健康/就绪/告警，只读、无特权键。
# 用法：monitor.sh <base_url>（默认 http://127.0.0.1:8099）
set -u
BASE="${1:-http://127.0.0.1:8099}"
fail=0
code() { curl -s -o /dev/null -w "%{http_code}" "$@" 2>/dev/null || echo 000; }

h="$(code "$BASE/healthz")"
r="$(code "$BASE/readyz")"
a="$(code "$BASE/alerts")"
echo "[monitor] healthz=$h readyz=$r alerts=$a"
[ "$h" = "200" ] || { echo "[monitor][FAIL] healthz=$h"; fail=1; }
[ "$r" = "200" ] || { echo "[monitor][FAIL] readyz=$r（未就绪）"; fail=1; }
[ "$a" = "200" ] || { echo "[monitor][FAIL] alerts=$a"; fail=1; }
if [ "$r" = "200" ]; then
  echo "[monitor] readyz: $(curl -s "$BASE/readyz" 2>/dev/null)"
fi
[ "$fail" -eq 0 ] && echo "[monitor][ok] 服务健康/就绪/告警接口正常" || exit 1
