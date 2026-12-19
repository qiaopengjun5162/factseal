#!/usr/bin/env python3
"""组件 registry + 包契约校验（25.1/25.2）。fail-closed：
- 每条 component 含 name/path/entry/depends_on/evidence/boundary/decommission；
- id 唯一；path 目录存在、entry 文件存在、每个 evidence 路径存在；
- depends_on 的 id 必须存在于 registry（依赖方向有效）；
- 包契约模板 docs/PACKAGE_CONTRACT.md 存在。
"""
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
REQ = ["name", "path", "entry", "depends_on", "evidence", "boundary", "decommission"]


def main():
    reg = tomllib.load(open(ROOT / "registry/components.toml", "rb")).get("component", [])
    if not reg:
        print("[registry][FAIL] registry/components.toml 无 component")
        return 1
    ids = [c.get("name") for c in reg]
    if len(ids) != len(set(ids)):
        print("[registry][FAIL] 组件 id 重复")
        return 1
    idset = set(ids)
    err = 0
    for c in reg:
        for k in REQ:
            if k not in c or (isinstance(c[k], str) and not c[k].strip()):
                print(f"[registry][FAIL] {c.get('name','?')} 缺字段 {k}")
                err = 1
        p = ROOT / c.get("path", "")
        if not p.is_dir():
            print(f"[registry][FAIL] {c.get('name')} path 不存在：{c.get('path')}")
            err = 1
        ent = ROOT / c.get("entry", "")
        if not ent.is_file():
            print(f"[registry][FAIL] {c.get('name')} entry 不存在：{c.get('entry')}")
            err = 1
        for e in c.get("evidence", []):
            if not (ROOT / e).exists():
                print(f"[registry][FAIL] {c.get('name')} evidence 不存在：{e}")
                err = 1
        for d in c.get("depends_on", []):
            if d not in idset:
                print(f"[registry][FAIL] {c.get('name')} 依赖未知组件：{d}")
                err = 1
    if not (ROOT / "docs/PACKAGE_CONTRACT.md").is_file():
        print("[registry][FAIL] 缺包契约模板 docs/PACKAGE_CONTRACT.md（25.2）")
        err = 1
    if err:
        return 1
    print(f"[registry][ok] {len(reg)} 组件 registry/包契约一致")
    return 0


if __name__ == "__main__":
    sys.exit(main())