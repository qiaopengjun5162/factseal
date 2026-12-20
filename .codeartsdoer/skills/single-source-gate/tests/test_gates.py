import json
import os

import pytest

import gates


def write_gates(root, gates_list):
    lines = []
    for g in gates_list:
        lines.append("[[gate]]")
        for k, v in g.items():
            if isinstance(v, bool):
                vv = "true" if v else "false"
            else:
                vv = '"' + str(v) + '"'
            lines.append("%s = %s" % (k, vv))
    with open(os.path.join(root, "gates.toml"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")


@pytest.mark.unit
def test_fingerprint_and_lock(tmp_path):
    root = str(tmp_path)
    write_gates(root, [{"name": "a", "cmd": "true", "stage": "both", "required": True}])
    gs = gates.load_gates(root)
    assert len(gs) == 1
    fp = gates.cmd_fingerprint(gs)
    assert fp == gates.cmd_fingerprint(gs)
    gates.freeze(root, gs)
    ok, msg = gates.verify_lock(root, gs)
    assert ok, msg
    # 篡改 lock → 拒绝
    lock = os.path.join(root, "gates.lock")
    rec = json.load(open(lock, encoding="utf-8"))
    rec["sha256"] = "deadbeef"
    json.dump(rec, open(lock, "w", encoding="utf-8"))
    ok, _ = gates.verify_lock(root, gs)
    assert not ok


@pytest.mark.unit
def test_run_stage_filtering(tmp_path):
    root = str(tmp_path)
    write_gates(
        root,
        [
            {"name": "ok", "cmd": "true", "stage": "both", "required": True},
            {"name": "bad", "cmd": "false", "stage": "ci", "required": True},
        ],
    )
    gates.freeze(root, gates.load_gates(root))
    # pre-commit 不跑 ci-only 的 bad → 通过
    assert gates.run(root, "pre-commit") == 0
    # ci 跑 bad → 失败
    assert gates.run(root, "ci") == 1


@pytest.mark.unit
def test_non_required_failure_does_not_fail(tmp_path):
    root = str(tmp_path)
    write_gates(root, [{"name": "warn", "cmd": "false", "stage": "ci", "required": False}])
    gates.freeze(root, gates.load_gates(root))
    assert gates.run(root, "ci") == 0