#!/usr/bin/env bash
# 架构门禁：核心 core/evidence 零外部依赖；web-wasm 仅允许 wasm-bindgen + 内部；
# 核心不得反向依赖服务层 factseal-service。
set -u
cd "$(dirname "$0")/.." || exit 2
fail=0
deps_of() { awk '/^\[dependencies\]/{f=1;next} /^\[/{f=0} f' "crates/$1/Cargo.toml" | sed 's/#.*//' | grep -v '^[[:space:]]*$'; }

for c in core evidence; do
  d="$(deps_of "$c")"
  if [ -n "$d" ]; then echo "[FAIL] 核心 $c 不应有依赖："; echo "$d"; fail=$((fail+1)); fi
done

ww="$(deps_of web-wasm)"
if [ -n "$ww" ]; then
  while IFS= read -r line; do
    [ -z "$line" ] && continue
    case "$line" in
      wasm-bindgen*) : ;;
      "factseal-core ="*|"factseal-evidence ="*) : ;;
      factseal-core\ *|factseal-evidence\ *) : ;;
      *) echo "[FAIL] web-wasm 出现未允许依赖: $line"; fail=$((fail+1)) ;;
    esac
  done <<< "$ww"
fi

if deps_of core | grep -q factseal-service || deps_of evidence | grep -q factseal-service; then
  echo "[FAIL] 核心依赖了服务层 factseal-service"; fail=$((fail+1))
fi

if [ "$fail" -eq 0 ]; then echo "[ok] check-arch: 核心零依赖 / web-wasm 仅 wasm-bindgen+内部 / 核心不依赖服务层"; fi
[ "$fail" -eq 0 ]
