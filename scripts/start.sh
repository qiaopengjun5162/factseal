#!/usr/bin/env bash
# 启动 factseal-server（PID 文件管理，17.3 / E12）。env: FACTSEAL_ADDR/STORAGE/DB/PID_FILE
set -u
cd "$(dirname "$0")/.." || exit 2
ADDR="${FACTSEAL_ADDR:-127.0.0.1:8099}"
PID_FILE="${FACTSEAL_PID_FILE:-.factseal.pid}"
BIN="./target/debug/factseal-server"
export FACTSEAL_STORAGE="${FACTSEAL_STORAGE:-postgres}"
# 生产默认 PostgreSQL：二进制需含 pg feature；SQLite 也可用同一二进制（显式覆盖）。
if [ "${FACTSEAL_SKIP_BUILD:-0}" != "1" ]; then
  cargo build -q -p factseal-service --features pg --bin factseal-server || {
    echo "构建失败：cargo build -p factseal-service --features pg --bin factseal-server"
    exit 2
  }
fi
[ -x "$BIN" ] || { echo "未找到 $BIN"; exit 2; }
if [ -f "$PID_FILE" ] && kill -0 "$(cat "$PID_FILE" 2>/dev/null)" 2>/dev/null; then
  echo "已在运行 (PID $(cat "$PID_FILE"))"
  exit 0
fi
export FACTSEAL_AUTH_MODE="${FACTSEAL_AUTH_MODE:-header}"
if [ "$FACTSEAL_STORAGE" = "postgres" ]; then
  export DATABASE_URL="${DATABASE_URL:-postgres://postgres@127.0.0.1:5432/factseal}"
fi
FACTSEAL_ADDR="$ADDR" nohup "$BIN" >/tmp/factseal-server.log 2>&1 &
echo $! >"$PID_FILE"
sleep 1
if kill -0 "$(cat "$PID_FILE")" 2>/dev/null; then
  echo "已启动 (PID $(cat "$PID_FILE"), addr=$ADDR, storage=$FACTSEAL_STORAGE)；日志 /tmp/factseal-server.log"
else
  echo "启动失败（storage=$FACTSEAL_STORAGE），见 /tmp/factseal-server.log"
  if [ "$FACTSEAL_STORAGE" = "postgres" ]; then
    echo "提示：需本机 PostgreSQL 且库存在（createdb factseal）；本地无 PG 可显式 FACTSEAL_STORAGE=sqlite"
    echo "提示：若刚回滚到旧二进制，可能未含 pg feature；可先 cargo build -p factseal-service --features pg --bin factseal-server"
  fi
  rm -f "$PID_FILE"
  exit 1
fi
