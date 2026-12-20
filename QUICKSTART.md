# Quickstart（5 分钟跑起来）

> 目标：新环境从零到「CLI 判定 + Web 演示 + 服务端判定 + 一键验收」全跑通。更完整的说明见 `README.md` / `docs/USER_GUIDE.md`。

## 0. 前置
- Rust 1.83+ 与 `cargo`；Node 18+（前端测试/构建 wasm/本地静态服务）。
- 平台：macOS / Linux。**断网也可构建运行**（`--offline`）。

## 0.1 双轨上手（先选你是哪类）

先看 [`docs/PRODUCT.md`](docs/PRODUCT.md) 的角色/入口矩阵，二选一：

- **技术轨（A 类：Rust/DevOps/AI 平台，约 3–5 分钟）**
  ```bash
  just doctor          # 前置一键检查（cargo/node/wasm/integrity）
  cargo build --offline
  just demo            # 看到 BLOCK / ALLOW / 审计链（首张拦截立即可见）
  ```
- **非技术轨（B 类：合规/业务/演示）**
  ```bash
  just web-serve       # 本地静态服务（web/）
  # 浏览器打开提示地址 → 点「▶ 自动演示」→ 看到首张红色拦截卡
  ```

遇到问题：先看 [`docs/FAQ.md`](docs/FAQ.md) 与 [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md)；
工程踩坑经验见 [`docs/EXPERIENCE.md`](docs/EXPERIENCE.md)；隐私与零遥测见 [`docs/PRIVACY.md`](docs/PRIVACY.md)。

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
