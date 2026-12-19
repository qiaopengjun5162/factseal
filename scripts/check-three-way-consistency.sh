#!/usr/bin/env bash
# 三端一致校验：同一组操作请求，CLI(native) 与 WASM(浏览器同构) 判定必须一致。
# MCP 端与 CLI 复用同一 core::decide 内核（native），故以 CLI 代表 native 结论。
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; cd "$ROOT"
echo "[1/3] 构建 CLI 与 WASM ..."
cargo build -q -p factseal-cli
cargo build -q -p factseal-web-wasm --target wasm32-unknown-unknown --release
WASM=target/wasm32-unknown-unknown/release/factseal_web_wasm.wasm
VEC="$(mktemp)"
cat > "$VEC" <<'EOF'
refund 5000 0
refund 50000 0
refund 10000 0
refund 10001 0
export 0 1
export 0 0
other 0 0
db_delete 0 0
EOF
fail=0; total=0
while read -r op yuan pii; do
  [ -z "$op" ] && continue
  total=$((total+1))
  wasm_code=$(OP="$op" YUAN="$yuan" PII="$pii" WASM="$WASM" node -e '
    const fs=require("fs");
    const m={refund:0,export:1,db_delete:2,device_cmd:3,other:4};
    const op=process.env.OP, yuan=Number(process.env.YUAN), pii=Number(process.env.PII);
    WebAssembly.instantiate(fs.readFileSync(process.env.WASM)).then(({instance})=>{
      process.stdout.write(String(instance.exports.gate_decide_code(m[op], BigInt(yuan*100), pii)));
    });')
  case "$wasm_code" in 0) wasm_v=ALLOW;;1) wasm_v=BLOCK;;2) wasm_v=REVIEW;;*) wasm_v="ERR($wasm_code)";; esac
  args=(decide "$op" "$yuan"); [ "$pii" = "1" ] && args+=(--pii)
  cli_out=$(cargo run -q -p factseal-cli -- "${args[@]}" 2>/dev/null || true)
  case "$cli_out" in *"决策 ALLOW"*) cli_v=ALLOW;;*"决策 BLOCK"*) cli_v=BLOCK;;*"决策 REVIEW"*) cli_v=REVIEW;;*) cli_v="ERR";; esac
  if [ "$wasm_v" = "$cli_v" ]; then
    printf "  OK   %-10s %6s yuan pii=%s  -> %s\n" "$op" "$yuan" "$pii" "$cli_v"
  else
    printf "  FAIL %-10s %6s yuan pii=%s  CLI=%s WASM=%s\n" "$op" "$yuan" "$pii" "$cli_v" "$wasm_v"; fail=1
  fi
done < "$VEC"
rm -f "$VEC"
echo "[3/3] 结果：$total 条向量"
if [ "$fail" -eq 0 ]; then echo "三端一致(CLI vs WASM): PASS"; else echo "三端一致: FAIL"; exit 1; fi
