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
