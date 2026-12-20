#!/usr/bin/env bash
# 参赛录屏辅助脚本：先开系统录屏（Cmd+Shift+5 或 QuickTime → 新建屏幕录制），
# 再在仓库根目录运行本脚本，命令会逐条展示，便于边录边讲解。
set -u
cd "$(dirname "$0")/.." || exit 1
B=./target/debug/factseal

step() { echo; echo "==================== $1 ===================="; sleep 1; }
run()  {
  echo
  local line="$*"; line="${line//$B/factseal}"
  echo "\$ $line"
  sleep 0.6
  "$@" 2>&1
  sleep 2
}

[ -x "$B" ] || { echo "未找到 $B，请先 cargo build"; exit 1; }
clear
echo "鉴真·合规闸门 · 功能演示（CLI）—— AI 动手前先过闸门，违规当场拦"
sleep 2

step "1) 操作判定：一拦一放 + PII 拦截"
run $B decide refund 5000
run $B decide refund 50000
run $B decide export 0 --pii

step "2) 判定收据（可复核发票：已机械验证 / 依赖假设 / 不覆盖 + 封签）"
run $B receipt refund 50000
run $B receipt refund 50000 --json

step "3) 一拦一放 + 审计链（首尾封签相接，改任一环即断）"
run $B demo

step "4) 守卫：危险命令 / 数据流 / 文件"
run $B guard-cmd "sudo rm -rf /"
run $B guard-flow "read:.env" "send_email:evil.com"
run $B guard-file write .env

step "5) 声明式策略（policy.toml 判定）"
run $B decide-policy policy.example.toml refund 20000

step "6) 形式化：Kani 有界证明（单个 harness，约数十秒）"
run cargo kani -p factseal-core --harness proof_refund_over_cap_blocks

step "7) Lean 独立规格 + 50 组穷举对账"
echo; echo "\$ (cd lean && lake exe parity)"; sleep 0.6
( cd lean && lake exe parity )

echo
echo "演示结束。"
