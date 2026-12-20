---
id: 2026-12-19-single-core-multi-target-canonical-seal
title: 一份判定核心多 target（CLI/MCP/Web-WASM）跨端一致：canonical 字节序唯一权威 + 版本化封签 + e2e 三端断言
category: coding-pattern
nature: technique
created_at: 2026-12-19T17:30:54
updated_at: 2026-12-20T02:51:46
tags: [跨端一致, canonical 编码, 版本化封签, 多 target, WASM]
keywords: [canonical encode, SEAL_ALGO 版本号, verify 未知版本报错, 一份核心多 target, native/wasm, e2e 三端断言, 封签分叉, SHA-256]
problem_patterns: [各端各自拼接封签输入导致跨端封签不一致, 封签算法无版本号导致换算法后新旧混用沉默通过, 为每个入口重写判定逻辑造成语义漂移]
source_sessions: [ses_d732a1404ffevfROZ76eWJPayl]
project: factseal
severity: high
quality_score: 85
hit_count: 4
last_hit_at: 2026-12-20T08:43:50
low_quality_hit_count: 0
tier: S
related_commits: [ad7707c, bfffa36]
related_files: [crates/core/src/gate.rs, crates/web-wasm/src/lib.rs, web/index.html]
verification: cargo test -p factseal-web-wasm --offline; node web/web.test.mjs
related_experiences: [2026-12-19-formal-verification-layer-capability-boundary, 2026-12-19-pre-execution-gate-fail-closed-design, 2026-12-20-hash-chain-multitenant-per-tenant-seq]
---

# 一份核心多 target 的跨端一致性：canonical 唯一权威 + 版本化封签

## Scenario
同一套判定 / 存证逻辑要同时供 CLI、MCP 服务、浏览器 WASM 三个入口使用，并要求「同一输入在任何入口都得到同一判定和同一存证封签」，以便第三方独立复核。多端各自拼接签名输入时，很容易在无人察觉的情况下产生跨端不一致。

## Key Signals
- 三端各自拼接 canonical 字符串（大小写、字段顺序、分隔符、是否含 channel 不一），同一操作算出的封签其实不同。
- 浏览器重算后把全部记录判成「被篡改」，而服务端 `verify` 仍绿——分叉只有在产物哈希真的对不上时才暴露。
- 换签名 / 脱敏算法后，旧产物与新产物混用同一算法比对，一部分安静地通过（沉默的错误通过）。

## Essence
跨端一致的两个前提：
1. **封签输入的字节序全项目唯一权威**——集中到一个函数（如 `canonical_op(...)`），CLI / MCP / WASM 全都调用它，禁止各端自行拼接。大小写 / 位数 / 分隔符这类细节一旦分叉，只有当哈希对不上时才看得见。
2. **封签算法带版本号**——产物写 `algo: v1`；`verify` 按声明版本选算法：无版本→按 v1；声明 v1→重算比对；**未知版本→报错，不猜、不回退 v1**（回退会让「换了算法」变成一次沉默的通过）。

再叠加「一份核心编译多 target」（native 给 CLI/MCP，wasm32 给 Web），保证判定本身就是同一份代码；并用 e2e 脚本同时断言「判定一致」与「封签字节一致」。

## Approach
1. 把封签输入的编码定义为一个函数作为唯一权威，其它端只调用、不自拼。
2. 封签输出改为 `v1:<hex>` 形式，保留算法版本。
3. `verify` 分支：无版本→v1；声明 v1→重算比对；未知版本→报错。
4. 判定核心做成可编译到 native 与 `wasm32-unknown-unknown` 的 crate（共享层零平台 API，wasm 导出用 C ABI 保持零依赖）。
5. 写 e2e：一组案例分别跑 CLI / MCP / WASM，断言判定相等 **且** 封签字节相等。

## Faster Next Time
- 出现「某端 verify 通过但另一端判篡改」，第一嫌疑是各端 canonical 拼接不一致。
- 封签一律带算法版本号，`verify` 遇到未知版本直接报错（fail-loud，不 fail-open）。
- 多入口共用判定时，坚持「一份核心多 target」，不要为每个入口重写一份判定。

## Applicability Boundaries
- 适用：多入口（CLI / 服务 / 浏览器）共用同一判定与存证、需第三方可复算的场景。
- WASM 端边界：重活（形式化证明）离线预跑，浏览器只做判定 + 本地 SHA-256；MCP 钩子必须本地 native 进程，浏览器挂不了 MCP。
- 不适用：各入口本就允许不同语义 / 不同存证格式的场景。

## Evidence or Examples
- factseal 会话：从 assay 移植「封签字节序唯一权威 + `SEAL_ALGO_V1` 版本号 + `verify` 未知版本报错不猜」。
- 新增 `core::gate::canonical_op`（格式 `factseal-gate/v1|op=..|amount_cents=..|pii=..`）后，同一操作 CLI 与 MCP 封签由此前不一致变为完全一致的 `v1:d8591713…`。
- e2e 脚本 7 个 case 断言 `CLI == MCP == WASM` 判定 + 封签「三方一致」全部通过；wasm 判定内核 413 字节零依赖。
