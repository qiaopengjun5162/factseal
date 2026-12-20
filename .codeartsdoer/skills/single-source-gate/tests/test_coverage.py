import os

import pytest

import coverage_check


def wr(root, name, entries):
    with open(os.path.join(root, name), "w", encoding="utf-8") as f:
        f.write(entries)


def gates_toml(names):
    out = []
    for n in names:
        out.append('[[gate]]\nname = "%s"\ncmd = "true"\nstage = "ci"\nrequired = true\n' % n)
    return "\n".join(out)


def coverage_toml(names):
    out = []
    for n in names:
        out.append('[[coverage]]\ngate = "%s"\nnegative = "破坏 %s → 应失败"\n' % (n, n))
    return "\n".join(out)


@pytest.mark.unit
def test_one_to_one_ok(tmp_path):
    root = str(tmp_path)
    wr(root, "gates.toml", gates_toml(["a", "b"]))
    wr(root, "coverage.toml", coverage_toml(["a", "b"]))
    assert coverage_check.check(root) == 0


@pytest.mark.unit
def test_missing_sample_fails(tmp_path):
    root = str(tmp_path)
    wr(root, "gates.toml", gates_toml(["a", "b"]))
    wr(root, "coverage.toml", coverage_toml(["a"]))
    assert coverage_check.check(root) == 1


@pytest.mark.unit
def test_orphan_sample_fails(tmp_path):
    root = str(tmp_path)
    wr(root, "gates.toml", gates_toml(["a"]))
    wr(root, "coverage.toml", coverage_toml(["a", "c"]))
    assert coverage_check.check(root) == 1