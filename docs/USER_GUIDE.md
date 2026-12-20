# 用户上手指南（USER_GUIDE）

> 站在使用者角度：**你是谁 → 走哪条入口 → 第一步怎么敲 → 得到什么效果**。命令与端点均已对照当前代码/CLI 帮助。

## 1. 你是谁，先走哪条

| 你 | 第一步入口 | 30 秒效果 |
|---|---|---|
| 开发者试用 | `./target/debug/factseal demo` | 一拦一放 + 追加式审计链（可录屏） |
| 给 AI 助手加“闸门” | `factseal integrate claude`（或 `cursor`/`codearts`）→ 客户端起 `factseal mcp` | 危险命令/敏感文件/外发在**执行前**被 block/review |
| 要权威判定+审计+多租户 | 起 `factseal-server`（HTTP） | `/v1/decide` 判定+封签；`/v1/audit` 可回溯 |

## 1.1 前置检查（30 秒，强烈建议）

```bash
just doctor
```
会检查 `cargo` / `node` / `web/pkg/*.wasm` / `web/integrity.json` 是否就绪；缺什么会直接给出修复命令。

## 2. 第一步：把项目跑起来（一次性）
> 想先看端到端效果：`bash scripts/demo.sh`（CLI 判定 + 起服务 + `/v1/decide` + `/v1/audit`，自动收尾）。

```bash
cargo build --offline
cargo nextest run --offline      # 或 just ci（质量门禁）
./target/debug/factseal demo
```

## 3. 第二步（开发者）：本地判定与复核
```bash
factseal decide refund 5000000      # 超上限 → block（默认上限 1,000,000 元）
factseal decide refund 100          # → allow
factseal guard-cmd "rm -rf /"       # → block（灾难删除）
factseal receipt refund 5000000     # 收据：证明/假设/不覆盖 + 封签
factseal seal notes.txt             # 给文件算封签
factseal verify notes.txt <封签>    # 复核：重算比对
```
效果：任何结论带**可复核算封签**；同输入跨 CLI/MCP/Web 一致。

## 4. 第三步（给 AI 用）：接入客户端当执行前钩子
```bash
factseal integrate claude     # 打印 MCP stdio 配置（命令为 factseal mcp）
```
按提示写入 `~/.claude.json` 的 `mcpServers`（`cursor`/`codearts` 同理）。效果：AI 要执行的命令、读写的文件、跨工具外发，在**真正发生前**被拦或转人工复核。

## 5. 第四步（团队/生产）：起权威服务端
本地（SQLite + 便捷 header 模式）：
```bash
FACTSEAL_STORAGE=sqlite FACTSEAL_AUTH_MODE=header \
  cargo run -p factseal-service --bin factseal-server     # :8099
curl -s -X POST localhost:8099/v1/decide -H 'content-type: application/json' \
  -H 'x-tenant: default' -H 'x-user: alice' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}'
curl -s localhost:8099/v1/audit -H 'x-tenant: default'
```
生产（PostgreSQL + 凭据认证，fail-closed；默认编排即 PostgreSQL）：
```bash
# 首次部署前：替换凭据/授权文件，并改 POSTGRES_PASSWORD 与 DATABASE_URL
docker compose -f deploy/docker-compose.yml --profile nginx up -d
# 仅本地二进制调试（不推荐生产）：
FACTSEAL_STORAGE=postgres DATABASE_URL=postgres://USER:PASS@host:5432/db \
FACTSEAL_AUTH_MODE=credential FACTSEAL_CREDENTIALS=deploy/credentials.json \
FACTSEAL_CAPABILITIES=deploy/capabilities.json \
cargo run -p factseal-service --features pg --bin factseal-server
```
端点一览：`/v1/decide`、`/v1/audit`、`/v1/policy(+versions/rollback)`、`/v1/config(+versions/rollback)`、`/v1/workflow/check`、`/v1/credentials`、`/healthz`、`/readyz`、`/metrics`、`/alerts`。

## 6. 第五步（合规/可复核）：看证明 + 看时间线
```bash
factseal proof                        # 离线证明结论（Lean 对账 + Kani 存档）
cd web && python3 -m http.server 8765 # 打开 127.0.0.1:8765（WASM 纯壳判定）
# 时间线：打开 web/timeline.html，填服务端 /audit 地址（可自动刷新、显示链校验）
```

## 7. 你会得到什么
1. 执行前就能拦（fail-closed，绝不默认放行）。
2. 每次结论可复核（判定→封签→收据，四端一致）。
3. 事后可审计（追加式审计链 + 时间线 + 链校验）。
4. 策略/配置可控（版本化、证明后生效、可回滚）。
5. 诚实边界：只证“实现忠实、执行无漏、代码健壮”，**不证规则本身合法**；规则需人来定。

## 8. 常见问题
- **401 / 403**：`credential` 模式下缺/错 `Authorization: Bearer <id>.<secret>` → 401；已认证但无该租户权限 → 403。本地可用 `FACTSEAL_AUTH_MODE=header`（仅本地/测试）。
- **时间线空白/回退样例**：服务端未起或跨端口被拦；确认 `/audit` 可达、CSP `connect-src` 放行该来源（本地默认放行 127.0.0.1/localhost）。
- **证明是不是在线跑**：`factseal proof` 只展示离线存档；真实证明在 CI 由 `proof_honesty` 门禁跑。
