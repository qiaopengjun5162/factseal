#!/usr/bin/env bash
# 发布产物 + sha256 + release-smoke（19.6）。默认 debug（快）；`bash scripts/release.sh release` 用 release。
set -u
cd "$(dirname "$0")/.." || exit 2
PROFILE="${1:-debug}"
DIST="dist"
mkdir -p "$DIST"
if [ "$PROFILE" = "release" ]; then
  cargo build --release -p factseal-cli || exit 1
else
  cargo build -p factseal-cli || exit 1
fi
BIN="target/$PROFILE/factseal"
if [ ! -x "$BIN" ]; then
  echo "[release] 缺少二进制 $BIN"
  exit 1
fi
cp "$BIN" "$DIST/factseal"

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1"
  else
    shasum -a 256 "$1"
  fi
}
H="$(hash_file "$DIST/factseal" | awk '{print $1}')"
if [ -z "$H" ]; then
  echo "[release] sha256 计算失败"
  exit 1
fi
printf '%s  factseal\n' "$H" >"$DIST/SHA256SUMS"
echo "[release] 产物: $DIST/factseal"
echo "[release] SHA256SUMS:"; cat "$DIST/SHA256SUMS"

# release-smoke：产物必须可执行且能跑（demo 走纯函数判定，不依赖网络/DB）
echo "[release-smoke] 运行 dist/factseal demo ..."
if "$DIST/factseal" demo >/tmp/release_smoke.log 2>&1; then
  echo "[release-smoke] OK"
else
  echo "[release-smoke] FAIL（详见 /tmp/release_smoke.log）"
  exit 1
fi
