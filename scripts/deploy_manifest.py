#!/usr/bin/env python3
"""部署 manifest 单一事实源校验（17.4 / R-PCLI-1 / R-QOS-2）。fail-closed：
- `--check`（默认，用于门禁）：结构校验（字段/存储枚举/health 以 / 开头/rollback 脚本存在/commit 40hex）。
- `--reviewed`（部署前）：另要求 manifest.commit == 当前 git HEAD（reviewed-commit 部署准入）。
"""
import json
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAN = pathlib.Path(os.environ["DEPLOY_MANIFEST"]) if os.environ.get("DEPLOY_MANIFEST") else ROOT / "deploy/manifest.local.json"
REQ = ["env", "commit", "storage", "db", "addr", "health", "backup_dir", "rollback"]


def main():
    strict = "--reviewed" in sys.argv
    if not MAN.exists():
        print("[manifest][FAIL] 缺 deploy/manifest.local.json")
        return 1
    m = json.loads(MAN.read_text(encoding="utf-8"))
    err = 0
    for k in REQ:
        if k not in m or (isinstance(m[k], str) and not m[k].strip()):
            print(f"[manifest][FAIL] 缺字段 {k}")
            err = 1
    if m.get("storage") not in {"sqlite", "postgres"}:
        print(f"[manifest][FAIL] storage 非法：{m.get('storage')}")
        err = 1
    if not re.fullmatch(r"[0-9a-f]{40}", str(m.get("commit", ""))):
        print("[manifest][FAIL] commit 非 40 位十六进制")
        err = 1
    health = m.get("health")
    if not isinstance(health, list) or not health or not all(
        isinstance(h, str) and h.startswith("/") for h in health
    ):
        print("[manifest][FAIL] health 须为以 / 开头的路径列表")
        err = 1
    if not (ROOT / m.get("rollback", "")).is_file():
        print(f"[manifest][FAIL] rollback 脚本不存在：{m.get('rollback')}")
        err = 1
    if "artifact_sha256" not in m:
        print("[manifest][FAIL] 缺字段 artifact_sha256（产物需与 provenance 绑定）")
        err = 1
    elif strict and not re.fullmatch(r"[0-9a-f]{64}", str(m.get("artifact_sha256", ""))):
        print("[manifest][FAIL] 部署准入：artifact_sha256 须为 64 位小写十六进制（与 provenance 绑定）")
        err = 1
    if strict:
        head = subprocess.run(
            ["git", "rev-parse", "HEAD"], capture_output=True, text=True, cwd=ROOT
        ).stdout.strip()
        if m.get("commit") != head:
            print(f"[manifest][FAIL] 部署准入失败：manifest.commit={m.get('commit')} != HEAD={head}")
            err = 1
    if err:
        return 1
    print("[manifest][ok] manifest 结构" + ("且 reviewed commit 匹配" if strict else "合法"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
