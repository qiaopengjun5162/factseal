# 鉴真·合规闸门 · 第一轮代码安全检查报告

- 项目：FactSeal Gate（鉴真·合规闸门）
- 审查轮次：第 1 轮（修复前基线）
- 审查方式：Code Review Skill 五步流程（参数评估 → 风险发现 → 深度分析 → 置信度评估 → 结果生成）
- 审查范围：`crates/`（core / evidence / cli / service / sdk / web-wasm / rules）、`web/`、`www/`、`scripts/`
- 风险维度：内存安全 / 注入漏洞 / 并发问题 / 资源管理 / 信息泄露
- 严重度定义：HIGH（可直接致崩溃/数据损坏/可利用漏洞）、MEDIUM（可致异常行为/潜在安全风险）、LOW（代码质量/加固建议）

## 一、结论摘要

| 维度 | 结论 | 说明 |
|---|---|---|
| 内存安全 | ✅ 良好 | 核心/证据/CLI/WASM `#![forbid(unsafe_code)]`；无裸指针；`decide_code` 经 Kani 证明 total（无 panic/无溢出）；整数用 `try_from` fail-closed |
| 注入漏洞 | ✅ 无实际注入 | SQL 全 sqlx 参数化（`$1` bind）；无外部命令执行（无 `Command::new` 执行）；唯一字符串 SQL 处 `table` 为硬编码常量（LOW 反模式） |
| 并发问题 | ✅ 良好 | PG 事务级 `advisory_xact_lock` + `PRIMARY KEY(tenant,seq)` 双保险；Mutex 中毒全部安全处理（无 panic） |
| 资源管理 | ✅ 良好 | 连接池/超时/限流/熔断齐备；SDK 响应体上限 8MB；`cmdguard` 深度≤8+长度≤64KB；`deobfuscate`≤3 层 |
| 信息泄露 | ⚠ 1 项 MEDIUM | 前端 `innerHTML` 未转义 + CSP `unsafe-inline` → server 模式存在 XSS 潜力；另有 1 项 LOW（凭据摘要非常量时间比较） |

**总体：未发现 HIGH 级问题；1 项 MEDIUM（前端 XSS 潜力，需 server 模式 + 恶意 action 输入才触发）；若干 LOW 加固项。**

## 二、逐维度审查

### 1. 内存安全（memory）
- **事实**：`crates/core/src/lib.rs:6`、`crates/evidence/src/lib.rs:8`、`crates/cli/src/main.rs:4`、`web-wasm`（注释声明）均 `#![forbid(unsafe_code)]`；全仓无 `unsafe` 代码块。
- **事实**：`crates/service/src/storage/pg.rs:50` `u32_of` 用 `u32::try_from(v)`，越界即 `StoreError::Internal`，**禁止 `as` 静默回绕**。
- **事实**：`decide_code` 由 Kani harness（`proof_decide_code_in_range` 等）证明：任意输入不 panic、结论属 {0,1,2}、无溢出（见 `proofs/kani_results.tsv`）。
- **事实**：递归均有界——`cmdguard.rs:137` `MAX_NORMALIZE_DEPTH=8`、`:138` `MAX_CMD_LEN=64KB`；`deobfuscate.rs:5` `MAX_DEPTH=3`；并有 `depth_capped_no_stack_overflow` 测试。
- **结论**：内存安全良好。
- **LOW-1**：`service` / `sdk` / `rules` 三 crate 未声明 `#![forbid(unsafe_code)]`（核心/证据/CLI/WASM 已声明）。当前三者无 `unsafe` 代码，属**加固空缺**（防未来引入）。

### 2. 注入漏洞（injection）
- **SQL**：`pg.rs` 全部 `query/query_as` + `.bind($1/$2…)` 参数化（如 `pg.rs:65-86`、`144-154`、`199-220`）；`sqlite.rs` 为 rusqlite 参数化。**无 SQL 注入**。
- **LOW-2**：`legacy.rs:20` `format!("PRAGMA table_info({table})")` 为字符串拼接；`table` 实参为常量 `"audit"`（`legacy.rs:35`），**当前不可控、无注入**；属反模式，若未来参数化需改用白名单/校验。
- **命令注入**：全仓**无 `std::process::Command` 执行外部命令**（仅 `process::id`/`exit`）；`guard-cmd`/`guard-flow`/`guard-file` 仅做**文本判定**，不执行被检命令。**无命令注入面**。
- **路径**：CLI 读取用户指定文件（`seal/verify/audit`）属工具正当行为；未见将用户路径拼接进系统调用执行。
- **结论**：无实际注入漏洞。

### 3. 并发问题（concurrency）
- **事实**：`pg.rs:57-94` 同租户 `append` 用 `pg_advisory_xact_lock(hashtext($1))` 事务级串行化链头读-算-写，配合 `PRIMARY KEY(tenant,seq)` 双保险。
- **事实**：`server.rs` 生产段（1-923）所有 `.lock()` 均以 `if let Ok(..)` 或 `.map_err(|_| ApiError::Internal)?` 处理中毒，**不 panic**；`sqlite.rs:45`、`observe.rs:194` 用 `unwrap_or_else(|p| p.into_inner())`。`server.rs:1337` 的 `lock().unwrap()` 位于 `mod tests`（第 924 行起）。
- **结论**：并发安全良好，无死锁/中毒 panic 路径。

### 4. 资源管理（resource）
- **事实**：`pg.rs:21-33` 连接池 `max_connections(8)` + `acquire_timeout(5s)` + `statement_timeout=3000ms`；`server.rs:33` 请求超时 10s；限流(429)/熔断(短路 503)齐备。
- **事实**：SDK 响应读取上限 `MAX_RESP_BYTES=8MB`（防不可信服务端 OOM）；`cmdguard` 命令长度上限 64KB、`deobfuscate` 深度上限 3。
- **结论**：资源管理良好，无未受控放大路径。

### 5. 信息泄露（information）
- **事实（正面）**：`credentials.rs` 仅存 secret 的 sha256 摘要（`:18` `digest_secret`），无明文；`auth_failure_action`（`:52`）不含 secret；日志仅有公钥（`admin_main.rs:67` `public_key_hex`），无 secret/token/密码打印。
- **MEDIUM-1（前端 XSS 潜力）**：`web/index.html:193` `res.innerHTML = tag + "<span class='why'>" + decision + "</span>"`；`:245/:259` 审计表 `tr.innerHTML` 拼接 `e.action`/`tag`；`:198` 发票 `innerHTML` 拼接 `seal` 与 receipt 字段；`www/app.js:48` 同理。上述字符串经 `innerHTML` 注入未做 HTML 转义；配合 `web/index.html:5` CSP `script-src ... 'unsafe-inline'`（允许内联/事件处理器），在**server 模式**下若 `action` 含恶意 HTML（多租户/外部 API 提交），审计台渲染可触发存储型 XSS。
  - 触发约束：需 server 模式 + 攻击者可写入含 HTML 的 `action`；本地 WASM 演示场景（`SCEN` 硬编码于 `:164-169`）不可控，暂不触发。
  - 置信度：7（`innerHTML` 未转义为直接代码证据；实际触发依赖上述条件）。
- **LOW-3（凭据摘要非常量时间比较）**：`credentials.rs:47-48` `verify` 用 `digest_secret(secret) == cred.secret_digest`（字符串 `==` 短路比较）。理论上存在极微时序侧信道（比较对象为**摘要**而非明文，且需本地精确计时，经网络噪声基本不可利用）。
  - 置信度：6（间接证据，触发条件苛刻）。

## 三、风险汇总

| ID | 类别 | 严重度 | 置信度 | 位置 | 摘要 |
|---|---|---|---|---|---|
| MEDIUM-1 | 信息泄露/XSS | MEDIUM | 7 | `web/index.html:193,198,245,259`、`www/app.js:48`、CSP `web/index.html:5` | innerHTML 未转义 + CSP unsafe-inline，server 模式 XSS 潜力 |
| LOW-1 | 内存加固 | LOW | 8 | `service`/`sdk`/`rules` crate 根 | 未声明 `#![forbid(unsafe_code)]` |
| LOW-2 | 注入反模式 | LOW | 8 | `crates/service/src/storage/legacy.rs:20` | `PRAGMA table_info({table})` 字符串拼接（当前 table 硬编码） |
| LOW-3 | 信息/时序 | LOW | 6 | `crates/service/src/credentials.rs:47-48` | 凭据摘要 `==` 非常量时间比较 |

## 四、加固方向（供修复轮参考，不含具体补丁）

- **MEDIUM-1（前端 XSS）**：审计台/结果/发票渲染由 `innerHTML` 拼接改为 `textContent` 或对插入串做 HTML 转义（`& < > " '`）；同时收紧 CSP，去掉 `script-src` 的 `unsafe-inline`（改为外部脚本 + nonce/hash）。服务端 `action` 落库前建议做输出编码或前端渲染时统一转义。
- **LOW-1**：为 `service`/`sdk`/`rules` 增加 `#![forbid(unsafe_code)]`，与核心对齐（编译期红线）。
- **LOW-2**：`PRAGMA table_info` 的 `table` 虽为常量，仍建议改为固定白名单校验（非拼接口径），避免将来参数化误用。
- **LOW-3**：凭据摘要比较改为常量时间比较（如逐字节异或累加后判零），消除时序侧信道。

## 五、覆盖与局限

- 本轮为**静态代码审查**（读码 + 模式定位 + 交叉证据），配合既有 Kani/Lean/测试结论；未做动态渗透与模糊测试。
- 未覆盖：部署环境（TLS/网关/防重放）属部署层，见 `docs/DEPLOY_SPEC.md` 诚实边界；第三方依赖（`simple-zanzibar`、`sqlx`、`axum` 等）的已知漏洞需另行 `cargo-deny`/SCA（CI 已含 `cargo-deny` 门禁）。
- 修复将在下一轮进行；本报告为**修复前基线**。
