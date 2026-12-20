#!/usr/bin/env python3
"""承诺强度/方向标签校验（12.11 / R-LEAN-1）。fail-closed：
- proofs/promise_strength.tsv 覆盖 promises.tsv 的全部 id（不多不少）；
- strength ∈ {model,compiled,conditional,arithmetic,tested,heuristic}，direction ∈ {forward,backward,both}，均非空；
- id 唯一。
"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
STRENGTH = ROOT / "proofs/promise_strength.tsv"
PROMISES = ROOT / "proofs/promises.tsv"
OK_STRENGTH = {"model", "compiled", "conditional", "arithmetic", "tested", "heuristic"}
OK_DIRECT = {"forward", "backward", "both"}


def labels(path, id_col=0):
    lines = path.read_text(encoding="utf-8").splitlines()
    ids = []
    for line in lines[1:]:
        cols = line.split("\t")
        if len(cols) > id_col and cols[id_col].strip():
            ids.append(cols[id_col].strip())
    return ids


def main():
    promise_ids = set(labels(PROMISES))
    if not STRENGTH.exists():
        print("[strength][FAIL] 缺 proofs/promise_strength.tsv")
        return 1
    rows = STRENGTH.read_text(encoding="utf-8").splitlines()[1:]
    seen = []
    err = 0
    for line in rows:
        c = line.split("\t")
        if len(c) < 3:
            print(f"[strength][FAIL] 行形状不足：{line!r}")
            err = 1
            continue
        pid, st, di = c[0].strip(), c[1].strip(), c[2].strip()
        if pid not in promise_ids:
            print(f"[strength][FAIL] 孤儿标签（非 promises.tsv 的 id）：{pid}")
            err = 1
        if st not in OK_STRENGTH:
            print(f"[strength][FAIL] {pid} strength 非法/空：{st!r}")
            err = 1
        if di not in OK_DIRECT:
            print(f"[strength][FAIL] {pid} direction 非法/空：{di!r}")
            err = 1
        seen.append(pid)
    if len(seen) != len(set(seen)):
        print("[strength][FAIL] 存在重复 id")
        err = 1
    missing = promise_ids - set(seen)
    if missing:
        print(f"[strength][FAIL] 未标注的承诺：{sorted(missing)}")
        err = 1
    if err:
        return 1
    print(f"[strength][ok] {len(seen)} 条承诺强度/方向标签齐全")
    return 0


if __name__ == "__main__":
    sys.exit(main())
