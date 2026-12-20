#!/usr/bin/env python3
"""单一门禁事实源运行器（19.8 / E10）。
从 `gates.toml` 读取门禁清单，按 stage 过滤并执行：
  python3 scripts/gates.py <pre-commit|ci|all> [--list] [--freeze]
- pre-commit：仅跑 stage∈{pre-commit,both}，GATES_SCOPE=staged（只查暂存文件）；
- ci：跑 stage∈{ci,both}，GATES_SCOPE=all-files（--all-files 兜底 --no-verify）；
- --freeze：重生成 gates.lock（gates.toml 的 cmd 变更须显式执行；配合 CODEOWNERS 防 PR 注入）。
本地钩子 / `just check` / CI 全部调用本运行器 => 三处同源，消除命令集漂移。"""

import hashlib
import json
import os
import subprocess
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOCK = os.path.join(ROOT, "gates.lock")


def load_gates():
    with open(os.path.join(ROOT, "gates.toml"), "rb") as f:
        return tomllib.load(f).get("gate", [])


def cmd_fingerprint(gates):
    # 指纹覆盖门禁完整定义（name/cmd/stage/scope/required），
    # 防止仅改 required/stage/scope 或增删门禁而绕过锁校验（单一事实源完整性）。
    recs = sorted(
        f"{g.get('name','')}\t{g['cmd']}\t{g.get('stage','both')}\t"
        f"{g.get('scope','all-files')}\t{g.get('required', True)}"
        for g in gates
    )
    return hashlib.sha256("\n".join(recs).encode()).hexdigest()


def verify_lock(gates):
    if not os.path.isfile(LOCK):
        print(
            "[gates][FAIL] 缺 gates.lock（运行 python3 scripts/gates.py --freeze 生成；"
            "变更 gates.toml cmd 须显式重生成，配合 CODEOWNERS 防 PR 注入）"
        )
        return False
    rec = json.load(open(LOCK, encoding="utf-8"))
    if rec.get("sha256") != cmd_fingerprint(gates):
        print(
            "[gates][FAIL] gates.toml 的 cmd 已变更但 gates.lock 未更新"
            "（防 PR 静默改门禁命令；请审查后 gates.py --freeze）"
        )
        return False
    return True


def freeze(gates):
    with open(LOCK, "w", encoding="utf-8") as f:
        json.dump({"sha256": cmd_fingerprint(gates)}, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print("[gates] gates.lock 已更新")
    return 0


def main(argv):
    stage = argv[1] if len(argv) > 1 else "all"
    gates = load_gates()
    if "--list" in argv:
        for g in gates:
            print(
                f"{g['name']:16} stage={g.get('stage', 'both'):11} "
                f"scope={g.get('scope', 'all-files'):10} "
                f"required={str(g.get('required', True)):5} :: {g.get('desc', '')}"
            )
        return 0
    if "--freeze" in argv:
        return freeze(gates)
    if not verify_lock(gates):
        return 1
    env = dict(os.environ)
    env["GATES_SCOPE"] = "staged" if stage == "pre-commit" else "all-files"
    ran, failed = [], []
    for g in gates:
        gs = g.get("stage", "both")
        if stage != "all" and gs not in (stage, "both"):
            continue
        name, cmd = g["name"], g["cmd"]
        required = g.get("required", True)
        print(f"\n== [{name}] {cmd}")
        rc = subprocess.run(cmd, shell=True, cwd=ROOT, env=env).returncode
        ran.append(name)
        if rc != 0:
            if required:
                failed.append(name)
                print(f"[FAIL] {name}")
            else:
                print(f"[warn] {name}（非必需，不阻断）")
    print(f"\n[gates:{stage}] ran={len(ran)} failed={len(failed)}")
    if failed:
        print("FAILED:", failed)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
