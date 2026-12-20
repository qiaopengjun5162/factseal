# 架构（Architecture）

> 目标：一个**判定内核**，多端复用；判定与证据分离；前端纯壳；所有可执行路径 fail-closed。

## 1. 组件与依赖方向

```
                 ┌──────────────┐
      CLI ──────▶│  factseal-   │◀────── MCP（stdio）
   (crates/cli)  │     core     │◀────── HTTP（crates/service）
                 │ (零依赖纯函数) │◀────── Web（crates/web-wasm→WASM）
                 └──────┬───────┘
                        │ 判定结论（0/1/2）
                 ┌──────▼───────┐
                 │ factseal-    │  封签 v1 / 追加式审计链 / 收据
                 │  evidence    │
                 └──────┬───────┘
                        │ append / verify / anchor
                 ┌──────▼───────┐
                 │  storage     │  SQLite | PostgreSQL（同语义）
                 └──────────────┘
```

- `crates/core`：**零依赖**判定内核（`gate.rs`、`cmdguard.rs`、`flowguard.rs`、`policystate.rs`、`deobfuscate.rs` 等）。
  无 `unsafe`；Kani 证明 total（无 panic/无溢出）；Lean 独立规格另有 `lean/`。
- `crates/rules`：规则/模式层（HEURISTIC），经 core 暴露给各端。
- `crates/evidence`：封签（SHA-256，算法版本 `v1`）、审计链（前封签相接）、收据（三栏：已证/假设/不覆盖）。
- `crates/service`：axum HTTP 服务；中间件洋葱：CORS → 访问日志 → 请求超时 → 治理（认证/限流）→ panic 兜底 → handler。
- `crates/cli`：`factseal` 命令（decide/guard/audit/policy/integrate/mcp 等）。
- `crates/sdk`：嵌入方调用。
- `crates/web-wasm`：把 core 编译成 WASM；浏览器只做渲染与调用（纯壳）。
- `crates/xtask`：工程工具（门禁/证据/证明/发布检查），替代原 `scripts/*.py`。

依赖方向约束由门禁 `check_arch` 强制：核心不依赖服务层；web-wasm 白名单；前端无业务算法。

## 2. 一次判定的数据流

1. **入口治理**（服务端）：认证（`credential` 模式 `Authorization: Bearer <id>.<secret>`，摘要常量时间比较）→ 限流（默认 1000/s/进程，可配）。
2. **判定**：`decide_code(kind, amount, pii, cap)` 纯函数返回 `0=allow / 1=block / 2=review`；策略激活为三层门禁（draft→prove→activate）。
3. **封签**：对操作、结论、渠道等字段做规范化后 SHA-256，得到 `v1:<hex>`；未知算法版本直接拒绝（不静默退回）。
4. **留痕**：审计链追加（`seq`、`action`、`seal`，前封签相接）；SQLite 单连接串行 / PostgreSQL 事务 + advisory lock。
5. **收据**：返回 `proven / assumed / not_covered` 三栏，消费方可拒绝未知版本。

## 3. 边缘与信任边界

- 浏览器：纯壳，仅调用 WASM/HTTP；CSP + SRI；不持有判定算法。
- 网关：nginx 终止 TLS（1.2/1.3）、限流、剥离客户端身份头；应用信任网关但**仍自行校验凭据**。
- 存储：SQLite（单实例）与 PostgreSQL（多实例）；两者判定与封签逐字节一致（`storage_parity` 门禁 + `pg_it` 实测）。
- 证明资产：`crates/core/tests/proofs_*.rs`（Kani）、`lean/`（规格+穷举对账）、`proofs/*.tsv`（承诺/证据台账）。

## 4. 证据与门禁（工程侧）

- 门禁单一事实源：`gates.toml` → `gates.lock`（指纹冻结）；本地钩子与 CI 同源执行。
- 反注水：`proofs/promises.tsv` ↔ `proofs/ledger.tsv` ↔ 源码三方核对（`factseal-xtask proof-check`，含 7 个变异体自测）。
- 证明绑定：`proofs/proof-receipt.json`（source/rule/manifest/tool 摘要）；构建来源：`proofs/provenance.json`。
- 实测数据：`docs/PERFORMANCE.md`（只写实测，未测项如实标注）。

## 5. 部署形态

- 单机：二进制 + SQLite（`scripts/start.sh`）；容器：`deploy/docker-compose.yml`（server / 可选 postgres / 可选 nginx TLS）。
- 多实例：PostgreSQL + 共享存储；审计链一致性由事务 + 租户级 advisory lock 保证；已实测 2 实例/6000 条链（`docs/PERFORMANCE.md` §2.6）。

## 6. 为什么这样分层

- **判定与证据分离**：判定必须可被形式化验证（纯函数）；封签/IO/协同放在 evidence/service，避免污染内核。
- **多端同核**：CLI/MCP/HTTP/WASM 共用同一 core，避免「不同端不同结论」；三端一致由 e2e 门禁验证。
- **前端纯壳**：把算法从浏览器移走，减少可篡改面，便于 CSP/SRI 与静态断言。
