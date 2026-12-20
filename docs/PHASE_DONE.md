# 各阶段 Done 逐项核对（PHASE DONE · 20.1）

按 spec 的 P0–P5 阶段 Done(EARS) 逐项核对当前状态。判定口径：**Done**=该阶段核心 EARS 有实现+证据+门禁；**Partial**=主干已落地但列出仍缺项；**Blocked**=依赖真实外部环境。权威清单：`.codeartsdoer/specs/compliance_gate/tasks.md`；进度：`web/progress.json`。

| 阶段 | Done(EARS) 要点 | 状态 | 证据 / 未闭环项 |
|---|---|---|---|
| P0 基线 | 纯判定+封签+审计+门禁全绿、docs 锚定 | **Done** | `gates.py ci`、golden、check-arch、proof_honesty |
| P0 修正 1A | web-wasm C ABI（alloc/free、gate_decide 含 cap、audit_*、guard_*、policy_parse） | **Partial** | 导出多数已实现（字符串 ABI）；`factseal_alloc/free`(C ABI) 与 `gate_decide` 带 cap 待补（1A.1/1A.2） |
| P1 MVP A0/B0/A1 | storage 抽象 / WorkflowGuard / PG 后端 | **Done** | `storage`、`workflow`、`pg_it`、`storage_parity`、migrations |
| P1 其余（2–6） | rules 骨架 / 凭据 / 检索导出迁移 / 策略状态机 / 可观测配置 | **Partial** | 6.x 全 Done；2.5 rules 骨架（核心 rules.rs 已替代）、3.x 凭据、4.x query/export/migrate、5.x 状态机 待补 |
| P2 真实联调与 SDK | 一键安装 / 真实客户端联调 / OpenAPI / SDK | **Partial** | 7.x、9.2/9.3/9.4、17.x Done；8.x 真实 Claude/Cursor/码道联调 **Blocked**（需真实环境） |
| P3 形式化扩展 | 形化对账 2^k / Kani harness / CI 证明 / proof receipt | **Done** | 10.x、11.1/11.5–11.8、12.1–12.10、Lean/Kani/对账全绿；11.2/11.3 目标函数不存在（moot）、12.3 Kani 入 CI 部分 |
| P4 加固 | 规则库数据化 / 跨会话追踪 / PII 去敏 / 证据签名 / 前端加固 | **Done** | 13.1/13.4、14.2、15.x、16.2、19.x、rules-data、media、redact_url |
| P5 收尾 | 容器化 / 可靠性 / 横切 / 验收文档 | **Partial** | 17.2、18.1–18.5、19.2–19.8、20.3/20.4 Done；20.1(本文)、20.2 HTTP 入 e2e、附录 backlog 待补 |

## 诚实结论

- 主干能力（判定/封签/审计/三端/强制网关/双后端/形式化/证明工程/可靠性/部署）**已落地并有门禁**。
- 明确 **Blocked**：8.x 真实客户端联调需真实 Claude/Cursor/码道 环境，不可离线伪造。
- 明确 **Partial**：1A C ABI、2.5/3.x/4.x/5.x 特性族、20.2 HTTP 入 e2e。
- 纪律：不把 Partial/Blocked 当 Done；`PROVED/PASS` 不冒充，`sampled/gapped` 不夸大（见 `HONESTY_MATRIX.md`）。

## 剩余未完成项分类（latest）

| 项 | 分类 | 原因 |
|---|---|---|
| 2.5 `rules` crate 骨架 | **Moot** | 已由 `core::rules`（数据化规则）+ `core::policystate` 覆盖，无需独立占位 crate |
| 7.4 一键安装图形化 UI | **Optional** | 规格即标注「如提供」，纯可选 |
| 8.1–8.4 真实客户端联调 | **Blocked** | 需真实 Claude/Cursor/码道 环境，离线不可伪造 |
| 11.2 `merge_harness` | **Moot** | 目标函数 `merge_verdicts` 不存在（实现分别判定） |
| 11.3 `decode_harness` | **Moot** | 目标 `checked_*` 不存在；解码由 `core::deobfuscate`(15.4) 覆盖 |
| P4-完整性.1 前端加载前比对 | **Partial/Blocked** | 构建层 `gen_integrity.sh` 已做；运行时 `crypto.subtle` 比对违反「纯壳」红线 |
| P2/P4 治理（registry/workflow） | **Optional** | 参考他项目治理，非本项目 MVP |
| 接 `release-please` | **Optional** | 明确可选 |

> 结论：可离线、可形式化、可验证范围内的能力已全部落地并通过 17 门禁；剩余项均因 **moot/需真实环境/可选/与红线冲突** 未做，**不虚勾**。
