#!/usr/bin/env python3
"""构建来源 provenance（19.9 / R-RATTLE-1）：记录 commit + Cargo.lock + toolchain + registry 摘要，
并与证明收据 source_hash 绑定；实现「产物↔provenance↔receipt」三方对齐。陈旧即 fail-closed。
用法：provenance.py [write|verify|bind --artifact <path>]（默认 verify）。
"""
import hashlib
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PROV = ROOT / "proofs/provenance.json"
RECEIPT = ROOT / "proofs/proof-receipt.json"
VERIFY_KEYS = ["cargo_lock", "toolchain", "registry_digest", "receipt_source_hash"]


def sha_file(p):
    h = hashlib.sha256()
    h.update(p.read_bytes())
    return h.hexdigest()


def git_commit():
    try:
        out = subprocess.run(
            ["git", "rev-parse", "HEAD"], capture_output=True, text=True, cwd=ROOT
        )
        return out.stdout.strip()
    except Exception:  # noqa: BLE001
        return "unknown"


def rustc_version():
    try:
        out = subprocess.run(["rustc", "--version"], capture_output=True, text=True)
        return out.stdout.strip()
    except Exception:  # noqa: BLE001
        return "unknown"


def build():
    lean = ""
    lt = ROOT / "lean/lean-toolchain"
    if lt.exists():
        lean = lt.read_text(encoding="utf-8").strip()
    receipt_hash = ""
    if RECEIPT.exists():
        receipt_hash = json.loads(RECEIPT.read_text(encoding="utf-8")).get("source_hash", "")
    return {
        "commit": git_commit(),
        "cargo_lock": sha_file(ROOT / "Cargo.lock"),
        "toolchain": {"rustc": rustc_version(), "lean": lean},
        "registry_digest": sha_file(ROOT / "registry/components.toml"),
        "receipt_source_hash": receipt_hash,
    }


def cmd_write():
    PROV.parent.mkdir(parents=True, exist_ok=True)
    PROV.write_text(json.dumps(build(), ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print("[prov] wrote proofs/provenance.json")
    return 0


def cmd_verify():
    if not PROV.exists():
        print("[prov][FAIL] 缺 proofs/provenance.json（先 write）")
        return 1
    old = json.loads(PROV.read_text(encoding="utf-8"))
    new = build()
    stale = [k for k in VERIFY_KEYS if old.get(k) != new.get(k)]
    if stale:
        print(f"[prov][FAIL] provenance 陈旧（需重写）：{stale}")
        return 1
    print("[prov][ok] provenance 与 lock/toolchain/registry/receipt 一致")
    return 0


def cmd_bind(path):
    art = pathlib.Path(path)
    if not art.exists():
        print(f"[prov][FAIL] 产物不存在：{path}")
        return 1
    old = json.loads(PROV.read_text(encoding="utf-8")) if PROV.exists() else build()
    old["artifact"] = str(art)
    old["artifact_sha256"] = sha_file(art)
    PROV.write_text(json.dumps(old, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"[prov] bound artifact sha256={old['artifact_sha256']}")
    return 0


def main():
    arg = sys.argv[1] if len(sys.argv) > 1 else "verify"
    if arg == "write":
        sys.exit(cmd_write())
    if arg == "bind":
        p = sys.argv[3] if len(sys.argv) > 3 and sys.argv[2] == "--artifact" else (
            sys.argv[2] if len(sys.argv) > 2 else ""
        )
        sys.exit(cmd_bind(p) if p else 2)
    sys.exit(cmd_verify())


if __name__ == "__main__":
    main()
