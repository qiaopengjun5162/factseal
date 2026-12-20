---
name: single-source-gate
description: '把仓库质量门禁收敛成「单一事实源」并强制三处同源执行，防止本地钩子/just/CI 命令集漂移与 --no-verify 绕过。Use when a repo needs: (1) one canonical gates list driving pre-commit hooks, `just check`, and CI; (2) a negative-sample coverage ledger so every gate is provably able to fail; (3) a config fingerprint lock so a PR cannot silently rewrite the gate commands executed by CI; (4) fail-closed gate wiring. Triggers on "gates.toml", "single source of truth gate", "门禁单一事实源", "pre-commit/CI 同源", "coverage negative samples", "防 --no-verify", "gate lock".'
metadata:
  id: "3f9c1a2b-7d4e-4c8a-9b6f-1a2d3c4e5f60"
  version: "1.0.0"
  author: "Paxon Qiao"
  author_email: "qiaopengjun0@gmail.com"
  github: "https://github.com/qiaopengjun5162"
  repository: "https://github.com/qiaopengjun5162/factseal"
  license: "Apache-2.0"
---

# Single Source Gate（门禁单一事实源）

## Overview

把一个仓库的质量门禁收敛为**一份 `gates.toml` 清单**，由 `scripts/gates.py` 按阶段派生执行；本地 `.githooks`、`just check`、CI 三处**同源**调用，避免清单三份各写一套而漂移。再用 `coverage.toml`（每个门禁一条负向样本）证明“门禁能红”，用 `gates.lock` 指纹锁 + CODEOWNERS 防 PR 静默改写门禁命令。全部 fail-closed：任一必需门禁失败即非零退出。

## 落地步骤（按顺序）

1. **建单一清单 `gates.toml`**：每项 `name` / `cmd` / `stage`(pre-commit|ci|both) / `scope` / `required` / `desc`。命令集只在这里出现一次。
2. **放入运行器 `scripts/gates.py`**（本 skill `scripts/gates.py`）：按 stage 过滤；pre-commit 时 `GATES_SCOPE=staged`，ci 时 `all-files`；先校验 `gates.lock` 指纹再执行。
3. **三处同源接线**：`.githooks/pre-commit` → `python3 scripts/gates.py pre-commit`；`just check` → `python3 scripts/gates.py ci`；CI（如 `.github/workflows/ci.yml`）→ `python3 scripts/gates.py ci`。
4. **负向对账 `coverage.toml`**：每个门禁登记一条 `negative`（说明如何让它变红），用 `scripts/coverage_check.py` 双向校验（缺样本/孤儿都失败）。
5. **指纹锁 `gates.lock` + CODEOWNERS**：`python3 scripts/gates.py --freeze` 生成；改 `cmd` 必须显式重生成，否则运行器拒绝；对 `gates.toml`/`gates.lock`/CI 文件设 CODEOWNERS，并在隔离 Runner 跑 PR。
6. **install 可验证**：`git config core.hooksPath .githooks` 并断言等于该值；本地钩子只是快速反馈，`--no-verify` 由 CI 全量兜底。

## 校验要点

- `gates.py --list` 应打印全部门禁与 stage。
- `gates.py ci` 与 `.githooks`、`just check` 跑的是**同一份** `gates.toml`。
- `coverage_check.py` 返回 0 表示“门禁↔负向样本一一对应”。
- 篡改 `gates.lock` 或改 `cmd` 未 `--freeze` → 运行器 fail-closed。

## Resources

- `scripts/gates.py`：单一事实源运行器（stage 派生、lock 校验、--list/--freeze）。
- `scripts/coverage_check.py`：门禁↔负向样本双向对账。
- `references/wiring.md`：`gates.toml`/`coverage.toml` 样例与钩子/just/CI 接线片段、CODEOWNERS 与 fail-closed 说明。
