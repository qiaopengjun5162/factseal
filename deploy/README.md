# 部署（P5）

## 构建/运行（容器）
```bash
docker build -t factseal-gate .
docker run -d --name factseal -p 8099:8099 -v factseal-data:/data factseal-gate
```
- 环境变量：`FACTSEAL_ADDR`（默认 127.0.0.1:8099）、`FACTSEAL_DB`（默认 factseal.db）。
- 审计库持久化到 `/data`（vol um 挂载）。

## 健康检查
```bash
curl -fsS http://127.0.0.1:8099/health   # -> ok
curl -fsS http://127.0.0.1:8099/audit     # -> {verified,count,anchor,entries}
```

## 权威判定 API
```bash
curl -sS -X POST http://127.0.0.1:8099/decide -H 'content-type: application/json' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}'
# -> {"verdict":"block","decision":"BLOCK: ...","seal":"v1:...","receipt":"{...}"}
```
> 服务端是权威判定；客户端（CLI/MCP/Web）只发起与展示。

## 本地直跑（不走容器）
```bash
cargo run -p factseal-service --bin factseal-server
```

## 前端 WASM 完整性（P4）
```bash
bash scripts/integrity.sh   # 生成 web/integrity.json（wasm sha256）
```
部署层（nginx/服务端）据此做 **SRI/CSP** 或加载前校验；前端保持纯壳，不在浏览器重算业务逻辑。
