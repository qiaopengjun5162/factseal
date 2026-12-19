# 服务层（鉴权 / 审计存储 / HTTP / 签名 / 部署）

## HTTP API（服务端权威判定，axum）

> OpenAPI 规范：`docs/openapi.yaml`（可据此生成 client/SDK）。
- `GET /health` → `ok`
- `POST /decide` body `{"op_type","amount_cents","contains_pii"}` → `{"verdict","decision","seal","receipt"}`，并落审计库
- `GET /audit` → `{"verified",count,"anchor":{len,head_seal},"entries":[...]}`

> 客户端（CLI/MCP/Web）只发起；权威判定在服务端（对应 THREAT_MODEL 第九章"客户端可绕过"）。

## 数据（SQLite，rusqlite bundled）
表 `audit(seq INTEGER PK, prev_seal TEXT, action TEXT, seal TEXT, created_at TEXT)`；链结构与校验复用 `evidence::chain`，`head()` 产出锚点(防删尾)。

## 鉴权（ReBAC，simple-zanzibar 0.2.1）
默认 schema：`tenant{admin,member}`、`resource{owner,viewer=union(this, owner)}`；`Auth::grant("resource:r1#owner@user:alice")`、`Auth::can("resource","r1","viewer","alice")`。

## 安全能力
- **Ed25519 证据签名**：`signing::{EvidenceSigner, verify_hex}`；密钥由部署方提供（接收 seed，不擅自持久化）。
- **链锚定**：`chain::{Anchor, verify_against_anchor}`，防删尾/截断。
- **防绕过**：`cmdguard` 拦 `base64 -d|sh`/`xxd -r|sh`，`eval` 复核。
- **WASM 完整性**：`scripts/integrity.sh` → `web/integrity.json`（部署层 SRI/CSP/加载前校验）。

## 部署
见 `deploy/README.md`（`docker build/run`、`FACTSEAL_ADDR/FACTSEAL_DB`、健康检查、持久化卷）。

## 红线
核心 `core/evidence` 零依赖（`just check-arch` 守）；生产代码零 panic/unwrap；前端纯壳。
