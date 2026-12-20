# 服务端 API（API Reference）

> 机器可读规格见 `docs/openapi.yaml`。服务端默认 `127.0.0.1:8099`。

## 认证
- **credential 模式（生产默认、fail-closed）**：`Authorization: Bearer <id>.<secret>`；身份取自凭据（`tenant/user = id`）。
- **header 模式（仅本地/测试）**：`x-tenant: <t>` + `x-user: <u>`；服务端忽略客户端伪造，只认该头（**生产禁用**）。
- 失败：缺/无效/撤销 → `401`；已认证无权限 → `403`。

## 端点
| 方法 | 路径 | 说明 | 鉴权 |
|---|---|---|---|
| GET | `/healthz` | 存活探针 | 否 |
| GET | `/readyz` | 就绪（store 连通 + 策略可加载），未就绪 503（含 backend） | 否 |
| GET | `/metrics` | Prometheus 文本（请求数/判定分布/熔断/存储失败） | 建议内网 |
| POST | `/decide` | 执行前判定 + 封签 + 收据 + 落审计 | 是（member） |
| GET | `/audit` | 审计链与锚点 | 是 |
| POST | `/workflow/check` | 多步工作流逐步判定 + 聚合收据 | 是 |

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
