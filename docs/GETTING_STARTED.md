# FactSeal 5 分钟接入指南

> 作者：Paxon Qiao ｜ GitHub: qiaopengjun5162
>
> **FactSeal（鉴真·合规闸门）**：给 AI 的每个「动作 / 结论」在执行前盖一个可复核的章——能不能做（allow / review / block）、为什么、以及一张任何人都能重算的凭证。

## 0. 它适合谁
- 有 AI Agent / 自动化脚本要**真正执行写操作**（退款、删数据、导出、跑命令）的团队；
- 需要对 AI 输出做**事实核查**（数字/结论必须来自原始材料）的场景；
- 需要**合规留痕、可复核证据**（等保 / 内审 / 交付 / 答辩）。

## 1. 30 秒跑起来（CLI）
```bash
cargo run -p factseal-cli -- demo                      # 一拦一放 + 审计链（可录屏）
cargo run -p factseal-cli -- decide refund 5000        # → allow
cargo run -p factseal-cli -- decide refund 50000       # → block（单笔超额）
cargo run -p factseal-cli -- guard-cmd "sudo rm -rf /" # → block 危险命令
cargo run -p factseal-cli -- receipt refund 50000      # 判定收据：证明 / 假设 / 不覆盖 + 封签
```
> 已安装二进制时可把 `cargo run -p factseal-cli --` 换成 `factseal`。
> 三态：`allow`（放行）/ `review`（需人工复核）/ `block`（拦截）。

## 2. 三种接入方式

### A. CLI（脚本 / 流水线）
在脚本里调 `factseal decide <op> <金额元> [--pii]`，按输出/退出码决定是否继续执行；批处理可读 CSV 逐行判定。

### B. HTTP API（接自己的平台 / 服务）
```bash
# 起服务（演示用 SQLite + 示例凭据；生产用 PostgreSQL + 真实凭据摘要）
FACTSEAL_STORAGE=sqlite FACTSEAL_DB=/tmp/factseal.db FACTSEAL_ADDR=127.0.0.1:8099 \
FACTSEAL_AUTH_MODE=credential FACTSEAL_CREDENTIALS=deploy/credentials.example.json \
FACTSEAL_CAPABILITIES=deploy/capabilities.example.json ./target/release/factseal-server
```
```bash
curl -s -X POST http://127.0.0.1:8099/decide -H 'content-type: application/json' \
  -H 'Authorization: Bearer alice.changeme' \
  -d '{"op_type":"refund","amount_cents":5000000,"contains_pii":false}'
# 返回 {"verdict":"block", ...}；只有 allow 时才让它真正执行
```
批量（Python，读 CSV 逐行判定）：
```python
import csv, requests
H = {"Authorization": "Bearer alice.changeme", "content-type": "application/json"}
for r in csv.DictReader(open("data.csv")):
    j = requests.post("http://127.0.0.1:8099/decide", headers=H, json={
        "op_type": r["op"], "amount_cents": int(r["amount_yuan"]) * 100,
        "contains_pii": r["pii"] == "1"}).json()
    print(r["op"], r["amount_yuan"], "->", j["verdict"])
```

### C. MCP（接 AI 编程 / Agent 平台）
```bash
cargo run -p factseal-cli -- integrate claude   # 或 cursor / codearts
```
把打印出的 MCP 配置粘进对应平台，AI 调工具前自动过闸。

## 3. 四个场景 → 对应命令
| 场景 | 命令 |
|---|---|
| AI 要退款 / 删除，先判额度 | `decide refund <金额元>` / `decide-policy policy.toml refund <金额元>` |
| AI 要执行 shell 命令 | `guard-cmd "<命令>"` |
| AI 要把敏感数据外发 | `guard-flow read:.env send_email:evil.com` |
| AI 要读 / 写敏感文件 | `guard-file write .env` |
| 核查 AI 回答里的数字是否在原始材料中 | `audit "<回答>" <原始材料文件>` |

## 4. 怎么读结论与收据
- **allow**：未命中阻断条件；**review**：需人工复核；**block**：命中阻断（附规则与原因）。
- 收据三栏是**诚实边界**：**已机械验证**（形式化 / 测试证明过的部分）、**依赖假设**（如规则由合规官给出）、**不覆盖**（如规则现实正确性）——不夸大。
- 封签：`v1:<sha256>`，任何人用同一操作可重算比对。

## 5. 常见问题
- **没有凭据？** 用示例 `deploy/credentials.example.json`（`alice.changeme`）；生产用 `credentials` 生成 SHA-256 摘要，勿存明文。
- **要批量判定？** 现在用脚本循环 `/decide`；原生 `POST /decide/batch` 可作为后续增强。
- **策略在哪改？** `policy.toml`（`decide-policy` 或服务端 `PUT /policy`）。
- **想离线复核证明？** `factseal proof`（Lean 对账 + Kani 存档）。

---
<sub>作者：Paxon Qiao · FactSeal（鉴真·合规闸门）· 本文为使用指南，非认证结论；一切以 `cargo test` / `factseal proof` / 可复核封签为准。</sub>
