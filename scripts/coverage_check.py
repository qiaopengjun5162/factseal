#!/usr/bin/env python3
"""门禁 ↔ 负向样本 双向对账（19.3 / moonpub）。fail-closed：
- gates.toml 的每个门禁都必须在 coverage.toml 登记负向样本（新增门禁未登记 → 失败）；
- coverage.toml 不得有孤儿（gate 不在 gates.toml）；
- 每条 negative 非空。
"""
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    gates = [g["name"] for g in tomllib.load(open(ROOT / "gates.toml", "rb")).get("gate", [])]
    cov = tomllib.load(open(ROOT / "coverage.toml", "rb")).get("coverage", [])
    cov_map = {c["gate"]: c for c in cov}
    err = 0
    for g in gates:
        if g not in cov_map:
            print(f"[coverage][FAIL] 门禁 `{g}` 未登记负向样本")
            err = 1
        elif not str(cov_map[g].get("negative", "")).strip():
            print(f"[coverage][FAIL] 门禁 `{g}` 的 negative 为空")
            err = 1
    for c in cov:
        if c["gate"] not in gates:
            print(f"[coverage][FAIL] 孤儿覆盖项 `{c['gate']}`（不在 gates.toml）")
            err = 1
    if err:
        return 1
    print(f"[coverage][ok] {len(gates)} 门禁与负向样本一一对应")
    return 0


if __name__ == "__main__":
    sys.exit(main())
