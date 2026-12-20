#!/usr/bin/env bash
# 生成证明收据（12.2）：调用 factseal-xtask proof-receipt write 写入 proofs/proof-receipt.json；
# 其新鲜度/绑定由 scripts/proof_honesty.sh 第 6 步 verify 强制（evidence 门禁校验）。
set -u
cd "$(dirname "$0")/.." || exit 2
cargo build -q -p factseal-xtask 2>/dev/null || true
./target/debug/factseal-xtask proof-receipt write
