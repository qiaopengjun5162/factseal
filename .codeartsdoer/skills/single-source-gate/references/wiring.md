# 接线样例（gates.toml / coverage.toml / 钩子 / just / CI）

## gates.toml（唯一事实源）
```toml
[[gate]]
name = "fmt"
cmd  = "cargo fmt --all -- --check"
stage = "both"          # pre-commit + ci
scope = "all-files"
required = true

[[gate]]
name = "tests"
cmd  = "cargo test --locked"
stage = "ci"            # 仅 CI
scope = "all-files"
required = true

[[gate]]
name = "clippy"
cmd  = "cargo clippy --workspace --all-targets"
stage = "ci"
scope = "all-files"
required = false        # 非必需，仅告警
```

## coverage.toml（每个门禁一条负向样本）
```toml
[[coverage]]
gate = "fmt"
negative = "写入非 rustfmt 代码 → cargo fmt --check 应失败"
enforced_by = "cargo fmt"

[[coverage]]
gate = "tests"
negative = "破坏断言 → cargo test 应失败"
enforced_by = "cargo test"
```

## .githooks/pre-commit
```bash
#!/usr/bin/env bash
exec python3 "$(dirname "$0")/../scripts/gates.py" pre-commit
```
安装（唯一路径、可验证）：`git config core.hooksPath .githooks`，并断言 `git config --get core.hooksPath` == `.githooks`。

## just / Makefile
```
check:
	python3 scripts/gates.py ci
```

## CI（示例，--all-files 兜底 --no-verify）
```yaml
- name: gates (single source)
  run: python3 scripts/gates.py ci
```

## 为什么需要 gates.lock + CODEOWNERS
`gates.py` 以 `shell=True` 执行 `gates.toml` 的 `cmd`；若 PR 能同时改 `gates.toml` 和 `gates.lock`，CI 会执行其命令。
- `gates.lock`：命令集 sha256，改 `cmd` 必须 `--freeze` 显式重生成，制造一次可见变更。
- CODEOWNERS：对 `gates.toml`/`gates.lock`/CI 文件强制评审。
- 隔离 Runner：只读、无 secrets；勿用 `pull_request_target` 检出并执行 PR 代码。

## fail-closed 行为
- `gates.lock` 缺失或不匹配 → 运行器拒绝（非零退出）。
- 任一 `required` 门禁失败 → 非零退出。
- 未登记负向样本的门禁 / 孤儿样本 → `coverage_check.py` 失败。
