# single-source-gate

> 作者 / Author: **Paxon Qiao** · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · 仓库 / Repo: [factseal](https://github.com/qiaopengjun5162/factseal)

将仓库质量门禁收敛为「单一事实源」，让 **pre-commit 钩子 / `just check` / CI** 三处从同一份 `gates.toml` 派生执行，并用 `coverage.toml`（每门禁一条负向样本）+ `gates.lock`（命令集指纹锁）保证“门禁能红、且 PR 不能静默偷改命令”。

## 何时使用
- 仓库里门禁命令分散在 `.githooks`、`Makefile/Justfile`、CI 多处，容易漂移。
- 想证明“每个门禁都能失败”（负向样本对账），而不是只声明通过。
- 想让 `git commit --no-verify` 绕过的坏提交仍被 CI `--all-files` 拦下。
- 想让“改门禁命令”必须显式评审（指纹锁 + CODEOWNERS）。

## 组成
| 文件 | 作用 |
|---|---|
| `gates.toml` | 唯一门禁清单（name/cmd/stage/scope/required/desc） |
| `scripts/gates.py` | 按 stage 派生执行；`GATES_SCOPE`；`--list`/`--freeze`；执行前校验 `gates.lock` |
| `coverage.toml` | 每个门禁一条 `negative` 负向样本说明 |
| `scripts/coverage_check.py` | 门禁↔负向样本 1:1 对账（缺/孤儿都失败） |
| `gates.lock` | `gates.toml` 命令集 sha256 指纹 |
| `.githooks/pre-commit` | `exec python3 scripts/gates.py pre-commit` |

## 快速接线
```bash
# 1) 生成/更新指纹锁（改 gates.toml 的 cmd 后必须执行）
python3 scripts/gates.py --freeze
# 2) 本地钩子
git config core.hooksPath .githooks
# 3) 本地/CI 全量
python3 scripts/gates.py ci
# 4) 负向对账
python3 scripts/coverage_check.py
```

## fail-closed 原则
- 运行器先校验 `gates.lock`：`gates.toml` 的 `cmd` 变更但未 `--freeze` → 直接拒绝执行。
- 任一 `required` 门禁失败 → 非零退出；`required=false` 仅告警。
- 钩子可被 `--no-verify` 绕过，故 CI 必须无条件跑 `gates.py ci`（`--all-files`）兜底。
- 对 `gates.toml`/`gates.lock`/CI 文件设 CODEOWNERS；在只读、无 secrets 的隔离 Runner 运行 PR 门禁。

## 资源
- `scripts/gates.py`、`scripts/coverage_check.py`
- `references/wiring.md`（样例与接线片段）

## 许可
见 `LICENSE.txt`。
