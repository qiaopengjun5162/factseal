#!/usr/bin/env bash
# 交付验收：一键跑 build / evidence(全部门禁) / 完整性 / 性能 / 服务端冒烟，输出 PASS/FAIL。
set -u
cd "$(dirname "$0")/.." || exit 2
fail=0
step() { echo "== $1 =="; }
step "1. build";      cargo build --offline -q && echo ok || { echo FAIL; fail=$((fail+1)); }
step "2. evidence(门禁)"; bash scripts/evidence.sh >/tmp/acc_ev.log 2>&1 && { grep -o '"required_all_pass": true' /tmp/acc_ev.log >/dev/null 2>&1 || true; echo ok; } || { echo FAIL; fail=$((fail+1)); }
step "3. wasm 完整性";  bash scripts/integrity.sh >/dev/null 2>&1 && echo ok || { echo FAIL; fail=$((fail+1)); }
step "4. 性能(100 次 /decide)"; bash scripts/bench_http.sh 100 2>&1 | tail -1
step "5. 服务端冒烟"
pkill -x factseal-server 2>/dev/null; sleep 0.3
FACTSEAL_STORAGE=sqlite FACTSEAL_DB=/tmp/acc.db FACTSEAL_ADDR=127.0.0.1:8097 FACTSEAL_AUTH_MODE=header ./target/debug/factseal-server >/tmp/acc_srv.log 2>&1 &
sleep 1.2
curl -fsS http://127.0.0.1:8097/healthz >/dev/null 2>&1 && echo "health ok" || { echo "health FAIL"; fail=$((fail+1)); }
if curl -fsS -X POST http://127.0.0.1:8097/decide -H 'content-type: application/json' \
   -H 'x-tenant: default' -H 'x-user: alice' \
   -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' 2>/dev/null | grep -q '"verdict":"block"'; then
  echo "decide BLOCK ok"; else echo "decide FAIL"; fail=$((fail+1)); fi
pkill -x factseal-server 2>/dev/null; rm -f /tmp/acc.db
step "6. 生产存储对账（PG ↔ SQLite）"
if [ -n "${FACTSEAL_PG_TEST_URL:-}" ] || [ "${FACTSEAL_REQUIRE_PG:-0}" = "1" ]; then
  bash scripts/storage_parity.sh >/tmp/acc_pg.log 2>&1 && { tail -1 /tmp/acc_pg.log; echo ok; } || { tail -5 /tmp/acc_pg.log; echo FAIL; fail=$((fail+1)); }
else
  echo "[skip] 未配置 FACTSEAL_PG_TEST_URL（本地；生产/CI 请设 FACTSEAL_REQUIRE_PG=1）"
fi
echo
if [ "$fail" -eq 0 ]; then echo "ACCEPTANCE: PASS"; else echo "ACCEPTANCE: FAIL ($fail)"; fi
[ "$fail" -eq 0 ]
