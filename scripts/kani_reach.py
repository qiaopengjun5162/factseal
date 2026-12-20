#!/usr/bin/env python3
"""Kani 可达性 / 覆盖 gap map（11.7 / R-PERC-3）。零依赖（不引 cargo-llvm-cov）。
启发式：扫描 crates/core/src 的 `pub fn`，判断其名是否出现在 harness 名或 ledger 文本中；
未出现者列为「可达性待审候选」。仅作线索，非精确调用图（诚实标注）。
用法：kani_reach.py [--write|--check]（默认 --check）。
"""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT_JSON = ROOT / "proofs/reachability.json"
OUT_MD = ROOT / "proofs/KANI_COVERAGE.md"


def harnesses():
    kl = json.loads((ROOT / "crates/core/kani-list.json").read_text(encoding="utf-8"))
    out = []
    for names in kl.get("harnesses", {}).values():
        out.extend(names)
    return out


def pub_fns():
    res = {}
    for p in (ROOT / "crates/core/src").rglob("*.rs"):
        text = p.read_text(encoding="utf-8")
        for m in re.finditer(r"pub fn ([A-Za-z0-9_]+)", text):
            res.setdefault(m.group(1), str(p.relative_to(ROOT)))
    return res


def build():
    hs = harnesses()
    ledger = (ROOT / "proofs/ledger.tsv").read_text(encoding="utf-8")
    fns = pub_fns()
    blob = " ".join(hs) + "\n" + ledger
    referenced = sorted(f for f in fns if f in blob)
    unreferenced = sorted(f for f in fns if f not in referenced)
    return {
        "public_fns": len(fns),
        "referenced": len(referenced),
        "unreferenced_count": len(unreferenced),
        "unreferenced": unreferenced,
        "note": "启发式：源码 pub fn 名是否出现在 harness 名或 ledger 文本中；仅作可达性线索，非精确调用图",
    }


def render_md(d):
    lines = ["# Kani 覆盖 / 可达性 gap map", ""]
    lines.append("| 指标 | 值 |")
    lines.append("|---|---|")
    lines.append(f"| 源码 pub fn 总数 | {d['public_fns']} |")
    lines.append(f"| 在证据中出现的 | {d['referenced']} |")
    lines.append(f"| 未出现的（可达性待审候选） | {d['unreferenced_count']} |")
    lines.append("")
    lines.append("> 启发式线索，非精确调用图。未出现者需人工判断是否有 harness/测试覆盖。")
    lines.append("")
    if d["unreferenced"]:
        lines.append("待审候选（前 30）：")
        lines.append("")
        for f in d["unreferenced"][:30]:
            lines.append(f"- `{f}`")
        lines.append("")
    lines.append("<!-- reachability:begin -->")
    lines.append("```json")
    lines.append(json.dumps(d, ensure_ascii=False, indent=2))
    lines.append("```")
    lines.append("<!-- reachability:end -->")
    lines.append("")
    return "\n".join(lines)


def main():
    arg = sys.argv[1] if len(sys.argv) > 1 else "--check"
    d = build()
    if arg == "--write":
        OUT_JSON.write_text(json.dumps(d, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        OUT_MD.write_text(render_md(d), encoding="utf-8")
        print("[reach] wrote proofs/KANI_COVERAGE.md + reachability.json")
        return 0
    if not OUT_JSON.exists():
        print("[reach][FAIL] 缺 proofs/reachability.json（先 --write）")
        return 1
    old = json.loads(OUT_JSON.read_text(encoding="utf-8"))
    keys = ["public_fns", "referenced", "unreferenced_count", "unreferenced"]
    stale = [k for k in keys if old.get(k) != d.get(k)]
    if stale:
        print(f"[reach][FAIL] 陈旧（需重生成）：{stale}")
        return 1
    print(f"[reach][ok] 可达性报告最新（pub_fns={d['public_fns']}, 待审={d['unreferenced_count']}）")
    return 0


if __name__ == "__main__":
    sys.exit(main())