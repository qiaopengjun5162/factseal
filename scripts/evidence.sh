#!/usr/bin/env bash
# 跑必过门禁，产出 evidence.json（一份"这次提交被验证过"的证据 / 收据）。
# 借鉴 MoonPub 的 evidence.json：把"验证过什么"落成结构化证据，可复核。
# 注：证据收据签发（evidence_receipt）已切 Rust factseal-xtask；proof_check 仍 Python。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build -q -p factseal-xtask 2>/dev/null || true
XT=./target/debug/factseal-xtask
COMMIT="$(git rev-parse --short HEAD 2>/dev/null || echo none)"
TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
names=(); stats=(); fail=0

run() {
  local name="$1"; shift
  if "$@" >"/tmp/fev_${name}.log" 2>&1; then
    names+=("$name"); stats+=("pass")
  else
    names+=("$name"); stats+=("fail"); fail=$((fail+1))
    echo "[FAIL] $name -> /tmp/fev_${name}.log"
  fi
}

run tests      cargo nextest run --offline
run golden     cargo test -p factseal-cli --offline --test golden_decisions
run lean-parity cargo test -p factseal-core --offline --test rule_parity
run three-way-e2e node scripts/e2e_parity.js
run guard-e2e   bash scripts/guard_e2e.sh
run web-test    node --test web/web.test.mjs
run pure-shell  node web/pure_shell_check.mjs
run check-arch  bash scripts/check_arch.sh
run storage-parity bash scripts/storage_parity.sh
run proof-honesty python3 scripts/proof_check.py

ALLPASS=$([ "$fail" -eq 0 ] && echo true || echo false)
{
  printf '{\n  "commit": "%s",\n  "generated_at": "%s",\n  "required_all_pass": %s,\n  "gates": [\n' "$COMMIT" "$TS" "$ALLPASS"
  n=${#names[@]}
  for ((i=0;i<n;i++)); do
    c=","; [ $i -eq $((n-1)) ] && c=""
    printf '    {"name": "%s", "status": "%s"}%s\n' "${names[$i]}" "${stats[$i]}" "$c"
  done
  printf '  ]\n}\n'
} > evidence.json

echo "---- evidence.json ----"
cat evidence.json
echo "-----------------------"
[ -d web ] && cp evidence.json web/evidence.json && echo "已复制 -> web/evidence.json"
$XT evidence-receipt --write || { echo "证据收据签发失败（source_hash/单调性）"; exit 1; }
[ "$fail" -eq 0 ] || { echo "[evidence] $fail 项门禁失败"; exit 1; }
