#!/usr/bin/env python3
"""MCP stdio 真实联调（8.1-8.4）：驱动真实 factseal mcp 进程，验证 initialize/tools/list/
tools/call 的拦截与放行，并输出「Proof passed + 钩子生效 + 红拦」同框验收物。
3 个客户端（claude/cursor/codearts）配置由 `factseal integrate` 打印并收录。fail-closed：任一不符即非零。"""
import json
import pathlib
import subprocess
import sys

BIN = "./target/debug/factseal"


def main():
    reqs = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
        {"jsonrpc": "2.0", "id": 3, "method": "tools/call",
         "params": {"name": "guard_cmd", "arguments": {"command": "rm -rf /"}}},
        {"jsonrpc": "2.0", "id": 4, "method": "tools/call",
         "params": {"name": "guard_cmd", "arguments": {"command": "echo hi"}}},
        {"jsonrpc": "2.0", "id": 5, "method": "tools/call",
         "params": {"name": "guard_file", "arguments": {"action": "read", "path": ".env"}}},
    ]
    inp = "\n".join(json.dumps(r) for r in reqs) + "\n"
    r = subprocess.run([BIN, "mcp"], input=inp, capture_output=True, text=True)
    objs = {}
    for line in r.stdout.splitlines():
        try:
            o = json.loads(line)
        except Exception:
            continue
        if isinstance(o.get("id"), int):
            objs[o["id"]] = o

    errs = []

    def need(cond, msg):
        if not cond:
            errs.append(msg)

    need(objs.get(1, {}).get("result", {}).get("protocolVersion") == "2024-11-05", "initialize")
    tools = objs.get(2, {}).get("result", {}).get("tools") or []
    need(any(t.get("name") == "guard_cmd" for t in tools), "tools/list 缺 guard_cmd")
    need(objs.get(3, {}).get("result", {}).get("isError") is True, "guard_cmd rm -rf / 未拦截")
    need(objs.get(4, {}).get("result", {}).get("isError") is False, "guard_cmd echo hi 未放行")
    need(objs.get(5, {}).get("result", {}).get("isError") is True, "guard_file .env 未拦截")

    pr = subprocess.run(["python3", "scripts/proof_receipt.py", "verify"], capture_output=True, text=True)
    need(pr.returncode == 0, "proof_receipt verify 未通过")
    cl = subprocess.run([BIN, "decide", "refund", "5000000"], capture_output=True, text=True)
    need("BLOCK" in cl.stdout, "CLI 大额退款未 BLOCK")

    integrations = {}
    for c in ["claude", "cursor", "codearts"]:
        ig = subprocess.run([BIN, "integrate", c], capture_output=True, text=True)
        integrations[c] = ig.stdout.strip()
        need(bool(ig.stdout.strip()), "integrate " + c + " 无输出")

    rep = [
        "=== MCP stdio 真实联调验收物（非模拟进程；8.1-8.4）===",
        "1) Proof passed: " + ("OK" if pr.returncode == 0 else "FAIL") + "（proof_receipt verify）",
        "2) 钩子生效: guard_cmd 'rm -rf /' -> isError="
        + str(objs.get(3, {}).get("result", {}).get("isError")),
        "   放行对照: guard_cmd 'echo hi' -> isError="
        + str(objs.get(4, {}).get("result", {}).get("isError")),
        "   敏感路径: guard_file read .env -> isError="
        + str(objs.get(5, {}).get("result", {}).get("isError")),
        "3) 红拦同框: CLI decide refund 5000000 -> " + ("BLOCK" if "BLOCK" in cl.stdout else "??"),
        "",
        "--- Claude 集成配置 ---", integrations["claude"],
        "--- Cursor 集成配置 ---", integrations["cursor"],
        "--- 码道 集成配置 ---", integrations["codearts"],
        "",
        "RESULT: " + ("PASS" if not errs else "FAIL " + str(errs)),
    ]
    text = "\n".join(rep) + "\n"
    pathlib.Path("proofs/mcp-conformance-report.txt").write_text(text, encoding="utf-8")
    print(text)
    return 0 if not errs else 1


if __name__ == "__main__":
    sys.exit(main())
