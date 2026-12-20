import os
import subprocess
import sys

import pytest

GATES_PY = os.path.join(os.path.dirname(os.path.dirname(__file__)), "scripts", "gates.py")


def write_gates(root):
    body = (
        '[[gate]]\nname = "ok"\ncmd = "true"\nstage = "both"\nrequired = true\n\n'
        '[[gate]]\nname = "bad"\ncmd = "false"\nstage = "ci"\nrequired = true\n'
    )
    with open(os.path.join(root, "gates.toml"), "w", encoding="utf-8") as f:
        f.write(body)


@pytest.mark.e2e
def test_e2e_freeze_then_run(tmp_path):
    root = str(tmp_path)
    write_gates(root)
    r = subprocess.run([sys.executable, GATES_PY, "--freeze"], cwd=root, capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    assert os.path.isfile(os.path.join(root, "gates.lock"))

    r = subprocess.run([sys.executable, GATES_PY, "pre-commit"], cwd=root, capture_output=True, text=True)
    assert r.returncode == 0, r.stdout + r.stderr
    assert "[gates:pre-commit]" in r.stdout

    r = subprocess.run([sys.executable, GATES_PY, "ci"], cwd=root, capture_output=True, text=True)
    assert r.returncode == 1, "ci 含必失败门禁应非零退出"
    assert "[FAIL] bad" in r.stdout