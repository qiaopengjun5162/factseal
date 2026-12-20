# 用户承诺与证明台账（Promises & Proof Ledger）

> 写法借鉴 `aeyakovenko/percolator-antt` 的 **User Promises** 与 `aeyakovenko/percolator` 的 **proof ledger**：
> 把「我们向用户承诺什么」逐条写成可核对命题，并为每条挂上**真实存在**的证据；
> 由 `./target/debug/factseal-xtask proof-check`（`just proof-honesty`）机器核对——**没有证据的承诺过不了门禁**。
> 机读账本：`proofs/promises.tsv`（承诺）+ `proofs/ledger.tsv`（证据）；状态总表见 `README.md` 自动生成块。

## 一、四层证据（诚实分层，不混用）

| 层级 | 含义 | 证据形态 | 能说明什么 | 不能说明什么 |
|---|---|---|---|---|
| `PROVED`（kernel 级） | 判定**纯内核**的全称性质 | Kani 有界模型检查（`crates/core/tests/proofs_gate.rs`，逐条隔离运行）+ Lean 独立规格一般定理（`lean/GateSpec.lean`） | 任意输入（有界/全称整数）下内核实现与规格一致、不 panic、不误放行 | 不证「规则本身合法」；不证 IO/服务层/第三方工具链 |
| `TESTED`（system 级） | 跨端/链路/存储/封签性质 | 参考模型差分测试、属性测试、golden、e2e、架构门禁 | 在测过的域与路径上成立；回归零退步 | 不是对所有输入的数学证明 |
| `HEURISTIC`（rule 级） | 命令/数据流/文件护栏 | 规则/模式匹配 + 单测 + guard-e2e | 确定性规则命中，可回归 | **不构成形式化保证**（规则可被新变体绕过） |
| `ASSUMED` | 依赖人的假设 | 文档声明（`docs/THREAT_MODEL.md`） | 把假设摊开写清 | 工具不证 |

证明台账里的每条证据还有 **kind**：`kani` / `lean` / `parity`（80 组合穷举对账）/ `test` / `gate`。
`PROVED` 必须至少挂一条 `kani` 或 `lean` 证据（反注水门禁强制）。

## 二、承诺总表（与 `proofs/promises.tsv` 一一对应）

### 判定内核（kernel）

- **P1** 退款金额超过单笔上限必被拦截（任意上限值；Kani 有界 + Lean 全称 + 参考模型差分）
- **P2** 退款金额不超过上限（非负）必放行（Kani + Lean + 参考模型）
- **P3** 导出目标含 PII 必被拦截（非负金额；负金额由 P6 覆盖）
- **P4** 导出目标不含 PII 必放行（非负金额）
- **P5** 未授权操作类型必转人工复核（fail-closed，绝不默认放行）
- **P6** 负金额（畸形输入）绝不默认放行，一律转人工复核（Lean 全称定理 + Kani + 测试）
- **P7** 授权白名单内 `db_delete` / `device_cmd` 判定为放行（非负金额）
- **P8** 基础/带符号判定内核 total：任意输入不 panic，结论必属 0/1/2
- **P10** 操作类型字符串解析/序列化往返稳定，未知值归 `other`

### 独立规格（spec）

- **P9** Lean 独立规格（不引用 Rust）与 Rust 实现 80 组合穷举对账一致 + 参考模型差分一致

### 系统与链路（system）

- **P11** 判定与封签在 CLI 路径 golden 零退步
- **P12** CLI / MCP / Web(WASM) 三端同判定、同封签（逐字节一致）
- **P13** 危险命令护栏：命令链最坏胜出、包装识别、pipe-to-shell/解码绕过拦截（规则层）
- **P14** 跨工具数据外泄流「先读敏感再外发」必拦截（规则层）
- **P15** 敏感路径写入/删除必拦截（规则层）
- **P16** 封签可复算且篡改可检出；审计链任意环被改/被删必检出
- **P17** 封签算法版本未识别必拒绝返回 Err（不静默退回 v1）
- **P18** 声明式策略白名单（2^5 全子集）与上限判定符合参考模型
- **P19** 规范封签字节对判定字段单射、与 channel 无关、可确定性复算
- **P20** 诚实边界：链内自洽不防整段截尾（防删尾靠 receipt 锚点/外部锚定）
- **P22** 前端纯壳（业务逻辑全在 Rust/WASM）+ 核心零依赖架构边界
- **P23** SQLite/PostgreSQL 双存储后端审计链/策略语义一致

### 规则层（rule，不构成形式化保证）

- **P21** 命令/数据流/文件护栏为规则/模式匹配层，不构成形式化保证

## 三、不承诺（诚实边界）

- **不证规则合法**：形式化只保证「规则定好后实现忠实、执行无漏、代码健壮」，规则是否符合现实/法律由合规官/法务负责。
- **不证执行环境**：AI 工具是否真的挂载并在动手前调用闸门，属部署方假设（`docs/THREAT_MODEL.md` §五）。
- **不证工具链**：rustc / Lean / Kani / CBMC 自身缺陷不在证明范围。
- **不证规则层护栏完备**：`cmdguard` / `flowguard` 是规则/启发式匹配（`HEURISTIC`），新变体可能绕过；要形式化保证的规则必须迁入 `GateSpec` + 参考模型。
- **审计链截尾**：`chain::verify` 只保证链内自洽；截掉尾部的前缀仍自洽（P20）。防删尾靠 receipt 的 `chain_len`/`head_seal` 锚点与外部锚定。

## 四、一键复核

```bash
bash scripts/kani.sh                         # 12 条 Kani harness 逐条隔离运行 -> proofs/kani_results.tsv
cd lean && lake build && lake exe parity > parity_table.csv && cd ..   # Lean 一般定理 + 80 组合对账表
cargo nextest run --offline                  # 含参考模型差分测试 / 证据链属性测试
./target/debug/factseal-xtask proof-check               # 反注水门禁：承诺↔证据↔源码 三方核对 + README 状态块
./target/debug/factseal-xtask proof-check --selftest    # 门禁自测：7 个变异体必须全部被拦住
```

- **P24（kernel, PROVED）**：判定内核函数契约 `decide_code`/`decide_with_cap_code` 返回值恒 ∈{0,1,2}（Kani function contracts，证据 K13,K14）。

- **P25（kernel, PROVED）**：策略激活三层门禁 —— 无 proof_ref / 未绑定 receipt 不得 active（Kani：K15/K16/K17）。

- **P26（kernel, PROVED）**：三态合并 Block 支配（Kani：K18）。
- **P27（kernel, PROVED）**：base64/hex 长度 checked 不溢出（Kani：K19/K20）。
- **P28（system, TESTED）**：Capability 细粒度授权 —— 主体 × 对象（audit/policy/decide/workflow/config）× 动作（read < suggest < modify），
  同对象多授权按**交集**（最严）生效；`amount_ceiling_cents` 限制单笔金额；credential 模式缺 `FACTSEAL_CAPABILITIES` 直接拒启（证据 T18）。
