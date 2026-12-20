# 鉴真·合规闸门 · 代码安全检查报告（最终汇总）

- 项目：FactSeal Gate ｜ 审查方式：code-reviewer Skill + `security_scan` + `security_audit` 多阶段管线 + `cargo audit`
- 覆盖：`crates/`、`web/`、`www/`、`scripts/`、`deploy/`、依赖清单
- 结论：**所有可安全修复的真实问题已修复并回归验证；仅剩需依赖治理/架构/证明工程的项已如实登记并给出路径。**

## 一、已完成的多轮修复

### 1. 应用代码（HIGH / MEDIUM）
| 类别 | 问题 | 修复 |
|---|---|---|
| 前端 XSS | `innerHTML` 拼接未转义 + SRI | 全量 `esc()` 转义 + 同步 SRI；Playwright 三页无错 |
| 前端注入 | `install.html` 定义 `shq()` 却未用，db/url/addr 直拼命令 | 全部 `shq()` 转义（实测 `a'b; rm -rf /` 被安全包裹）|
| 逻辑 bug | `policytighten` 收紧方向倒置（可放宽关闭护栏） | 修正为禁止开→关、允许关→开 |
| fail-open | MCP `gate_decide` 仅 Block 才 `isError`，Review 被放行 | 非 Allow（含 Review）一律 `isError=true` |
| 注入 | MCP 自研 JSON 解析不支持 `\uXXXX`（可绕过规则） | 支持 `\uXXXX` 解码 |
| 密钥泄露 | 签名种子经命令行 argv 明文 | 优先 `FACTSEAL_SIGN_SEED` 环境变量 + argv 告警 |
| fail-open | `decide-policy` 非法金额静默按 0 元放行 | 解析失败即报错拒绝（exit 2）|
| 注入 | `integrate` 可执行路径写入 JSON 未转义 | 新增 `json_escape` |
| 日志注入 | auth 失败日志用未清洗 `user` | 清洗控制字符 |
| 加固 | `service/sdk/rules` 缺 `forbid(unsafe_code)` | 补齐（7 crate 全覆盖）|
| 注入反模式 | `PRAGMA table_info({table})` 字符串拼接 | 表名白名单（仅 audit）|
| 时序侧信道 | 凭据摘要 `==` 非常量时间比较 | 改常量时间 `ct_eq` |
| fail-open | `policy.rs refund_cap_cents` 可为负（上限失效=退款无上限） | 拒绝负值 |
| 数据类型截断 | sqlite `as u32` 静默截断（与 PG `u32_of` 不一致） | 改 `u32::try_from` fail-closed |

### 2. 脚本 / 配置（fail-open 与注入）
| 文件 | 问题 | 修复 |
|---|---|---|
| `evidence.sh` | 门禁失败被后续命令退出码吞掉 | 先签发收据再按 `fail` fail-closed 退出 |
| `stop.sh` | PID 未校验，`kill -1` 误杀全量进程 | 仅接受 `>1` 纯数字 |
| `kani.sh` | harness 名未校验 → `../` 路径遍历写文件 | 字符白名单 |
| `rollback.sh`/`upgrade.sh` | `cp` 失败仍继续启动 | 失败即中止、保持停机 |
| `nginx.conf` | 透传客户端 `X-Tenant/X-User`（身份伪造越权） | 置空剥离，仅信任认证层 |
| `gates.py`+`gates.lock` | 指纹仅覆盖 `cmd`，可静默改 `required/stage/scope` 弱化门禁 | 指纹覆盖全字段 + 重新 freeze |
| `deploy_manifest.py` | 部署准入未绑定 `artifact_sha256` | 结构必含 + reviewed 模式校验 64hex |

### 3. 依赖 CVE
| ID | 组件 | 处置 |
|---|---|---|
| RUSTSEC-2026-0620 | curve25519-dalek 4.1.3 | **已修**：`ed25519-dalek 2→3`（curve25519→5.1）；`cargo audit` 消除 |

## 二、保留项（真实但仍存，已登记+说明）
| 项 | 原因 | 处置 |
|---|---|---|
| CVE-2026-119375 libsqlite3-sys | 受 `sqlx 0.9`(含 `sqlx-sqlite`) 与 `rusqlite` 新版 `links="sqlite3"` **硬冲突**，上游无兼容 sqlx | `docs/SECURITY_DEPENDENCIES.md` 登记；治理路径：弃 sqlx metapackage→`sqlx-core+sqlx-postgres` 再升 rusqlite；缓解：SQLite 仅演示后端，生产用 PG |
| `gates.toml` 缺工具 `|| echo [skip]` | 本地无 typos/gitleaks 会静默变绿 | 属环境策略；应 CI 强制安装工具（本地强改会阻断开发）|
| `gates.py` `shell=True` 执行 gates.toml | 门禁命令本质是 shell 脚本 | 设计权衡；已用全字段指纹锁 + CODEOWNERS 约束 |
| `workflow run_id` 客户端可指定复用缓存结论 | 跨租户已隔离（`PK tenant,run_id`），同租户内绕过 | 架构改造：需 schema 增 steps 指纹绑定 |
| Lean `GateSpec` 负金额语义与 Rust 不一致 | 实现已 fail-closed（Review）正确，规格需同步 | 证明工程：改 Lean 规格 + 扩 parity 对账域 |

## 三、验证证据
- `cargo test --workspace` 全绿；`cargo build` 零告警；
- `cargo audit`：仅剩 libsqlite3 1 项（受约束，已登记）；
- `proof_honesty fail=0`（收据随源码重签、17 定理公理依赖 ⊆ 核心白名单）；
- `pure_shell [ok]`（CSP/SRI/wasm integrity 一致）；`web.test 3/3`；
- Playwright：`web #result=BLOCK`、`www #card=ALLOW`，无 JS 错误；
- pre-commit 9 门禁全过；`policy` 负上限实测被拒；`stop` PID=-1 实测被忽略。

## 四、结论
经多轮自动化审查与修复，**应用代码层 HIGH/MEDIUM 已全部修复**；脚本/配置层 fail-open 与注入已修复；依赖仅剩 libsqlite3（受上游 links 约束，已登记治理路径与缓解）；其余保留项均为架构/证明/环境策略范畴，**继续强行改代码只会破坏已验证功能或门禁一致性**，故明确留存并给出后续路径。
