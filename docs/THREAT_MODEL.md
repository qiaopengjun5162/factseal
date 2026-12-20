# 鉴真·合规闸门 · 威胁模型与可信基（借鉴 google/anneal 的 trust model）

> "Extraordinary claims require extraordinary evidence." —— 一个验证器若不讲清「凭什么信它」，绿灯比没查更危险。本篇把 factseal 的**承诺、可信基(TCB)、假设、边界**摊开写清（方法吸收自 Google Anneal 的 how-anneal-earns-trust / PRINCIPLES）。

## 一、我们的条件式承诺（conditional promise）
**若** TCB 内的代码与假设均正确、**且**工具链未被攻破、**且** 判定无报错，**则**：
- 被判 `BLOCK` 的操作确实违反策略；被判 `ALLOW` 的确实满足全部策略；`REVIEW` 为「拿不准」；
- 操作封签（canonical + SHA-256 + 版本）未被篡改，任何人可重算复核；
- CLI / MCP / Web(WASM) 三端对同一操作给出**相同判定与相同封签**。

## 二、可信基（TCB，需被信任的最小集合）
1. **Rust 判定内核** `decide_code`（纯函数）与其对应的**人写规格意图**；
2. **canonical_op + SHA-256** 实现（`evidence`）；
3. **Lean `GateSpec` 独立规格 + `Parity` 穷举对账**；
4. **Kani proof**（内核 total、超额必拦）；
5. **工具链**：rustc/cargo、Lean/lake（锁 `lean-toolchain`）、Kani/CBMC 版本。

## 三、关键设计：规格与实现分离（= Anneal 的 statement-origin separation）
`GateSpec.lean` **只写 Bool 语义、不引用任何 Rust 代码**；`Parity` 枚举操作域全组合，与 Rust 实现**逐行比对**。
这防住「实现与规格同源、把 `>` 写成 `>=` 还一起通过」——**独立规格是我们信任链的关键一环**。

## 四、fail-closed / never fail open
- 拿不准 → `REVIEW`（转人工），**绝不默认放行**；
- 引擎不可用（WASM 加载失败 / 工具链缺失）→ **禁用操作**，不降级到 JS 兜底判定；
- 无法推理的情况一律「不放行 / 不编译」，与 Anneal "never fail open" 一致。

## 五、假设（由人负责，工具不证）
- **规则本身由合规官/法务正确给出**——形式化只保证「规则定好后实现忠实、执行无漏、代码健壮」，**不证**规则是否符合现实/法律；
- 部署方正确挂载执行前钩子（AI 工具确实在动手前调用闸门，而不是绕过）。

## 六、覆盖 / 不覆盖
- **覆盖**：判定语义正确、规则集合无矛盾/无漏（Lean）、内核对所有输入不 panic 且结论属三态（Kani）、封签完整性、三端一致。
- **不覆盖**：规则现实正确性、工具链自身 bug、OS/FFI、以及「AI 工具是否真遵守钩子」这类执行环境假设。

## 七、AI 生成代码的威胁
AI 写规则或写实现，可能**前后不一致、漏判、自相矛盾**甚至被 prompt 注入带偏。独立规格 + 穷举对账 + 形式化证明，正是把「AI 觉得没违规」变成「数学上不可能违规」的防线——这也是本项目的立身之本。

## 八、任何人都能复核
```bash
cargo test --offline          # 单元/集成/对账（含参考模型差分与证据链属性测试）
cd lean && lake build         # 规格与一般定理
bash scripts/kani.sh          # 12 条 Kani harness 逐条隔离运行（结果落 proofs/kani_results.tsv）
./target/debug/factseal-xtask proof-check  # 反注水门禁：承诺<->证据<->源码 三方核对（just proof-honesty）
node scripts/e2e_parity.js    # 三端判定 + 封签一致
```

## 九、架构决策记录（2026-12-19）：四类已知边界的处置
| 问题 | 本质 | 决策 | 落层 | 破零依赖? | 阶段 |
|---|---|---|---|---|---|
| 审计链可伪造 | hash 链防篡改、不防伪造 | 核心保持无密钥链；签名(Ed25519/HMAC)放**服务层** | 服务层 | 否 | P4 |
| 审计链截断 | 内部自洽不防删尾 | **链锚定**：receipt/evidence 带 `chain_len`+`head_seal`，verify 校验"包含锚点" | 核心(纯 hash) | 否 | P4（可提前）|
| WASM 无完整性 | 前端加载不可信 | 构建自动注入 wasm sha256，前端加载前比对、不符 **fail-closed**；生产用 CSP/SRI | 构建/部署 | 否 | P4/P5 |
| 客户端可绕过 | 浏览器闸门不防对抗 | 承认边界；**权威判定在服务端 + MCP 宿主钩子** | 服务层/宿主 | 否 | P1/P2 |

> 诚实边界：单机 demo 明确——"链防篡改不防伪造、单机无 SRI、浏览器闸门仅防手滑、权威判定在服务端/宿主"。**不为这四项破「核心零依赖」红线。**
