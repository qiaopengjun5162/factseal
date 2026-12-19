#!/usr/bin/env python3
"""证明进度路线图（12.9 / R-PERC-1）：从台账/收据/证明链机读生成 proofs/ROADMAP.md + roadmap.json。
用法： proof_roadmap.py [--write|--check]（默认 --check）。--check 与已提交 roadmap.json 逐字段比较，陈旧即失败。
"""
import json
import pathlib
import re
import sys
from collections import Counter

ROOT = pathlib.Path(__file__).resolve().parent.parent
ROADMAP_JSON = ROOT / "proofs/roadmap.json"
ROADMAP_MD = ROOT / "proofs/ROADMAP.md"


def kind_counts():
    rows = (ROOT / "proofs/ledger.tsv").read_text(encoding="utf-8").splitlines()
    hdr = rows[0].lstrip("\ufeff").split("\t")
    ki = hdr.index("kind")
    c = Counter()
    for line in rows[1:]:
        cols = line.split("\t")
        if len(cols) > ki and cols[ki].strip():
            c[cols[ki].strip()] += 1
    return dict(c)


def kani_pass():
    rows = (ROOT / "proofs/kani_results.tsv").read_text(encoding="utf-8").splitlines()
    n = 0
    for line in rows[1:]:
        cols = line.split("\t")
        if len(cols) >= 2 and cols[1] == "PASS":
            n += 1
    return n


def layers():
    t = (ROOT / "docs/PROOF_CHAIN.md").read_text(encoding="utf-8")
    m = re.search(
        r"<!-- proof-chain:begin -->\s*```json\s*(\{.*?\})\s*```\s*<!-- proof-chain:end -->",
        t,
        re.S,
    )
    if not m:
        return []
    chain = json.loads(m.group(1))["chain"]
    return [
        {
            "layer": l["layer"],
            "name": l["name"],
            "quantification": l["quantification"]["scope"],
            "per": l.get("per", ""),
        }
        for l in chain
    ]


def gaps_n():
    return len(json.loads((ROOT / "proofs/gaps.json").read_text(encoding="utf-8"))["gaps"])


def build():
    counts = kind_counts()
    return {
        "evidence_counts": counts,
        "total_evidence": sum(counts.values()),
        "kani_pass": kani_pass(),
        "gaps": gaps_n(),
        "layers": layers(),
    }


def render_md(d):
    lines = ["# 证明进度路线图（ROADMAP）", ""]
    lines.append("证据类型计数（来自 `proofs/ledger.tsv`）：")
    lines.append("")
    lines.append("| kind | 数量 |")
    lines.append("|---|---|")
    for k in sorted(d["evidence_counts"]):
        lines.append(f"| {k} | {d['evidence_counts'][k]} |")
    lines.append(f"| **合计** | **{d['total_evidence']}** |")
    lines.append("")
    lines.append(f"Kani PASS 记录：**{d['kani_pass']}** 条；gap 登记：**{d['gaps']}** 条。")
    lines.append("")
    lines.append("证明链分层（量化范围如实标注，见 `docs/PROOF_CHAIN.md`）：")
    lines.append("")
    lines.append("| 层 | 名称 | 量化范围 | per |")
    lines.append("|---|---|---|---|")
    for l in d["layers"]:
        lines.append(f"| {l['layer']} | {l['name']} | {l['quantification']} | {l['per']} |")
    lines.append("")
    lines.append("<!-- roadmap:begin -->")
    lines.append("```json")
    lines.append(json.dumps(d, ensure_ascii=False, indent=2))
    lines.append("```")
    lines.append("<!-- roadmap:end -->")
    lines.append("")
    return "\n".join(lines)


def main():
    arg = sys.argv[1] if len(sys.argv) > 1 else "--check"
    d = build()
    if arg == "--write":
        ROADMAP_JSON.write_text(json.dumps(d, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        ROADMAP_MD.write_text(render_md(d), encoding="utf-8")
        print("[roadmap] wrote proofs/ROADMAP.md + roadmap.json")
        return 0
    # --check
    if not ROADMAP_JSON.exists():
        print("[roadmap][FAIL] 缺 proofs/roadmap.json（先 --write）")
        return 1
    old = json.loads(ROADMAP_JSON.read_text(encoding="utf-8"))
    keys = ["evidence_counts", "total_evidence", "kani_pass", "gaps", "layers"]
    stale = [k for k in keys if old.get(k) != d.get(k)]
    if stale:
        print(f"[roadmap][FAIL] 陈旧（需重生成）：{stale}")
        return 1
    print("[roadmap][ok] 路线图与台账/证明链一致")
    return 0


if __name__ == "__main__":
    sys.exit(main())