#!/usr/bin/env python3
"""单一门禁事实源运行器：从 gates.toml 读清单，按 stage 派生执行，并用 gates.lock 指纹锁防静默改命令。
用法：gates.py <pre-commit|ci|all> [--list] [--freeze]
- pre-commit：stage∈{pre-commit,both}，GATES_SCOPE=staged；
- ci：stage∈{ci,both}，GATES_SCOPE=all-files；fail-closed（required 失败即非零退出）。
"""
import hashlib
import json
import os
import subprocess
import sys
import tomllib


def load_gates(root):
    with open(os.path.join(root, "gates.toml"), "rb") as f:
        return tomllib.load(f).get("gate", [])


def cmd_fingerprint(gates):
    return hashlib.sha256("\n".join(sorted(g["cmd"] for g in gates)).encode()).hexdigest()


def verify_lock(root, gates):
    lock = os.path.join(root, "gates.lock")
    if not os.path.isfile(lock):
        return False, "缺 gates.lock（运行 gates.py --freeze 生成）"
    rec = json.load(open(lock, encoding="utf-8"))
    if rec.get("sha256") != cmd_fingerprint(gates):
        return False, "gates.toml 的 cmd 已变更但 gates.lock 未更新（请审查后 --freeze）"
    return True, ""


def freeze(root, gates):
    with open(os.path.join(root, "gates.lock"), "w", encoding="utf-8") as f:
        json.dump({"sha256": cmd_fingerprint(gates)}, f, ensure_ascii=False, indent=2)
        f.write("\n")


def run(root, stage):
    gates = load_gates(root)
    ok, msg = verify_lock(root, gates)
    if not ok:
        print("[gates][FAIL]", msg)
        return 1
    env = dict(os.environ)
    env["GATES_SCOPE"] = "staged" if stage == "pre-commit" else "all-files"
    failed = []
    for g in gates:
        gs = g.get("stage", "both")
        if stage != "all" and gs not in (stage, "both"):
            continue
        name, cmd = g["name"], g["cmd"]
        required = g.get("required", True)
        print("== [%s] %s" % (name, cmd))
        # shell=True 便于门禁命令；用 gates.lock + CODEOWNERS 防 PR 静默改命令。
        rc = subprocess.run(cmd, shell=True, cwd=root, env=env).returncode
        if rc != 0:
            if required:
                failed.append(name)
                print("[FAIL]", name)
            else:
                print("[warn]", name)
    print("[gates:%s] failed=%d" % (stage, len(failed)))
    return 1 if failed else 0


def main(argv):
    root = os.getcwd()
    stage = argv[1] if len(argv) > 1 else "all"
    gates = load_gates(root)
    if "--list" in argv:
        for g in gates:
            print("%s\tstage=%s" % (g["name"], g.get("stage", "both")))
        return 0
    if "--freeze" in argv:
        freeze(root, gates)
        print("[gates] wrote gates.lock")
        return 0
    return run(root, stage)


if __name__ == "__main__":
    sys.exit(main(sys.argv))