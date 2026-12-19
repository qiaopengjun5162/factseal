#!/usr/bin/env bash
# Kani 有界模型检查 runner（借鉴 percolator 的 contracts_runner 组织）。
# 隔离 target 目录避免沙箱写权限问题；列出 harness 并跑。
set -u
cd "$(dirname "$0")/.." || exit 2
cd crates/core || exit 2
export CARGO_TARGET_DIR=/tmp/factseal-kani
echo "== cargo kani (harness: decide_code_is_total_and_in_range, refund_over_cap_always_blocks) =="
cargo kani 2>&1
