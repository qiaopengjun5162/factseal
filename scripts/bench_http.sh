#!/usr/bin/env bash
# 注：SQLite 仅本地对照；生产（PostgreSQL）并发基准用 scripts/bench_pg.sh。
# P5: /decide 端到端时延基准（P50/P99）。本地起服务 -> 打点 -> 统计。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build -q --release --offline -p factseal-service --bin factseal-server 2>/dev/null || true
DB=/tmp/factseal_bench.db; ADDR=127.0.0.1:8098; N=${1:-200}
pkill -x factseal-server 2>/dev/null; sleep 0.3
FACTSEAL_STORAGE=sqlite FACTSEAL_DB=$DB FACTSEAL_ADDR=$ADDR FACTSEAL_AUTH_MODE=header ./target/release/factseal-server >/tmp/fsrvb.log 2>&1 &
SRV=$!
sleep 1
: > /tmp/factseal_times.txt
for _ in $(seq 1 "$N"); do
  curl -sS -o /dev/null -w '%{time_total}\n' -X POST "http://$ADDR/decide" -H 'content-type: application/json' \
    -H 'x-tenant: default' -H 'x-user: alice' \
    -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' >> /tmp/factseal_times.txt 2>/dev/null
done
kill "$SRV" 2>/dev/null
sort -n /tmp/factseal_times.txt > /tmp/factseal_times.sorted
awk -v want="$N" '
  { a[NR]=$1 }
  END {
    n=NR
    if (n==0) { print "no samples"; exit 1 }
    i50=int(n*0.5)-1; if (i50<0) i50=n-1
    i99=int(n*0.99)-1; if (i99<0) i99=n-1; if (i99>n-1) i99=n-1
    printf "decide 端到端: n=%d p50=%.2fms p99=%.2fms max=%.2fms\n", n, a[i50+1]*1000, a[i99+1]*1000, a[n]*1000
  }' /tmp/factseal_times.sorted
awk_rc=$?
rm -f "$DB" /tmp/factseal_times.txt /tmp/factseal_times.sorted
exit $awk_rc
rm -f "$DB"; rm -f /tmp/factseal_times.txt
