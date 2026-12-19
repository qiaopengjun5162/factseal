# 里程碑与完成度（人工盘点 · 2026-12-19）

> 口径：**完成度按"可交付能力"估，不按代码行数**。"100%"=生产就绪（真实联调 + 全量证明 + 运维硬化 + SDK/多租户策略）。当前整体约 **60%**。

## 里程碑
| 里程碑 | 内容 | 完成度 | 状态 |
|---|---|---|---|
| M0 演示骨架 | 判定三态/封签/审计链/Lean对账/Kani/guard/CLI·MCP·Web(WASM)/evidence | **100%** | ✅ 已完成 |
| M1 服务端化 | 鉴权(ReBAC)、SQLite 审计、axum 3+ 端点、策略持久化/版本/回滚/proof_ref、CORS | **~85%** | 🟡 基本完成（缺策略按租户、可观测实装） |
| M2 端到端产品闭环 | Web↔服务端↔鉴权↔策略↔审计 打通、租户审计隔离 | **~75%** | 🟡（缺策略按租户、SDK、TLS） |
| M3 真实集成 | Claude/Cursor/码道 真实 MCP 联调；接入包已备 | **~35%** | 🟠 待真实联调（需环境） |
| M4 形式化 & CI | Lean/Kani 本地通过；CI 仅轻量门禁 | **~55%** | 🟠（缺 CI 跑全量证明、更多规则入 Lean） |
| M5 部署与运维 | Dockerfile/部署文档/健康/P99；缺 TLS/反代/演练/观测 | **~35%** | 🟠 |
| M6 规则/多租户/SDK | 规则库扩充、策略按租户、SDK、审计导出 | **~30%** | 🔴 待办 |

**整体 ≈ 60%**。（M0–M2 是"能演示的产品雏形"，M3–M6 是"生产就绪"）

## 还差什么（按优先级）
### P0（上线/答辩必做）
- [ ] 真实 Claude/Cursor/码道 联调一次（接入包见 `deploy/integrations/`）
- [ ] CI 跑全量 Lean/Kani 证明（目前 CI 只跑轻量门禁）
- [ ] TLS/反代 + 持久化卷验证（`deploy/`）
- [ ] 策略**按租户**存储（现在全局一份）
- [ ] 审计**导出**（合规证据包导出）

### P1（产品化）
- [ ] 客户端 SDK（据 `docs/openapi.yaml`）
- [ ] 更多规则纳入 Lean 规格+对账
- [ ] 可观测实装（metrics/tracing，`observe` 现为骨架）
- [ ] 故障演练（server 不可用 → fail-closed）、并发压测
- [ ] 前端：按租户切换、策略 diff、审计导出

### P2
- [ ] 文档/交付物随能力更新；更多示例场景

## 参考/吸收来源（已纳入，详见 `docs/DEV_PRINCIPLES.md`）
本人：assay（Lean规格+对账）、yucun（哈希链）、moonpub（门禁/evidence/gitleaks）、roselet（WASM/工程）、chime（lint/golden）｜GitHub：cc-safety-net（命令语义）、avakill（policy/规则/setup）、laya-guard（命令链/文件/fallback）、invariant（数据流）、google/anneal（receipt/TCB/方法论）、tyrchen/simple-zanzibar（ReBAC 鉴权）、qintopia-agent-os（registry/agent 治理）。
