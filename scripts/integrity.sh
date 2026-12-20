#!/usr/bin/env bash
# 生成 web/integrity.json（WASM 产物的 sha256），供部署层做 SRI/CSP 或启动前校验。
# 前端保持纯壳：完整性由构建产出 + 部署层执行，不在浏览器 JS 里重算业务逻辑。
set -u
cd "$(dirname "$0")/.." || exit 2
WASM="web/pkg/factseal_web_wasm_bg.wasm"
[ -f "$WASM" ] || { echo "缺 $WASM（先 wasm-pack build）"; exit 1; }
if command -v sha256sum >/dev/null 2>&1; then H="$(sha256sum "$WASM" | awk '{print $1}')"; else H="$(shasum -a 256 "$WASM" | awk '{print $1}')"; fi
[ -n "$H" ] || { echo "sha256 失败"; exit 1; }
printf '{\n  "path": "%s",\n  "sha256": "%s",\n  "note": "构建层 SRI/CSP 锚点；前端不重算业务逻辑（纯壳）"\n}\n' "$WASM" "$H" > web/integrity.json
echo "integrity: $H"
