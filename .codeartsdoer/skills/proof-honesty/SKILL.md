---
name: proof-honesty
description: '把形式化验证做成「诚实门禁」：Expected 结果表 + UNVERIFIED 不冒充 PASS、已知 gaps 登记、无 sorry/无未登记公理（含 #print axioms 传递依赖 ⊆ 核心公理白名单）、ProofReceipt 与源码/规则/manifest/工具版本强绑定（stale 即拒）、构建来源 provenance 三方绑定、promise 强度/方向标签、组件 blast radius、证明链/路线图/可达性与 panic/溢出 PO 清单。Use when a repo has Lean/Kani/对账等证明资产，需要 (1) 防「无结论当通过」，(2) 防「偷偷加 sorry/公理」，(3) 证明与代码/规则版本绑定，(4) 诚实标注 sampled/bounded/gapped 而不夸大全称。Triggers on "proof honesty", "UNVERIFIED", "sorry/axiom audit", "ProofReceipt binding", "provenance binding", "proof gate", "证明工程化", "证明门禁", "证明收据", "gap 登记".'
metadata:
  id: "c4a1e8d2-6b7f-4a3c-9d5e-8f0a1b2c3d4e"
  version: "1.0.0"
  author: "Paxon Qiao"
  author_email: "qiaopengjun0@gmail.com"
  github: "https://github.com/qiaopengjun5162"
  repository: "https://github.com/qiaopengjun5162/factseal"
  license: "Apache-2.0"
---

# Proof Honesty（证明诚实门禁）

## Overview

有 Lean/Kani/穷举对账等证明资产时，真正的风险不是“证明不够多”，而是**谎报**：无结论当通过、偷偷加 `sorry`/公理、证明与代码/规则版本脱钩、把 sampled/bounded 夸大成全称。本 skill 把这些做成一个 fail-closed 聚合门禁，并让收据/来源/清单三方可复核。

## 落地步骤

1. **证明 manifest（允许的公理/受信扩展）**：`proof-manifest.json` 显式登记 `allowed_axioms`、`allowed_core_axioms`（如 propext/Classical.choice/Quot.sound）、`allowed_trusted_extensions`（如 native_decide）。未登记者一律拒。
2. **Expected 结果表**：每 harness/theorem 登记期望结论（PASS / INTRACTABLE）。规则：**无 PASS 记录 = UNVERIFIED，视为不通过**；INTRACTABLE 必须在 gaps 登记。
3. **gaps 机读登记**：`gaps.json` 如实列“想证但未证/不可证”（sampled、bounded、PG 时序、停机/资源等），与简化清单分开。
4. **无所/无未登记公理审计**：源码无 `sorry`/`admit`；`axiom` 声明 ⊆ allowed；对定理跑 `#print axioms`，传递依赖 ⊆ 核心白名单 ∪ 允许公理。
5. **ProofReceipt 强绑定**：`policy_version/source_hash/rule_set_hash/manifest_hash/proof_tool_version/proof_chain[]/simplifications[]/promise_strength[]`；`verify` 重算，任一变化 → **stale，拒绝签发**。
6. **来源 provenance 三方绑定**：构建产物 sha256 ↔ provenance（源码/Cargo.lock/工具链/registry 摘要）↔ ProofReceipt(source_hash) 一致；来源不明/无收据 → 拒绝发布。
7. **诚实边界 + 门禁**：路线图/可达性/PO 清单/强度标签/blast radius 一并纳入聚合门禁（`proof` gate，CI required）；**每个负向样本能红**（变异体/注入 sorry/无 PASS/漏登 gap 必失败）。

## 纪律
- `PROVED/PASS` 绝不冒充；`sampled/bounded/gapped` 不夸大为全称。
- 证明只在“证明+收据+来源”三者对齐时才算数。
- 聚合门禁 fail-closed；本地钩子可绕过，CI 必须无条件跑。

## Resources
- `references/playbook.md`：manifest/expected/gaps/receipt 样例、聚合门禁步骤、#print axioms 审计、selftest 期望、与 gates 的接线。
