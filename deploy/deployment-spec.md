# FactSeal（鉴真·合规闸门）部署规格书

> 参考部署规格模板结构编写，适配 FactSeal 技术栈（Rust 判定闸门 + 三态 allow/block/review + 追加式审计链 + Lean/Kani 证明 + WASM 纯壳 + PostgreSQL）。

## 1. 云资源需求
- **ECS**：1 台，2 核 4GB，Ubuntu 22.04 LTS。
- **安全组**：入方向开放 80（HTTP）与 443（HTTPS）端口；其余端口默认拒绝；出方向按需放行。
- **弹性公网 IP（EIP）**：分配 1 个并绑定到该 ECS，用于公网访问。
- **数据盘（建议）**：≥20GB，用于 PostgreSQL 数据与追加式审计链持久化。

## 2. 应用部署配置
- **部署目录**：`/var/www/factseal`
- **运行时**：Rust release 二进制（`factseal` CLI / `factseal-server`），无需 Python 运行时。
- **数据库**：PostgreSQL（生产默认，fail-closed；SQLite 仅用于本地/离线演示，不进生产编排）。
- **反向代理**：Nginx（80 强制跳转 443、TLSv1.2/1.3 + 强套件 + HSTS、`limit_req/limit_conn` 限流、剥离伪造 `X-Tenant`/`X-User` 身份头）。
- **凭据管理**：高德 API 不涉及；应用凭据仅从环境变量/凭据文件读取，且**仅存 SHA-256 摘要**，绝不存明文 secret。
- **关键环境变量**：
  - `FACTSEAL_STORAGE=postgres`
  - `DATABASE_URL=postgres://<user>:<pass>@<host>:5432/factseal`
  - `FACTSEAL_AUTH_MODE=credential`（缺凭据即启动失败）
  - `FACTSEAL_CREDENTIALS=/etc/factseal/credentials.json`
  - `FACTSEAL_CAPABILITIES=/etc/factseal/capabilities.json`
  - `FACTSEAL_ADDR=0.0.0.0:8099`

## 3. 验收标准
- **公网可访问**：通过 EIP 的 80/443 端口打开首页返回 HTTP 200。
- **健康/就绪**：`/healthz`、`/readyz` 返回 200，`readyz` 中 `backend=postgres`。
- **判定功能**：`POST /decide` 返回三态 `allow/block/review`；异常输入 fail-closed（大额/PII/熔断路径无 allow 泄漏）。
- **审计链**：`/audit` 可复核（SHA-256 封签 + 追加链 + 收据），写入/读回/校验一致。
- **页面加载**：WASM 纯壳首页正常渲染，无 404。

## 4. 关联文档
- 部署前检查清单：`deploy/PRE_DEPLOY_CHECKLIST.md`
- 完整性核对：`deploy/deployment-spec.checklist.md`
- 运维/回滚/备份：`scripts/upgrade.sh`、`scripts/rollback.sh`、`scripts/monitor.sh`
