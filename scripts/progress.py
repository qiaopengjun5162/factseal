#!/usr/bin/env python3
"""进度计算 -> web/progress.json（看板动态读取）。
区分两个口径，避免误导：
- tasks：tasks.md 勾选（=任务清单完成度，**不等于可发布**）；
- release：docs/RELEASE_READINESS.md 勾选（=生产/发布就绪度，看板以它为准）；
并记录主分支（origin/main）commit 与是否已 released。"""
import re
import json
import subprocess
import datetime
import os

base = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def pct(d, t):
    return round(d * 100.0 / t, 1) if t else 0.0


def git(*args):
    try:
        return subprocess.check_output(["git", "-C", base, *args], stderr=subprocess.DEVNULL).decode().strip()
    except Exception:
        return ""


# --- tasks.md ---
tasks_path = os.path.join(base, ".codeartsdoer/specs/compliance_gate/tasks.md")
groups, cur = [], None
done = total = 0
if os.path.exists(tasks_path):
    for line in open(tasks_path, encoding="utf-8").read().splitlines():
        m = re.match(r"^##\s+(.+?)\s*$", line)
        if m:
            cur = {"name": m.group(1), "done": 0, "total": 0}
            groups.append(cur)
            continue
        c = re.match(r"^\s*- \[([ xX])\]\s*(.*)$", line)
        if c:
            total += 1
            if cur:
                cur["total"] += 1
            if c.group(1).lower() == "x":
                done += 1
                if cur:
                    cur["done"] += 1

# --- docs/RELEASE_READINESS.md (生产就绪) ---
rel_path = os.path.join(base, "docs/RELEASE_READINESS.md")
rd = rt = 0
ritems = []
if os.path.exists(rel_path):
    for line in open(rel_path, encoding="utf-8").read().splitlines():
        c = re.match(r"^\s*- \[([ xX])\]\s*(.*)$", line)
        if c:
            rt += 1
            d = c.group(1).lower() == "x"
            rd += 1 if d else 0
            name = re.sub(r"\*\*", "", c.group(2)).strip()
            ritems.append({"name": name[:90], "done": d})

branch = git("rev-parse", "--abbrev-ref", "HEAD") or "?"
commit = git("rev-parse", "--short", "origin/main") or git("rev-parse", "--short", "HEAD") or "?"
released = rt > 0 and rd == rt

data = {
    "tasks": {"done": done, "total": total, "pct": pct(done, total)},
    "release": {"done": rd, "total": rt, "pct": pct(rd, rt), "items": ritems},
    "branch": branch,
    "commit": commit,
    "released": released,
    "updated_at": datetime.datetime.now().strftime("%Y-%m-%d %H:%M"),
    "groups": [
        {"name": g["name"], "done": g["done"], "total": g["total"], "pct": pct(g["done"], g["total"])}
        for g in groups
        if g["total"] > 0
    ],
}
open(os.path.join(base, "web", "progress.json"), "w", encoding="utf-8").write(
    json.dumps(data, ensure_ascii=False, indent=2) + "\n"
)
print(
    f"tasks {done}/{total}={data['tasks']['pct']}% | "
    f"release {rd}/{rt}={data['release']['pct']}% released={released} "
    f"commit={commit}({branch}) -> web/progress.json"
)
