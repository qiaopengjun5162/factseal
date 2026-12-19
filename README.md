# 鉴真 · 合规闸门（FactSeal Guard）

AI 执行敏感操作前，先过一道**用形式化证明过的合规策略**——违规当场拦截、合规放行、全程可复核留痕。

## 架构（一份 Rust 核心，多 target，三端一致）
```
CLI（调试/demo）    MCP 执行前钩子（挂 AI 工具，不问即拒 Exec）
        \                 /
         Rust 核心：OperationRequest → decide_code → 三态 Decision → SHA-256 封签 → 审计链
        /                 \
Web 控制台（Rust→WASM）   证据包（可复核）
```

## 三层验证网（缺一有洞）
| 层 | 工具 | 覆盖 | 入口 |
|---|---|---|---|
| 测试（日常主力） | cargo test / nextest | 边界、组合、fail-closed、确定性 | `cargo nextest run` |
| 补边界（运行时安全） | Kani（有界模型检查） | 任意输入不 panic、结论必属三态、退款必拦 | `cd crates/core && CARGO_TARGET_DIR=/tmp/k cargo kani` |
| 钉关键命题（规格正确） | Lean 4（独立规格 + 穷举对账） | 规则逻辑无矛盾、实现忠实于规格 | `cd lean && lake build && lake exe parity` |

> 诚实边界：形式化只证"规则一旦人定好，实现忠实、执行无漏、代码健壮"，**不证规则本身合法合规**（归合规官/法务）。

## 目录
- `crates/core` 纯判定层（gate：三态、OpKind、decide_code）+ Lean 对账测试
- `crates/evidence` 零依赖 SHA-256 + 追加式审计链
- `crates/cli` CLI：`decide` / `demo` / `mcp` / `seal` / `verify`
- `crates/web-wasm` WASM 判定内核（cdylib，C ABI）
- `web/` 三屏控制台（策略 / 拦截 / 审计）
- `lean/` GateSpec 独立规格 + Parity 穷举
- `scripts/e2e_parity.js` 三端一致性验证（CLI==MCP==WASM）
- `docs/` 需求 spec / 设计 / 任务 / 交付文档(docx)

## 快速开始
```bash
cargo build --offline
cargo nextest run --offline        # 或 cargo test --offline
./target/debug/factseal demo       # 一拦一放 + 审计链（可录屏）
cd web && python3 -m http.server 8765   # 浏览器开 127.0.0.1:8765
node scripts/e2e_parity.js         # 三端一致性验证
```
MCP 调用示例：
```bash
echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gate_decide","arguments":{"op_type":"refund","amount_cents":5000000}}}' | ./target/debug/factseal mcp
```

## 技术要点
- 零外部依赖，断网可 `cargo build` / `lake build` 复核；核心可编 WASM。
- 金额用 i64「分」（不用浮点）：三端一致 + Lean 离散域可穷举。
- 一条 Rust 核心多 target：native(CLI/MCP) + wasm(Web)，同输入同输出。
- fail-closed：拿不准转人工复核，绝不默认放行；拦截卡在执行前、不可绕过。

## 致谢 / 借鉴
- `assay`：Lean 独立规格 + 穷举对账（FiresSpec/Parity）范式
- `yucun`：哈希链结构验证（审计链）
- `tyrchen/anneal`：Lean 4 验证 Rust 的思路参考
