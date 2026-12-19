#!/usr/bin/env python3
"""单一门禁事实源运行器（19.8 / E10）。
从 `gates.toml` 读取门禁清单，按 stage 过滤并执行：
  python3 scripts/gates.py <pre-commit|ci|all> [--list]
- pre-commit：仅跑 stage∈{pre-commit,both}，GATES_SCOPE=staged（只查暂存文件）；
- ci：跑 stage∈{ci,both}，GATES_SCOPE=all-files（--all-files 兜底 --no-verify）；
本地钩子 / `just check` / CI 全部调用本运行器 => 三处同源，消除命令集漂移。"""

import os
import subprocess
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load_gates():
    with open(os.path.join(ROOT, "gates.toml"), "rb") as f:
        return tomllib.load(f).get("gate", [])


def main(argv):
    stage = argv[1] if len(argv) > 1 else "all"
    gates = load_gates()
    if "--list" in argv:
        for g in gates:
            print(
                f"{g['name']:16} stage={g.get('stage', 'both'):11} "
                f"scope={g.get('scope', 'all-files'):10} required={str(g.get('required', True)):5} :: {g.get('desc', '')}"
            )
        return 0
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