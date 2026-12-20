#!/usr/bin/env bash
# 一键端到端演示（面向新用户）：CLI 判定 + 本地服务端判定/审计。仅本地/演示（header 模式）。
set -u
cd "$(dirname "$0")/.." || exit 2
BIN="./target/debug/factseal"
[ -x "$BIN" ] || { echo "缺 $BIN，请先 cargo build -p factseal-cli"; exit 1; }
PORT="8097"
API="http://127.0.0.1:$PORT"

echo "=== 1) 判定演示（一拦一放 + 审计链）==="
"$BIN" demo

echo
echo "=== 2) 起本地服务端（SQLite + header 模式）==="
FACTSEAL_STORAGE=sqlite FACTSEAL_DB=/tmp/factseal_demo.db \
FACTSEAL_AUTH_MODE=header FACTSEAL_ADDR=127.0.0.1:$PORT \
  bash scripts/start.sh
sleep 1.2

echo
echo "=== 3) 服务端判定 + 审计 ==="
curl -s -X POST "$API/v1/decide" -H 'content-type: application/json' \
  -H 'x-tenant: default' -H 'x-user: alice' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' \
  | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{const d=JSON.parse(s);console.log("decide: verdict="+d.verdict+" seal="+d.seal)}catch(e){process.exit(1)}})' 2>/dev/null || echo "decide: (解析失败)"
curl -s "$API/v1/audit" -H 'x-tenant: default' \
  | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{const d=JSON.parse(s);console.log("audit: count="+d.count+" verified="+d.verified)}catch(e){process.exit(1)}})' 2>/dev/null || echo "audit: (解析失败)"

FACTSEAL_ADDR=127.0.0.1:$PORT bash scripts/stop.sh
echo
echo "=== 完成：CLI 判定 + 服务端判定/审计 已演示（时间线见 web/timeline.html）==="
