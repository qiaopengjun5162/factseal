#!/usr/bin/env bash
# wasm integrity（P4-完整性.1）：计算 sha256 → web/integrity.json；--check 比对当前 wasm 与已记录摘要，不一致 fail-closed。
set -u
cd "$(dirname "$0")/.." || exit 2
WASM="web/pkg/factseal_web_wasm_bg.wasm"
[ -f "$WASM" ] || { echo "[integrity] 缺 $WASM（先构建 wasm）"; exit 1; }
if command -v sha256sum >/dev/null 2>&1; then H="$(sha256sum "$WASM" | awk '{print $1}')"; else H="$(shasum -a 256 "$WASM" | awk '{print $1}')"; fi
[ -n "$H" ] || { echo "[integrity] sha256 失败"; exit 1; }
if [ "${1:-}" = "--check" ]; then
  CUR="$(python3 -c "import json;print(json.load(open('web/integrity.json')).get('sha256',''))" 2>/dev/null)"
  if [ "$CUR" = "$H" ]; then echo "[integrity][ok] wasm sha256 与 integrity.json 一致"; exit 0; fi
  echo "[integrity][FAIL] wasm sha256 与 integrity.json 不一致（期望 $CUR，实际 $H）— 重新生成并复核"; exit 1
fi
printf '{\n  "path": "%s",\n  "sha256": "%s",\n  "note": "构建层 SRI/CSP 锚点；前端不重算业务逻辑（纯壳）"\n}\n' "$WASM" "$H" > web/integrity.json
echo "[integrity] $WASM sha256=$H -> web/integrity.json"
