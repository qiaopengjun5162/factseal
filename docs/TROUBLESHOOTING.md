# 故障排查（Troubleshooting）

> 按现象查因、给命令。未列的请开 issue 或查 `docs/OPERATIONS.md`。

## 服务端
| 现象 | 原因 | 处理 |
|---|---|---|
| 启动报 `凭据加载失败：未设置 FACTSEAL_CREDENTIALS` 并退出 | 默认 `credential` 模式（fail-closed）缺凭据 | 生产：设 `FACTSEAL_CREDENTIALS=deploy/credentials.json`；本地测试：`FACTSEAL_AUTH_MODE=header` |
| `POST /decide` 返回 **403** | header 模式 `x-tenant/x-user` 非该租户 member | 用 seed 身份 `x-tenant: default` `x-user: alice`，或配 ReBAC 关系 |
| `/health` **404** | 端点是 `/healthz` / `/readyz`（非 `/health`） | `curl /healthz`、`/readyz` |
| `credential` 模式请求 **401** | 未带 `Authorization: Bearer <id>.<secret>` 或凭据被 `revoked` | 校验凭据文件与 token |
| **429** | 命中限流/nginx `limit_req` | 降低频率或调 `limit_req` 参数 |
| **503/504** | 熔断/存储超时/请求超时（fail-closed） | 看 `/metrics` 与日志；查存储连通 |
| 端口被占用 | 旧进程/端口冲突 | `scripts/stop.sh`（含端口兜底）或改 `FACTSEAL_ADDR` |

## 构建 / 证明
| 现象 | 处理 |
|---|---|
| `cargo build --offline` 失败（缺依赖） | 先联网 `cargo fetch` 或去掉 `--offline` 预取一次 |
| `proof_honesty` 报 stale（改了 core/evidence） | 重签：`./target/debug/factseal-xtask proof-receipt write`、`./target/debug/factseal-xtask provenance write`、`./target/debug/factseal-xtask evidence-receipt --write`、`./target/debug/factseal-xtask kani-reach --write`、`./target/debug/factseal-xtask proof-roadmap --write`、`./target/debug/factseal-xtask proof-check --write-readme` |
| `pure_shell`/wasm 完整性失败 | `bash scripts/gen_integrity.sh`（写 `web/integrity.json`）后重跑；重建 wasm：`wasm-pack build crates/web-wasm --target web --out-dir ../../web/pkg --release` |
| `gates.lock` 校验失败（改了 gates.toml 的 required/stage/scope） | 显式 `./target/debug/factseal-xtask gates --freeze` 重新冻结，并走 CODEOWNERS 复核 |

## 前端
| 现象 | 处理 |
|---|---|
| Web 页面 WASM 不加载 | 确认 `web/pkg/*.wasm` 与 `web/integrity.json` 一致；用 `http.server`（file:// 下 WASM 受限） |
| SRI 拦截（legacy 页） | 改 `www/app.js` 后需更新 `www/index.html` 的 `integrity`（sha384）；主入口为 `web/` |

## 部署 / TLS
| 现象 | 处理 |
|---|---|
| nginx TLS 不生效/`nginx -t` 失败 | 证书须放 `deploy/certs/{fullchain.pem,privkey.pem}`；`docker run --rm -v $PWD/deploy/nginx.conf:/etc/nginx/conf.d/default.conf:ro -v $PWD/deploy/certs:/etc/nginx/certs:ro nginx:1.27-alpine nginx -t` |
| docker daemon 未运行 | 启动 Docker/OrbStack 后重试；`docker compose config` 可在无 daemon 时做语法校验 |

## 依赖安全
| 现象 | 处理 |
|---|---|
| `cargo audit` 报 CVE | 见 `docs/SECURITY_DEPENDENCIES.md`（已修复/登记/治理路径） |
