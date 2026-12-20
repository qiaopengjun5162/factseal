#!/usr/bin/env bash
# 升级（17.3）：备份数据库 → 备份当前二进制 → 停止 → 重建（含 pg）→ 启动。失败保持停机（fail-safe）。
# 用法：bash scripts/upgrade.sh [--backup-only]
#   --backup-only  只做数据备份（演练/发布前），不构建、不重启。
set -u
cd "$(dirname "$0")/.." || exit 2
BIN="./target/debug/factseal-server"
BACKUP_DIR="${FACTSEAL_BACKUP_DIR:-.backups}"
TS="$(date +%Y%m%d%H%M%S)"
STORAGE="${FACTSEAL_STORAGE:-postgres}"
DATABASE_URL="${DATABASE_URL:-postgres://postgres@127.0.0.1:5432/factseal}"
SQLITE_DB="${FACTSEAL_DB:-factseal.db}"
mkdir -p "$BACKUP_DIR"

backup_db() {
  case "$STORAGE" in
    postgres)
      command -v pg_dump >/dev/null 2>&1 || {
        echo "[upgrade][FAIL] 缺 pg_dump，无法备份 PostgreSQL；中止（不升级）"
        return 1
      }
      if pg_dump "$DATABASE_URL" -Fc -f "$BACKUP_DIR/factseal.$TS.dump"; then
        echo "[upgrade] 已备份 PostgreSQL -> $BACKUP_DIR/factseal.$TS.dump"
      else
        echo "[upgrade][FAIL] pg_dump 失败（库不可连/权限不足）；中止（不升级）"
        return 1
      fi
      ;;
    sqlite)
      if [ -f "$SQLITE_DB" ]; then
        cp "$SQLITE_DB" "$BACKUP_DIR/factseal.$TS.db" || {
          echo "[upgrade][FAIL] 复制 SQLite 库失败；中止（不升级）"
          return 1
        }
        echo "[upgrade] 已备份 SQLite -> $BACKUP_DIR/factseal.$TS.db"
      else
        echo "[upgrade] SQLite 库不存在（$SQLITE_DB），跳过数据备份（首次启动）"
      fi
      ;;
    auto)
      echo "[upgrade][FAIL] storage=auto 无法确定后端，拒绝自动备份；请显式设 FACTSEAL_STORAGE=postgres|sqlite"
      return 1
      ;;
    *)
      echo "[upgrade][FAIL] 未知 FACTSEAL_STORAGE=$STORAGE"
      return 1
      ;;
  esac
}

backup_db || exit 1
if [ "${1:-}" = "--backup-only" ]; then
  echo "[upgrade] --backup-only 完成（未构建、未重启）"
  exit 0
fi

if [ -f "$BIN" ]; then
  if ! cp "$BIN" "$BACKUP_DIR/factseal-server.$TS"; then
    echo "[upgrade][FAIL] 备份失败，中止（保持现状，避免丢失旧二进制）"
    exit 1
  fi
  echo "[upgrade] 已备份当前二进制 -> $BACKUP_DIR/factseal-server.$TS"
fi
bash scripts/stop.sh || true
echo "[upgrade] 重新构建 factseal-server（--features pg）..."
if ! cargo build -p factseal-service --features pg --bin factseal-server; then
  echo "[upgrade][FAIL] 构建失败；保持停机（不重启），可执行 scripts/rollback.sh 回退"
  exit 1
fi
FACTSEAL_SKIP_BUILD=1 bash scripts/start.sh
echo "[upgrade] 完成。数据备份：$BACKUP_DIR/factseal.$TS.{dump|db}；回退：scripts/rollback.sh"
