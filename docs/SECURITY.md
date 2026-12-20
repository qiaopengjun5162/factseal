# 安全策略（Security Policy）

## 支持版本

| 版本 | 支持 |
|---|---|
| `0.1.x`（当前） | 是（安全修复仅进入主线） |
| 更早/未发布分支 | 否 |

## 报告漏洞

- 优先使用仓库托管平台的**私密漏洞报告 / Security Advisory**（不要开公开 issue）。
- 若无法使用平台私密通道：通过仓库提交者信息联系项目所有者，主题标明 `[SECURITY]`。
- 请提供：受影响版本/提交、复现步骤或 PoC、影响评估、是否已公开。
- **不要**在报告中附带真实生产凭据、租户数据或密钥；示例数据即可。

## 响应目标（尽力而为，非合同 SLA）

| 阶段 | 目标 |
|---|---|
| 收到确认 | 72 小时内 |
| 初步定级（Critical/High/Medium/Low） | 7 天内 |
| 修复/缓解计划 | 按定级排期；Critical 优先阻断发布 |
| 协调披露 | 修复发布后 90 天内，或双方约定 |

## 范围

**在范围内**：`crates/*`（判定内核、证据链、服务端、CLI、SDK、WASM）、`deploy/*`（compose/nginx/Dockerfile）、
`scripts/*`（门禁与运维脚本）、`web/*` 与 `www/*`（纯壳前端、CSP/SRI）。

**不在范围内**：第三方依赖自身缺陷（登记与治理见 `docs/SECURITY_DEPENDENCIES.md`）、宿主机/网络/身份提供商、
部署方未按 `docs/DEPLOY.md`、`docs/OPERATIONS.md` 加固导致的配置问题。

## 已知边界（不冒充保证）

- 判定**规则本身是否合法/正确**不由工具证明；工具证明的是「规则定好后实现忠实、执行无漏、代码健壮」。
  详见 `docs/HONESTY_MATRIX.md`、`docs/FORMAL_GUARANTEES.md`、`docs/THREAT_MODEL.md`。
- 命令/数据流/文件护栏属**规则层（HEURISTIC）**，可被新变体绕过；不构成形式化保证。
- TLS 终止于 nginx；应用不证网关正确性、不证防重放。生产必须置于可信网关之后并启用 `credential` 模式。
- 凭据为静态摘要校验（sha256，常量时间比较）；不在本工具内提供密钥托管/轮换编排。
- 审计链**链内自洽不防整段截尾**；防删尾依赖 receipt 锚点/外部锚定（见 `docs/PROMISES.md` P20）。

## 安全控制（已实现，有证据）

- **fail-closed**：限流 429、鉴权 401/403、熔断 503、超时 504；任何失败路径**绝不返回 allow**。
- **探针最小暴露**：`/healthz`、`/readyz` 免凭据；`/metrics` 需认证。
- **身份不可伪造**：`credential` 模式忽略 `x-tenant/x-user`；nginx 再剥离一次客户端身份头。
- **细粒度授权（Capability）**：主体×对象×读/建议/改 + 金额上限；同对象多授权按交集（最严）生效；
  credential 模式缺授权文件拒绝启动（fail-closed）。
- **封签与审计链**：版本化 SHA-256 封签、追加式链、篡改/截尾边界有测试与证明（`crates/evidence`）。
- **前端纯壳**：业务判定只在 Rust/WASM/服务端；页面含 CSP，外部资源带 SRI（`web/pure_shell_check.mjs` 门禁）。
- **供应链**：`gitleaks`、`cargo-deny` 门禁（CI 与本地均可跑）；依赖清单 `docs/SECURITY_DEPENDENCIES.md`。
  `.gitleaks.toml` 仅豁免**示例凭据/本地自签测试证书/平台临时文件**（均不入库），不掩盖真实 secret；
  `deny.toml` 当前**无 advisory 豁免**（已修复项已移除 ignore）。
- **不留明文秘密**：凭据只存摘要；日志不打印 secret。

## 安全审查记录

- 三轮安全审查报告：`docs/SECURITY_REVIEW_ROUND1.pdf`、`ROUND2.pdf`、`FINAL.pdf`（对应 `.md` 源）。
- 依赖风险与治理路径：`docs/SECURITY_DEPENDENCIES.md`（含 curve25519 CVE 修复、libsqlite3 治理计划）。
- 等保 2.0 **自评估**（非第三方测评）：`docs/DENGBAO_PRE_ASSESSMENT.pdf`、`docs/COMPLIANCE_DENGBAO.md`。

> 第三方等保测评尚未完成；任何「已通过等保」的表述都不准确。
