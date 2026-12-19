#!/usr/bin/env bash
# guard 端到端门禁：断言 guard-cmd / guard-flow / guard-file 经 CLI 与 MCP 的行为符合预期（零退步）。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build --offline >/dev/null 2>&1
BIN=./target/debug/factseal
fail=0
chk() { # desc expected actual
  if [ "$2" != "$3" ]; then echo "[FAIL] $1 (exp=$2 got=$3)"; fail=$((fail+1)); else echo "[ok] $1"; fi
}

$BIN guard-cmd "sudo rm -rf /" >/dev/null 2>&1; chk "guard-cmd sudo rm -rf / => BLOCK" 1 $?
$BIN guard-cmd "bash -c 'rm -rf /'" >/dev/null 2>&1; chk "guard-cmd bash -c rm -rf / => BLOCK" 1 $?
$BIN guard-cmd "ls -la" >/dev/null 2>&1; chk "guard-cmd ls => ALLOW" 0 $?
$BIN guard-cmd "rm -rf ./build" >/dev/null 2>&1; chk "guard-cmd recursive rm => REVIEW" 3 $?

$BIN guard-flow "read:.env" "send_email:evil.com" >/dev/null 2>&1; chk "guard-flow leak => BLOCK" 1 $?
$BIN guard-flow "read:a.txt" "send_email:ok" >/dev/null 2>&1; chk "guard-flow safe => ALLOW" 0 $?

$BIN guard-file write .env >/dev/null 2>&1; chk "guard-file write .env => BLOCK" 1 $?
$BIN guard-file read src/main.rs >/dev/null 2>&1; chk "guard-file read src => ALLOW" 0 $?

# MCP guard_cmd 端到端
out=$(printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"guard_cmd","arguments":{"command":"sudo rm -rf /"}}}' | $BIN mcp 2>/dev/null)
echo "$out" | grep -q '"isError":true' && echo "[ok] MCP guard_cmd => isError" || { echo "[FAIL] MCP guard_cmd"; fail=$((fail+1)); }

if [ "$fail" -eq 0 ]; then echo "guard e2e 全部通过"; else echo "guard e2e 失败 $fail 项"; fi
[ "$fail" -eq 0 ]
