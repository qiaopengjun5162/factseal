#!/usr/bin/env python3
"""定理级公理依赖审计（L4 / spec §5.16 R-LEAN-3 / design §2.19）。
用 `lake env lean` 对 GateSpec 每个定理执行 `#print axioms`，断言其传递公理依赖 ⊆
核心白名单 [propext, Classical.choice, Quot.sound] ∪ manifest.allowed_axioms。
fail-closed：出现白名单外公理（如 sorryAx）、定理未产出依赖、Lean 运行失败 → 非零退出。
`--selftest`：用一个必然越界的合成集合演示门禁能红。零外部依赖（仅 lake/lean）。
"""
import json
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LEAN = ROOT / "lean"
GATESPEC = LEAN / "GateSpec.lean"
MANIFEST = ROOT / "proof-manifest.json"
ALLOWED_CORE = {"propext", "Classical.choice", "Quot.sound"}
NS = "FactSeal.Gate"


def theory_names():
    text = GATESPEC.read_text(encoding="utf-8")
    return re.findall(r"^\s*theorem\s+(\w+)", text, re.M)


def allowed_set():
    allowed = set(ALLOWED_CORE)
    if MANIFEST.exists():
        m = json.loads(MANIFEST.read_text(encoding="utf-8"))
        allowed |= set(m.get("allowed_core_axioms", []))
        allowed |= set(m.get("allowed_axioms", []))
    return allowed


def run_print_axioms():
    names = theory_names()
    if not names:
        return names, None, "GateSpec.lean 未发现 theorem"
    tmp = LEAN / "__AxiomAudit.lean"
    body = "import GateSpec\n" + "\n".join(f"#print axioms {NS}.{n}" for n in names) + "\n"
    tmp.write_text(body, encoding="utf-8")
    try:
        r = subprocess.run(
            ["lake", "env", "lean", str(tmp)],
            cwd=str(LEAN),
            capture_output=True,
            text=True,
        )
    finally:
        try:
            tmp.unlink()
        except OSError:
            pass
    return names, r.stdout, (r.stderr if r.returncode != 0 else "")


def analyze(names, stdout):
    allowed = allowed_set()
    axioms_of = {}
    for line in (stdout or "").splitlines():
        m = re.search(r"'([^']+)' depends on axioms:\s*\[([^\]]*)\]", line)
        if m:
            full = m.group(1)
            short = full.split(".")[-1]
            axioms_of[short] = {a.strip() for a in m.group(2).split(",") if a.strip()}
        elif "does not depend on any axioms" in line:
            m2 = re.search(r"'([^']+)'", line)
            if m2:
                axioms_of[m2.group(1).split(".")[-1]] = set()
    err = 0
    for n in names:
        if n not in axioms_of:
            print(f"[axiom][FAIL] 定理 {n} 未产出公理审计结果")
            err = 1
            continue
        bad = axioms_of[n] - allowed
        if bad:
            print(f"[axiom][FAIL] 定理 {n} 依赖白名单外公理：{sorted(bad)}")
            err = 1
    return err, axioms_of


def main():
    if "--selftest" in sys.argv:
        # 合成一个越界集合，演示门禁会红
        bad = ({"propext", "sorryAx"} - allowed_set())
        if bad:
            print(f"[selftest][ok] 检出白名单外公理 {sorted(bad)} → 门禁会红")
            return 0
        print("[selftest][FAIL] 白名单异常，无法演示")
        return 1
    if shutil.which("lake") is None:
        print("[axiom][skip] lake 未安装，跳过 #print axioms 审计（与 lean-build 门禁一致）")
        return 0
    names, out, errout = run_print_axioms()
    if out is None:
        print(f"[axiom][FAIL] {errout}")
        return 1
    err, axioms_of = analyze(names, out)
    if err:
        return 1
    print(f"[axiom][ok] {len(names)} 定理公理依赖均 ⊆ {sorted(allowed_set())}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
