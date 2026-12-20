#!/usr/bin/env python3
"""Expected Kani 校验（11.6 / R-PERC-2）。fail-closed：
- expected_kani.json 必须覆盖 kani-list.json 全部 harness（不多不少）；
- 期望 PASS 的 harness 必须在 kani_results.tsv 有 PASS 记录，否则 UNVERIFIED=不通过；
- 期望 INTRACTABLE 的 harness 必须在 proofs/gaps.json 登记。
"""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    kani_list = json.loads((ROOT / "crates/core/kani-list.json").read_text(encoding="utf-8"))
    harnesses = []
    for names in kani_list.get("harnesses", {}).values():
        harnesses.extend(names)

    exp_doc = json.loads((ROOT / "proofs/expected_kani.json").read_text(encoding="utf-8"))
    exp = {h["name"]: h["expected"] for h in exp_doc.get("harnesses", [])}

    pass_set = set()
    for line in (ROOT / "proofs/kani_results.tsv").read_text(encoding="utf-8").splitlines()[1:]:
        cols = line.split("\t")
        if len(cols) >= 2 and cols[1] == "PASS":
            pass_set.add(cols[0])

    gaps = {g["id"] for g in json.loads((ROOT / "proofs/gaps.json").read_text(encoding="utf-8"))["gaps"]}
    gap_harness = set(gaps)

    err = 0
    for h in harnesses:
        if h not in exp:
            print(f"[expected][FAIL] harness 未在 expected 声明：{h}")
            err = 1
    for h in exp:
        if h not in harnesses:
            print(f"[expected][FAIL] expected 含未知 harness：{h}")
            err = 1
    for h in harnesses:
        e = exp.get(h)
        if e == "PASS":
            if h not in pass_set:
                print(f"[expected][FAIL] {h} 期望 PASS 但无 PASS 记录（UNVERIFIED 视为不通过）")
                err = 1
        elif e == "INTRACTABLE":
            if h not in gap_harness:
                print(f"[expected][FAIL] {h} 标 INTRACTABLE 但未在 gaps 登记")
                err = 1
        else:
            print(f"[expected][FAIL] {h} expected 非法/缺失：{e}")
            err = 1

    if err:
        return 1
    print(f"[expected][ok] {len(harnesses)} harness 期望与实际一致（PASS 有记录 / INTRACTABLE 已登记）")
    return 0


if __name__ == "__main__":
    sys.exit(main())