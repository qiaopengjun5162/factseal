# 变更路由索引（CHANGE ROUTING · 25.3）

「改 X → 需同步哪些文档/门禁/证据」的最小机读路由。用于机械发现「改了却忘了同步」。纪律见 `docs/PACKAGE_CONTRACT.md`、`./target/debug/factseal-xtask registry-check`。

<!-- change-routing:begin -->
```json
[
  { "change": "core/src(gate/policy/redact/cmdguard/flowguard/rules/deobfuscate/policystate)", "sync": ["proofs/proof-receipt.json(source_hash)", "proofs/reachability.json", "web/evidence.json", "golden", "kani_list(若新增 harness)"] },
  { "change": "evidence/src", "sync": ["proofs/proof-receipt.json(source_hash)", "docs/PROOF_CHAIN.md(如链语义变)", "golden"] },
  { "change": "service/src", "sync": ["web/evidence.json(source_hash)", "scripts/storage_parity 若存储变", "docs/DEPLOY.md 若端点/探针变"] },
  { "change": "web-wasm/src 或 web/pkg", "sync": ["web/integrity.json", "web/pure_shell_check", "web/web.test"] },
  { "change": "gates.toml / coverage.toml", "sync": ["coverage.toml 负向样本一一对应", "scripts/proof_honesty.sh 若纳入 proof", "ci.yml(gates.py ci)"] },
  { "change": "lean/*.lean 或 proofs/*.tsv", "sync": ["./target/debug/factseal-xtask proof-check --write-readme", "proofs/ROADMAP.md", "docs/PROOF_CHAIN.md"] },
  { "change": "deploy/* 或 scripts/{release,start,stop,upgrade,rollback}", "sync": ["docs/DEPLOY.md", "deploy manifest(preflight)", "gen_integrity(release)"] },
  { "change": "registry/components.toml 或 docs/PACKAGE_CONTRACT.md", "sync": ["./target/debug/factseal-xtask registry-check", "docs/BLAST_RADIUS.md(如边界变)"] }
]
```
<!-- change-routing:end -->

## 使用

- 提交前按上表核对待同步项；`scripts/proof_honesty.sh`/`gates.py` 已能捕获多数「忘了重签/重生成」的失效。
- 机读块供后续 `change_routing_check`（可选）校验「被改组件是否命中需同步项」。
