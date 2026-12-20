#!/usr/bin/env bash
# UX 半自动验收：复用现有 demo/xtask/静态检查，不判定、不计算封签、不上传数据。
set -u
cd "$(dirname "$0")/.." || exit 2

failed=0
pass() { printf '[PASS] %s\n' "$1"; }
fail() { printf '[FAIL] %s\n' "$1"; failed=$((failed + 1)); }

demo_output="$(just demo 2>&1)"
if [ "$?" -eq 0 ] && printf '%s\n' "$demo_output" | rg -q 'BLOCK' && printf '%s\n' "$demo_output" | rg -q 'ALLOW'; then
  pass 'demo 同时产生 BLOCK 与 ALLOW'
else
  fail 'demo 未产生 BLOCK 与 ALLOW'
fi

issue_count="$(find .github/ISSUE_TEMPLATE -maxdepth 1 -name '*.yml' -type f 2>/dev/null | wc -l | tr -d ' ')"
if [ "${issue_count:-0}" -ge 3 ]; then
  pass "Issue 模板数量 >= 3（${issue_count}）"
else
  fail "Issue 模板数量不足（${issue_count:-0}）"
fi

if cargo run -q -p factseal-xtask -- experience-index --check >/dev/null 2>&1; then
  pass '经验索引未陈旧'
else
  fail '经验索引陈旧或校验失败'
fi

entry_hits="$(rg -n --glob '!ux_accept.sh' -e 'directory www' -e 'www/index\.html' README* docs Justfile scripts 2>/dev/null || true)"
if [ -z "$entry_hits" ]; then
  pass 'README/docs/Justfile/scripts 无 www 主入口引用'
elif printf '%s\n' "$entry_hits" | rg -qv -i 'legacy'; then
  fail '仍存在非 legacy 的 www 主入口引用'
else
  pass '剩余 www 引用均明确标记为 legacy'
fi

if rg -q '不采集|完全不采集' docs/PRIVACY.md; then
  pass '隐私策略包含不采集清单'
else
  fail '隐私策略缺少不采集清单'
fi

web="$(<web/index.html)"
if printf '%s' "$web" | rg -q 'no credentials/PII/request body included' \
  && ! printf '%s' "$web" | rg -q 'sendBeacon|analytics|fetch\("https://'; then
  pass '诊断信息脱敏且无外发/埋点入口'
else
  fail '诊断信息脱敏或零遥测静态检查失败'
fi

if [ "$failed" -eq 0 ]; then
  printf 'UX_ACCEPT PASS（6 项）\n'
  exit 0
fi
printf 'UX_ACCEPT FAIL（失败 %s 项）\n' "$failed"
exit 1
