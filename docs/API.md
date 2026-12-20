# 服务端 API（API Reference）

> 机器可读规格见 `docs/openapi.yaml`。服务端默认 `127.0.0.1:8099`。

## 认证
- **credential 模式（生产默认、fail-closed）**：`Authorization: Bearer <id>.<secret>`；身份取自凭据（`tenant/user = id`）。
- **header 模式（仅本地/测试）**：`x-tenant: <t>` + `x-user: <u>`；服务端忽略客户端伪造，只认该头（**生产禁用**）。
- 失败：缺/无效/撤销 → `401`；已认证无权限 → `403`。

## 端点
| 方法 | 路径 | 说明 | 鉴权 / 能力 |
|---|---|---|---|
| GET | `/healthz` | 存活探针 | 否 |
| GET | `/readyz` | 就绪（store 连通 + 策略可加载），未就绪 503（含 backend） | 否 |
| GET | `/metrics` | Prometheus 文本（请求数/判定分布/熔断/存储失败） | 建议内网 |
| POST | `/decide` | 执行前判定 + 封签 + 收据 + 落审计 | 是 / suggest·decide（可限额） |
| GET | `/audit` | 审计链与锚点 | 是 / read·audit |
| POST | `/workflow/check` | 多步工作流逐步判定 + 聚合收据 | 是 / suggest·workflow |
| GET | `/workflow/{run_id}` | 取已存工作流整体结论（跨租户天然 404） | 是 / read·workflow |

## `/decide` 示例
```bash
curl -s -X POST http://127.0.0.1:8099/decide \
  -H 'content-type: application/json' \
  -H 'x-tenant: default' -H 'x-user: alice' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}'
# => {"verdict":"block","decision":"BLOCK: 退款 5000000 分超过单笔上限 1000000 分", ...}
```
请求体：`{ op_type: string, amount_cents: i64, contains_pii: bool }`
响应：`verdict` ∈ `allow|block|review`；附封签与收据字段（见 openapi `DecideResp`）。

## 状态码
`400` 参数错误 · `401` 未认证 · `403` 无权限 · `429` 限流 · `500` 内部错误 · `503` 未就绪/熔断 · `504` 超时。

## 契约与一致性
- 服务端判定与 CLI/MCP/Web(WASM) **同源**（同一份 `core` 编成），同一操作同封签（三端一致，见 `proofs/`）。
- 生产务必置于 TLS 反代（nginx 443）之后；`/metrics` 限内网。

## `/workflow/check` 幂等与 run_id 绑定

- `run_id` 可省略：由 **steps 指纹**（label|op_type|amount|cpi 串联的 sha256）生成 `wf-<16hex>`。
- 幂等键为 `(tenant, run_id)`，但**必须同时校验 steps 指纹**：
  同一 `run_id` 换成不同 steps → **409 Conflict**（`{"error":"Conflict"}`），绝不返回旧结论；
  steps 相同重放 → `200` 且 `stored=true`（返回首次结论与封签）。
- 为什么：防止「先跑一次 allow，再用同 run_id 塞危险 steps 复用缓存结论」的绕过。
- 旧库（无指纹列）升级后首次命中会按 409 处理（fail-closed），重新用新 run_id 或重跑即可。

## 未提供的端点（设计决定）

- **不提供批量写审计链的 HTTP API**（如 `POST /audit/bulk`）。审计链是「谁做了什么」的凭据，批量写入口会扩大伪造/污染面；
  生产回填/迁移只走运维通道（`PgStore::append_many` 或数据库迁移），不对外暴露。
