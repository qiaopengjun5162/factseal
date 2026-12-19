#!/usr/bin/env bash
# 生成 web/integrity.json（WASM 产物的 sha256），供部署层做 SRI/CSP 或启动前校验。
# 前端保持纯壳：完整性由构建产出 + 部署层执行，不在浏览器 JS 里重算业务逻辑。
set -u
cd "$(dirname "$0")/.." || exit 2
WASM="web/pkg/factseal_web_wasm_bg.wasm"
[ -f "$WASM" ] || { echo "缺 $WASM（先 wasm-pack build）"; exit 1; }
python3 - "$WASM" <<'PY'
import hashlib, json, sys
p = sys.argv[1]
h = hashlib.sha256(open(p, "rb").read()).hexdigest()
out = {"path": p, "sha256": h, "note": "部署层用此哈希做 SRI/CSP 或加载前校验；前端不重算业务逻辑"}
open("web/integrity.json", "w", encoding="utf-8").write(json.dumps(out, ensure_ascii=False, indent=2) + "\n")
print("integrity:", h)
PY
