#!/usr/bin/env python3
"""从 tasks.md 的勾选自动计算项目进度 -> web/progress.json（看板动态读取）。"""
import re, json, subprocess, datetime, os

base = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tasks = os.path.join(base, ".codeartsdoer/specs/compliance_gate/tasks.md")
lines = open(tasks, encoding="utf-8").read().splitlines()

groups, cur = [], None
done = total = 0
for line in lines:
    m = re.match(r'^##\s+(.+?)\s*$', line)
    if m:
        cur = {"name": m.group(1), "done": 0, "total": 0}
        groups.append(cur)
        continue
    c = re.match(r'^\s*- \[([ xX])\]\s*(.*)$', line)
    if c:
        total += 1
        if cur:
            cur["total"] += 1
        if c.group(1).lower() == "x":
            done += 1
            if cur:
                cur["done"] += 1

def pct(d, t):
    return round(d * 100.0 / t, 1) if t else 0.0

try:
    commit = subprocess.check_output(["git", "-C", base, "rev-parse", "--short", "HEAD"]).decode().strip()
except Exception:
    commit = "?"

data = {
    "done": done,
    "total": total,
    "pct": pct(done, total),
    "commit": commit,
    "updated_at": datetime.datetime.now().strftime("%Y-%m-%d %H:%M"),
    "groups": [
        {"name": g["name"], "done": g["done"], "total": g["total"], "pct": pct(g["done"], g["total"])}
        for g in groups if g["total"] > 0
    ],
}
open(os.path.join(base, "web", "progress.json"), "w", encoding="utf-8").write(
    json.dumps(data, ensure_ascii=False, indent=2)
)
print(f"progress: {done}/{total} = {data['pct']}%  commit={commit}  -> web/progress.json")
