#!/usr/bin/env bash
# PostgreSQL 百万级审计链规模测试（独立临时库；单事务批量追加 + 链校验）。
# 用法：bash scripts/bench_chain_pg.sh [n=1000000]
set -u
cd "$(dirname "$0")/.." || exit 2
for c in createdb dropdb; do
  command -v "$c" >/dev/null 2>&1 || { echo "[chain-pg][skip] 缺 $c"; exit 0; }
done

N="${1:-1000000}"
DBNAME="factseal_scale_$$_$RANDOM"
PGBASE="${FACTSEAL_PG_BASE_URL:-postgres://postgres@127.0.0.1:5432}"
DBURL="$PGBASE/$DBNAME"

cleanup() { dropdb -h 127.0.0.1 -U postgres "$DBNAME" 2>/dev/null || true; }
trap cleanup EXIT

createdb -h 127.0.0.1 -U postgres "$DBNAME" || { echo "[chain-pg][FAIL] createdb"; exit 1; }
echo "[chain-pg] PostgreSQL 临时库 $DBNAME，n=$N（批量 500/INSERT，单事务 + 租户锁）"
FACTSEAL_PG_SCALE_URL="$DBURL" FACTSEAL_CHAIN_SCALE="$N" \
  cargo test --release --features pg -q -p factseal-service --test chain_scale_pg -- --ignored --nocapture 2>&1 \
  | grep -E 'SCALE-PG|test result|FAILED|panicked|error'
rc=${PIPESTATUS[0]}
echo "[chain-pg] rc=$rc"
exit "$rc"
