#!/usr/bin/env bash
# 多实例横向扩展实测：两个 server 实例共享同一 PostgreSQL，并发写同一租户审计链，
# 校验 seq 连续唯一、全链 verified。仅 PostgreSQL（SQLite 不支持多实例语义）。
# 用法：bash scripts/multi_instance_it.sh [每实例请求数=3000] [并发=16]
set -u
cd "$(dirname "$0")/.." || exit 2
for c in ab createdb dropdb curl node; do
  command -v "$c" >/dev/null 2>&1 || { echo "[multi][skip] 缺 $c"; exit 0; }
done

N="${1:-3000}"
C="${2:-16}"
ADDR1="127.0.0.1:${PORT1:-8090}"
ADDR2="127.0.0.1:${PORT2:-8091}"
DBNAME="factseal_multi_$$_$RANDOM"
PGBASE="${FACTSEAL_PG_BASE_URL:-postgres://postgres@127.0.0.1:5432}"
DBURL="$PGBASE/$DBNAME"
BODY="/tmp/factseal_multi_body.json"
AUDIT="/tmp/factseal_multi_audit.json"

cleanup() {
  kill "${S1:-0}" "${S2:-0}" 2>/dev/null || true
  dropdb -h 127.0.0.1 -U postgres "$DBNAME" 2>/dev/null || true
  rm -f "$BODY" "$AUDIT" /tmp/factseal_multi_1.log /tmp/factseal_multi_2.log
}
trap cleanup EXIT

createdb -h 127.0.0.1 -U postgres "$DBNAME" || { echo "[multi][FAIL] createdb"; exit 1; }
printf '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' > "$BODY"
cargo build -q --release --features pg -p factseal-service --bin factseal-server 2>/dev/null || true

start_srv() {
  local addr="$1" log="$2"
  FACTSEAL_AUTH_MODE=credential \
  FACTSEAL_CREDENTIALS=deploy/credentials.example.json \
  FACTSEAL_CAPABILITIES=deploy/capabilities.example.json \
  FACTSEAL_STORAGE=postgres \
  DATABASE_URL="$DBURL" \
  FACTSEAL_ADDR="$addr" \
  FACTSEAL_RATE_LIMIT_PER_SEC=1000000 \
    ./target/release/factseal-server >"$log" 2>&1 &
  echo $!
}

S1=$(start_srv "$ADDR1" /tmp/factseal_multi_1.log)
S2=$(start_srv "$ADDR2" /tmp/factseal_multi_2.log)
for _ in $(seq 1 80); do
  curl -fsS "http://$ADDR1/readyz" 2>/dev/null | grep -q postgres && \
  curl -fsS "http://$ADDR2/readyz" 2>/dev/null | grep -q postgres && break
  sleep 0.25
done
curl -fsS "http://$ADDR1/readyz" 2>/dev/null | grep -q postgres || { echo "[multi][FAIL] srv1 未就绪"; exit 1; }
curl -fsS "http://$ADDR2/readyz" 2>/dev/null | grep -q postgres || { echo "[multi][FAIL] srv2 未就绪"; exit 1; }

echo "[multi] 两实例共享 PG：n=$N/实例 c=$C（credential+caps）"
ab -q -k -n "$N" -c "$C" -p "$BODY" -T application/json \
  -H 'authorization: Bearer alice.changeme' "http://$ADDR1/decide" 2>/dev/null > /tmp/factseal_multi_ab1.txt &
A1=$!
ab -q -k -n "$N" -c "$C" -p "$BODY" -T application/json \
  -H 'authorization: Bearer alice.changeme' "http://$ADDR2/decide" 2>/dev/null > /tmp/factseal_multi_ab2.txt &
A2=$!
wait "$A1" "$A2"

for f in /tmp/factseal_multi_ab1.txt /tmp/factseal_multi_ab2.txt; do
  grep -E 'Failed requests|Non-2xx|Requests per second|99%' "$f" | sed 's/^/  /'
done

curl -s -H 'authorization: Bearer alice.changeme' "http://$ADDR1/audit" -o "$AUDIT"
EXPECT=$((N * 2))
node -e '
const fs = require("fs");
const d = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
const want = Number(process.argv[2]);
const seqs = d.entries.map(e => e.seq);
let ok = d.count === want && d.verified === true && seqs.length === want;
for (let i = 0; i < seqs.length && ok; i++) if (seqs[i] !== i + 1) ok = false;
console.log(`[multi] count=${d.count} verified=${d.verified} seq_contiguous=${ok}`);
process.exit(ok ? 0 : 1);
' "$AUDIT" "$EXPECT"
rc=$?
rm -f /tmp/factseal_multi_ab1.txt /tmp/factseal_multi_ab2.txt
echo "[multi] rc=$rc（0=两实例并发写链成功且链完整）"
exit "$rc"
