# 鉴真·合规闸门 —— 统一任务入口（借鉴 roselet justfile 的组织方式）

# 列出所有任务
default:
	@just --list

# 构建（离线、零依赖）
build:
	cargo build --offline

# 测试（nextest，更快更清晰）
test:
	cargo nextest run --offline

# 测试（cargo 原生，含 doc-test）
test-cargo:
	cargo test --offline

# Kani 有界模型检查（必须换 target 目录规避沙箱）
kani:
	cd crates/core && CARGO_TARGET_DIR=/tmp/factseal-kani cargo kani

# Lean：编译独立规格 + 生成穷举对账表
lean-build:
	cd lean && lake build

parity-table:
	cd lean && lake exe parity > parity_table.csv

# Lean 规格 <-> Rust 实现 逐组合对账
parity:
	cargo test -p factseal-core --offline --test rule_parity

# 生成 Web 用 WASM（wasm-pack --target web -> web/pkg）
wasm:
	wasm-pack build crates/web-wasm --target web --out-dir web/pkg --release

# 生成 node 测试/e2e 用 WASM（--target nodejs -> web/pkg-node）
wasm-node:
	wasm-pack build crates/web-wasm --target nodejs --out-dir web/pkg-node --release

# 三端一致性验证（CLI == MCP == WASM 判定 + 封签）
e2e:
	node scripts/e2e_parity.js

# Golden 回归门禁（判定 + 封签零退步，借鉴 chime replay-gate）
golden:
	cargo test -p factseal-cli --offline --test golden_decisions

# 重录 golden 基准（判定/封签有意变更后显式录制，借鉴 tensa golden-record）
golden-record:
	FACTSEAL_GOLDEN_RECORD=1 cargo test -p factseal-cli --offline --test golden_decisions

# 前端逻辑测试（WASM 判定 / canonical 封签 / fail-closed）
web-test:
	node --test web/web.test.mjs

# guard 端到端（命令/数据流/文件，CLI+MCP）
guard-e2e:
	bash scripts/guard_e2e.sh

# 前端纯壳静态守卫（页内无业务算法）
pure-shell:
	node web/pure_shell_check.mjs

# 架构门禁：核心零依赖 / web-wasm 仅 wasm-bindgen / 核心不依赖服务层
check-arch:
	bash scripts/check_arch.sh

# 本地模拟 CI（与 .github/workflows/ci.yml 对齐）
ci: build test-cargo check-arch guard-e2e pure-shell web-test

# 本地起 Web 控制台（浏览器开 127.0.0.1:8765）
web-serve:
	cd web && python3 -m http.server 8765

# CLI 演示：一拦一放 + 审计链
demo:
	./target/debug/factseal demo

# 格式检查 / 格式化
fmt-check:
	cargo fmt --all -- --check

fmt:
	cargo fmt --all

# clippy
clippy:
	cargo clippy --workspace --all-targets   # unwrap/expect/panic 仅告警（warn 级），不阻断

# 拼写检查（借鉴 tensa typos 门禁）
typos:
	typos crates web scripts Justfile

# 一键本地门禁（push 前）
check: fmt-check typos clippy test parity e2e golden web-test guard-e2e

# 完整：构建 + 测试 + 形式化对账 + 三端一致 + golden
full: build test parity e2e golden web-test guard-e2e pure-shell check-arch

# 生成验证证据（跑必过门禁 -> evidence.json）
evidence:
	bash scripts/evidence.sh

# 端到端时延基准（P50/P99）
bench:
	bash scripts/bench_http.sh

# 从 tasks.md 勾选重新计算进度 -> web/progress.json（刷新看板即最新）
progress:
	python3 scripts/progress.py

# 交付验收（一键 PASS/FAIL）
accept:
	bash scripts/acceptance.sh

# 安装 git pre-commit 钩子（启用 .githooks：fmt-check + golden 零退步）
install-hooks:
	cp .githooks/pre-commit .git/hooks/pre-commit
	chmod +x .git/hooks/pre-commit
	@echo "pre-commit 已安装到 .git/hooks/pre-commit"
