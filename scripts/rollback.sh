#!/usr/bin/env bash
# 回滚（17.3）：从最近备份恢复二进制 → 停止 → 替换 → 启动。
set -u
cd "$(dirname "$0")/.." || exit 2
BIN="./target/debug/factseal-server"
BACKUP_DIR="${FACTSEAL_BACKUP_DIR:-.backups}"
LAST="$(ls -1t "$BACKUP_DIR"/factseal-server.* 2>/dev/null | head -1)"
if [ -z "$LAST" ]; then
  echo "[rollback] 无可用备份于 $BACKUP_DIR"
  exit 1
fi
bash scripts/stop.sh || true
if ! cp "$LAST" "$BIN"; then
  echo "[rollback][FAIL] 复制备份失败，保持停机（不启动）"; exit 1
fi
echo "[rollback] 已恢复 $LAST -> $BIN"
bash scripts/start.sh
echo "[rollback] 完成。"
