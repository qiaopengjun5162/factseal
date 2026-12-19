#!/usr/bin/env python3
"""反注水门禁（借鉴 percolator-antt 的 tools/slop_check.py + percolator 的 proof_ledger 机制）。

它检查的不是「文档写得好不好看」，而是**每一条声称有证据的承诺，证据必须真实存在**：
  1. proofs/ledger.tsv 每行都指向源码里真实存在的 Kani harness / Lean theorem / 测试函数 / 门禁；
  2. crates/core/tests/proofs_*.rs 里的每个 `#[kani::proof]` 都登记在 kani-list.json 与 ledger，
     且 proofs/kani_results.tsv 里有一行 PASS（证明记录不能缺）；
  3. 每个 lean 文件不得出现 `sorry` / `admit`（不允许假证明）；
  4. proofs/promises.tsv 的 `PROVED` 必须有至少一条 kani 或 lean 证据；
  5. 没有孤儿账本行（每条证据都被至少一条承诺引用）；
  6. README 里的证明状态块与台账一致（--write-readme 生成；手改/过期即失败）；
  7. 每个承诺 ID 在 docs/PROMISES.md 里都能找到。

自测（--selftest）内置变异体：任一门禁被改动/加回假证据都必须报错，防「门禁本身是摆设」。

用法：
  python3 scripts/proof_check.py                # 全量检查（含 README 状态块新鲜度）
  python3 scripts/proof_check.py --write-readme # 由台账重写 README 状态块
  python3 scripts/proof_check.py --selftest     # 跑内置变异体自测
"""
import copy
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

LEDGER_KINDS = {"kani", "lean", "parity", "test", "gate"}
LEVELS = {"kernel", "spec", "system", "rule"}
STATUSES = {"PROVED", "TESTED", "HEURISTIC", "ASSUMED"}
BEGIN = "<!-- proofs:begin"
END = "<!-- proofs:end -->"


def read_tsv(path):
    text = pathlib.Path(path).read_text(encoding="utf-8-sig")
    lines = [ln for ln in text.splitlines() if ln.strip() and not ln.startswith("#")]
    header = lines[0].split("\t")
    rows = []
    for i, ln in enumerate(lines[1:], start=2):
        parts = ln.split("\t")
        if len(parts) != len(header):
            raise SystemExit(f"[FAIL] {path}:{i} 列数 {len(parts)} != 表头 {len(header)}")
        rows.append(dict(zip(header, parts)))
    return header, rows


def discover_kani(root):
    out = {}
    for f in sorted((root / "crates/core/tests").glob("proofs_*.rs")):
        text = f.read_text(encoding="utf-8")
        for m in re.finditer(
            r"#\[kani::proof[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*fn\s+(\w+)", text, re.S
        ):
            out[m.group(1)] = str(f.relative_to(root))
    return out


def discover_lean(root):
    theorems, sorry = {}, []
    for f in sorted((root / "lean").glob("*.lean")):
        if ".lake" in f.parts:
            continue
        text = f.read_text(encoding="utf-8")
        rel = str(f.relative_to(root))
        for m in re.finditer(r"^\s*theorem\s+(\w+)", text, re.M):
            theorems[m.group(1)] = rel
        for m in re.finditer(r"(?<![\w.])(sorry|admit)(?![\w.])", text):
            sorry.append(f"{rel}: {m.group(1)}")
    return theorems, sorry


def load_world(root=ROOT):
    root = pathlib.Path(root)

    class W:
        pass

    w = W()
    w.root = root

    lh, ledger = read_tsv(root / "proofs/ledger.tsv")
    want_lh = ["id", "kind", "ref", "file", "count", "statement"]
    if lh != want_lh:
        raise SystemExit(f"[FAIL] proofs/ledger.tsv 表头应为 {want_lh}，实际 {lh}")
    w.ledger = ledger

    ph, promises = read_tsv(root / "proofs/promises.tsv")
    want_ph = ["id", "level", "status", "promise", "evidence"]
    if ph != want_ph:
        raise SystemExit(f"[FAIL] proofs/promises.tsv 表头应为 {want_ph}，实际 {ph}")
    for p in promises:
        p["evidence_list"] = [x.strip() for x in p["evidence"].split(",") if x.strip()]
    w.promises = promises

    w.discovered_kani = discover_kani(root)
    w.lean_theorems, w.lean_sorry = discover_lean(root)

    gates_toml = root / "gates.toml"
    w.gates = set(re.findall(r'name\s*=\s*"([^"]+)"', gates_toml.read_text(encoding="utf-8")))
    # 门禁名以 gates.toml 为准；若尚未收录则退而查 evidence.sh 的 run 行（迁移期宽容）
    ev = root / "scripts/evidence.sh"
    if ev.exists():
        w.gates |= set(re.findall(r"^run\s+(\S+)", ev.read_text(encoding="utf-8"), re.M))

    manifest_path = root / "crates/core/kani-list.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    w.kani_manifest = [n for names in manifest.get("harnesses", {}).values() for n in names]
    w.kani_versions = manifest

    results_path = root / "proofs/kani_results.tsv"
    w.kani_results = {}
    if results_path.exists():
        _, rows = read_tsv(results_path)
        for r in rows:
            w.kani_results[r["harness"]] = r["status"]

    csv_path = root / "lean/parity_table.csv"
    if csv_path.exists():
        rows = [ln for ln in csv_path.read_text(encoding="utf-8").splitlines() if ln.strip()]
        w.parity_rows = max(len(rows) - 1, 0)
    else:
        w.parity_rows = -1

    readme_path = root / "README.md"
    w.readme_path = readme_path
    w.readme = readme_path.read_text(encoding="utf-8") if readme_path.exists() else ""

    promises_doc = root / "docs/PROMISES.md"
    w.promises_doc = promises_doc.read_text(encoding="utf-8") if promises_doc.exists() else ""
    return w


def render_status(w):
    lines = [
        "<!-- proofs:begin (generated from proofs/promises.tsv + proofs/ledger.tsv by scripts/proof_check.py --write-readme; do not edit by hand) -->",
        "## 用户承诺与证明台账（自动生成 · `just proof-honesty` 机器核对）",
        "",
        "| ID | 用户承诺 | 层级 | 状态 | 证据 |",
        "|---|---|---|---|---|",
    ]
    for p in w.promises:
        promise = p["promise"].replace("|", "\\|")
        lines.append(
            f"| {p['id']} | {promise} | {p['level']} | {p['status']} | {', '.join(p['evidence_list'])} |"
        )
    by_status = {s: sum(1 for p in w.promises if p["status"] == s) for s in sorted(STATUSES)}
    by_kind = {k: sum(1 for r in w.ledger if r["kind"] == k) for k in sorted(LEDGER_KINDS)}
    lines += [
        "",
        (
            f"- 账本合计：承诺 {len(w.promises)} 条（PROVED {by_status['PROVED']} / TESTED {by_status['TESTED']} / "
            f"HEURISTIC {by_status['HEURISTIC']} / ASSUMED {by_status['ASSUMED']}）；证据 {len(w.ledger)} 条"
            f"（Kani {by_kind['kani']} / Lean {by_kind['lean']} / parity {by_kind['parity']} / "
            f"test {by_kind['test']} / gate {by_kind['gate']}）。"
        ),
        "- 诚实边界：`PROVED` 只表示「规则定好后实现忠实、执行无漏、代码健壮」（Kani 有界模型检查 + Lean 独立规格 + 穷举对账），**不证规则本身合法**；`HEURISTIC` 为规则/模式匹配层，不构成形式化保证。详见 `docs/PROMISES.md`。",
        END,
    ]
    return "\n".join(lines)


def extract_readme_block(readme):
    start = readme.find(BEGIN)
    if start < 0:
        return None
    end = readme.find(END, start)
    if end < 0:
        return None
    end += len(END)
    return readme[start:end]


def write_readme(root=ROOT):
    w = load_world(root)
    readme_path = w.readme_path
    block = render_status(w)
    text = readme_path.read_text(encoding="utf-8")
    cur = extract_readme_block(text)
    if cur is None:
        raise SystemExit("[FAIL] README.md 缺 <!-- proofs:begin ... --> / <!-- proofs:end --> 标记块")
    readme_path.write_text(text.replace(cur, block), encoding="utf-8")
    print("[ok] 已按台账重写 README.md 证明状态块")


def validate(w):
    errs = []
    ledger_ids = [r["id"] for r in w.ledger]
    if len(ledger_ids) != len(set(ledger_ids)):
        errs.append("ledger: 存在重复 id")
    by_id = {r["id"]: r for r in w.ledger}

    kani_ledger = {}
    for r in w.ledger:
        rid, kind, ref = r["id"], r["kind"], r["ref"]
        if kind not in LEDGER_KINDS:
            errs.append(f"ledger {rid}: 未知 kind `{kind}`")
            continue
        if not r["statement"].strip():
            errs.append(f"ledger {rid}: statement 为空（=没有可核对的命题）")
            continue
        if kind == "kani":
            where = w.discovered_kani.get(ref)
            if where is None:
                errs.append(f"ledger {rid}: kani harness `{ref}` 在源码中不存在")
            elif where != r["file"]:
                errs.append(f"ledger {rid}: harness `{ref}` 实际在 {where}，台账写 {r['file']}")
            if ref not in w.kani_manifest:
                errs.append(f"ledger {rid}: kani harness `{ref}` 未登记在 kani-list.json")
            if w.kani_results.get(ref) != "PASS":
                errs.append(f"ledger {rid}: kani harness `{ref}` 缺 PASS 记录（先跑 bash scripts/kani.sh）")
            kani_ledger[ref] = rid
        elif kind == "lean":
            where = w.lean_theorems.get(ref)
            if where is None:
                errs.append(f"ledger {rid}: lean theorem `{ref}` 在 lean/ 中不存在")
            elif where != r["file"]:
                errs.append(f"ledger {rid}: theorem `{ref}` 实际在 {where}，台账写 {r['file']}")
        elif kind == "parity":
            if ref != "lean-parity":
                errs.append(f"ledger {rid}: parity ref 应为 lean-parity，实际 `{ref}`")
            try:
                want = int(r["count"])
            except ValueError:
                errs.append(f"ledger {rid}: parity 行需要整型 count 列")
                continue
            if w.parity_rows != want:
                errs.append(
                    f"ledger {rid}: 声称 {want} 个组合，实际 lean/parity_table.csv 有 {w.parity_rows} 行数据"
                )
        elif kind == "gate":
            if ref not in w.gates:
                errs.append(f"ledger {rid}: 门禁 `{ref}` 不在 gates.toml / evidence.sh 中")
        elif kind == "test":
            fpath = w.root / r["file"]
            if not fpath.exists():
                errs.append(f"ledger {rid}: 测试文件 {r['file']} 不存在")
            elif not re.search(r"\bfn\s+" + re.escape(ref) + r"\s*\(", fpath.read_text(encoding="utf-8")):
                errs.append(f"ledger {rid}: 测试函数 `{ref}` 不在 {r['file']} 中")

    # 每个 Kani harness：源码 ↔ 清单 ↔ 台账 三方一致
    src_set = set(w.discovered_kani)
    man_set = set(w.kani_manifest)
    for h in sorted(src_set - man_set):
        errs.append(f"kani-list.json 漏登记 harness `{h}`（源码 {w.discovered_kani[h]}）")
    for h in sorted(man_set - src_set):
        errs.append(f"kani-list.json 幽灵 harness `{h}`（源码中不存在）")
    for h in sorted(src_set - set(kani_ledger)):
        errs.append(f"proofs/ledger.tsv 漏登记 Kani harness `{h}`")
    for s in w.lean_sorry:
        errs.append(f"lean 中出现禁止的假证明标记：{s}")

    # 承诺
    promise_ids = [p["id"] for p in w.promises]
    if len(promise_ids) != len(set(promise_ids)):
        errs.append("promises: 存在重复 id")
    referenced = set()
    for p in w.promises:
        pid, lvl, st = p["id"], p["level"], p["status"]
        if lvl not in LEVELS:
            errs.append(f"promise {pid}: 非法 level `{lvl}`")
        if st not in STATUSES:
            errs.append(f"promise {pid}: 非法 status `{st}`")
        if not p["promise"].strip():
            errs.append(f"promise {pid}: 承诺描述为空")
        ev = p["evidence_list"]
        if not ev:
            errs.append(f"promise {pid}: 没有任何证据")
        missing = [x for x in ev if x not in by_id]
        for x in missing:
            errs.append(f"promise {pid}: 引用了不存在的证据 id `{x}`")
        referenced.update(x for x in ev if x in by_id)
        if st == "PROVED":
            kinds = {by_id[x]["kind"] for x in ev if x in by_id}
            if not (kinds & {"kani", "lean"}):
                errs.append(f"promise {pid}: 标 PROVED 但没有任何 kani/lean 证据（只有 {sorted(kinds)}）")
        if pid not in w.promises_doc:
            errs.append(f"promise {pid}: docs/PROMISES.md 未提及该承诺 ID")
    for rid in ledger_ids:
        if rid not in referenced:
            errs.append(f"ledger {rid}: 孤儿证据（没有任何承诺引用）")

    # README 状态块新鲜度
    cur = extract_readme_block(w.readme)
    if cur is None:
        errs.append("README.md 缺 proofs:begin / proofs:end 标记块")
    elif cur != render_status(w):
        errs.append("README.md 证明状态块已过期：跑 python3 scripts/proof_check.py --write-readme")
    return errs


def selftest(w):
    """变异体自测：注入 7 类假证据/过期，断言检查器必须报错。"""
    cases = []

    def case(name, mutate, needle):
        mut = copy.deepcopy(w)
        mutate(mut)
        errs = validate(mut)
        hit = any(needle in e for e in errs)
        cases.append((name, hit, errs[:2]))

    def m_proved_without_formal(x):
        x.promises[0]["status"] = "PROVED"
        x.promises[0]["evidence_list"] = ["G01"]
        x.promises[0]["evidence"] = "G01"

    def m_ghost_kani(x):
        x.ledger.append(
            {"id": "K99", "kind": "kani", "ref": "proof_ghost", "file": "crates/core/tests/proofs_gate.rs", "count": "-", "statement": "x"}
        )

    def m_orphan_kani(x):
        x.discovered_kani["proof_injected_orphan"] = "crates/core/tests/proofs_gate.rs"

    def m_stale_readme(x):
        x.readme = x.readme.replace(
            extract_readme_block(x.readme) or "", "<!-- proofs:begin stale -->\nstale\n" + END
        )

    def m_parity_count(x):
        x.parity_rows += 1

    def m_sorry(x):
        x.lean_sorry = ["lean/GateSpec.lean: sorry"]

    def m_missing_doc(x):
        x.promises_doc = ""

    case("PROVED 只给 gate 证据必须拒", m_proved_without_formal, "没有任何 kani/lean 证据")
    case("幽灵 Kani harness 必须拒", m_ghost_kani, "在源码中不存在")
    case("未登记到源码的 Kani harness 必须拒", m_orphan_kani, "漏登记 harness")
    case("README 状态块过期必须拒", m_stale_readme, "已过期")
    case("parity 组合数对不上必须拒", m_parity_count, "实际 lean/parity_table.csv")
    case("Lean sorry 必须拒", m_sorry, "假证明标记")
    case("承诺未写进 PROMISES.md 必须拒", m_missing_doc, "未提及该承诺 ID")

    bad = 0
    for name, ok, sample in cases:
        print(f"[selftest] {'PASS' if ok else 'FAIL'}  {name}" + ("" if ok else f"  ← {sample}"))
        if not ok:
            bad += 1
    return bad


def main(argv):
    if "--write-readme" in argv:
        write_readme()
        return 0
    w = load_world()
    if "--selftest" in argv:
        bad = selftest(w)
        if bad:
            print(f"[FAIL] 自测有 {bad} 个变异体未被拦住")
            return 1
        print(f"[ok] 自测 {7} 个变异体全部被拦住")
    errs = validate(w)
    if errs:
        print(f"[FAIL] proof-honesty 检查失败（{len(errs)} 项）：")
        for e in errs:
            print("  -", e)
        return 1
    print(
        f"[ok] proof-honesty: {len(w.promises)} 条承诺 / {len(w.ledger)} 条证据 / "
        f"{len(w.discovered_kani)} 个 Kani harness / {len(w.lean_theorems)} 条 Lean 定理 —— 全部有据可查"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
