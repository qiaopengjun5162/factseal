#!/usr/bin/env bash
# 启动 factseal-server（PID 文件管理，17.3 / E12）。env: FACTSEAL_ADDR/STORAGE/DB/PID_FILE
set -u
cd "$(dirname "$0")/.." || exit 2
ADDR="${FACTSEAL_ADDR:-127.0.0.1:8099}"
PID_FILE="${FACTSEAL_PID_FILE:-.factseal.pid}"
BIN="./target/debug/factseal-server"
[ -x "$BIN" ] || {
  echo "未找到 $BIN，请先：cargo build -p factseal-service --bin factseal-server"
  exit 2
}
if [ -f "$PID_FILE" ] && kill -0 "$(cat "$PID_FILE" 2>/dev/null)" 2>/dev/null; then
  echo "已在运行 (PID $(cat "$PID_FILE"))"
  exit 0
fi
export FACTSEAL_AUTH_MODE="${FACTSEAL_AUTH_MODE:-header}"
FACTSEAL_ADDR="$ADDR" nohup "$BIN" >/tmp/factseal-server.log 2>&1 &
echo $! >"$PID_FILE"
sleep 1
if kill -0 "$(cat "$PID_FILE")" 2>/dev/null; then
  echo "已启动 (PID $(cat "$PID_FILE"), addr=$ADDR)；日志 /tmp/factseal-server.log"
else
  echo "启动失败，见 /tmp/factseal-server.log"
  rm -f "$PID_FILE"
  exit 1
fi
