#!/usr/bin/env bash
# 构建层 wasm integrity 注入（P4-完整性.1 可行部分）：计算 wasm sha256 → web/integrity.json。
# 说明：前端运行时用 crypto.subtle 比对会违反「纯壳」红线，故完整性锚定在构建/部署层（SRI/CSP + 本文件）。
set -u
cd "$(dirname "$0")/.." || exit 2
WASM="web/pkg/factseal_web_wasm_bg.wasm"
if [ ! -f "$WASM" ]; then
  echo "[integrity] 缺 $WASM（先构建 wasm）"
  exit 1
fi
if command -v sha256sum >/dev/null 2>&1; then
  H="$(sha256sum "$WASM" | awk '{print $1}')"
else
  H="$(shasum -a 256 "$WASM" | awk '{print $1}')"
fi
if [ -z "$H" ]; then
  echo "[integrity] sha256 计算失败"
  exit 1
fi
printf '{\n  "path": "%s",\n  "sha256": "%s",\n  "note": "构建层 SRI/CSP 锚点；前端不重算业务逻辑（纯壳）"\n}\n' "$WASM" "$H" >web/integrity.json
echo "[integrity] $WASM sha256=$H -> web/integrity.json"
