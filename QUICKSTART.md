# Quickstart（5 分钟跑起来）

> 目标：新环境从零到「CLI 判定 + Web 演示 + 服务端判定 + 一键验收」全跑通。更完整的说明见 `README.md` / `docs/USER_GUIDE.md`。

## 0. 前置
- Rust 1.83+ 与 `cargo`；Node 18+（仅前端测试/构建 wasm 时需要）；`python3`。
- 平台：macOS / Linux。**断网也可构建运行**（`--offline`）。

## 1. 构建与测试
```bash
cargo build --offline
cargo test --workspace --offline        # 全绿即通过
```

## 2. CLI：执行前判定
```bash
./target/debug/factseal decide refund 50000      # BLOCK（超单笔上限）
./target/debug/factseal decide refund 5000       # ALLOW
./target/debug/factseal decide export 0 --pii    # BLOCK（含 PII）
./target/debug/factseal receipt refund 50000     # 三栏(已机械验证/依赖假设/不覆盖)+封签
./target/debug/factseal demo                     # 一拦一放 + 审计链校验
```

## 3. Web 控制台（纯壳，Rust→WASM 本地判定）
```bash
cd web && python3 -m http.server 8765
# 浏览器打开 http://127.0.0.1:8765 （策略台 / 拦截台 / 审计链）
```

## 4. 服务端（权威判定，默认 PostgreSQL）
```bash
# 首次：本机建库（生产请用强口令与独立账号）
createdb -h 127.0.0.1 -U postgres factseal

# 生产口径：PostgreSQL + header 本地鉴权（生产改 credential，见下文）
DATABASE_URL='postgres://postgres@127.0.0.1:5432/factseal' \
FACTSEAL_ADDR=127.0.0.1:8099 FACTSEAL_AUTH_MODE=header \
  ./target/release/factseal-server &

curl -s http://127.0.0.1:8099/healthz ; echo
curl -s http://127.0.0.1:8099/readyz  ; echo   # 期望 {"backend":"postgres",...}
curl -s -X POST http://127.0.0.1:8099/decide -H 'content-type: application/json' \
  -H 'x-tenant: default' -H 'x-user: alice' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}' ; echo
```
> 本地无 PostgreSQL 时，可显式回退 SQLite（**仅本地/离线演示，生产不用**）：
> `FACTSEAL_STORAGE=sqlite FACTSEAL_DB=/tmp/factseal.db FACTSEAL_ADDR=127.0.0.1:8099 FACTSEAL_AUTH_MODE=header ./target/release/factseal-server &`
>
> **生产**：必须用 `credential` 模式（`FACTSEAL_CREDENTIALS` + `FACTSEAL_CAPABILITIES`），置于 TLS 反代之后；见 `docs/DEPLOY.md` / `docs/DEPLOY_SPEC.md`。

## 5. Docker（可选，含 TLS）
```bash
docker compose -f deploy/docker-compose.yml up -d                         # 默认 server + postgres
docker compose -f deploy/docker-compose.yml --profile nginx up -d         # + nginx(443)
# 证书放 deploy/certs/{fullchain.pem,privkey.pem}（.gitignore 已忽略私钥）
```

## 6. 一键验收
```bash
bash scripts/acceptance.sh     # build → evidence(全门禁) → wasm完整性 → 性能基准 → 服务端冒烟，输出 PASS/FAIL
```

## 常见问题
见 `docs/TROUBLESHOOTING.md`。
