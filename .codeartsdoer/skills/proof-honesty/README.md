# proof-honesty

> 作者 / Author: **Paxon Qiao** · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · 仓库 / Repo: [factseal](https://github.com/qiaopengjun5162/factseal)

把 Lean/Kani/对账等证明资产收敛成一个 **fail-closed 聚合门禁**，重点防“谎报”：无结论当通过、偷偷加 `sorry`/公理、证明与代码/规则版本脱钩、把 sampled/bounded 夸大成全称。

## 何时使用
- 仓库有形式化证明（Lean、Kani、穷举对账）且结果要对外可信。
- 需要 `ProofReceipt` 与源码/规则/manifest/工具版本**强绑定**（stale 即拒）。
- 需要把“构建产物”与“证明来源”三方绑定后再发布。
- 需要诚实标注 sampled/bounded/gapped 而非全称。

## 组成
| 文件 | 作用 |
|---|---|
| `proof-manifest.json` | 允许的公理/核心公理/受信扩展白名单 |
| `expected_*`（表/JSON） | 每 harness/theorem 期望结论（PASS/INTRACTABLE） |
| `gaps.json` | 未证/不可证的 gap 登记 |
| `ProofReceipt`（json） | 绑定版本/源码/规则/manifest/工具 + 证明链/简化/强度 |
| `provenance.json` | 源码/lock/工具链/registry 摘要 + receipt 绑定 |
| `scripts/proof_honesty.sh` | 聚合门禁（下面步骤） |
| `gates.toml[proof]` | CI required 门禁，`--selftest` 能红 |

## 聚合门禁步骤
1. Lean 源码无 `sorry`/`admit`；`axiom` 声明 ⊆ `allowed_axioms`。
2. 证据反注水 + 变异体自测（注入坏样本必红）。
3. Expected 表：期望 PASS 必须有 PASS 记录（否则 UNVERIFIED=不通过）；INTRACTABLE ⊆ gaps。
4. 路线图/可达性/PO 清单新鲜度（`--check` 陈旧失败）。
5. `#print axioms`：定理传递依赖 ⊆ 核心公理 ∪ 允许公理。
6. `ProofReceipt verify`：source/rule/manifest/tool/policy 任一变化 → stale 拒绝。
7. `provenance verify`：产物↔provenance↔receipt 三方一致。
8. 承诺强度/方向标签齐全；组件 blast radius 与组件清单一致。

## 诚实边界
- `PROVED/PASS` 不冒充；`sampled/bounded/gapped` 不夸大全称。
- 只证“实现忠实、执行无漏、代码健壮”，不证“规则本身合法”。

## 资源
- `references/playbook.md`

## 许可
见 `LICENSE.txt`。
