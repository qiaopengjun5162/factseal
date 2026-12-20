#!/usr/bin/env bash
# PG 集成测试 + 服务端 PG 端到端（需本机 PostgreSQL，默认 127.0.0.1:5432）。
# 用法：bash scripts/pg_it.sh
#   或：FACTSEAL_PG_TEST_URL=postgres://user@127.0.0.1:5432/factseal_test bash scripts/pg_it.sh
set -u
cd "$(dirname "$0")/.." || exit 2
URL="${FACTSEAL_PG_TEST_URL:-postgres://postgres@127.0.0.1:5432/factseal_test}"
fail=0

echo "== [1/2] pg_it 集成测试（迁移幂等/并发append/PG-SQLite封签一致/workflow幂等隔离）=="
FACTSEAL_PG_TEST_URL="$URL" cargo test -p factseal-service --features pg --test pg_it 2>&1 | tail -6
[ "${PIPESTATUS[0]}" -eq 0 ] || fail=1

echo "== [2/2] 服务端 PG 端到端 =="
cargo build -q --release --features pg -p factseal-service --bin factseal-server 2>/dev/null || true
FACTSEAL_STORAGE=postgres DATABASE_URL="$URL" FACTSEAL_ADDR=127.0.0.1:8096 FACTSEAL_AUTH_MODE=header \
  ./target/release/factseal-server >/tmp/pg_it_srv.log 2>&1 &
SRV=$!; sleep 2.5
curl -fsS http://127.0.0.1:8096/readyz 2>/dev/null | rg -q '"backend":"postgres"' && echo "readyz backend=postgres ok" || { echo "readyz FAIL"; fail=1; }
curl -fsS -X POST http://127.0.0.1:8096/decide -H 'content-type: application/json' \
  -H 'x-tenant: default' -H 'x-user: alice' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' 2>/dev/null | rg -q '"verdict":"block"' \
  && echo "decide block ok" || { echo "decide FAIL"; fail=1; }
curl -fsS "http://127.0.0.1:8096/audit?tenant=default" -H 'x-tenant: default' -H 'x-user: alice' 2>/dev/null | rg -q '"entries"' \
  && echo "audit entries ok" || { echo "audit FAIL"; fail=1; }
kill "$SRV" 2>/dev/null

[ "$fail" -eq 0 ] && echo "PG_IT: PASS" || echo "PG_IT: FAIL ($fail)"
exit "$fail"
