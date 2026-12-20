# 证明进度路线图（ROADMAP）

证据类型计数（来自 `proofs/ledger.tsv`）：

| kind | 数量 |
|---|---|
| gate | 8 |
| kani | 20 |
| lean | 12 |
| parity | 1 |
| test | 18 |
| **合计** | **59** |

Kani PASS 记录：**20** 条；gap 登记：**4** 条。

证明链分层（量化范围如实标注，见 `docs/PROOF_CHAIN.md`）：

| 层 | 名称 | 量化范围 | per |
|---|---|---|---|
| L0 | 独立规格（Lean） | forall_inputs | per_proof |
| L1 | 穷举对账（Spec ↔ 实现 判定一致） | exhaustive_domain | per_build |
| L2 | 决策内核 core::decide | bounded_model | per_build |
| L3 | 门面 canonical_op / 封签 | forall_inputs | per_call |
| L4 | 三端一致（CLI / MCP / Web-WASM / HTTP） | sampled | per_build |
| L5 | 服务层（HTTP / PG / SQLite） | sampled | per_call |

<!-- roadmap:begin -->
```json
{
  "evidence_counts": {
    "gate": 8,
    "kani": 20,
    "lean": 12,
    "parity": 1,
    "test": 18
  },
  "gaps": 4,
  "kani_pass": 20,
  "layers": [
    {
      "layer": "L0",
      "name": "独立规格（Lean）",
      "per": "per_proof",
      "quantification": "forall_inputs"
    },
    {
      "layer": "L1",
      "name": "穷举对账（Spec ↔ 实现 判定一致）",
      "per": "per_build",
      "quantification": "exhaustive_domain"
    },
    {
      "layer": "L2",
      "name": "决策内核 core::decide",
      "per": "per_build",
      "quantification": "bounded_model"
    },
    {
      "layer": "L3",
      "name": "门面 canonical_op / 封签",
      "per": "per_call",
      "quantification": "forall_inputs"
    },
    {
      "layer": "L4",
      "name": "三端一致（CLI / MCP / Web-WASM / HTTP）",
      "per": "per_build",
      "quantification": "sampled"
    },
    {
      "layer": "L5",
      "name": "服务层（HTTP / PG / SQLite）",
      "per": "per_call",
      "quantification": "sampled"
    }
  ],
  "total_evidence": 59
}
```
<!-- roadmap:end -->
