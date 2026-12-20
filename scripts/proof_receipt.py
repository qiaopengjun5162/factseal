#!/usr/bin/env python3
"""证明收据（12.1/12.5 / N8）：把「证明」与「策略版本 / 规则组合 / 源码 / 工具 / manifest」严格绑定。
- write : 生成 proofs/proof-receipt.json（含 source_hash/rule_set_hash/manifest_hash/proof_tool_version + proof_chain[] + simplifications[]）。
- verify: 重算并与已提交收据比对绑定字段；任一变化即判 stale（exit 1，fail-closed）。
- --json: 打印当前收据（对应 `factseal proof --json` 的机读载荷）。
"""
import hashlib
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
RECEIPT = ROOT / "proofs/proof-receipt.json"


def sha_files(paths):
    h = hashlib.sha256()
    for p in sorted(paths):
        h.update(str(p.relative_to(ROOT)).encode())
        h.update(b"\0")
        h.update(p.read_bytes())
        h.update(b"\0")
    return h.hexdigest()


def rust_sources():
    return list((ROOT / "crates/core/src").rglob("*.rs")) + list(
        (ROOT / "crates/evidence/src").rglob("*.rs")
    )


def rule_sources():
    rels = [
        "crates/core/src/cmdguard.rs",
        "crates/core/src/gate.rs",
        "crates/core/src/flowguard.rs",
    ]
    return [ROOT / r for r in rels if (ROOT / r).exists()]


def tool_version():
    lean = ROOT / "lean/lean-toolchain"
    lv = lean.read_text(encoding="utf-8").strip() if lean.exists() else "unknown"
    kani = "unknown"
    kl = ROOT / "crates/core/kani-list.json"
    if kl.exists():
        try:
            kani = json.loads(kl.read_text(encoding="utf-8")).get("kani-version", "unknown")
        except Exception:  # noqa: BLE001
            pass
    return {"lean": lv, "kani": kani}


def proof_chain():
    p = ROOT / "docs/PROOF_CHAIN.md"
    if not p.exists():
        return []
    t = p.read_text(encoding="utf-8")
    m = re.search(
        r"<!-- proof-chain:begin -->\s*```json\s*(\{.*?\})\s*```\s*<!-- proof-chain:end -->",
        t,
        re.S,
    )
    return json.loads(m.group(1))["chain"] if m else []


SIMPLIFICATIONS = [
    "单指令事务模型（one instruction per transaction）",
    "PDA 派生(SHA-256) 未建模（PDA 以 CPI 签名列表代替）",
    "runtime 事后 rent/lamport-sum/compute-budget/executable 检查未建模",
    "SPL delegates 未建模",
    "Kani 为有界模型检查（bounded），非全称",
    "L4/L5 为 golden/样例级验证，非穷举全称",
    "SHA-256 实现与 DB 引擎语义作为 trusted base",
]




def promise_strength():
    p = ROOT / "proofs/promise_strength.tsv"
    if not p.exists():
        return []
    out = []
    for line in p.read_text(encoding="utf-8").splitlines()[1:]:
        c = line.split("\t")
        if len(c) >= 3 and c[0].strip():
            out.append({"id": c[0].strip(), "strength": c[1].strip(), "direction": c[2].strip()})
    return out


def build():
    manifest = ROOT / "proof-manifest.json"
    manifest_hash = hashlib.sha256(manifest.read_bytes()).hexdigest() if manifest.exists() else ""
    return {
        "policy_version": "1",
        "source_hash": sha_files(rust_sources()),
        "rule_set_hash": sha_files(rule_sources()),
        "manifest_hash": manifest_hash,
        "proof_tool_version": tool_version(),
        "proof_chain": proof_chain(),
        "simplifications": SIMPLIFICATIONS,
        "promise_strength": promise_strength(),
        "generated_note": "由 scripts/proof_receipt.py 生成；改动 core/evidence/规则/工具/manifest 后需重生成，否则 verify 判 stale",
    }


def cmd_write():
    r = build()
    RECEIPT.parent.mkdir(parents=True, exist_ok=True)
    RECEIPT.write_text(json.dumps(r, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"[receipt] wrote {RECEIPT.relative_to(ROOT)}")


def cmd_verify():
    if not RECEIPT.exists():
        print("[receipt][FAIL] 缺 proofs/proof-receipt.json")
        return 1
    old = json.loads(RECEIPT.read_text(encoding="utf-8"))
    new = build()
    keys = [
        "policy_version",
        "source_hash",
        "rule_set_hash",
        "manifest_hash",
        "proof_tool_version",
    ]
    stale = [k for k in keys if old.get(k) != new.get(k)]
    if stale:
        print(f"[receipt][FAIL] stale（绑定已变化，需重生成）：{stale}")
        return 1
    print("[receipt][ok] 证明↔版本绑定一致（source/rule/manifest/tool）")
    return 0


if __name__ == "__main__":
    arg = sys.argv[1] if len(sys.argv) > 1 else "verify"
    if arg == "write":
        cmd_write()
    elif arg == "verify":
        sys.exit(cmd_verify())
    elif arg == "--json":
        print(json.dumps(build(), ensure_ascii=False, indent=2))
    else:
        print("usage: proof_receipt.py [write|verify|--json]")
        sys.exit(2)