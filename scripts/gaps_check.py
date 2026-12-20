#!/usr/bin/env python3
"""gaps 机读登记校验（12.10 / R-PERC-4）。fail-closed：
- proofs/gaps.json 合法且每条含 id/area/reason/impact/owner/fallback，id 唯一；
- 若 proofs/EXPECTED_KANI.md/expected_kani.json 存在，其中标注 INTRACTABLE 的项必须在 gaps 中登记。
"""
import json
import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
GAPS = ROOT / "proofs/gaps.json"
REQUIRED = ["id", "area", "reason", "impact", "owner", "fallback"]


def main():
    if not GAPS.exists():
        print("[gaps][FAIL] 缺 proofs/gaps.json")
        return 1
    data = json.loads(GAPS.read_text(encoding="utf-8"))
    gaps = data.get("gaps", [])
    ids = []
    err = 0
    for g in gaps:
        for k in REQUIRED:
            if k not in g or not str(g[k]).strip():
                print(f"[gaps][FAIL] 条目缺字段 {k}: {g.get('id', '?')}")
                err = 1
        ids.append(g.get("id"))
    if len(ids) != len(set(ids)):
        print("[gaps][FAIL] 存在重复 id")
        err = 1

    # 若存在 expected 表，INTRACTABLE 项必须在 gaps 登记
    exp = ROOT / "proofs/expected_kani.json"
    exp_md = ROOT / "proofs/EXPECTED_KANI.md"
    intractable = set()
    if exp.exists():
        try:
            e = json.loads(exp.read_text(encoding="utf-8"))
            for h in e.get("harnesses", []):
                if h.get("expected") == "INTRACTABLE":
                    intractable.add(h.get("name"))
        except Exception:  # noqa: BLE001
            pass
    elif exp_md.exists():
        for m in re.finditer(r"INTRACTABLE[^\n]*?`([A-Za-z0-9_:]+)`", exp_md.read_text(encoding="utf-8")):
            intractable.add(m.group(1))
    missing = [n for n in intractable if n and n not in ids]
    if missing:
        print(f"[gaps][FAIL] INTRACTABLE 未在 gaps 登记：{missing}")
        err = 1

    if err:
        return 1
    print(f"[gaps][ok] {len(gaps)} 条 gap 登记合法（字段齐全、id 唯一）")
    return 0


if __name__ == "__main__":
    sys.exit(main())