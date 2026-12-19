#!/usr/bin/env bash
# 初始化部署环境（17.3）：准备数据目录并打印配置摘要。幂等、可重复执行。
set -u
cd "$(dirname "$0")/.." || exit 2
DB="${FACTSEAL_DB:-factseal.db}"
DIR="$(dirname "$DB")"
mkdir -p "$DIR" 2>/dev/null || true
echo "[init] 数据目录就绪：$DIR"
echo "[init] 当前配置：STORAGE=${FACTSEAL_STORAGE:-postgres} DB=$DB ADDR=${FACTSEAL_ADDR:-127.0.0.1:8099}"
echo "[init] 生产 PostgreSQL：export FACTSEAL_STORAGE=postgres DATABASE_URL=postgres://user:pass@host:5432/db"
echo "[init] 本地 SQLite   ：export FACTSEAL_STORAGE=sqlite FACTSEAL_DB=$DB"
echo "[init] 完成。用 scripts/start.sh 启动（生产请先 cargo build --release 或构建 --features pg）。"
