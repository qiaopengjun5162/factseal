#!/usr/bin/env python3
"""门禁↔负向样本 双向对账（fail-closed）：
- gates.toml 的每个门禁都必须在 coverage.toml 登记负向样本（negative 非空）；
- coverage.toml 不得有孤儿（gate 不在 gates.toml）。
用法：coverage_check.py   （在含 gates.toml / coverage.toml 的仓库根运行）
"""
import os
import sys
import tomllib


def check(root):
    gates = [g["name"] for g in tomllib.load(open(os.path.join(root, "gates.toml"), "rb")).get("gate", [])]
    cov = tomllib.load(open(os.path.join(root, "coverage.toml"), "rb")).get("coverage", [])
    m = {c["gate"]: c for c in cov}
    err = 0
    for g in gates:
        if g not in m:
            print("[coverage][FAIL] 门禁 %s 未登记负向样本" % g)
            err = 1
        elif not str(m[g].get("negative", "")).strip():
            print("[coverage][FAIL] 门禁 %s negative 为空" % g)
            err = 1
    for c in cov:
        if c["gate"] not in gates:
            print("[coverage][FAIL] 孤儿覆盖项 %s（不在 gates.toml）" % c["gate"])
            err = 1
    if err:
        return 1
    print("[coverage][ok] %d 门禁与负向样本一一对应" % len(gates))
    return 0


def main():
    return check(os.getcwd())


if __name__ == "__main__":
    sys.exit(main())