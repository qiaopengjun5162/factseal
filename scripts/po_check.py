#!/usr/bin/env python3
"""panic/溢出 PO 清单校验（11.8 / R-PERC-6）。fail-closed：
每条 PO 含 id/file/snippet/kind/reason/covered_by；kind∈{no-panic,no-wrap,overflow}；
file 存在且 snippet 在源码真实出现；id 唯一。据实定位（不虚构内核溢出）。
"""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REQ = ["id", "file", "snippet", "kind", "reason", "covered_by"]
KINDS = {"no-panic", "no-wrap", "overflow"}


def main():
    doc = json.loads((ROOT / "proofs/po.json").read_text(encoding="utf-8"))
    items = doc.get("items", [])
    err = 0
    ids = []
    for it in items:
        for k in REQ:
            if k not in it or not str(it[k]).strip():
                print(f"[po][FAIL] {it.get('id', '?')} 缺字段 {k}")
                err = 1
        if it.get("kind") not in KINDS:
            print(f"[po][FAIL] {it.get('id')} kind 非法：{it.get('kind')}")
            err = 1
        f = ROOT / it.get("file", "")
        if not f.exists():
            print(f"[po][FAIL] {it.get('id')} 文件不存在：{it.get('file')}")
            err = 1
        elif it.get("snippet", "") not in f.read_text(encoding="utf-8", errors="replace"):
            print(f"[po][FAIL] {it.get('id')} snippet 未在源码找到：{it.get('snippet')}")
            err = 1
        ids.append(it.get("id"))
    if len(ids) != len(set(ids)):
        print("[po][FAIL] 存在重复 id")
        err = 1
    if err:
        return 1
    print(f"[po][ok] {len(items)} 条 PO（no-panic/no-wrap/overflow）合法且定位到真实源码")
    return 0


if __name__ == "__main__":
    sys.exit(main())