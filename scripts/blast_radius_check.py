#!/usr/bin/env python3
"""组件 blast radius 校验（12.12 / R-LEAN-2）。fail-closed：
- proofs/blast_radius.json 的组件集合与 registry/components.toml 完全一致（不多不少）；
- 每组件 can_break/cannot_break 均非空，proof_boundary 非空；
- links 若给出则路径必须存在。
"""
import json
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
BR = ROOT / "proofs/blast_radius.json"


def main():
    reg = {c["name"] for c in tomllib.load(open(ROOT / "registry/components.toml", "rb"))["component"]}
    if not BR.exists():
        print("[blast][FAIL] 缺 proofs/blast_radius.json")
        return 1
    comps = json.loads(BR.read_text(encoding="utf-8")).get("components", [])
    names = [c.get("name") for c in comps]
    if len(names) != len(set(names)):
        print("[blast][FAIL] 组件名重复")
        return 1
    if set(names) != reg:
        miss = reg - set(names)
        extra = set(names) - reg
        print(f"[blast][FAIL] 与 registry 不一致：缺 {sorted(miss)} 多 {sorted(extra)}")
        return 1
    err = 0
    for c in comps:
        for k in ["can_break", "cannot_break"]:
            if not isinstance(c.get(k), list) or not c[k]:
                print(f"[blast][FAIL] {c.get('name')} {k} 为空")
                err = 1
        if not str(c.get("proof_boundary", "")).strip():
            print(f"[blast][FAIL] {c.get('name')} 缺 proof_boundary")
            err = 1
        for link in c.get("links", []):
            if not (ROOT / link).exists():
                print(f"[blast][FAIL] {c.get('name')} link 不存在：{link}")
                err = 1
    if not (ROOT / "docs/BLAST_RADIUS.md").is_file():
        print("[blast][FAIL] 缺 docs/BLAST_RADIUS.md")
        err = 1
    if err:
        return 1
    print(f"[blast][ok] {len(comps)} 组件 blast radius 与 registry 一致")
    return 0


if __name__ == "__main__":
    sys.exit(main())
