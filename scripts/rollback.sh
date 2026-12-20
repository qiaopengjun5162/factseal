#!/usr/bin/env bash
# 回滚（17.3）：从最近备份恢复二进制 → 停止 → 替换 → 启动。
# 注意：默认只回滚二进制；数据恢复需人工确认（避免误清生产库），命令在输出中给出。
set -u
cd "$(dirname "$0")/.." || exit 2
BIN="./target/debug/factseal-server"
BACKUP_DIR="${FACTSEAL_BACKUP_DIR:-.backups}"
LAST="$(ls -1t "$BACKUP_DIR"/factseal-server.* 2>/dev/null | head -1)"
case "${FACTSEAL_STORAGE:-postgres}" in
  postgres) LASTDB="$(ls -1t "$BACKUP_DIR"/factseal.*.dump 2>/dev/null | head -1)" ;;
  sqlite)   LASTDB="$(ls -1t "$BACKUP_DIR"/factseal.*.db 2>/dev/null | head -1)" ;;
  *)        LASTDB="" ;;
esac
if [ -z "$LAST" ]; then
  echo "[rollback] 无可用备份于 $BACKUP_DIR"
  exit 1
fi
bash scripts/stop.sh || true
if ! cp "$LAST" "$BIN"; then
  echo "[rollback][FAIL] 复制备份失败，保持停机（不启动）"; exit 1
fi
echo "[rollback] 已恢复 $LAST -> $BIN"
if [ -n "$LASTDB" ]; then
  echo "[rollback] 最近数据备份：$LASTDB"
  echo "[rollback] 数据恢复需人工确认（默认不自动清库）："
  case "${FACTSEAL_STORAGE:-postgres}" in
    postgres) echo "  PostgreSQL: pg_restore --clean --if-exists -d \$DATABASE_URL $LASTDB" ;;
    sqlite)   echo "  SQLite    : 停服后 cp $LASTDB \$FACTSEAL_DB" ;;
  esac
fi
FACTSEAL_SKIP_BUILD=1 bash scripts/start.sh
echo "[rollback] 完成。"
