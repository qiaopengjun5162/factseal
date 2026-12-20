#!/usr/bin/env bash
# P5: /decide 端到端时延基准（P50/P99）。本地起服务 -> 打点 -> 统计。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build -q --offline -p factseal-service --bin factseal-server 2>/dev/null || true
DB=/tmp/factseal_bench.db; ADDR=127.0.0.1:8098; N=${1:-200}
pkill -f factseal-server 2>/dev/null; sleep 0.3
FACTSEAL_STORAGE=sqlite FACTSEAL_DB=$DB FACTSEAL_ADDR=$ADDR FACTSEAL_AUTH_MODE=header ./target/debug/factseal-server >/tmp/fsrvb.log 2>&1 &
SRV=$!
sleep 1
: > /tmp/factseal_times.txt
for _ in $(seq 1 "$N"); do
  curl -sS -o /dev/null -w '%{time_total}\n' -X POST "http://$ADDR/decide" -H 'content-type: application/json' \
    -H 'x-tenant: default' -H 'x-user: alice' \
    -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' >> /tmp/factseal_times.txt 2>/dev/null
done
kill "$SRV" 2>/dev/null
python3 - /tmp/factseal_times.txt "$N" <<'PY'
import sys
xs=[float(l) for l in open(sys.argv[1]) if l.strip()]
xs.sort(); n=len(xs)
if n==0: print("no samples"); raise SystemExit(1)
p50=xs[int(n*0.5)-1]; p99=xs[min(n-1,int(n*0.99)-1)]
print(f"decide 端到端: n={n} p50={p50*1000:.2f}ms p99={p99*1000:.2f}ms max={xs[-1]*1000:.2f}ms")
PY
rm -f "$DB"; rm -f /tmp/factseal_times.txt
