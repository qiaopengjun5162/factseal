#!/usr/bin/env bash
# 改状态运维操作前的 preflight 安全闸（17.5 / R-PCLI-2）。四类操作：migrate|upgrade|release|rollback。
# 六闸，任一失败或「无法判定」→ 中止（fail-closed，绝不默认放行）。
# 注：已移植的 manifest/provenance/proof_receipt 校验走 Rust factseal-xtask。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build -q -p factseal-xtask 2>/dev/null || true
XT=./target/debug/factseal-xtask

if [ "${1:-}" = "--selftest" ]; then
  TMP="$(mktemp)"
  printf '{"env":"x' >"$TMP"   # 坏 JSON
  if DEPLOY_MANIFEST="$TMP" bash scripts/preflight.sh release >/tmp/pf_self.log 2>&1; then
    echo "[selftest][FAIL] 坏 manifest 未使 preflight 变红"
    rm -f "$TMP"
    exit 1
  fi
  rm -f "$TMP"
  echo "[selftest][ok] 坏 manifest → preflight 红（fail-closed 生效）"
  exit 0
fi

OP="${1:-}"
case "$OP" in
  migrate | upgrade | release | rollback) ;;
  *) echo "用法: preflight.sh <migrate|upgrade|release|rollback>"; exit 2 ;;
esac

fail=0
say() { echo "== $* =="; }

say "1/6 manifest 结构"
$XT deploy-manifest --check || fail=1

say "2/6 reviewed-commit 部署准入（manifest.commit==HEAD）"
$XT deploy-manifest --reviewed || fail=1

say "3/6 构建来源 provenance（产物↔provenance↔receipt）"
$XT provenance verify || fail=1

say "4/6 证明收据新鲜度"
$XT proof-receipt verify || fail=1

say "5/6 备份目录可写"
B="${FACTSEAL_BACKUP_DIR:-.backups}"
if mkdir -p "$B" && [ -w "$B" ]; then :; else echo "备份目录不可写：$B"; fail=1; fi

say "6/6 操作脚本/能力存在（$OP）"
case "$OP" in
  release) [ -f scripts/release.sh ] || { echo "缺 scripts/release.sh"; fail=1; } ;;
  upgrade) [ -f scripts/upgrade.sh ] || { echo "缺 scripts/upgrade.sh"; fail=1; } ;;
  rollback) [ -f scripts/rollback.sh ] || { echo "缺 scripts/rollback.sh"; fail=1; } ;;
  migrate) [ -f crates/service/src/storage/legacy.rs ] || { echo "缺迁移器 storage/legacy.rs"; fail=1; } ;;
esac

say "汇总：fail=$fail（期望 0；任何失败/无法判定即中止）"
[ "$fail" -eq 0 ]
