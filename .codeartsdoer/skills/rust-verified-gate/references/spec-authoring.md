# 形式化规格编写与审计（spec-authoring，裁剪自 google/anneal）

> **弱规格 / 空洞规格 / 回声规格上的"证明"，只是虚假的安心。** 先把 `GateSpec`（独立规格）写好、冻住，再去做证明与对账。

## 核心原则
- **规格独立于实现**：`GateSpec.lean` 只写语义（Bool/三态），**不 import 实现、不引用 Rust**。对账靠 `Parity` 穷举 + Rust 逐组合比对。
- **拒绝"回声规格"**：不要把实现的控制流逐行抄成规格（"实现怎么 if，规格就怎么 if"）——那样实现写错也一起错。规格要陈述**可独立验证的性质**：边界（cap-1/cap/cap+1）、单调（金额越大越严）、幂等/确定性、三端一致。
- **拒绝空洞规格**：规格里写恒真/恒假（如前置条件 `False`）会让"证明"轻松通过却毫无意义。前置/后置条件要真有约束。

## 工作流
1. **Body-last（先别看实现）**：从 ≥2 条"非实现"渠道提炼"规格应该是什么"——文档/注释、单元测试/调用方、业务规范。写完初版规格后，再看实现核对边界（整数宽度、负数、溢出、异常）。
2. **冲突即停**：若实现与 ≥2 条非实现渠道矛盾，**停下问人**（是实现 bug 还是文档过期？），**绝不静默放宽规格去迁就可疑代码**。
3. **精确算术**：金额用整数（分，i64），不用浮点；负数/边界显式建模（如负金额→REVIEW）。
4. **client-sufficiency**：写一条**临时 theorem**，只用 `Spec.safety + Spec.property`（不偷看实现/Proof）证明"调用方需要成立的性质"；commit 前删掉临时 theorem。
5. **双极突变自检（证明前做，标明这只是 sanity 不是证明）**：
   - **负极性**：把实现里 `>` 改成 `>=`、或返回值 `+1` → 验证 `cargo test` / 对账 / golden **会失败**（证明规格/对账真能抓 bug）。
   - **正极性**：违反前置条件的输入，应证不出后置条件。
6. **Spec 与 Proof 分离**：规格变更单独成一个可评审 commit，先于证明变更。
7. **Spec-Change 分类**（commit/PR 注明）：`initial` | `tightening` | `weakening` | `refactor`；**任何 `weakening`（放宽规格）需用户明确授权**并重跑步骤 5。

## factseal 落地
- 规格 = `lean/GateSpec.lean`；对账 = `lean/Parity.lean` 出表 + `crates/core/tests/rule_parity.rs` 逐行比对；回归 = `benchmarks/golden_decisions.csv`。
- 新增规则：**先写 GateSpec + 重跑 Parity 出表 + 对账通过**，再改 Rust 实现；负极性突变应能让对账/测试变红。
