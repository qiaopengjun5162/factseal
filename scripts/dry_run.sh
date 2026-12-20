#!/usr/bin/env bash
# DRY 预演 + 彩排报告（17.6 / R-PCLI-3）。不改变生产状态：只跑 preflight + 打印计划 + 记录
# “生产指纹未变”；报告写 out/dry-run-report.txt。fail-closed：preflight 不过即报告红、退出非零。
set -u
cd "$(dirname "$0")/.." || exit 2
OP="${1:-release}"
OUT="out/dry-run-report.txt"
mkdir -p out

fingerprint() {
  git ls-files -s 2>/dev/null | awk '{print $2}' | sort | sha256sum 2>/dev/null \
    || git ls-files -s 2>/dev/null | awk '{print $2}' | sort | shasum -a 256
}
BEFORE="$(fingerprint)"
pf_out="/tmp/dry_pf.log"
bash scripts/preflight.sh "$OP" >"$pf_out" 2>&1
pf_code=$?
AFTER="$(fingerprint)"

{
  echo "=== factseal DRY 预演彩排报告 ($(date -u +%Y-%m-%dT%H:%M:%SZ)) ==="
  echo "op=$OP  mode=DRY  performed=none（未启动/未写入任何服务或存储）"
  echo
  echo "--- preflight 结果（exit=$pf_code）---"
  cat "$pf_out"
  echo
  echo "--- 计划步骤（DRY 不执行）---"
  case "$OP" in
    release) echo "1) scripts/release.sh（构建产物+sha256+bind provenance）" ;;
    upgrade) echo "1) scripts/upgrade.sh（备份→stop→build→start）" ;;
    rollback) echo "1) scripts/rollback.sh（恢复备份→stop→替换→start）" ;;
    migrate) echo "1) 运行迁移器 import_legacy/import_text_log → verify 复校" ;;
  esac
  echo
  echo "--- 生产零变更指纹 ---"
  echo "before=$BEFORE"
  echo "after =$AFTER"
  if [ "$BEFORE" = "$AFTER" ]; then echo "prod_fingerprint: UNCHANGED（DRY 未改生产）"; else echo "prod_fingerprint: CHANGED（异常！）"; fi
  echo
  if [ "$pf_code" -eq 0 ]; then echo "RESULT: PASS"; else echo "RESULT: FAIL（preflight 未过，禁部署）"; fi
} | tee "$OUT"

[ "$pf_code" -eq 0 ]
