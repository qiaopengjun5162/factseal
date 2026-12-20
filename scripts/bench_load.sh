#!/usr/bin/env bash
# 注：SQLite 仅本地对照；生产（PostgreSQL）并发基准用 scripts/bench_pg.sh。
# 并发吞吐基准（keep-alive）。默认 SQLite；可用 FACTSEAL_STORAGE=postgres + DATABASE_URL 测 PG。
# 口径：先显式抬高进程内限流（默认 1000/s 会把压测打成 429），只统计 2xx；结果如实记录。
# 用法：bash scripts/bench_load.sh [每个并发的请求数=3000]
set -u
cd "$(dirname "$0")/.." || exit 2
command -v ab >/dev/null 2>&1 || { echo "[load][skip] 未安装 ab（ApacheBench）"; exit 0; }
cargo build -q --release -p factseal-service --bin factseal-server 2>/dev/null || true
N="${1:-3000}"
CONCURRENCIES="${CONCURRENCIES:-1 8 32 64}"
ADDR="127.0.0.1:${PORT:-8096}"
DB="/tmp/factseal_load.db"
BODY="/tmp/factseal_load.json"

printf '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' > "$BODY"
rm -f "$DB"
FACTSEAL_STORAGE="${FACTSEAL_STORAGE:-sqlite}" \
FACTSEAL_DB="$DB" \
FACTSEAL_ADDR="$ADDR" \
FACTSEAL_AUTH_MODE=header \
FACTSEAL_RATE_LIMIT_PER_SEC="${FACTSEAL_RATE_LIMIT_PER_SEC:-1000000}" \
  ./target/release/factseal-server >/tmp/factseal_load_server.log 2>&1 &
SRV=$!
trap 'kill "$SRV" 2>/dev/null; rm -f "$DB"' EXIT

for _ in $(seq 1 60); do
  curl -fsS "http://$ADDR/healthz" >/dev/null 2>&1 && break
  sleep 0.25
done
curl -fsS "http://$ADDR/healthz" >/dev/null 2>&1 || { echo "[load][FAIL] server 未就绪"; exit 1; }

echo "[load] storage=${FACTSEAL_STORAGE:-sqlite} n=$N addr=$ADDR limit=${FACTSEAL_RATE_LIMIT_PER_SEC:-1000000}/s"
for C in $CONCURRENCIES; do
  echo "--- c=$C ---"
  ab -q -k -n "$N" -c "$C" -p "$BODY" -T application/json \
    -H 'x-tenant: default' -H 'x-user: alice' \
    "http://$ADDR/decide" 2>/dev/null \
    | grep -E 'Complete requests|Failed requests|Non-2xx|Requests per second|Time per request|50%|95%|99%|100%'
done
