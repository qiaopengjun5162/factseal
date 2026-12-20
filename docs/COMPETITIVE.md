# 竞品分析与我们的位置（"做得更好"的依据）

同类（AI agent 执行前拦截/护栏）与 factseal 的对照。结论：**他们是"规则/ML 拦截"，我们是"规则拦截 + 形式化证明 + 可复核收据"**。

## 主要同类
| 项目 | 强项 | 短板（我们补上） |
|---|---|---|
| kenryu42/cc-safety-net（2.3k★） | 拦破坏性命令 + 读 secrets，语义解析命令，坏配置回退安全默认 | 纯规则，无形式化保证、无跨端封签证据 |
| log-bell/avakill | 一份 YAML policy + 81 规则 / 14 类；setup 一键装 11 agent；三条执行路径 | 规则引擎，不证"规则本身无矛盾/实现忠实" |
| scs0209/laya-guard | allow/review/block+reason；命令链拆分最坏胜出；离线 fallback；dashboard | 同上，且依赖小模型（非确定性） |
| invariantlabs/invariant | Python 式规则、**跨工具数据流**检测（收信→外发） | 规则匹配，无形式化证明 |

## 我们已吸收的（做得不差）
- **危险命令护栏**（借鉴 cc-safety-net / laya-guard / avakill）：`factseal guard-cmd`，命令链拆分、最坏胜出、fail-closed，覆盖 `rm -rf /`、`git push --force`、`DROP TABLE`、`curl|sh`、读 `.env`/SSH key。
- **三态 allow/review/block + 原因 + 封签**（同 laya-guard 的 UX，且多一层可复核封签）。
- **MCP 执行前钩子**（同类多有，我们也齐）。
- **策略/门禁/证据**（gates.toml + evidence.json）。

## 我们的护城河（同类没有的）
1. **形式化证明**：Lean 独立规格 + 穷举对账 + Kani —— 不只"命中规则"，还证"判定内核 total、规则实现忠实于独立规格"。**规则拦截谁都会写，'证明过的规则'别人给不出。**
2. **可复核收据**：每次判定给 [已机械验证 / 依赖假设 / 不覆盖] 三栏 + 版本化 SHA-256 封签，任何人可重算（借鉴 Anneal receipt）。
3. **三端一致**：CLI / MCP / Web(WASM) 同一核心、判定与封签跨端一致（e2e 自动验证）。
4. **追加式审计链 + evidence 门禁**：防篡改留痕，可交付级证据。

## 路线（继续逼近"最好"）
- [x] 危险命令护栏（命令链拆分、最坏胜出、fail-closed）
- [x] 声明式策略文件（`policy.toml` / `decide-policy`）——借鉴 avakill
- [x] 一键集成（`integrate claude|cursor|codearts` 打印 MCP 配置）——借鉴 avakill setup / laya-guard install
- [x] 跨工具数据流规则（`guard-flow`：读敏感→外发拦截）——借鉴 invariant
- [x] 收据 / evidence / 三端一致 / 形式化（我们独有，已具备）

> 一句话定位：**别人拦得住靠规则，我们拦得住靠"证明过的规则"，而且每一步都开得出可复核的发票。**

## 客观基准数据（只列本仓实测；不引用未核实的三方数字）

| 维度 | factseal 实测值 | 方法/出处 |
|---|---|---|
| 单发 `/decide` 延迟（release, SQLite） | p50 **2.33 ms** / p99 **9.17 ms**（n=200） | `scripts/bench_http.sh 200` → `docs/PERFORMANCE.md` §2.1 |
| 并发吞吐（release, SQLite） | c=1/8/32/64 → **1.1k / 2.1k / 2.0k / 2.4k RPS**，0 失败 | `scripts/bench_load.sh` → §2.2 |
| 1 万条审计链读回+校验 | **29–33 ms**，1.2 MB，`verified=true` | §2.4 |
| 默认入口限流（防护行为） | 超 1000/s → **429**（不进入判定） | §2.3 |
| 跨端一致 | CLI/MCP/WASM 判定与封签逐字节一致 | 门禁 `three-way-e2e` |
| 证明资产 | 20 Kani harness / 17 Lean 定理 / 27 承诺 / 57 证据 | `factseal-xtask proof-check` |

> 对同类项目的性能数字：**未采集、不比较**（不同硬件/负载/语义不可比）。只陈述「我们有可复现的测量脚本与如实数据」。

## 比较方法（避免自说自话）

1. 只在**可验证维度**上比较：是否有形式化证明资产、是否 fail-closed、是否多端同核、是否可复核收据/审计链。
2. 不把「规则数量多」当优势（规则多 ≠ 正确）；把「证明过的规则」与「诚实边界」作为差异点。
3. 第三方数字若未在对方文档/基准脚本中可复现，本文不引用。
