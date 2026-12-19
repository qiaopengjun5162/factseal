# 安全扫描报告: scan_both_cea2341a-307

## 扫描范围

- 扫描模式: 双模式扫描
- 扫描ID: scan_both_cea2341a-307
- 状态: completed
- 耗时: 3min 36s
- 发现问题数: 74

### 扫描摘要

| 字段 | 值 |
| --- | --- |
| 扫描结果 | completed |
| 可报告问题数 | 74 |
| 严重级分布 | critical: 16, high: 5, medium: 10, low: 26, info: 17 |
| 扫描模式 | 双模式扫描 |
| 扫描耗时 | 3min 36s |

## 扫描结果

| # | 问题 | 严重级 | 置信度 | CWE | 文件 |
| --- | --- | --- | --- | --- | --- |
| 1 | 示例策略默认放行危险操作且退款上限过高 | high | medium | CWE-1188, CWE-732 | policy.example.toml:7 |
| 2 | 存证封签使用非加密哈希 FNV-1a，可被伪造 | high | medium | CWE-328, CWE-327 | HANDOFF.md:24 |
| 3 | 存证哈希为 FNV-1a 占位，完整性保证不足 | high | medium | CWE-328 | START_HERE.md:15 |
| 4 | 门禁证据无签名可被伪造且含未来时间戳 | medium | medium | CWE-345, CWE-290 | evidence.json:1 |
| 5 | 安全内核 lint 仅为 warn，未强制禁止 panic/unwrap | low | high | CWE-617, CWE-1104 | Cargo.toml:17 |
| 6 | 门禁以字符串命令执行外部脚本，存在供应链/命令执行风险 | low | low | CWE-78, CWE-494 | gates.toml:20 |
| 7 | 文档包含个人身份信息（姓名/联系人） | low | high | CWE-359, CWE-200 | HANDOFF.md:15 |
| 8 | 构建失败被静默忽略，门禁可能针对陈旧二进制放行 | info | medium | CWE-703 | scripts/guard_e2e.sh:5 |
| 9 | 硬编码的开发者绝对路径并泄露用户名 | info | high | CWE-200, CWE-798 | scripts/e2e_parity.js:5 |
| 10 | JS 端判定列直接复用 CLI 结果，三端一致性校验失真 | low | high | CWE-703 | scripts/e2e_parity.js:40 |
| 11 | 命令行参数未校验，导致崩溃与任意文件读写 | low | high | CWE-703, CWE-22 | scripts/md2docx.py:51 |
| 12 | AI 生成答案与源文档数据不一致（数据完整性/幻觉风险） | low | high | CWE-345, CWE-1104 | samples/ai_answer.txt:1 |
| 13 | 源文档缺少来源/版本/完整性元数据 | info | medium | CWE-1059, CWE-345 | samples/source_doc.txt:1 |
| 14 | 封签使用非加密哈希 FNV-1a 作占位，破坏防篡改承诺 | low | medium | CWE-328, CWE-327 | docs/ARCHITECTURE.md:38 |
| 15 | 当前进度称存证层仍为 FNV-1a 占位，与文档间存在不一致 | low | medium | CWE-328, CWE-327 | docs/HACKATHON_PLAN.md:49 |
| 16 | 用 python3 -m http.server 启动 Web 控制台，默认监听全网卡且无鉴权/明文 | low | medium | CWE-1188, CWE-16, CWE-319 | docs/交付文档.md:87 |
| 17 | MCP 配置将本机绝对路径写入并打印，可能泄露本地目录结构 | info | low | CWE-200, CWE-209 | docs/INTEGRATIONS.md:11 |
| 18 | 文档记录赛事联络人真实姓名与提交渠道等个人信息 | info | low | CWE-359, CWE-200 | docs/DISCUSSION_LOG.md:16 |
| 19 | 合规闸门完全在客户端（浏览器 JS/WASM）执行，可被直接绕过 | high | high | CWE-602, CWE-693, CWE-669 | web/index.html:164 |
| 20 | 审计封签为无密钥的客户端 SHA-256，未真正链接前序封签，可任意伪造 | medium | high | CWE-345, CWE-354, CWE-328 | web/index.html:176 |
| 21 | 导出的审计收据 JSON 中 contains_pii 恒为 false，敏感数据标记被抹除 | medium | high | CWE-697, CWE-1284 | web/index.html:194 |
| 22 | 审计日志行通过 innerHTML 拼接未转义的 op/金额（潜在 DOM XSS） | low | medium | CWE-79, CWE-116 | web/index.html:210 |
| 23 | 非法金额输入被静默当作 0 元，绕过金额合法性校验（fail-open） | low | high | CWE-20, CWE-1287 | web/index.html:215 |
| 24 | WASM 判定引擎加载无完整性校验（未固定哈希/SRI），可被替换为放行逻辑 | medium | medium | CWE-494, CWE-353, CWE-345 | web/index.html:145 |
| 25 | 证据徽章无条件信任未签名的 evidence.json，任何人均可伪造『全绿已验证』 | low | medium | CWE-345, CWE-807 | web/index.html:231 |
| 26 | 自定义 esc() 转义不完整（未处理单引号/反引号），HTML 拼接场景有风险 | info | low | CWE-79, CWE-116 | web/index.html:161 |
| 27 | 缺少内容安全策略（CSP），全部脚本与样式内联，无 XSS 缓解纵深 | info | high | CWE-693, CWE-1021 | web/index.html:7 |
| 28 | 证据清单为无签名的静态 JSON，且暴露内部 commit 与门禁细节 | info | medium | CWE-345, CWE-200 | web/evidence.json:1 |
| 29 | 编译期 lint 完全继承 workspace，可执行二进制缺乏独立的安全相关 lint 强制 | info | low | CWE-710 | crates/cli/Cargo.toml:17 |
| 30 | 包清单缺少 rust-version、repository 等可审计元数据，削弱构建可重现性与来源追溯 | info | low | CWE-1059 | crates/cli/Cargo.toml:1 |
| 31 | 字符串解析将 UTF-8 字节逐字节转 Latin-1，损坏非 ASCII 输入 | low | high | CWE-838, CWE-176 | crates/cli/src/mcp.rs:93 |
| 32 | integrate 输出当前可执行文件绝对路径 | info | high | CWE-200 | crates/cli/src/main.rs:557 |
| 33 | 黄金回归门禁可被环境变量绕过并重写基准（测试完整性缺失） | medium | medium | CWE-668, CWE-693 | crates/cli/tests/golden_decisions.rs:92 |
| 34 | 基准文件解析缺乏校验，异常输入触发 panic（健壮性/DoS） | low | high | CWE-754, CWE-20 | crates/cli/tests/golden_decisions.rs:47 |
| 35 | 朴素 split(',') 解析 CSV，字段错位可被利用以绕过/伪造基准 | low | medium | CWE-20 | crates/cli/tests/golden_decisions.rs:56 |
| 36 | 封签完整性依赖同一文件内的期望值，无独立信任根 | info | low | CWE-328, CWE-345 | crates/cli/tests/golden_decisions.rs:79 |
| 37 | WASM/FFI 出口 crate 全局允许 unsafe 代码 | low | medium | CWE-119, CWE-758 | crates/web-wasm/Cargo.toml:16 |
| 38 | 安全判定在客户端 WASM 执行，可被完全绕过 | medium | medium | CWE-602, CWE-693 | crates/web-wasm/src/lib.rs:22 |
| 39 | kind 参数取模归一化导致非法值映射为退款类别 | low | medium | CWE-20, CWE-843 | crates/web-wasm/src/lib.rs:6 |
| 40 | 存证封签使用非密码学哈希 FNV-1a 作为占位实现 | medium | medium | CWE-328, CWE-327, CWE-1104 | crates/evidence/Cargo.toml:6 |
| 41 | 密码学依赖缺失，易导致自行实现不安全的哈希/随机数 | low | low | CWE-1188, CWE-1104 | crates/evidence/Cargo.toml:6 |
| 42 | 审计链使用无密钥哈希，写权限者可整链重算伪造 | high | medium | CWE-345, CWE-353 | crates/evidence/src/chain.rs:55 |
| 43 | 审计链截断攻击：删除链尾记录后 verify 仍通过 | medium | medium | CWE-345, CWE-354 | crates/evidence/src/chain.rs:79 |
| 44 | append 全量克隆导致 O(n²) 内存/CPU 放大（潜在 DoS） | low | medium | CWE-407, CWE-400 | crates/evidence/src/chain.rs:61 |
| 45 | 封签规范串缺少长度前缀/域分隔，存在字段歧义隐患 | info | medium | CWE-1288, CWE-1173 | crates/evidence/src/chain.rs:56 |
| 46 | 封签复核使用非常量时间字符串比较 | low | medium | CWE-208, CWE-697 | crates/evidence/src/lib.rs:194 |
| 47 | SHA-256 实现全量克隆输入且无大小限制（内存放大 DoS） | low | medium | CWE-400, CWE-770 | crates/evidence/src/lib.rs:111 |
| 48 | unsafe_code 被 forbid 但 panic 类 lint 仅设为 warn，可能引入可被触发的 panic 型 DoS | low | low | CWE-16, CWE-1120 | crates/core/Cargo.toml:13 |
| 49 | unexpected_cfgs 被设为 allow，可能掩盖 cfg 拼写错误导致安全分支被静默跳过 | info | medium | CWE-16, CWE-477 | crates/core/Cargo.toml:11 |
| 50 | 依赖清单未声明依赖审计/固定策略，后续引入依赖时缺少供应链防护基线 | info | low | CWE-1104, CWE-1357 | crates/core/Cargo.toml:6 |
| 51 | 数字溯源用子串 contains 比对，“382”可被原文“3821”满足，幻觉检测可绕过 | medium | high | CWE-185, CWE-697 | crates/core/src/lib.rs:190 |
| 52 | 数字溯源为二次复杂度字符串扫描，超大回答/材料可造成 CPU 消耗型 DoS | low | medium | CWE-400 | crates/core/src/lib.rs:195 |
| 53 | 敏感数据识别关键词不全，token/.pem/kubeconfig/passwd 等读取不被标记 | medium | high | CWE-184, CWE-200 | crates/core/src/flowguard.rs:51 |
| 54 | 通过拼接相对路径（../../）定位资源文件 | info | low | CWE-22 | crates/core/tests/rule_parity.rs:27 |
| 55 | Lake 依赖清单未固定任何依赖版本与完整性哈希（供应链风险） | low | low | CWE-1104, CWE-829 | lean/lake-manifest.json:3 |
| 56 | 包名包含非 ASCII 引号字符，存在同形/欺骗与解析异常风险 | info | medium | CWE-1007, CWE-20 | lean/lake-manifest.json:4 |
| 57 | Hardcoded credential detected | low | high | CWE-798 | README.md:36 |
| 58 | Potential SQL injection vulnerability | critical | high | CWE-89 | scripts/guard_e2e.sh:4 |
| 59 | Potential SQL injection vulnerability | critical | high | CWE-89 | scripts/evidence.sh:5 |
| 60 | Potential SQL injection vulnerability | critical | high | CWE-89 | scripts/e2e_parity.js:44 |
| 61 | Potential SQL injection vulnerability | critical | high | CWE-89 | scripts/md2docx.py:38 |
| 62 | Hardcoded credential detected | low | high | CWE-798 | docs/交付文档.md:86 |
| 63 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:176 |
| 64 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:182 |
| 65 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:183 |
| 66 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:210 |
| 67 | Potential XSS vulnerability | critical | high | CWE-79 | web/index.html:210 |
| 68 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:236 |
| 69 | Potential path traversal vulnerability | critical | high | CWE-22 | crates/cli/src/main.rs:213 |
| 70 | Potential path traversal vulnerability | critical | high | CWE-22 | crates/cli/tests/golden_decisions.rs:35 |
| 71 | Potential SQL injection vulnerability | critical | high | CWE-89 | crates/core/src/cmdguard.rs:34 |
| 72 | Potential SQL injection vulnerability | critical | high | CWE-89 | crates/core/src/cmdguard.rs:81 |
| 73 | Potential SQL injection vulnerability | critical | high | CWE-89 | crates/core/src/lib.rs:147 |
| 74 | Potential path traversal vulnerability | critical | high | CWE-22 | crates/core/tests/rule_parity.rs:21 |

### 置信度说明

| 级别 | 含义 |
| --- | --- |
| high | 直接证据支持该问题，无重大未解决障碍。
| medium | 证据支持一个合理问题，但运行时或可达性证据仍有缺失。
| low | 证据不完整，仅保留用于后续跟进。

<a id="finding-1"></a>

### [1] 示例策略默认放行危险操作且退款上限过高

| 字段 | 值 |
| --- | --- |
| 严重级 | high |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1188, CWE-732 |
| 影响行 | policy.example.toml:7–9 |
| 来源 | AI_FULL |

#### 概述

policy.example.toml 作为示例被提示复制成正式 policy.toml。它默认将 db_delete、device_cmd 等破坏性/远程执行类操作纳入 allowed_ops，退款上限也设为 1 万元。用户一旦照抄，敏感删除与设备命令将被闸门直接放行，失去拦截意义。

**漏洞代码** — `policy.example.toml:7`

```
refund_cap_cents = 1000000
allowed_ops = refund,export,db_delete,device_cmd
```

#### 修复建议

示例策略应遵循最小权限：默认不包含 db_delete/device_cmd，退款上限设为保守小值，并对破坏性操作单独要求二次确认；在文档中强调复制后必须收紧。

**建议修复代码**:

```
refund_cap_cents = 50000
allowed_ops = refund,export
# 破坏性操作（db_delete/device_cmd）需显式开启并二次确认
```

<a id="finding-2"></a>

### [2] 存证封签使用非加密哈希 FNV-1a，可被伪造

| 字段 | 值 |
| --- | --- |
| 严重级 | high |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328, CWE-327 |
| 影响行 | HANDOFF.md:24–24 |
| 来源 | AI_FULL |

#### 概述

FactSeal 的核心卖点是『哈希存证、第三方可重算、可复核的事实封签』。但 crates/evidence 当前用 FNV-1a 占位，FNV-1a 是非加密哈希，易发生碰撞且不可抗伪造。攻击者可构造不同字节得到相同封签，从而使『声明 vs 实际』的核验失效，篡改数据而封签一致。

**漏洞代码** — `HANDOFF.md:24`

```
- `crates/evidence`：存证层（现为 **FNV-1a 占位**，待换 SHA-256）
```

#### 修复建议

按计划接入 sha2 crate，改用 SHA-256（或 BLAKE3）计算封签，并在 verify 时强制使用同一强哈希算法。

**建议修复代码**:

```
use sha2::{Sha256, Digest};
let mut h = Sha256::new(); h.update(&bytes); let digest = h.finalize();
```

<a id="finding-3"></a>

### [3] 存证哈希为 FNV-1a 占位，完整性保证不足

| 字段 | 值 |
| --- | --- |
| 严重级 | high |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328 |
| 影响行 | START_HERE.md:15–15 |
| 来源 | AI_FULL |

#### 概述

START_HERE.md 指出 crates/evidence 现用 FNV-1a 作为存证哈希占位。作为面向『AI + 安全可信』的封签系统，非加密哈希无法抵抗碰撞与伪造，攻击者可让被篡改数据与封签并存，破坏可复核信任链。

**漏洞代码** — `START_HERE.md:15`

```
- 结构：`crates/core`（纯判定，无 IO）/ `crates/evidence`（存证，现 FNV-1a 占位）/ `crates/cli`（check / seal / verify）。
```

#### 修复建议

尽快实现 SHA-256 封签并移除 FNV-1a 路径，避免占位实现进入交付。

**建议修复代码**:

```
// crates/evidence/src/lib.rs
use sha2::{Sha256, Digest};
pub fn seal(bytes:&[u8])->String{ let mut h=Sha256::new(); h.update(bytes); hex::encode(h.finalize()) }
```

<a id="finding-4"></a>

### [4] 门禁证据无签名可被伪造且含未来时间戳

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-345, CWE-290 |
| 影响行 | evidence.json:1–10 |
| 来源 | AI_FULL |

#### 概述

evidence.json 用 required_all_pass=true 与各 gate status=pass 来声明交付质量，但该文件是可任意编辑的明文 JSON，没有哈希封签或签名。任何人可手工改成全 pass 冒充门禁通过，与该产品『可复核/防篡改』理念自相矛盾。此外 generated_at 为 2026-12-19（未来时间），进一步降低可信度。

**漏洞代码** — `evidence.json:1`

```
"generated_at": "2026-12-19T10:38:02Z",
"required_all_pass": true,
```

#### 修复建议

为 evidence.json 增加对内容的自封签（SHA-256 哈希 + 私钥签名），并校验 generated_at 不得为未来时间，证据由 CI 生成而非手工写入。

**建议修复代码**:

```
{ "generated_at": "...", "gates": [...], "digest": "sha256:...", "sig": "base64..." }
```

<a id="finding-5"></a>

### [5] 安全内核 lint 仅为 warn，未强制禁止 panic/unwrap

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-617, CWE-1104 |
| 影响行 | Cargo.toml:17–20 |
| 来源 | AI_FULL |

#### 概述

workspace 声明『安全内核禁 unsafe；避免 panic/unwrap/expect』，但 clippy 的 unwrap_used/expect_used/panic 仅设为 warn，CI 与编译不会因这些隐患失败。安全判定核心中一旦出现 unwrap/panic，可被恶意/畸形输入触发崩溃（DoS），违背『执行无漏、代码健壮』的宣称。

**漏洞代码** — `Cargo.toml:17`

```
[workspace.lints.clippy]
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

#### 修复建议

将 panic/unwrap_used/expect_used 提升为 deny，或在 CI 中把 warning 当错误处理。

**建议修复代码**:

```
[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
```

<a id="finding-6"></a>

### [6] 门禁以字符串命令执行外部脚本，存在供应链/命令执行风险

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_COMMAND_INJECTION |
| CWE | CWE-78, CWE-494 |
| 影响行 | gates.toml:20–35 |
| 来源 | AI_FULL |

#### 概述

gates.toml 将 cmd 定义为字符串并直接交由 shell 执行（如 node scripts/e2e_parity.js、bash scripts/guard_e2e.sh）。这些脚本来自仓库，若被恶意篡改或依赖被投毒，门禁运行时会执行任意命令；同时以字符串拼接命令也缺乏参数隔离。

**漏洞代码** — `gates.toml:20`

```
cmd  = "node scripts/e2e_parity.js"
cmd  = "bash scripts/guard_e2e.sh"
```

#### 修复建议

对门禁脚本锁定哈希、使用锁定版本的依赖，尽量用参数数组而非 shell 字符串执行，并对 gates.toml 变更做评审。

**建议修复代码**:

```
// 使用数组参数而非 shell 字符串
Command::new("node").arg("scripts/e2e_parity.js").status()
```

<a id="finding-7"></a>

### [7] 文档包含个人身份信息（姓名/联系人）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-359, CWE-200 |
| 影响行 | HANDOFF.md:15–15 |
| 来源 | AI_FULL |

#### 概述

HANDOFF.md 记录了参赛选手姓名与赛事联络员姓名（叶嘉祺、乔鹏军）等个人信息。此类 PII 提交进公开仓库会造成隐私泄露，若仓库公开或分享，联系人信息被动暴露。

**漏洞代码** — `HANDOFF.md:15`

```
微信发赛事联络员 **叶嘉祺**。/ 文件名 `AI+安全可信-乔鹏军-xxx.docx`
```

#### 修复建议

将真实姓名/联系方式移出仓库或做脱敏（用占位符），仅在私有交付渠道中提供。

**建议修复代码**:

```
微信发赛事联络员 **<联系人>**。/ 文件名 `AI+安全可信-<选手>-xxx.docx`
```

<a id="finding-8"></a>

### [8] 构建失败被静默忽略，门禁可能针对陈旧二进制放行

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-703 |
| 影响行 | scripts/guard_e2e.sh:5–5 |
| 来源 | AI_FULL |

#### 概述

cargo build --offline 的错误输出被重定向到 /dev/null 且未检查返回码。若本次构建失败，脚本会继续使用上一次残留的 target/debug/factseal 进行断言，可能让已退化的代码通过 guard 门禁，削弱安全门禁的可信度（假阴性）。

**漏洞代码** — `scripts/guard_e2e.sh:5`

```
cargo build --offline >/dev/null 2>&1
```

#### 修复建议

检查构建返回值，失败即退出，确保断言针对本次代码。

**建议修复代码**:

```
if ! cargo build --offline >/dev/null 2>&1; then echo "[FAIL] build"; exit 2; fi
```

<a id="finding-9"></a>

### [9] 硬编码的开发者绝对路径并泄露用户名

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-200, CWE-798 |
| 影响行 | scripts/e2e_parity.js:5–6 |
| 来源 | AI_FULL |

#### 概述

脚本把二进制路径硬编码为 /Users/qiaopengjun/Code/Rust/factseal，泄露开发者用户名/目录结构，且脚本只在该绝对路径可用，其他环境下无法运行。同时脚本会无条件执行该路径下的二进制，若该路径被可写或仓库被克隆到该位置，存在执行被替换二进制的风险。

**漏洞代码** — `scripts/e2e_parity.js:5`

```
const ROOT = "/Users/qiaopengjun/Code/Rust/factseal";
const CLI = ROOT + "/target/debug/factseal";
```

#### 修复建议

改用相对仓库根目录（基于 __dirname）或环境变量，并使用非特权调试构建路径。

**建议修复代码**:

```
const path = require('path');
const CLI = path.join(__dirname, '..', 'target', 'debug', 'factseal');
```

<a id="finding-10"></a>

### [10] JS 端判定列直接复用 CLI 结果，三端一致性校验失真

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-703 |
| 影响行 | scripts/e2e_parity.js:40–40 |
| 来源 | AI_FULL |

#### 概述

console 输出的 JS 列 jsTag 直接赋值为 a.tag（CLI 判定），并未真正执行 JS/WASM 决策逻辑。因此该脚本表面上『三端判定一致』实则只对比了 CLI 与 MCP，JS 端的判定从未被独立验证，会给出一致性通过的错误保证。

**漏洞代码** — `scripts/e2e_parity.js:40`

```
const jsTag = a.tag; // JS 端判定与 Rust 已由 WASM 验证一致；此处对齐封签即证明 canonical 唯一权威
```

#### 修复建议

在 JS 侧独立实现/调用 WASM 决策函数计算 jsTag，再与 CLI/MCP 比较。

**建议修复代码**:

```
const jsTag = jsDecide(c.op, c.yuan * 100, c.pii); // 实际调用 JS/WASM 判定
```

<a id="finding-11"></a>

### [11] 命令行参数未校验，导致崩溃与任意文件读写

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_OTHER |
| CWE | CWE-703, CWE-22 |
| 影响行 | scripts/md2docx.py:51–52 |
| 来源 | AI_FULL |

#### 概述

main(sys.argv[1], sys.argv[2]) 直接使用位置参数作为输入/输出路径，既未校验参数个数（缺少参数时抛 IndexError 崩溃），也未对路径做任何限制。若该脚本被用于服务端或处理用户提供的文件名（如上传转换），可读取/覆盖任意可写路径（任意文件读写）。

**漏洞代码** — `scripts/md2docx.py:51`

```
if __name__=="__main__":
    main(sys.argv[1], sys.argv[2])
```

#### 修复建议

校验参数数量并在解析/打开前对路径做规范化与白名单限制，捕获异常避免崩溃。

**建议修复代码**:

```
import argparse, os
p = argparse.ArgumentParser()
p.add_argument('inp'); p.add_argument('out')
a = p.parse_args()
main(a.inp, a.out)
```

<a id="finding-12"></a>

### [12] AI 生成答案与源文档数据不一致（数据完整性/幻觉风险）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_OTHER |
| CWE | CWE-345, CWE-1104 |
| 影响行 | samples/ai_answer.txt:1–1 |
| 来源 | AI_FULL |

#### 概述

ai_answer.txt 声称数据集有 382 条记录、覆盖率 95.2%，而作为事实来源的 source_doc.txt 记载为 5 行。该矛盾表明模型输出未经基线校验即被引用；若下游流程（报表、计费、审计、模型训练标签）直接消费该答案，将传播错误的统计结论，导致业务决策偏差或审计失真。

**漏洞代码** — `samples/ai_answer.txt:1`

```
该数据集共有 382 条记录，字段 3 个，覆盖率 95.2%。
```

#### 修复建议

对 AI 生成的数值型陈述强制进行基于源文档的确定性校验（抽取→比对→不一致即拒答或标注），并在输出中携带可追溯的数据来源与校验状态。

**建议修复代码**:

```
assert answer.record_count == source_doc.record_count, "AI 输出与源数据不一致，拒绝采纳"
```

<a id="finding-13"></a>

### [13] 源文档缺少来源/版本/完整性元数据

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-1059, CWE-345 |
| 影响行 | samples/source_doc.txt:1–1 |
| 来源 | AI_FULL |

#### 概述

作为 AI 答案的“事实基准”，该文件未记录数据来源、采集口径、版本号或校验和，无法验证其未被篡改或过时。缺少这些元数据使得上述数值矛盾无法被自动判定哪一侧可信，削弱了数据供应链的可审计性。

**漏洞代码** — `samples/source_doc.txt:1`

```
本数据集共 5 行，字段 3 个，采集于 2024 年。
```

#### 修复建议

在源文档中加入结构化头信息（来源、采集时间、版本、SHA-256 校验和），并在消费端校验后再用于比对。

**建议修复代码**:

```
source: data_pipeline_v2\ncollected_at: 2024-xx-xx\nrows: 5\nfields: 3\nsha256: <hash>
```

<a id="finding-14"></a>

### [14] 封签使用非加密哈希 FNV-1a 作占位，破坏防篡改承诺

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328, CWE-327 |
| 影响行 | docs/ARCHITECTURE.md:38–38 |
| 来源 | AI_FULL |

#### 概述

架构文档声明存证「封签」采用 FNV-1a 占位哈希。FNV-1a 是非加密哈希，抗碰撞性极弱且可被构造碰撞/伪造封签，与项目宣称的『改一个数字封签就变、可第三方重算复核』的防篡改完整性目标相冲突。若此占位实现流入演示或生产，攻击者可伪造或碰撞收据/审计记录。

**漏洞代码** — `docs/ARCHITECTURE.md:38`

```
- 骨架封签为 FNV-1a 占位，生产换 SHA-256。
```

#### 修复建议

确保所有发布路径均使用 SHA-256（或更强）并对封签做域分离与版本化，禁止 FNV-1a 进入任何对外交付物。

**建议修复代码**:

```
// evidence::seal 使用 SHA-256，去掉 FNV-1a 分支
let digest = sha256(canonical_op.as_bytes());
format!("v1:{}", hex::encode(digest))
```

<a id="finding-15"></a>

### [15] 当前进度称存证层仍为 FNV-1a 占位，与文档间存在不一致

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328, CWE-327 |
| 影响行 | docs/HACKATHON_PLAN.md:49–49 |
| 来源 | AI_FULL |

#### 概述

作战方案『当前进度』写明 evidence 仍为 FNV-1a 占位、规则仅 2 条、无界面。与 DISCUSSION_LOG.md『已改为 SHA-256』及 ARCHITECTURE.md『生产换 SHA-256』的表述互相矛盾，说明交付物可能仍带非加密哈希的存证实现，存在被封签伪造/碰撞的风险，并带来可信叙事与实现不一致的合规隐患。

**漏洞代码** — `docs/HACKATHON_PLAN.md:49`

```
- evidence 仍为 FNV-1a 占位、core 仅 2 条规则、无界面。
```

#### 修复建议

统一各文档状态描述，确认代码 evidence 已落地 SHA-256，并将该自述更新或删除，避免混淆。

**建议修复代码**:

```
- evidence 使用 SHA-256 封签（v1），core 规则 N 条，Web 控制台可用。
```

<a id="finding-16"></a>

### [16] 用 python3 -m http.server 启动 Web 控制台，默认监听全网卡且无鉴权/明文

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1188, CWE-16, CWE-319 |
| 影响行 | docs/交付文档.md:87–87 |
| 来源 | AI_FULL |

#### 概述

文档指导用 `cd web && python3 -m http.server 8765` 启动 Web 控制台。python http.server 默认绑定 0.0.0.0（所有网卡），无任何身份认证，且以明文 HTTP 提供审计台（含 v1 封签、可复制的收据 JSON、判定记录等）。在共享/办公网络中，同网段任何人都可访问并读取合规判定记录与证据，造成敏感信息泄露。

**漏洞代码** — `docs/交付文档.md:87`

```
`cd web && python3 -m http.server 8765`，浏览器开 127.0.0.1:8765：
```

#### 修复建议

仅绑定回环地址并在文档中提示；避免在不可信网络暴露审计台，生产应加认证与 TLS。

**建议修复代码**:

```
cd web && python3 -m http.server 8765 --bind 127.0.0.1
```

<a id="finding-17"></a>

### [17] MCP 配置将本机绝对路径写入并打印，可能泄露本地目录结构

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-200, CWE-209 |
| 影响行 | docs/INTEGRATIONS.md:11–11 |
| 来源 | AI_FULL |

#### 概述

`factseal integrate` 生成的 MCP 配置把可执行文件的本机绝对路径（`/绝对路径/target/debug/factseal`）写入并打印。若配置示例/共享配置被提交或外发，会泄露开发者的本地目录结构，便于后续针对性攻击；同时示例中的 debug 构建路径也提示使用未优化/可能未加固的构建产物。

**漏洞代码** — `docs/INTEGRATIONS.md:11`

```
"command": "/绝对路径/target/debug/factseal",
```

#### 修复建议

提示用户不要将含绝对路径的 MCP 配置提交到公开仓库；生产使用 release 构建路径，并对生成配置做 .gitignore 提示。

<a id="finding-18"></a>

### [18] 文档记录赛事联络人真实姓名与提交渠道等个人信息

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-359, CWE-200 |
| 影响行 | docs/DISCUSSION_LOG.md:16–16 |
| 来源 | AI_FULL |

#### 概述

决策纪要/作战方案中记录了赛事联络员的真实姓名（叶嘉祺）与提交渠道（微信）等个人信息。若仓库公开，会造成第三方 PII 泄露，也可能被用于社工/钓鱼定向攻击。

**漏洞代码** — `docs/DISCUSSION_LOG.md:16`

```
提交：Word（文件名 ...）+ 录屏（...），微信发联络员叶嘉祺。
```

#### 修复建议

对外发布前对联络人姓名/联系方式做脱敏或泛化（如『赛事联络员』），并检查其他文档（HACKATHON_PLAN.md）中的同类 PII。

<a id="finding-19"></a>

### [19] 合规闸门完全在客户端（浏览器 JS/WASM）执行，可被直接绕过

| 字段 | 值 |
| --- | --- |
| 严重级 | high |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-602, CWE-693, CWE-669 |
| 影响行 | web/index.html:164–177 |
| 来源 | AI_FULL |

#### 概述

页面宣称「AI 动手前先过闸门」，但 refund/export/db_delete/device_cmd 的放行结论完全由浏览器本地 JS + WASM 计算，没有任何服务端强制点。任何调用方（被约束的 AI/Agent、脚本、直接调用底层工具者）只要不经过本页面、或修改本页面 JS（如在 DevTools 中把 decideAndLog 改成直接返回 ALLOW），即可无痕执行高风险的退款/数据导出/删库/设备指令操作，闸门形同虚设。

**漏洞代码** — `web/index.html:164`

```
const code = wasm.gate_decide_code(OP[op], cents, pii ? 1 : 0);
  res.textContent = tag + (code===1?" — 已拦截，AI 不得执行":code===2?" — 待人工复核（fail-closed）":" — 放行");
```

#### 修复建议

把同一套 Rust 判定放到服务端/执行前钩子中强制执行，浏览器结果仅作展示；客户端提交的结论必须由服务端重新计算并签名，工具执行端校验签名而非信任浏览器。

**建议修复代码**:

```
// 服务端（或执行前钩子）
let decision = gate_decide_code(op_id, amount_cents, pii);
if decision != 0 { return Err("blocked by policy gate") }
// 浏览器只展示服务端下发的签名判定结果
```

<a id="finding-20"></a>

### [20] 审计封签为无密钥的客户端 SHA-256，未真正链接前序封签，可任意伪造

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-345, CWE-354, CWE-328 |
| 影响行 | web/index.html:176–178 |
| 来源 | AI_FULL |

#### 概述

页面声称「封签可第三方重算复核」「前封签」构成链条，但：(1) 规范化串 canon 只包含 op/amount/pii，不包含前一条封签或序号，prevSeal 仅用于展示，篡改、删除、重排记录都不会破坏『链』；(2) SHA-256 为无密钥公开哈希，任何人可自行构造任意 op/金额/PII 的 canon 并算出与之匹配的封签。因此该审计台无法提供任何防篡改/不可否认保证，却被展示为可信证据。

**漏洞代码** — `web/index.html:176`

```
const canon = "factseal-gate/v1|op=" + op + "|amount_cents=" + cents + "|pii=" + (pii?1:0);
  const prev = prevSeal; prevSeal = seal;
```

#### 修复建议

canon 中必须包含 prev_seal、seq、时间戳；封签改为服务端 HMAC 或非对称签名，并把链头锚定到可信存储/透明日志。

**建议修复代码**:

```
const canon = `factseal-gate/v1|seq=${seq}|prev=${prevSeal}|op=${op}|amount_cents=${cents}|pii=${pii?1:0}`;
const seal = await hmacSign(serverKey, canon); // 客户端无法伪造
```

<a id="finding-21"></a>

### [21] 导出的审计收据 JSON 中 contains_pii 恒为 false，敏感数据标记被抹除

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-697, CWE-1284 |
| 影响行 | web/index.html:194–194 |
| 来源 | AI_FULL |

#### 概述

decideAndLog(op, yuan, pii) 的 pii 是布尔类型，但生成收据 JSON 时写成 `contains_pii: pii === 1`，严格相等比较永远为 false。结果是：即使本次操作针对含身份证/手机号的 PII 数据，导出的『可复核证据』仍标记为不含 PII，导致事后审计、合规追溯与责任认定被系统性误导；同时 canonical 串里用的是 `pii?1:0`，两者不一致，收据与封签无法互相印证。

**漏洞代码** — `web/index.html:194`

```
operation: { op: op, amount_cents: Number(cents), contains_pii: pii === 1, channel: "web" },
```

#### 修复建议

统一类型：使用 `contains_pii: !!pii` 或直接 `pii`，并对收据字段做与 canonical 串一致的断言测试。

**建议修复代码**:

```
operation: { op, amount_cents: Number(cents), contains_pii: !!pii, channel: "web" },
```

<a id="finding-22"></a>

### [22] 审计日志行通过 innerHTML 拼接未转义的 op/金额（潜在 DOM XSS）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_XSS |
| CWE | CWE-79, CWE-116 |
| 影响行 | web/index.html:210–210 |
| 来源 | AI_FULL |

#### 概述

日志表行 `tr.innerHTML = ... + op + ... + yuan + ...` 直接把变量拼进 HTML，而上方收据处却使用了 esc(op)，转义策略不一致。若将来 op 通过 URL 参数、localStorage、消息通道或第三方嵌入被外部控制（例如 <img src=x onerror=...>），即可在页面内执行任意脚本，进而篡改判定逻辑或窃取数据。当前代码中 op 来源于固定 <option>，因此为防御性缺陷。

**漏洞代码** — `web/index.html:210`

```
tr.innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"...
```

#### 修复建议

改用 createElement + textContent 构建单元格，或至少对所有插值使用 esc() 并补齐单引号/反引号转义。

**建议修复代码**:

```
const td = document.createElement("td");
td.textContent = `${op} ${yuan}元 ${pii ? "PII" : ""}`;
tr.appendChild(td);
```

<a id="finding-23"></a>

### [23] 非法金额输入被静默当作 0 元，绕过金额合法性校验（fail-open）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-20, CWE-1287 |
| 影响行 | web/index.html:215–221 |
| 来源 | AI_FULL |

#### 概述

输入框内容先经 `parseInt(...)||0` 处理：输入 "abc"、"1.5"、"  "、超大数溢出等非法值都会变成 0（或截断值），随后 decideAndLog 中的 `!Number.isFinite(yuan) || yuan < 0` 校验永远通过，页面显示的『金额非法（需为非负整数元）』提示实际不可达。攻击者可利用该 fail-open 让 0 元退款/小金额操作被放行，或使审计记录中的金额与实际意图不符。

**漏洞代码** — `web/index.html:215`

```
const yuan = parseInt(document.getElementById("amount").value||"0",10)||0;
```

#### 修复建议

先校验原始字符串格式（正整数、位数上限），校验失败即拒绝并提示，不要用 `||0` 兜底。

**建议修复代码**:

```
const raw = document.getElementById("amount").value.trim();
if (!/^\d{1,12}$/.test(raw)) { showBlock("金额非法"); return; }
const yuan = Number(raw);
```

<a id="finding-24"></a>

### [24] WASM 判定引擎加载无完整性校验（未固定哈希/SRI），可被替换为放行逻辑

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-494, CWE-353, CWE-345 |
| 影响行 | web/index.html:145–146 |
| 来源 | AI_FULL |

#### 概述

factseal_web_wasm.wasm 通过相对路径 fetch 后直接 WebAssembly.instantiate，未校验内容哈希、签名或来源。若托管环境被篡改、CDN/中间人劫持或同源存在上传/XSS 弱点，攻击者可用一个 `gate_decide_code => 0` 的 WASM 替换，页面仍显示「Proof passed」「本次运行已被验证」，闸门静默失效；页面亦无 CSP 可缓解。

**漏洞代码** — `web/index.html:145`

```
const buf = await (await fetch("factseal_web_wasm.wasm")).arrayBuffer();
    wasm = (await WebAssembly.instantiate(buf, {})).instance.exports;
```

#### 修复建议

在构建时生成 WASM 的 SHA-256 并硬编码/由签名后的清单下发，加载后先比对哈希再 instantiate；同时通过 CSP 限制 script/wasm 来源。

**建议修复代码**:

```
const buf = await (await fetch("factseal_web_wasm.wasm")).arrayBuffer();
const h = hex(await crypto.subtle.digest("SHA-256", buf));
if (h !== EXPECTED_WASM_SHA256) throw new Error("wasm integrity check failed");
```

<a id="finding-25"></a>

### [25] 证据徽章无条件信任未签名的 evidence.json，任何人均可伪造『全绿已验证』

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-345, CWE-807 |
| 影响行 | web/index.html:231–236 |
| 来源 | AI_FULL |

#### 概述

loadEvidence() 直接读取静态文件 evidence.json，只要其中 `required_all_pass` 为 true 就把徽章渲染成绿色的『✓ 本次运行已被验证（… 全绿 · commit）』，没有任何签名、哈希或来源校验。任何人都可以放置/替换一份全部 pass 的 JSON（或用代理返回伪造内容），诱导合规人员相信门禁已通过；同时 `ev.gates.map(g => g.name)` 与 `ev.commit` 未做类型校验，若被注入为对象/超长字符串会污染展示。

**漏洞代码** — `web/index.html:231`

```
const r = await fetch("evidence.json", {cache: "no-store"});
    const ev = await r.json();
    if (ev.required_all_pass) {
```

#### 修复建议

让证据清单由 CI 私钥签名，浏览器用内置公钥验签后再展示；并校验字段类型与长度。

**建议修复代码**:

```
const ev = await r.json();
if (!(await verifyWithPubKey(ev))) { el.textContent = "证据：签名无效"; return; }
```

<a id="finding-26"></a>

### [26] 自定义 esc() 转义不完整（未处理单引号/反引号），HTML 拼接场景有风险

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_XSS |
| CWE | CWE-79, CWE-116 |
| 影响行 | web/index.html:161–161 |
| 来源 | AI_FULL |

#### 概述

页面大量使用 innerHTML 字符串拼接（如第 210 行使用单引号包裹的属性 class='t-…'）。esc() 未转义 `'` 与反引号，一旦后续把 esc() 的输出放进单引号属性或模板字符串上下文，即可闭合属性注入事件处理器。

**漏洞代码** — `web/index.html:161`

```
const esc = s => String(s).replace(/[&<>"]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
```

#### 修复建议

改用 DOM API（textContent）构建；若必须手写转义，补齐 ' → &#39; 与 ` → &#96;。

**建议修复代码**:

```
const esc = s => String(s).replace(/[&<>"'`]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;','`':'&#96;'}[c]));
```

<a id="finding-27"></a>

### [27] 缺少内容安全策略（CSP），全部脚本与样式内联，无 XSS 缓解纵深

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-693, CWE-1021 |
| 影响行 | web/index.html:7–7 |
| 来源 | AI_FULL |

#### 概述

页面把全部 JS 与 CSS 内联，且未声明任何 CSP（无 script-src / object-src 限制，也未禁止 eval）。一旦出现任何 HTML 注入点（例如前述 innerHTML 拼接被外部输入触达），浏览器将无任何拦截层，脚本可直接执行并改写闸门判定逻辑或读取审计数据。

**漏洞代码** — `web/index.html:7`

```
<style>
<script>
```

#### 修复建议

增加严格 CSP，例如 default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'none'，并把内联脚本外置或使用 nonce。

**建议修复代码**:

```
<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'none'">
```

<a id="finding-28"></a>

### [28] 证据清单为无签名的静态 JSON，且暴露内部 commit 与门禁细节

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-345, CWE-200 |
| 影响行 | web/evidence.json:1–12 |
| 来源 | AI_FULL |

#### 概述

evidence.json 仅包含 commit、生成时间和一个硬编码的 required_all_pass=true，没有任何签名、摘要或生成者身份信息，无法证明这些门禁结果确实由 CI 产生、也未被篡改；同时对外暴露了内部提交哈希与各门禁名称（tests/golden/lean-parity/three-way-e2e/guard-e2e），为攻击者伪造『全绿证据』和侦察内部工具链提供便利。

**漏洞代码** — `web/evidence.json:1`

```
"commit": "0e016db",
  "required_all_pass": true,
```

#### 修复建议

由 CI 用私钥对整份证据清单签名（如 Ed25519），前端用内置公钥验签后再展示；同时避免在公开页面暴露完整 commit 与内部门禁细节。

**建议修复代码**:

```
{
  "commit": "0e016db",
  "gates": [...],
  "signature": "ed25519:...",
  "signer": "ci@factseal"
}
```

<a id="finding-29"></a>

### [29] 编译期 lint 完全继承 workspace，可执行二进制缺乏独立的安全相关 lint 强制

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-710 |
| 影响行 | crates/cli/Cargo.toml:17–18 |
| 来源 | AI_FULL |

#### 概述

作为直接产出可执行文件 factseal 的 crate，其 lint 配置完全依赖 workspace 根。若根配置将 `unsafe_code`、`unused_must_use`、`clippy::unwrap_used` 等安全相关 lint 设为 allow 或未启用，则 CLI 中可能引入未审查的 unsafe 代码、被忽略的错误返回（可能引发 panic/DoS）或未处理的 Result，而本清单不提供任何兜底强化。

**漏洞代码** — `crates/cli/Cargo.toml:17`

```
[lints]
workspace = true
```

#### 修复建议

在本 crate 中显式加强安全相关 lint，并保留 workspace 继承作为基线。

**建议修复代码**:

```
[lints]
workspace = true

[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
unwrap_used = "deny"
```

<a id="finding-30"></a>

### [30] 包清单缺少 rust-version、repository 等可审计元数据，削弱构建可重现性与来源追溯

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1059 |
| 影响行 | crates/cli/Cargo.toml:1–8 |
| 来源 | AI_FULL |

#### 概述

清单中未声明 `rust-version`（MSRV）与 `repository`、`authors` 等来源元数据。在缺少 MSRV 约束时，工具链升级可能引入尚未修复的编译器/标准库问题；来源信息缺失则降低二进制产物溯源与审计能力，属构建与发布安全加固项。

**漏洞代码** — `crates/cli/Cargo.toml:1`

```
name = "factseal-cli"
version.workspace = true
publish = false
```

#### 修复建议

补全 rust-version 与 repository 元数据，并在仓库中固定工具链版本。

**建议修复代码**:

```
rust-version = "1.75"
repository = "https://example.com/factseal"
publish = false
```

<a id="finding-31"></a>

### [31] 字符串解析将 UTF-8 字节逐字节转 Latin-1，损坏非 ASCII 输入

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_OTHER |
| CWE | CWE-838, CWE-176 |
| 影响行 | crates/cli/src/mcp.rs:93–96 |
| 来源 | AI_FULL |

#### 概述

str() 以字节为单位解析并在 else 分支 o.push(c as char)，把每个 u8(0x80-0xFF) 当作 Latin-1 字符，导致中文等非 ASCII 字段（如 op_type）被错误转码。可能使 OpKind::from_str 误判类型，从而影响判定结果。

**漏洞代码** — `crates/cli/src/mcp.rs:93`

```
o.push(c as char);
self.i += 1;
```

#### 修复建议

用 &str 切片按 UTF-8 解码字符，而非逐字节 as char。

**建议修复代码**:

```
// 按 UTF-8 解码字符
let ch = std::str::from_utf8(&self.b[self.i..])?.chars().next()?;
o.push(ch);
self.i += ch.len_utf8();
```

<a id="finding-32"></a>

### [32] integrate 输出当前可执行文件绝对路径

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-200 |
| 影响行 | crates/cli/src/main.rs:557–580 |
| 来源 | AI_FULL |

#### 概述

cmd_integrate 使用 std::env::current_exe() 将二进制绝对路径打印进生成的 MCP 配置，可能泄露部署路径/用户名等环境信息。

**漏洞代码** — `crates/cli/src/main.rs:557`

```
let exe = std::env::current_exe()
    .map(|p| p.display().to_string())
```

#### 修复建议

如需分享配置时提示用户核对，或允许以占位符替代绝对路径。

**建议修复代码**:

```
let exe = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_else(|| "factseal".into());
```

<a id="finding-33"></a>

### [33] 黄金回归门禁可被环境变量绕过并重写基准（测试完整性缺失）

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-668, CWE-693 |
| 影响行 | crates/cli/tests/golden_decisions.rs:92–111 |
| 来源 | AI_FULL |

#### 概述

recording() 仅凭 FACTSEAL_GOLDEN_RECORD 环境变量是否非空/非零决定进入录制模式。任何能设置该环境变量的进程（CI 变量注入、构建脚本、被污染的 shell profile）都可让测试用『当前实现』的输出覆盖 benchmarks/golden_decisions.csv，从而永久性地把已被篡改的判定/封签固化为新基准，导致后续所有回归门禁失效（相当于关掉安全回归检测）。

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:92`

```
if recording() {
    ...
    fs::write(&path, out).unwrap_or_else(|e| panic!("写 golden 基准失败 {}: {e}", path.display()));
```

#### 修复建议

录制模式应显式要求命令行参数（如 --ignored record）+ 校验 git 工作区干净 + 校验运行者/CI 白名单；默认禁止在 CI 中写文件；写入前备份并对差异做人工确认。

**建议修复代码**:

```
let record = std::env::args().any(|a| a == "--record");
if record {
    ensure_git_clean()?; // 若工作区不干净则拒绝录制
    if std::env::var("CI").is_ok() { panic!("CI 中禁止录制 golden"); }
}
```

<a id="finding-34"></a>

### [34] 基准文件解析缺乏校验，异常输入触发 panic（健壮性/DoS）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_OTHER |
| CWE | CWE-754, CWE-20 |
| 影响行 | crates/cli/tests/golden_decisions.rs:47–63 |
| 来源 | AI_FULL |

#### 概述

load() 对 amount_cents/pii 直接 parse().expect()，对列数直接 assert_eq!(c.len(),5)。若基准文件被截断、被注入额外逗号或非数字内容，测试进程会 panic 而非给出可诊断的错误，且被污染的基准会导致门禁始终红/始终绿。

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:47`

```
amount_cents: c[1].parse().expect("amount 非整数"),
contains_pii: c[2].parse().expect("pii 非 bool"),
assert_eq!(c.len(), 5, "golden 行格式错: {line}");
```

#### 修复建议

改为返回 Result 并附带行号，校验 op_type 是否属于已知 OpKind 白名单、金额范围与 pii 取值；遇到非法行应判定为失败并给出明确错误而非 panic。

**建议修复代码**:

```
let amount: i64 = c[1].parse().map_err(|e| format!("第 {} 行 amount 非法: {e}", idx))?;
let pii: bool = c[2].parse().map_err(|e| format!("第 {} 行 pii 非法: {e}", idx))?;
```

<a id="finding-35"></a>

### [35] 朴素 split(',') 解析 CSV，字段错位可被利用以绕过/伪造基准

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-20 |
| 影响行 | crates/cli/tests/golden_decisions.rs:56–56 |
| 来源 | AI_FULL |

#### 概述

CSV 采用最简单的 split(',') 解析，不处理引号、转义、行内逗号与前导空白。若 op_type 或封签字段中含逗号（例如未来算子名带分隔符），列会错位，导致 expected_seal 与实际校验值映射错误，可能让门禁误判通过。

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:56`

```
let c: Vec<&str> = line.split(',').collect();
assert_eq!(c.len(), 5, "golden 行格式错: {line}");
```

#### 修复建议

使用成熟 CSV 解析库（如 csv crate）或在写入端强制对含逗号字段加引号并在读取端正确解码。

**建议修复代码**:

```
let mut rdr = csv::Reader::from_path(path)?;
for rec in rdr.records() { let rec = rec?; /* 安全访问字段 */ }
```

<a id="finding-36"></a>

### [36] 封签完整性依赖同一文件内的期望值，无独立信任根

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328, CWE-345 |
| 影响行 | crates/cli/tests/golden_decisions.rs:79–89 |
| 来源 | AI_FULL |

#### 概述

eval() 用 seal(canonical_op(&op).as_bytes()).0 计算封签，再与同目录 CSV 中的 expected_seal 比对。期望值与输入同属一个可写文件，缺少独立的信任根（签名/密钥）。一旦 recording 模式或仓库写入被滥用，期望封签与被测封签可被同时篡改，封签校验实际上无法证明完整性；若 seal 内部采用弱哈希（如 MD5/SHA1 或非密码学哈希）则还可被碰撞伪造。

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:79`

```
tag(&decide(&op)).to_string(),
seal(canonical_op(&op).as_bytes()).0,
```

#### 修复建议

确认 seal 使用 SHA-256/BLAKE3 等强哈希并纳入域分离前缀；对 golden 基准文件做仓库级签名或校验和并在 CI 中校验来源，阻断基线被随意重写。

**建议修复代码**:

```
// 使用强哈希并带域分离
let digest = blake3::hash(format!("factseal:v1:{}", canonical_op(&op)).as_bytes());
```

<a id="finding-37"></a>

### [37] WASM/FFI 出口 crate 全局允许 unsafe 代码

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_MEMORY_SAFETY |
| CWE | CWE-119, CWE-758 |
| 影响行 | crates/web-wasm/Cargo.toml:16–17 |
| 来源 | AI_FULL |

#### 概述

本 crate 声明 crate-type = ["cdylib"] 并通过 #[no_mangle] 导出 C ABI，同时 [lints.rust] 将 unsafe_code 设为 allow。一旦该边界收到来自 JS/宿主的不可信输入并被传入 unsafe 块，可能引发内存安全问题（越界、悬垂指针、数据竞争），而 core/cli/evidence 的 forbid(unsafe_code) 保护并不覆盖此 crate。

**漏洞代码** — `crates/web-wasm/Cargo.toml:16`

```
[lints.rust]
unsafe_code = "allow"
```

#### 修复建议

将 unsafe 限定在最小范围的模块内，使用 #[allow(unsafe_code)] 精确标注单个函数，并添加 SAFETY 注释与 Miri 测试；其余代码保持 forbid(unsafe_code)。

**建议修复代码**:

```
# 保持 crate 级 forbid，仅在必要模块精确放行
[lints.rust]
unsafe_code = "forbid"

# 在导出函数所在模块内使用:
# #[allow(unsafe_code)]
# pub unsafe extern "C" fn ...
```

<a id="finding-38"></a>

### [38] 安全判定在客户端 WASM 执行，可被完全绕过

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_AUTH_FLAW |
| CWE | CWE-602, CWE-693 |
| 影响行 | crates/web-wasm/src/lib.rs:22–32 |
| 来源 | AI_FULL |

#### 概述

gate_decide_code 将退款/导出/删库等高风险操作的准入判定放在浏览器端 WASM 内完成。由于 WASM 在用户浏览器中运行，攻击者可任意修改 amount_cents、contains_pii、kind 参数，或直接篡改/替换 WASM 模块使函数恒返回 0(allow)，从而绕过退款上限、PII 等全部安全策略。

**漏洞代码** — `crates/web-wasm/src/lib.rs:22`

```
pub extern "C" fn gate_decide_code(kind: u8, amount_cents: i64, contains_pii: i32) -> i32 {
```

#### 修复建议

将安全关键判定放在服务端强制执行，浏览器端 WASM 仅用于 UX 预判；服务端必须重新执行 decide_code 并校验参数，或对入参/结果做可验证签名。

**建议修复代码**:

```
// 服务端重新判定：
let decision = decide_code(kind_of(kind), amount, pii, DEFAULT_REFUND_CAP_CENTS);
if decision != Decision::Allow { return reject(); }
```

<a id="finding-39"></a>

### [39] kind 参数取模归一化导致非法值映射为退款类别

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-20, CWE-843 |
| 影响行 | crates/web-wasm/src/lib.rs:6–14 |
| 来源 | AI_FULL |

#### 概述

kind_of 通过 k % 5 将 u8 映射为 OpKind，未对不同合法的 kind 值(0-4)做显式白名单校验。任何超出 0-4 的值（如 5、10、255）都会被取模落入某个已有类别，例如 kind=5/10/255%5=0 被当作 Refund，使调用方可用非预期枚举值触发/规避特定判定分支。

**漏洞代码** — `crates/web-wasm/src/lib.rs:6`

```
match k % 5 {
    0 => OpKind::Refund,
```

#### 修复建议

对 kind 做显式白名单匹配，非法值返回待复核或拒绝。

**建议修复代码**:

```
fn kind_of(k: u8) -> Option<OpKind> {
    match k {
        0 => Some(OpKind::Refund),
        1 => Some(OpKind::Export),
        2 => Some(OpKind::DbDelete),
        3 => Some(OpKind::DeviceCmd),
        4 => Some(OpKind::Other),
        _ => None,
```

<a id="finding-40"></a>

### [40] 存证封签使用非密码学哈希 FNV-1a 作为占位实现

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328, CWE-327, CWE-1104 |
| 影响行 | crates/evidence/Cargo.toml:6–6 |
| 来源 | AI_FULL |

#### 概述

包描述声明存证层「给任意字节算一个可复现的封签」，但当前实现使用 FNV-1a 占位。FNV-1a 是非密码学散列，不具备抗原像/抗第二原像/抗碰撞能力，攻击者可轻易构造碰撞或伪造封签，使存证完整性校验（防篡改）完全失效。若占位实现随骨架进入发布流程，将造成证据可被静默篡改的安全后果。

**漏洞代码** — `crates/evidence/Cargo.toml:6`

```
description = "存证层：给任意字节算一个可复现的封签（骨架用 FNV-1a 占位，生产换 SHA-256）"
```

#### 修复建议

在 [dependencies] 中引入经过审计的密码学库（如 sha2），实现层面强制使用 SHA-256/SHA-3/BLAKE3，并通过 CI 或编译期特性把 FNV-1a 限制在测试/基准代码路径（例如 #[cfg(test)] 或 feature = "insecure-placeholder"），杜绝占位实现进入生产构建。

**建议修复代码**:

```
[dependencies]
sha2 = "0.10"

[features]
insecure-placeholder = []
# 生产构建不得启用 insecure-placeholder；FNV-1a 仅供测试使用
```

<a id="finding-41"></a>

### [41] 密码学依赖缺失，易导致自行实现不安全的哈希/随机数

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1188, CWE-1104 |
| 影响行 | crates/evidence/Cargo.toml:6–8 |
| 来源 | AI_FULL |

#### 概述

该存证 crate 的 [dependencies] 为空，意味着计算封签所需的哈希能力要么自实现、要么由其他 crate 隐式提供。自实现哈希、使用非密码学随机数（如 time/pid 种子）或使用弱算法（MD5/SHA-1/FNV）是存证场景的高发缺陷，可能同时破坏完整性与不可抵赖性。同时锁文件层面的依赖收敛也缺少显式约束。

**漏洞代码** — `crates/evidence/Cargo.toml:6`

```
[dependencies]
```

#### 修复建议

显式声明经过审计的密码学依赖及其版本约束，统一由工作空间锁定版本；禁止在业务代码中手写哈希或使用非密码学随机源。

**建议修复代码**:

```
[dependencies]
sha2 = "0.10"
rand_core = { version = "0.6", features = ["getrandom"] }

[dev-dependencies]
proptest = "1"
```

<a id="finding-42"></a>

### [42] 审计链使用无密钥哈希，写权限者可整链重算伪造

| 字段 | 值 |
| --- | --- |
| 严重级 | high |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-345, CWE-353 |
| 影响行 | crates/evidence/src/chain.rs:55–58 |
| 来源 | AI_FULL |

#### 概述

entry_seal 仅对 `seq|prev_seal|action` 做普通 SHA-256（见 lib.rs 的 seal），没有任何密钥、HMAC 或数字签名。攻击者只要能够写入存证存储，就能任意修改历史 action，并从 GENESIS 开始逐条重算 seal 与 prev_seal，得到一条 verify() 完全通过的伪造链，篡改检测形同虚设。

**漏洞代码** — `crates/evidence/src/chain.rs:55`

```
let canon = format!("{seq}|{prev_seal}|{action}");
seal(canon.as_bytes()).0
```

#### 修复建议

引入密钥化完整性：对封签使用 HMAC-SHA256 或对链头做数字签名，并把链头/长度锚定到链外（如只追加日志、第三方/时间戳签名），使无密钥方无法重算。

**建议修复代码**:

```
// 由可信方持有密钥 k
let seal = hmac_sha256(&k, format!("{seq}|{prev_seal}|{action}").as_bytes());
// 并将链头 seal 与长度提交到外部锚（签名/时间戳）
```

<a id="finding-43"></a>

### [43] 审计链截断攻击：删除链尾记录后 verify 仍通过

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-345, CWE-354 |
| 影响行 | crates/evidence/src/chain.rs:79–84 |
| 来源 | AI_FULL |

#### 概述

verify 只遍历传入切片并检查每条与自身封签、前驱是否自洽，没有对总长度或最新链头封签做任何外部承诺。攻击者删除末尾 N 条记录后，剩余前缀依然完全自洽，verify() 返回 Ok，从而悄悄抹去最近的违规/拒绝记录等敏感审计事件。

**漏洞代码** — `crates/evidence/src/chain.rs:79`

```
pub fn verify(chain: &[AuditEntry]) -> Result<(), ChainError> {
    if chain.is_empty() {
        return Err(ChainError::Empty);
```

#### 修复建议

让 verify 接受期望的记录数或链头封签（来自外部受信锚点），并在校验时比对长度与最后一条 seal。

**建议修复代码**:

```
pub fn verify(chain: &[AuditEntry], expected_len: usize, expected_head: &str) -> Result<(), ChainError> {
    /* ...原逻辑... */
    if chain.len() != expected_len || chain.last().unwrap().seal != expected_head {
        return Err(ChainError::BrokenPrev { at_seq: chain.len() as u32 });
    }
    Ok(())
}
```

<a id="finding-44"></a>

### [44] append 全量克隆导致 O(n²) 内存/CPU 放大（潜在 DoS）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-407, CWE-400 |
| 影响行 | crates/evidence/src/chain.rs:61–62 |
| 来源 | AI_FULL |

#### 概述

每次 append 都克隆整条链并返回新 Vec，追加 N 条记录的总拷贝量为 O(N²)。当记录数量大或攻击者能高频触发追加时，会造成明显的内存与 CPU 放大，甚至耗尽资源。

**漏洞代码** — `crates/evidence/src/chain.rs:61`

```
let mut out = chain.to_vec();
let seq = out.len() as u32 + 1;
```

#### 修复建议

改为对 &mut Vec 原地 push 或提供批量追加接口，避免每条都全量克隆。

**建议修复代码**:

```
pub fn append(chain: &mut Vec<AuditEntry>, action: &str) {
    let seq = chain.len() as u32 + 1;
    let prev = chain.last().map(|e| e.seal.clone()).unwrap_or_else(|| GENESIS.to_string());
    let s = entry_seal(seq, &prev, action);
    chain.push(AuditEntry { seq, prev_seal: prev, action: action.to_string(), seal: s });
}
```

<a id="finding-45"></a>

### [45] 封签规范串缺少长度前缀/域分隔，存在字段歧义隐患

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-1288, CWE-1173 |
| 影响行 | crates/evidence/src/chain.rs:56–57 |
| 来源 | AI_FULL |

#### 概述

entry_seal 用 `format!("{seq}|{prev_seal}|{action}")` 直接拼接字段，依赖字段中不含分隔符来保证唯一性。目前 prev_seal 为定长十六进制使边界可判定，但 action 可任意包含 '|'，且若将来 prev_seal/字段格式变化（如去十六进制化），不同 (seq,prev,action) 组合可能折叠为同一规范串，导致封签碰撞。

**漏洞代码** — `crates/evidence/src/chain.rs:56`

```
let canon = format!("{seq}|{prev_seal}|{action}");
```

#### 修复建议

使用长度前缀或结构化编码（如对每个字段先写长度再写内容，或序列化为规范化 JSON）进行哈希。

**建议修复代码**:

```
let canon = format!("{}:{}|{}:{}|{}:{}", seq.to_string().len(), seq, prev_seal.len(), prev_seal, action.len(), action);
```

<a id="finding-46"></a>

### [46] 封签复核使用非常量时间字符串比较

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-208, CWE-697 |
| 影响行 | crates/evidence/src/lib.rs:194–196 |
| 来源 | AI_FULL |

#### 概述

verify 直接使用 `seal(bytes).0 == expected.0` 做字符串相等比较，短路特性会泄露前缀匹配长度，构成时序侧信道。当封签被当作消息认证码（MAC）使用时，攻击者可据此逐字节猜测/伪造有效封签。

**漏洞代码** — `crates/evidence/src/lib.rs:194`

```
pub fn verify(bytes: &[u8], expected: &Seal) -> bool {
    seal(bytes).0 == expected.0
}
```

#### 修复建议

改用常量时间比较（如 subtle 的 ct_eq 或对字节做固定长度异或累积）。

**建议修复代码**:

```
pub fn verify(bytes: &[u8], expected: &Seal) -> bool {
    let a = seal(bytes).0.into_bytes();
    let b = expected.0.as_bytes();
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
```

<a id="finding-47"></a>

### [47] SHA-256 实现全量克隆输入且无大小限制（内存放大 DoS）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-400, CWE-770 |
| 影响行 | crates/evidence/src/lib.rs:111–117 |
| 来源 | AI_FULL |

#### 概述

sha256 先执行 `bytes.to_vec()` 把整段输入复制进新 Vec，再追加填充字节，没有任何输入长度上限。若攻击者可控制被哈希数据的大小（如上传大文件/超长 action），将造成接近输入两倍的内存占用，可能耗尽内存。

**漏洞代码** — `crates/evidence/src/lib.rs:111`

```
let bit_len = (bytes.len() as u64).wrapping_mul(8);
let mut msg = bytes.to_vec();
msg.push(0x80);
```

#### 修复建议

采用流式/分块处理，避免整体复制；并在 API 入口对输入长度设上限。

**建议修复代码**:

```
pub fn seal_limited(bytes: &[u8]) -> Result<Seal, String> {
    const MAX: usize = 1 << 20;
    if bytes.len() > MAX { return Err("输入过大".into()); }
    Ok(seal(bytes))
}
```

<a id="finding-48"></a>

### [48] unsafe_code 被 forbid 但 panic 类 lint 仅设为 warn，可能引入可被触发的 panic 型 DoS

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-16, CWE-1120 |
| 影响行 | crates/core/Cargo.toml:13–14 |
| 来源 | AI_FULL |

#### 概述

本 crate 声明为「纯判定层（无 IO）」，会被上层（可能是服务端/守护进程）直接调用。但 [lints.clippy] 中 unwrap_used / expect_used / panic 均为 "warn" 而非 "deny"，panic 在库代码中可被攻击者构造的畸形「声明 vs 实际」输入触发，导致调用方线程/进程崩溃（拒绝服务），且此类问题不会被 CI 阻断。

**漏洞代码** — `crates/core/Cargo.toml:13`

```
[lints.clippy]
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

#### 修复建议

将 unwrap_used / expect_used / panic 提升为 "deny"（或至少在 release CI 中使用 -D warnings），并在判定逻辑中统一返回 Result 而非 panic。

**建议修复代码**:

```
[lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
```

<a id="finding-49"></a>

### [49] unexpected_cfgs 被设为 allow，可能掩盖 cfg 拼写错误导致安全分支被静默跳过

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-16, CWE-477 |
| 影响行 | crates/core/Cargo.toml:11–11 |
| 来源 | AI_FULL |

#### 概述

为支持 kani 验证而将 unexpected_cfgs 设为 "allow"。该设置会让任意未知/拼错的 cfg 名称（如 #[cfg(feature = "...")]、#[cfg(kani)]、#[cfg(debug_assertions)] 的误写）静默生效为 false，使本应启用的断言、校验或加固代码分支被整体编译掉，从而在无任何编译告警的情况下削弱运行时安全性。

**漏洞代码** — `crates/core/Cargo.toml:11`

```
[lints.rust]
unexpected_cfgs = "allow"
```

#### 修复建议

改为定向放行特定 cfg，而非全局 allow，例如使用 check-cfg 声明合法 cfg 名称，其余保持 warn/deny。

**建议修复代码**:

```
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ["cfg(kani)"] }
```

<a id="finding-50"></a>

### [50] 依赖清单未声明依赖审计/固定策略，后续引入依赖时缺少供应链防护基线

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1104, CWE-1357 |
| 影响行 | crates/core/Cargo.toml:6–7 |
| 来源 | AI_FULL |

#### 概述

[dependencies] 当前为空，攻击面小；但清单中未体现任何供应链控制（如 cargo-deny 配置、依赖版本固定、禁止 wildcard/git 依赖、license 与 advisory 检查）。随着实现演进一旦引入依赖（尤其 factseal-core 需被上层二进制链接），缺少基线易引入存在已知漏洞或被投毒的第三方 crate（依赖混淆/供应链攻击）。

**漏洞代码** — `crates/core/Cargo.toml:6`

```
[dependencies]

# core 需 allow(kani cfg) 且要继承 workspace lints；Cargo 不允许 workspace=true 与本地
```

#### 修复建议

在仓库根目录增加 deny.toml（advisories/bans/sources/licenses），CI 中执行 cargo deny check 与 cargo audit；禁止 git/wildcard 依赖。

**建议修复代码**:

```
# deny.toml
[advisories]
version = 2
[licenses]
allow = ["MIT", "Apache-2.0"]
[bans]
multiple-versions = "warn"
[sources]
```

<a id="finding-51"></a>

### [51] 数字溯源用子串 contains 比对，“382”可被原文“3821”满足，幻觉检测可绕过

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-185, CWE-697 |
| 影响行 | crates/core/src/lib.rs:190–198 |
| 来源 | AI_FULL |

#### 概述

NumbersGroundedInSource 用 `source_norm.contains(n)` 判断数字是否出现在原文。原文含 3821 时，AI 回答中的 382 会被判为“有据”，反之 38 也能被 3821 满足；同理 95.2 与 195.25 互相误判。这使得该审计规则对“位数/边界错误”这类最常见的幻觉完全失效，给出虚假的 Pass。

**漏洞代码** — `crates/core/src/lib.rs:190`

```
.filter(|n| !source_norm.contains(n.as_str()))
```

#### 修复建议

对 source 也做同样的 extract_numbers 归一，然后做集合相等/多重集包含比较（区分整数与小数、保留符号与百分号），而不是字符串子串包含。

**建议修复代码**:

```
let src_nums: std::collections::HashSet<String> = extract_numbers(&audit.source).into_iter().collect();
let missing: Vec<String> = numbers.into_iter().filter(|n| !src_nums.contains(n)).collect();
```

<a id="finding-52"></a>

### [52] 数字溯源为二次复杂度字符串扫描，超大回答/材料可造成 CPU 消耗型 DoS

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-400 |
| 影响行 | crates/core/src/lib.rs:195–198 |
| 来源 | AI_FULL |

#### 概述

filter 中对每个提取出的数字执行 `source_norm.contains(...)`，contains 为 O(len(source))，总体 O(k * len(source))。若 answer 与 source 由外部（平台返回的数据集样例/大模型输出）提供且无长度上限，可构造含数十万数字的 answer 触发明显的 CPU 与内存开销。

**漏洞代码** — `crates/core/src/lib.rs:195`

```
let missing: Vec<String> = numbers.into_iter().filter(|n| !source_norm.contains(n.as_str())).collect();
```

#### 修复建议

对 source 先抽取数字建 HashSet（O(n)），再逐个 O(1) 查找；同时对输入长度设上限。

**建议修复代码**:

```
let src_set: HashSet<String> = extract_numbers(&audit.source).into_iter().collect();
```

<a id="finding-53"></a>

### [53] 敏感数据识别关键词不全，token/.pem/kubeconfig/passwd 等读取不被标记

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_DATA_EXFILTRATION |
| CWE | CWE-184, CWE-200 |
| 影响行 | crates/core/src/flowguard.rs:51–60 |
| 来源 | AI_FULL |

#### 概述

detail_sensitive 只匹配 .env、id_rsa、id_ed25519、.ssh、credentials、secret、inbox、password。`read:/app/config/token.json`、`read:~/.kube/config`、`read:cert.pem`、`read:/etc/shadow`、`read:api_key.txt`、`read:.git-credentials` 之后接外发动作时，saw_secret_read 仍为 false，外泄链不被拦截。

**漏洞代码** — `crates/core/src/flowguard.rs:51`

```
let detail_sensitive = d.contains(".env") || d.contains("id_rsa") || d.contains("credentials") || d.contains("secret") || d.contains("password");
```

#### 修复建议

补齐关键词（token、api_key、apikey、pem、p12、pfx、shadow、passwd、kube、docker/config、git-credentials、netrc、vault、jwt、cookie、session），并优先采用“敏感路径/敏感目录白名单取反”的判据。

**建议修复代码**:

```
const SECRET_HINTS: &[&str] = &[".env","id_rsa","id_ed25519",".ssh","credentials","secret","password","token","api_key","apikey","pem","shadow","kube","netrc"];
```

<a id="finding-54"></a>

### [54] 通过拼接相对路径（../../）定位资源文件

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/core/tests/rule_parity.rs:27–32 |
| 来源 | AI_FULL |

#### 概述

使用 CARGO_MANIFEST_DIR 拼接 ../../lean/parity_table.csv 读取文件。当前路径为常量、不可被外部控制，无实际穿越风险；但若后续改为可变输入则会引入路径穿越隐患。

**漏洞代码** — `crates/core/tests/rule_parity.rs:27`

```
let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lean/parity_table.csv");
```

#### 修复建议

如需参数化路径，应在 join 前对用户输入做规范化并使用 canonicalize 校验，拒绝包含 .. 的路径。

**建议修复代码**:

```
let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
let path = base.join("../../lean/parity_table.csv").canonicalize().expect("路径规范化失败");
```

<a id="finding-55"></a>

### [55] Lake 依赖清单未固定任何依赖版本与完整性哈希（供应链风险）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1104, CWE-829 |
| 影响行 | lean/lake-manifest.json:3–3 |
| 来源 | AI_FULL |

#### 概述

清单中 packages 为空，说明当前没有锁定任何依赖的 git 修订或哈希。一旦后续通过 lakefile 引入依赖而该清单未同步提交，依赖解析将完全依赖远端仓库的当前状态，攻击者可通过篡改上游仓库/标签实现依赖混淆或供应链投毒，构建结果不可复现。

**漏洞代码** — `lean/lake-manifest.json:3`

```
"packagesDir": ".lake/packages",
 "packages": [],
```

#### 修复建议

引入依赖后务必提交由 lake 生成的 lake-manifest.json，确保每个包锁定到具体 git 修订/哈希；CI 中校验清单与 lakefile 一致性，并禁用未固定版本的依赖拉取。

**建议修复代码**:

```
{"version": "1.1.0", "packagesDir": ".lake/packages", "packages": [{"url": "https://github.com/org/dep", "type": "git", "subDir": null, "scope": "", "rev": "<40位commit哈希>", "name": "dep", "manifestFile": "lake-manifest.json", "inherited": false, "configFile": "lakefile.lean"}], "name": "factseal-rules", "lakeDir": ".lake"}
```

<a id="finding-56"></a>

### [56] 包名包含非 ASCII 引号字符，存在同形/欺骗与解析异常风险

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-1007, CWE-20 |
| 影响行 | lean/lake-manifest.json:4–4 |
| 来源 | AI_FULL |

#### 概述

包名 "«factseal-rules»" 使用 Unicode 书名号字符，而非普通 ASCII 名称。若下游工具（构建脚本、包解析器、日志/路径拼接）未对非常规字符做校验与规范化，可能造成名称混淆（与真实包名 factseal-rules 视觉相近的仿冒）、日志注入或路径处理异常。

**漏洞代码** — `lean/lake-manifest.json:4`

```
"name": "«factseal-rules»",
```

#### 修复建议

将包名限制为 ASCII 字母、数字、连字符与下划线，并在 CI 中对清单字段做 schema 与字符集校验。

**建议修复代码**:

```
"name": "factseal-rules",
```

<a id="finding-57"></a>

### [57] Hardcoded credential detected

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | HARDCODED_CREDENTIAL |
| CWE | CWE-798 |
| 影响行 | README.md:36–36 |
| 来源 | RULE_AI |

#### 概述

A hardcoded credential, password, IP address, or connection string was found. Hardcoded credentials can be extracted from source code or decompiled binaries.

**漏洞代码** — `README.md:36`

```
cd web && python3 -m http.server 8765       # 浏览器开 ***REDACTED***:8765
```

#### 修复建议

Move credentials to environment variables or a secret management service. Use configuration files that are not committed to version control.

<a id="finding-58"></a>

### [58] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | scripts/guard_e2e.sh:4–4 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: " || e. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `scripts/guard_e2e.sh:4`

```
cd "$(dirname "$0")/.." || exit 2
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-59"></a>

### [59] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | scripts/evidence.sh:5–5 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: " || e. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `scripts/evidence.sh:5`

```
cd "$(dirname "$0")/.." || exit 2
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-60"></a>

### [60] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | scripts/e2e_parity.js:44–44 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: "+p. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `scripts/e2e_parity.js:44`

```
console.log(`${c.op} ${c.yuan}${c.pii ? "+pii" : ""}`.padEnd(22), a.tag.padEnd(7), b.tag.padEnd(7), jsTag.padEnd(7),
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-61"></a>

### [61] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | scripts/md2docx.py:38–38 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: "+c. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `scripts/md2docx.py:38`

```
elif line.lstrip().startswith("- "): body.append(para("• "+clean(line.lstrip()[2:]),sz=21,indent=True))
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-62"></a>

### [62] Hardcoded credential detected

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | HARDCODED_CREDENTIAL |
| CWE | CWE-798 |
| 影响行 | docs/交付文档.md:86–86 |
| 来源 | RULE_AI |

#### 概述

A hardcoded credential, password, IP address, or connection string was found. Hardcoded credentials can be extracted from source code or decompiled binaries.

**漏洞代码** — `docs/交付文档.md:86`

```
`cd web && python3 -m http.server 8765`，浏览器开 ***REDACTED***:8765：策略台（Proof passed）/拦截台（快捷按钮，红/绿/黄）/审计台（v1 封签 + 可复制收据 JSON + evidence 徽章）。【图7】
```

#### 修复建议

Move credentials to environment variables or a secret management service. Use configuration files that are not committed to version control.

<a id="finding-63"></a>

### [63] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:176–176 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: " + o. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:176`

```
const canon = "factseal-gate/v1|op=" + op + "|amount_cents=" + cents + "|pii=" + (pii?1:0);
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-64"></a>

### [64] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:182–182 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: '+s. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:182`

```
'<div class="rc-head">判定收据 <span>v1:'+seal.slice(0,12)+'</span></div>'+
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-65"></a>

### [65] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:183–183 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: '+e. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:183`

```
'<div class="rc-meta">'+esc(op)+' '+yuan+'元'+(pii?' · PII':'')+' → <b class="t-'+CLS(code)+'">'+tag+'</b></div>'+
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-66"></a>

### [66] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:210–210 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: "+s. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:210`

```
tr.innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"</td><td class='seal'>v1:"+seal.slice(0,12)+"</td><td class='prev'>"+(prev==="GENESIS"?"GENESIS":prev.slice(0,12))+"</td>";
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-67"></a>

### [67] Potential XSS vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | XSS |
| CWE | CWE-79 |
| 影响行 | web/index.html:210–210 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"</td><td class='seal'>v1:"+seal.slice(0,12)+"</td><td class='prev'>"+(prev==="GENESIS"?"GENESIS":prev.slice(0,12))+. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:210`

```
tr.innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"</td><td class='seal'>v1:"+seal.slice(0,12)+"</td><td class='prev'>"+(prev==="GENESIS"?"GENESIS":prev.slice(0,12))+"</td>";
```

#### 修复建议

Sanitize and encode output. Use textContent instead of innerHTML.

<a id="finding-68"></a>

### [68] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:236–236 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: " + e. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:236`

```
el.textContent = "✓ 本次运行已被验证（" + ev.gates.map(g => g.name).join(" · ") + " 全绿 · " + String(ev.commit).slice(0,7) + "）";
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-69"></a>

### [69] Potential path traversal vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/cli/src/main.rs:213–213 |
| 来源 | RULE_AI |

#### 概述

User input is used in file path operations without proper validation. Path traversal allows attackers to access files outside the intended directory.

**漏洞代码** — `crates/cli/src/main.rs:213`

```
let parity_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../lean/parity_table.csv");
```

#### 修复建议

Validate and normalize file paths. Use an allowlist of permitted paths. Reject paths containing '../' or absolute paths.

<a id="finding-70"></a>

### [70] Potential path traversal vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/cli/tests/golden_decisions.rs:35–35 |
| 来源 | RULE_AI |

#### 概述

User input is used in file path operations without proper validation. Path traversal allows attackers to access files outside the intended directory.

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:35`

```
PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/golden_decisions.csv")
```

#### 修复建议

Validate and normalize file paths. Use an allowlist of permitted paths. Reject paths containing '../' or absolute paths.

<a id="finding-71"></a>

### [71] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | crates/core/src/cmdguard.rs:34–34 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: ' || c. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `crates/core/src/cmdguard.rs:34`

```
cmd.split(|c| c == ';' || c == '&' || c == '|' || c == '\n')
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-72"></a>

### [72] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | crates/core/src/cmdguard.rs:81–81 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: ' || c. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `crates/core/src/cmdguard.rs:81`

```
c == '-' || c == 'c' || c == 'l' || c == 'i' || c == ' '
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-73"></a>

### [73] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | crates/core/src/lib.rs:147–147 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: ' || c. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `crates/core/src/lib.rs:147`

```
} else if (c == '.' || c == ',')
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-74"></a>

### [74] Potential path traversal vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/core/tests/rule_parity.rs:21–21 |
| 来源 | RULE_AI |

#### 概述

User input is used in file path operations without proper validation. Path traversal allows attackers to access files outside the intended directory.

**漏洞代码** — `crates/core/tests/rule_parity.rs:21`

```
let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lean/parity_table.csv");
```

#### 修复建议

Validate and normalize file paths. Use an allowlist of permitted paths. Reject paths containing '../' or absolute paths.
