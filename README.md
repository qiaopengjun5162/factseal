# 鉴真 · 合规闸门（FactSeal Guard）

AI 执行敏感操作前，先过一道**用形式化证明过的合规/安全闸门**——违规当场拦截、合规放行、全程可复核留痕。三端（CLI / MCP / Web-WASM）同一份 Rust 核心。

## 能力
- **判定** `decide` / **收据** `receipt [--json]`（[已机械验证/依赖假设/不覆盖] + 版本化封签）
- **声明式策略** `decide-policy policy.toml`（退款上限 / 白名单 / 危险命令可配）
- **危险命令** `guard-cmd`（命令链拆分 + 语义解析：识破 sudo/env/nohup/bash -c）
- **数据外泄流** `guard-flow`（读敏感→外发拦截）
- **敏感文件** `guard-file`（read/write/edit/delete 访问 .env/.ssh/.git/hooks 等→BLOCK）
- **MCP 执行前钩子** `mcp`（stdio JSON-RPC，5 工具：gate_decide/guard_cmd/guard_flow/guard_file/gate_receipt）
- **一键集成** `integrate claude|cursor|codearts`（打印 MCP 配置）
- **Web 三屏** + Rust→WASM 本地判定 + 判定收据卡片（可复制 JSON）+ evidence 徽章
- `check`/`audit`/`seal`/`verify`（旧事实核验，保留）

## 三层验证网（缺一有洞）
- **测试**：`cargo nextest run`（判定/命令/数据流/文件/对账/golden）
- **Kani**（运行时安全）：`cd crates/core && CARGO_TARGET_DIR=/tmp/k cargo kani`
- **Lean**（规格正确）：`cd lean && lake build && lake exe parity` + 对账 `cargo test -p factseal-core --test rule_parity`

> 诚实边界：形式化只证"规则一旦人定好，实现忠实、执行无漏、代码健壮"，**不证规则本身合法合规**（归合规官/法务）。详见 `docs/THREAT_MODEL.md`。

## 差异化（vs 同类）
同类（cc-safety-net/avakill/laya-guard/invariant）是"规则/ML 拦截"；factseal = 规则拦截 **+ 形式化证明 + 可复核收据 + 三端一致封签 + evidence 门禁**。详见 `docs/COMPETITIVE.md`。

## 目录
`crates/{core,evidence,cli,web-wasm}` · `lean/` · `web/` · `benchmarks/` · `scripts/` · `docs/` · `.codeartsdoer/skills/rust-verified-gate`（沉淀的方法 skill）

## 快速开始
```bash
cargo build --offline
cargo nextest run --offline                 # 测试
./target/debug/factseal demo                # 一拦一放 + 审计链
./target/debug/factseal receipt refund 50000 --json
./target/debug/factseal guard-cmd "sudo rm -rf /"
cd web && python3 -m http.server 8765       # 浏览器开 127.0.0.1:8765
just evidence                               # 出一份 evidence.json（门禁证据）
```

## 质量门禁
`gates.toml`：tests / golden / lean-parity / three-way-e2e / guard-e2e（`just evidence` 一键跑，产 `evidence.json`）。
