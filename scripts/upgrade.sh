#!/usr/bin/env bash
# 升级（17.3）：备份当前二进制 → 停止 → 重新构建 → 启动。失败则不重启（保持停机，fail-safe）。
set -u
cd "$(dirname "$0")/.." || exit 2
BIN="./target/debug/factseal-server"
BACKUP_DIR="${FACTSEAL_BACKUP_DIR:-.backups}"
mkdir -p "$BACKUP_DIR"
TS="$(date +%Y%m%d%H%M%S)"
if [ -f "$BIN" ]; then
  if ! cp "$BIN" "$BACKUP_DIR/factseal-server.$TS"; then
    echo "[upgrade][FAIL] 备份失败，中止（保持现状，避免丢失旧二进制）"; exit 1
  fi
  echo "[upgrade] 已备份当前二进制 -> $BACKUP_DIR/factseal-server.$TS"
fi
bash scripts/stop.sh || true
echo "[upgrade] 重新构建 factseal-server ..."
if ! cargo build -p factseal-service --bin factseal-server; then
  echo "[upgrade] 构建失败；保持停机（不重启），可执行 scripts/rollback.sh 回退"
  exit 1
fi
bash scripts/start.sh
echo "[upgrade] 完成。如需回退：scripts/rollback.sh"
