---
name: rust-verified-gate
description: 构建用 Rust 实现、可形式化验证的「执行前安全/合规闸门」(decision gate)。纯函数判定内核 + 三态(allow/block/review) fail-closed + 三层验证网(单元测试 / Kani 有界模型检查 / Lean 独立规格+穷举对账) + 一份核心多 target(CLI/MCP/Web-WASM)三端一致 + 版本化封签与追加式审计链。当需要用 Rust 做「不可绕过的事前判定/合规拦截」、要求形式化保证、或要把同一判定同时供 CLI/MCP/浏览器/WASM 使用时使用。
metadata:
  id: 1b1aa310-e695-4b91-952d-7b484bcc80cd
  version: 1.0.0
  author: "Paxon Qiao"
  author_email: "qiaopengjun0@gmail.com"
  github: "https://github.com/qiaopengjun5162"
  repository: "https://github.com/qiaopengjun5162/factseal"
  license: "MIT"
---

# Rust 可验证闸门（rust-verified-gate）

构建「AI / 程序执行敏感操作前，先过一道**用形式化证明过的策略**，违规当场拦截、合规放行、全程可复核留痕」的能力。典型场景：合规闸门、权限/风控前置校验、任何需要「不可绕过 + 可证明 + 跨端一致」的判定。

## 何时用
- 需要「事中拦截」：执行**前**判定，不问即拒；不是事后翻日志。
- 判定要对**所有输入**有保证，而不是挑几个例子测试。
- 同一判定要同时供 CLI / MCP / 浏览器(WASM) 使用，且**结果与封签必须一致**。
- 需要一份任何人能重算复核的证据 / 审计链。

## 核心不变量（务必守住）
1. **判定内核纯函数、零外部依赖**：只吃基本类型，无 IO、无全局态；同输入同输出。
2. **三态 fail-closed**：allow / block / review；拿不准转 review，**绝不默认放行**；合并优先级 block > review > allow。
3. **一份核心、多 target**：同一 Rust 核心编 native(CLI/MCP) 与 wasm(Web)，三端同判定。
4. **封签唯一权威 + 版本化**：操作规范化字节全项目**只有一份**（canonical），封签带算法版本(如 v1)，复核按声明版本、**未知版本报错不猜**。
5. **诚实边界**：形式化只保证「规则一旦由人定好，实现忠实、执行无漏、代码健壮」，**不证**规则本身合法 / 符合现实——那归人或法务。
6. **fail-closed / never fail open（借鉴 google/anneal）**：拿不准转 review、引擎不可用禁用操作、判不了不默认放行；并维护一份 **TCB 审计 + 假设清单**（见 `references/trust-and-tcb.md`）。

## 分层架构
```
接入层： CLI / MCP(执行前钩子) / Web(Rust→WASM)
判定层： OperationRequest → decide_code(纯函数, 三态) → Decision
证明层： 测试(日常) + Kani(运行时安全) + Lean(独立规格 + 穷举对账)
存证层： canonical 封签(版本化) + 追加式审计链(SHA-256, prev 相接)
```

## 工作流（按序）
1. **判定内核**：`enum OpKind` + `OperationRequest { kind, amount_cents: i64, contains_pii: bool, channel }`。金额用整数最小单位（分，i64）避免浮点；op_type 用**枚举**（便于穷举 / WASM / Kani）。
2. **纯函数内核**：`decide_code(kind, amount_cents, contains_pii, cap) -> u8`（0/1/2，无字符串、无分配）。
3. **门面**：`decide()` 把 code 翻成带理由的三态 `Decision`。
4. **单元测试**：阈值边界（=cap / cap±1）、组合、fail-closed、确定性、channel 不影响判定。
5. **Kani**：给 decide_code 写 `#[kani::proof]`，证「任意输入不 panic + 返回属于 0/1/2」+ 关键命题（如「超额必拦」）。详见 `references/three-layer-verification.md`。
6. **Lean**：独立规格（只写语义、不引用 Rust）+ Parity 枚举全组合出表 + Rust 端逐行对账。详见 `references/three-layer-verification.md`。
7. **canonical 封签**：`canonical_op()` 唯一格式（钉操作语义，**不含 channel**，使同一操作跨端同封签）+ `SEAL_ALGO_V1` + `verify_tagged()`（未知版本报错）。
8. **审计链**：追加式，每条 prev 指向上一条封签，验证 seq 连续 + prev 相接 + 封签自洽。
9. **多端**：CLI(decide/演示) + MCP(stdio newline JSON-RPC，工具 gate_decide，拦截 isError=true) + WASM(C ABI 导出 gate_decide_code，浏览器用 Web Crypto 算**同格式**封签)。
10. **三端一致 e2e**：同一批操作，断言 CLI == MCP == WASM 判定一致 + **封签三方一致**。

## 关键命令
- 构建/测试：`cargo build --offline` / `cargo nextest run`
- Kani：`cd <core> && CARGO_TARGET_DIR=/tmp/k cargo kani`（**必须换 target 目录**，见 pitfalls）
- Lean：`cd lean && lake build && lake exe parity > parity_table.csv`
- 对账：`cargo test -p <core> --test rule_parity`
- WASM：`cargo build -p <wasm-crate> --target wasm32-unknown-unknown --release`

## 必读参考
- `references/three-layer-verification.md`：测试 / Kani / Lean 三层怎么写、命令、判定标准。
- `references/pitfalls.md`：**先读它**，能省 90% 的踩坑时间（文件重复写入、Kani 沙箱、crates 镜像、Lean 版本锁、MCP/WASM 细节）。
- `references/templates.md`：判定内核 / 三态 / canonical / 审计链 / MCP 骨架，可直接复制改造。
- `references/trust-and-tcb.md`：可信基(TCB)、never fail open、规格与实现分离、诚实边界（借鉴 google/anneal）。
- `references/spec-authoring.md`：怎么写**非空洞、非回声**的形式化规格 + 突变自检（裁剪自 google/anneal spec-authoring）。
- `references/trust-review.md`：对闸门变更做**对抗式信任边界审查**（TCB 面映射 / Pass1-2 / never fail open，裁剪自 google/anneal trust-review）。
- `references/boundary-audit.md`：**发货前边界审计**（证明结论 vs 实际发货 九轴 + 判定分级，裁剪自 google/anneal boundary-audit）。
- （google/anneal 的 `proof-scaling` 绑定其 MIR/Lean 证明器，本 skill 用 Assay 式独立规格+对账，故不吸收；仅当你真的用 Anneal 工具链时才参考。）
