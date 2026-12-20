#!/usr/bin/env bash
# 停止 factseal-server（SIGTERM 优雅关闭 → 超时 SIGKILL → 端口兜底强杀，17.3 / E12）。
set -u
cd "$(dirname "$0")/.." || exit 2
ADDR="${FACTSEAL_ADDR:-127.0.0.1:8099}"
PORT="${ADDR##*:}"
PID_FILE="${FACTSEAL_PID_FILE:-.factseal.pid}"
stopped=0
if [ -f "$PID_FILE" ]; then
  PID="$(cat "$PID_FILE" 2>/dev/null)"
  case "$PID" in ''|*[!0-9]*) PID="" ;; esac   # 仅接受纯数字，拒绝 -1/非数字，防误杀
  if [ -n "$PID" ] && [ "$PID" -gt 1 ] 2>/dev/null && kill -0 "$PID" 2>/dev/null; then
    kill "$PID" 2>/dev/null
    stopped=1
    for _ in $(seq 1 20); do
      kill -0 "$PID" 2>/dev/null || break
      sleep 0.25
    done
    if kill -0 "$PID" 2>/dev/null; then
      kill -9 "$PID" 2>/dev/null
      echo "优雅关闭超时，已强制结束 (PID $PID)"
    fi
  fi
  rm -f "$PID_FILE"
fi
# 端口占用兜底强杀（PID 文件缺失/失效时）
if command -v lsof >/dev/null 2>&1; then
  for P in $(lsof -ti tcp:"$PORT" 2>/dev/null); do
    kill "$P" 2>/dev/null && stopped=1
  done
fi
if [ "$stopped" -eq 1 ]; then echo "已停止 (port $PORT)"; else echo "无运行中的 factseal-server (port $PORT)"; fi
