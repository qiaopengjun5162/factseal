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

# Kani 有界模型检查：按清单逐条隔离运行（移植 percolator runner），结果留档 proofs/kani_results.tsv
kani:
	bash scripts/kani.sh

# Kani 强制全部重跑（忽略已有 PASS 记录）
kani-force:
	bash scripts/kani.sh --force

# 反注水门禁：承诺 <-> 证据 <-> 源码 三方核对（借鉴 percolator-antt slop_check）
proof-honesty:
	cargo run -q -p factseal-xtask -- proof-check

# 反注水门禁自测：7 个变异体必须全部被拦住
proof-selftest:
	cargo run -q -p factseal-xtask -- proof-check --selftest

# 由台账重新生成 README 证明状态块
proof-status:
	cargo run -q -p factseal-xtask -- proof-check --write-readme

experience-index:
	cargo run -q -p factseal-xtask -- experience-index --write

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
ci: build test-cargo check-arch guard-e2e pure-shell web-test proof-honesty

# 本地起 Web 控制台（浏览器开 127.0.0.1:8765）
web-serve:
	node scripts/serve.mjs 8765 web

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

# 一键本地门禁（push 前）——从单一事实源 gates.toml 派生（stage=ci，19.8）
check:
	cargo run -q -p factseal-xtask -- gates ci

# 完整：构建 + 测试 + 形式化对账 + 三端一致 + golden
full: build test parity e2e golden web-test guard-e2e pure-shell check-arch proof-honesty

# 生成验证证据（跑必过门禁 -> evidence.json）
evidence:
	bash scripts/evidence.sh

# 端到端时延基准（P50/P99）
bench:
	bash scripts/bench_http.sh

# 从 tasks.md 勾选重新计算进度 -> web/progress.json（刷新看板即最新）
progress:
	cargo run -q -p factseal-xtask -- progress

# 交付验收（一键 PASS/FAIL）
accept:
	bash scripts/acceptance.sh

# UX 半自动验收（独立运行，不属于 gates.toml 必过门禁）
ux-accept:
	bash scripts/ux_accept.sh

# 启用 git 钩子（19.8：唯一安装路径 core.hooksPath=.githooks，可验证；不再 cp 到 .git/hooks）
install-hooks:
	git config core.hooksPath .githooks
	@chmod +x .githooks/pre-commit .githooks/commit-msg
	@test "$(git config --get core.hooksPath)" = ".githooks" && echo "hooks 已启用：core.hooksPath=.githooks（可验证）" || (echo "安装失败" && exit 1)

# 门禁自检：钩子安装状态 + gates.toml 清单同源（19.8）
doctor:
	@echo "core.hooksPath=$(git config --get core.hooksPath || echo '<未设置>')"
	@command -v cargo >/dev/null && echo "cargo: $(cargo --version)" || echo "cargo: 缺失（安装 Rust 工具链）"
	@command -v node >/dev/null && echo "node: $(node --version)" || echo "node: 缺失（安装 Node 18+；Web 测试需要）"
	@test -f web/pkg/factseal_web_wasm_bg.wasm && echo "wasm: web/pkg 就绪" || echo "wasm: 缺失（运行 just wasm）"
	@test -f web/integrity.json && echo "integrity: 就绪" || echo "integrity: 缺失（运行 bash scripts/gen_integrity.sh）"
	@cargo run -q -p factseal-xtask -- gates --list
