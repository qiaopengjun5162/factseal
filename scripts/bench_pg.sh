#!/usr/bin/env bash
# PostgreSQL 并发吞吐基准（release；credential + Capability；真实 /decide）。
# 用法：bash scripts/bench_pg.sh [每档请求数=3000]
# 依赖：本机 PostgreSQL、createdb/dropdb、ApacheBench(ab)。
# 说明：每次 /decide 都会在 PG 事务内追加审计链（advisory lock 串行），因此吞吐反映「链式留痕」上限。
set -u
cd "$(dirname "$0")/.." || exit 2
for c in ab createdb dropdb; do
  command -v "$c" >/dev/null 2>&1 || { echo "[load-pg][skip] 缺 $c"; exit 0; }
done

N="${1:-3000}"
CONCURRENCIES="${CONCURRENCIES:-1 8 32 64}"
ADDR="127.0.0.1:${PORT:-8092}"
DBNAME="factseal_bench_$$_$RANDOM"
PGURL="${FACTSEAL_PG_BASE_URL:-postgres://postgres@127.0.0.1:5432}"
DBURL="$PGURL/$DBNAME"
BODY="/tmp/factseal_pg_bench.json"

cleanup() {
  kill "${SRV:-0}" 2>/dev/null || true
  dropdb -h 127.0.0.1 -U postgres "$DBNAME" 2>/dev/null || true
  rm -f "$BODY" /tmp/factseal_pg_bench_server.log
}
trap cleanup EXIT

createdb -h 127.0.0.1 -U postgres "$DBNAME" || { echo "[load-pg][FAIL] createdb 失败"; exit 1; }
printf '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' > "$BODY"
cargo build -q --release --features pg -p factseal-service --bin factseal-server 2>/dev/null || true

FACTSEAL_AUTH_MODE=credential \
FACTSEAL_CREDENTIALS=deploy/credentials.example.json \
FACTSEAL_CAPABILITIES=deploy/capabilities.example.json \
FACTSEAL_STORAGE=postgres \
DATABASE_URL="$DBURL" \
FACTSEAL_ADDR="$ADDR" \
FACTSEAL_RATE_LIMIT_PER_SEC=1000000 \
  ./target/release/factseal-server >/tmp/factseal_pg_bench_server.log 2>&1 &
SRV=$!

for _ in $(seq 1 80); do
  curl -fsS "http://$ADDR/readyz" 2>/dev/null | grep -q '"backend":"postgres"' && break
  sleep 0.25
done
curl -fsS "http://$ADDR/readyz" 2>/dev/null | grep -q '"backend":"postgres"' \
  || { echo "[load-pg][FAIL] server 未就绪"; tail -5 /tmp/factseal_pg_bench_server.log; exit 1; }

echo "[load-pg] PostgreSQL n=$N addr=$ADDR limit=1000000/s（credential+caps）"
for C in $CONCURRENCIES; do
  echo "--- c=$C ---"
  ab -q -k -n "$N" -c "$C" -p "$BODY" -T application/json \
    -H 'authorization: Bearer alice.changeme' \
    "http://$ADDR/decide" 2>/dev/null \
    | grep -E 'Complete requests|Failed requests|Non-2xx|Requests per second|Time per request|50%|95%|99%|100%'
done

echo "--- 审计链读回 ---"
curl -s -H 'authorization: Bearer alice.changeme' "http://$ADDR/audit" -o /tmp/factseal_pg_audit.json
grep -o '"count":[0-9]*' /tmp/factseal_pg_audit.json | head -1
grep -o '"verified":[a-z]*' /tmp/factseal_pg_audit.json | head -1
rm -f /tmp/factseal_pg_audit.json
