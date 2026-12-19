#!/usr/bin/env bash
# 生成证明收据（12.2）：调用 proof_receipt.py 写入 proofs/proof-receipt.json；
# 其新鲜度/绑定由 scripts/proof_honesty.sh 第 6 步 verify 强制（evidence 门禁校验）。
set -u
cd "$(dirname "$0")/.." || exit 2
python3 scripts/proof_receipt.py write
