# 鉴真·合规闸门 · 第二轮代码安全检查报告

- 项目：FactSeal Gate（鉴真·合规闸门）
- 审查轮次：第 2 轮（修复后复审 + 扩大覆盖）
- 审查方式：Code Review Skill 五步流程（参数评估 → 风险发现 → 深度分析 → 置信度评估 → 结果生成）
- 审查范围：全仓 `crates/`（core/evidence/cli/service/sdk/web-wasm/rules）、`web/`、`www/`、`scripts/`；重点复核第一轮修复，并补齐第一轮未深入模块（export/redact/mcp/sdk/resilience/observe/evidence-chain/web-wasm）
- 风险维度：内存安全 / 注入漏洞 / 并发问题 / 资源管理 / 信息泄露

## 一、结论摘要

| 维度 | 结论 | 关键依据 |
|---|---|---|
| 内存安全 | ✅ 无风险 | 7 个 crate 全部 `#![forbid(unsafe_code)]`；潜在 panic 点复核均安全（见下） |
| 注入漏洞 | ✅ 无注入 | SQL 全参数化 + PRAGMA 白名单；无外部命令执行；前端 `innerHTML` 全转义 |
| 并发问题 | ✅ 无缺陷 | PG 事务锁 + 中毒安全；熔断类型层排除 allow；限流锁 `into_inner` |
| 资源管理 | ✅ 受控 | 连接池/超时/限流/熔断；SDK 8MB；MCP 深度 128；命令 64KB；深度 3 |
| 信息泄露 | ✅ 无 MEDIUM/HIGH | 摘要+常量时间；无敏感日志；写前脱敏；仅剩 LOW 级加固观察 |

**总体：第一轮 MEDIUM-1 + LOW-1/2/3 已修复且经测试/回归验证有效；第二轮未发现新的 HIGH/MEDIUM；剩余为 5 项 LOW 级加固观察（设计性/部署层/已知局限），不影响可用性。**

## 二、第一轮修复验证

| 项 | 修复内容 | 验证证据 |
|---|---|---|
| MEDIUM-1 前端 XSS | 所有 `innerHTML` 动态插值统一 `esc()` 转义；同步 legacy 页 `www/index.html` 的 `app.js` SRI | `grep` 复核全部 `innerHTML` 均 `esc`/清空；Playwright 三页无 JS 错误（legacy 页 `#card=ALLOW`）；`pure_shell_check` 与 `web.test` 3/3 通过 |
| LOW-1 forbid(unsafe_code) | `service`/`sdk`/`rules` 补齐，现覆盖 core/evidence/cli/web-wasm/service/sdk/rules 共 7 crate | `cargo build --workspace` 通过、零告警 |
| LOW-2 PRAGMA 白名单 | `legacy.rs:20` 表名非 `audit` 即返回错 | `cargo test -p factseal-service`（含 legacy 导入测试）通过 |
| LOW-3 常量时间比较 | `credentials.rs` 新增 `ct_eq`，`verify` 改常量时间 | `verify`/`authenticate` 测试通过 |

## 三、第二轮逐维度审查

### 1. 内存安全（memory）
- **事实**：`#![forbid(unsafe_code)]` 覆盖 `core`/`evidence`/`cli`/`web-wasm`/`service`/`sdk`/`rules` 全部 7 crate。
- **潜在 panic 复核（均确认安全）**：
  - `evidence/src/chain.rs:226` `&chain[(anchor.len as usize)-1]`：前置有 `:217 len==0→EmptyAnchor`、`:220 chain.len()<anchor.len→TooShort`，索引必在 `[0, len-1]`，无下溢/越界。
  - `cli/src/mcp.rs:56/76/122`：`parse_inner` 先 `ws()` 后 `if i>=len return None`；`lit/str/num` 均以 `i<len` 守卫；`i<=len` 不变量成立，切片安全。
  - `sdk/src/lib.rs:187` `(&rest[..i], &rest[i..])`：`i` 来自 `find`，为字节边界，安全。
  - `core/src/redact.rs`：`digits[..6]/digits[n-4..]` 仅作用于 ASCII 数字串（单字节），且 `n>=18` 已保证边界有效。
- **结论**：无内存安全 / panic 风险。

### 2. 注入漏洞（injection）
- **SQL**：`pg.rs` 全 sqlx 参数化 `.bind($1…)`；`sqlite.rs` rusqlite 参数化；`legacy.rs` `PRAGMA` 已加表名白名单（LOW-2 修复）。
- **命令**：全仓无外部命令执行（仅 `process::id/exit`）；`guard-*` 仅文本判定。
- **前端**：`innerHTML` 动态插值已全 `esc()`（MEDIUM-1 修复）；无 `outerHTML/document.write/eval/new Function/javascript:` sink。
- **导出**：`export.rs` 仅构造内存结构（`build_export` → `ExportManifest`），**无 CSV/公式拼接**，无公式注入面；`action` 经 `redact` 脱敏。
- **观察（LOW）**：`web-wasm/src/lib.rs:39 json_str` 仅转义 `"`、`\`、`\n`，未转义其它 `<0x20` 控制字符（`\t/\r`）；因 `op_type` 多为固定枚举，仅在传入异常控制字符时产生非严格 JSON（正确性，非安全）。
- **结论**：无注入漏洞。

### 3. 并发问题（concurrency）
- **事实**：`pg.rs` 同租户 `append` 用事务级 `pg_advisory_xact_lock` + `PRIMARY KEY(tenant,seq)`；`server.rs` 生产段 Mutex 全部 `if let Ok`/`map_err(|_| Internal)` 处理中毒，不 panic；`observe.rs:194`、`sqlite.rs:45` 用 `unwrap_or_else(|p| p.into_inner())`。
- **事实**：`resilience.rs` 熔断为纯状态机，`FailClosedVerdict` 仅 `Review/Block`（类型层排除 `allow`，熔断短路永不产 allow）。
- **观察（LOW）**：`observe.rs RateLimiter` 为**进程级单一固定窗口**（非按租户/端点分桶），单租户洪泛会消耗共享配额、影响其它租户（可用性权衡，非数据错误）。
- **结论**：无并发正确性缺陷。

### 4. 资源管理（resource）
- **事实**：PG 池 `max=8` + `acquire_timeout=5s` + `statement_timeout=3000ms`；请求超时 10s；`sdk` 用 `stream.take(MAX_RESP_BYTES=8MB)` 防 OOM；`mcp` `MAX_PARSE_DEPTH=128` 防深层嵌套栈溢出；`cmdguard` `MAX_CMD_LEN=64KB`/`MAX_NORMALIZE_DEPTH=8`；`deobfuscate` `MAX_DEPTH=3`。
- **观察（LOW）**：`mcp str()` 单条字符串无显式长度上限（受单条 stdin 消息体大小间接约束）。
- **结论**：资源受控，无未受控放大。

### 5. 信息泄露（information）
- **事实（正面）**：`credentials` 仅存 sha256 摘要、`verify` 用常量时间 `ct_eq`；`auth_failure_action` 不含 secret；无敏感日志（`admin_main` 仅打印公钥）；`redact` 在写库前脱敏（身份证/手机/邮箱）。
- **观察（LOW）**：`redact` 覆盖有限——仅 18 位身份证、11 位手机号、邮箱本地部分；未覆盖 15 位旧身份证、带空格/连字符的卡号、护照等（已知局限，脱敏为尽力而为）。
- **观察（LOW）**：`/metrics` 暴露聚合判定分布计数（allow/block/review），须置于内网/鉴权之后（部署层，见 `docs/DEPLOY_SPEC.md`）。
- **结论**：无 MEDIUM/HIGH 信息泄露；仅 LOW 级加固观察。

## 四、第二轮观察汇总（LOW，加固方向，非缺陷）

| ID | 类别 | 严重度 | 置信度 | 位置 | 说明 |
|---|---|---|---|---|---|
| OBS-1 | 信息/脱敏 | LOW | 8 | `core/src/redact.rs` | 脱敏覆盖不全（15 位旧身份证/分隔符卡号/护照等） |
| OBS-2 | 信息/暴露 | LOW | 6 | `service/src/observe.rs`（/metrics） | 聚合指标或未鉴权暴露，需内网/鉴权 |
| OBS-3 | 并发/可用性 | LOW | 6 | `service/src/observe.rs` RateLimiter | 进程级单窗口，跨租户共享配额 |
| OBS-4 | 注入/正确性 | LOW | 6 | `web-wasm/src/lib.rs:39 json_str` | 未转义全部 `<0x20` 控制字符 |
| OBS-5 | 资源 | LOW | 5 | `cli/src/mcp.rs str()` | 单条字符串无显式长度上限 |

> 以上均为可接受的工程权衡或已知局限，非可利用缺陷；如需要可为 OBS-1/2 增加纵深加固（如扩展脱敏规则、`/metrics` 加内网鉴权）。

## 五、覆盖与局限

- 本轮为**静态代码审查 + 修复验证**（读码、模式定位、交叉证据、回归测试），未做动态渗透/模糊测试与第三方依赖 SCA（后者由 `cargo-deny` CI 门禁覆盖）。
- 部署层（TLS/网关/防重放、`/metrics` 网络边界）见 `docs/DEPLOY_SPEC.md` 诚实边界。
- 结论：**经两轮审查，HIGH/MEDIUM 均已消除或在服务可用性层以 fail-closed 处理；系统功能经全量测试与端到端回归验证不受影响。**
