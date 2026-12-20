# Playbook（样例与脚本骨架）

## 1) deploy manifest（单一事实源）
```json
{
  "env": "prod",
  "commit": "0123456789abcdef0123456789abcdef01234567",
  "artifact": "dist/app",
  "artifact_sha256": "…",
  "storage": "postgres",
  "addr": "0.0.0.0:8099",
  "health": ["/healthz", "/readyz"],
  "backup_dir": ".backups",
  "rollback": "scripts/rollback.sh"
}
```
- `commit` 必须是被评审的 SHA；`artifact_sha256` 由发布步骤写入。
- 结构与枚举校验放门禁（不需要 HEAD 匹配）；`--reviewed` 才断言 `commit == HEAD`（避免随每次提交抖动）。

## 2) preflight 六闸（`scripts/preflight.sh <op>`）
```bash
op="${1:?usage: preflight.sh <migrate|upgrade|release|rollback>}"
fail=0
# 1 manifest 结构
python3 scripts/validate_manifest.py || fail=1
# 2 reviewed-commit 准入
python3 scripts/validate_manifest.py --reviewed || fail=1
# 3 构建来源 + 证明收据新鲜
python3 scripts/provenance.py verify || fail=1
python3 scripts/proof_receipt.py verify || fail=1
# 4 备份目录可写
mkdir -p .backups && [ -w .backups ] || fail=1
# 5 操作脚本存在（按 op 映射）
case "$op" in release) [ -f scripts/release.sh ] || fail=1;; upgrade) [ -f scripts/upgrade.sh ] || fail=1;; rollback) [ -f scripts/rollback.sh ] || fail=1;; migrate) [ -f scripts/migrate.* ] || fail=1;; esac
# 6 无法判定 → 失败
[ "$fail" -eq 0 ] || { echo "preflight 未过，禁止 $op"; exit 1; }
```

## 3) DRY 彩排（`scripts/dry_run.sh <op>`）
- 跑 preflight；打印计划步骤；记录 **生产零变更指纹**（如 `git ls-files -s | … | sha256` 前后一致）；写 `out/dry-run-report.txt`；preflight 不过则报告 FAIL 且不部署。

## 4) 读回校验（动作后）
- GET `/readyz`（含 `backend`）、GET `/audit` 校验链、关键数据校验；任一不符 → 执行 `rollback`。

## 5) certify-strict（三方绑定）
- 计算产物 sha256；`provenance.py verify` 校验 `Cargo.lock/工具链/registry 摘要` 与 receipt `source_hash`；`artifact_sha256` 必须与 manifest/发布记录一致；来源不明或无收据 → 拒绝发布（debug 可标注放行）。

## 6) 只读 monitor / canary
```bash
monitor.sh <base>   # GET /healthz /readyz /alerts /metrics
canary.sh  <base>   # GET /readyz 必须 ready 且 /alerts 为空
```
- 仅 GET；不带特权键；不写数据。

## 陷阱
- 脚本/钩子可 `--no-verify` 绕过 → CI/流水线须无条件跑 preflight。
- 以 `shell=True` 执行配置里的命令会引入“配置即命令”风险 → 用配置指纹锁 + CODEOWNERS + 隔离 Runner。
- 不要用 `pull_request_target` 检出并执行 PR 代码。
