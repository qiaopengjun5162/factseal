#!/usr/bin/env bash
# 只读金丝雀（18.6 / R-PCLI-6）：只看 readyz 与 alerts，不发送判定请求、不写审计（保持只读）。
# 用法：canary.sh <base_url>（默认 http://127.0.0.1:8099）
set -u
BASE="${1:-http://127.0.0.1:8099}"
fail=0

ready="$(curl -s "$BASE/readyz" 2>/dev/null || echo '')"
echo "[canary] readyz: $ready"
echo "$ready" | grep -q '"status":"ready"' || { echo "[canary][FAIL] 未就绪"; fail=1; }

alerts="$(curl -s "$BASE/alerts" 2>/dev/null || echo '')"
echo "[canary] alerts: $alerts"
echo "$alerts" | grep -q '"alerts":\[\]' || { echo "[canary][FAIL] 存在告警"; fail=1; }

[ "$fail" -eq 0 ] && echo "[canary][ok] ready 且无告警（只读）" || exit 1
