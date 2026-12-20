#!/usr/bin/env python3
"""证据收据扩展（19.2 / moonpub）：给证据收据加 source_hash/test_count/coverage_floor/stale，
并强制「测试数单调性」——测试数不得低于历史峰值（例外需 FACTSEAL_TEST_DECREASE_REASON）。
用法：evidence_receipt.py [--write|--check]（默认 --check）。操作对象：web/evidence.json。
"""
import hashlib
import json
import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
EV = ROOT / "web/evidence.json"
BASE = ROOT / "proofs/evidence_baseline.json"


def source_hash():
    h = hashlib.sha256()
    files = [
        p
        for p in ROOT.rglob("*")
        if p.is_file()
        and p.suffix in (".rs", ".lean", ".toml")
        and "target" not in p.parts
        and ".lake" not in p.parts
    ]
    for p in sorted(files):
        h.update(str(p.relative_to(ROOT)).encode())
        h.update(b"\0")
        h.update(p.read_bytes())
        h.update(b"\0")
    return h.hexdigest()


def test_count():
    n = 0
    for p in ROOT.rglob("*.rs"):
        if "target" in p.parts or "xtask" in p.parts:
            continue
        t = p.read_text(encoding="utf-8", errors="replace")
        n += len(re.findall(r"#\[(?:tokio::)?test\]", t))
        n += len(re.findall(r"#\[kani::proof", t))
    return n


def load(p):
    return json.loads(p.read_text(encoding="utf-8")) if p.exists() else {}


def cmd_write():
    ev = load(EV)
    sh = source_hash()
    tc = test_count()
    base = load(BASE)
    peak = int(base.get("peak_test_count", 0))
    reason = (
        os.environ.get("FACTSEAL_TEST_DECREASE_REASON", "").strip()
        or str(ev.get("test_decrease_reason", "")).strip()
        or str(base.get("test_decrease_reason", "")).strip()
    )
    if tc < peak and not reason:
        print(f"[evidence][FAIL] 测试数下降 {peak}->{tc} 且未声明理由(FACTSEAL_TEST_DECREASE_REASON)，拒绝签发")
        return 1
    new_peak = max(peak, tc)
    prev = ev.get("source_hash")
    ev.update(
        {
            "source_hash": sh,
            "test_count": tc,
            "coverage_floor": float(os.environ.get("FACTSEAL_COVERAGE_FLOOR", "0.0")),
            "stale": bool(prev and prev != sh),
            "test_decrease_reason": reason,
        }
    )
    EV.write_text(json.dumps(ev, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    BASE.write_text(
        json.dumps(
            {"peak_test_count": new_peak, "test_decrease_reason": reason},
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print(f"[evidence] 写入 source_hash / test_count={tc} / coverage_floor / stale；峰值={new_peak}")
    return 0


def cmd_check():
    ev = load(EV)
    if "source_hash" not in ev:
        print("[evidence][FAIL] 证据收据缺 source_hash（先 --write）")
        return 1
    err = 0
    if ev["source_hash"] != source_hash():
        print("[evidence][FAIL] source_hash 陈旧（源码已变更，需重签）")
        err = 1
    base = load(BASE)
    peak = int(base.get("peak_test_count", 0))
    tc = test_count()
    stored_reason = str(ev.get("test_decrease_reason", "")).strip() or str(
        base.get("test_decrease_reason", "")
    ).strip()
    if tc < peak and not os.environ.get("FACTSEAL_TEST_DECREASE_REASON", "").strip() and not stored_reason:
        print(f"[evidence][FAIL] 测试数 {tc} 低于峰值 {peak}（删测未声明理由）")
        err = 1
    if err:
        return 1
    print("[evidence][ok] source_hash 最新、测试数不低于峰值")
    return 0


if __name__ == "__main__":
    arg = sys.argv[1] if len(sys.argv) > 1 else "--check"
    if arg == "--write":
        sys.exit(cmd_write())
    sys.exit(cmd_check())
