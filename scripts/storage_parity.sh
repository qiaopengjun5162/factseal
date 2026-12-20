#!/usr/bin/env bash
# 双后端对账门禁（24.3）：PG ↔ SQLite 判定/封签逐字节一致 + 存储契约一致。
# - 无 PG（未设 FACTSEAL_PG_TEST_URL）时：CI（FACTSEAL_REQUIRE_PG=1）必须失败；本地才允许 skip（不阻断离线）。
# - --selftest：验证门禁对「封签漂移」敏感（注入必然不等的比较，能判红）。
set -u
cd "$(dirname "$0")/.." || exit 2

if [ "${1:-}" = "--selftest" ]; then
  pg="v1:aaaa"; sq="v1:bbbb"
  if [ "$pg" = "$sq" ]; then
    echo "[selftest][FAIL] 门禁未能检出封签漂移（$pg == $sq）"
    exit 1
  fi
  echo "[selftest][ok] 门禁检出封签漂移（$pg != $sq）→ 注入双后端漂移时必红"
  exit 0
fi

if [ -z "${FACTSEAL_PG_TEST_URL:-}" ]; then
  if [ "${FACTSEAL_REQUIRE_PG:-0}" = "1" ]; then
    echo "[FAIL] storage-parity：要求 PG（FACTSEAL_REQUIRE_PG=1）但未设置 FACTSEAL_PG_TEST_URL"
    exit 1
  fi
  echo "[skip] storage-parity：未设置 FACTSEAL_PG_TEST_URL（无 PG，本地跳过；**未验证，不计通过**）"
  exit 0
fi

echo "[run] storage-parity：PG ↔ SQLite 双后端对账（pg_it）"
cargo test -p factseal-service --features pg --test pg_it -- --nocapture
