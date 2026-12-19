#!/usr/bin/env bash
# 启动 factseal MCP（stdio）。供 AI 工具作为 command 调用。
set -u
cd "$(dirname "$0")/.." || exit 2
BIN=./target/release/factseal
[ -x "$BIN" ] || BIN=./target/debug/factseal
[ -x "$BIN" ] || { echo "未找到 factseal 二进制，请 cargo build --release -p factseal-cli"; exit 1; }
exec "$BIN" mcp
