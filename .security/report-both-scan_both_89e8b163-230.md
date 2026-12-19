# 安全扫描报告: scan_both_89e8b163-230

## 扫描范围

- 扫描模式: 双模式扫描
- 扫描ID: scan_both_89e8b163-230
- 状态: completed
- 耗时: 2min 35s
- 发现问题数: 76

### 扫描摘要

| 字段 | 值 |
| --- | --- |
| 扫描结果 | completed |
| 可报告问题数 | 76 |
| 严重级分布 | critical: 11, high: 1, medium: 17, low: 34, info: 13 |
| 扫描模式 | 双模式扫描 |
| 扫描耗时 | 2min 35s |

## 扫描结果

| # | 问题 | 严重级 | 置信度 | CWE | 文件 |
| --- | --- | --- | --- | --- | --- |
| 1 | 证据包可被任意篡改：无哈希/签名，required_all_pass 为硬编码断言 | medium | medium | CWE-345, CWE-353, CWE-1173 | evidence.json:1 |
| 2 | 证据时间戳位于未来且结论字段为常量，证据可信度不可验证 | low | high | CWE-1284, CWE-1173 | evidence.json:3 |
| 3 | 证据未覆盖形式化验证门禁（kani/lean-build），内存安全命题无证据 | low | high | CWE-693, CWE-1059 | evidence.json:5 |
| 4 | 形式化验证门禁（kani/lean-build）标为非必需且 slow，可被常态跳过 | medium | medium | CWE-693, CWE-16 | gates.toml:28 |
| 5 | 门禁 cmd 字段为任意 shell 字符串，配置可写即等价代码执行 | low | low | CWE-78, CWE-829 | gates.toml:5 |
| 6 | 门禁使用全局可写 /tmp 作为构建目录，存在符号链接/竞态攻击面 | low | medium | CWE-377, CWE-367 | gates.toml:31 |
| 7 | 审计链/封签使用非密码学哈希 FNV-1a，却对外宣称 SHA-256 | high | medium | CWE-327, CWE-328, CWE-345 | README.md:9 |
| 8 | 证据层封签为 FNV-1a 占位，不满足存证完整性要求 | medium | high | CWE-327, CWE-328 | HANDOFF.md:23 |
| 9 | 自实现（零依赖）SHA-256，存在实现级密码学缺陷风险 | medium | low | CWE-1240, CWE-327 | README.md:25 |
| 10 | Web 控制台以无鉴权、明文 HTTP 方式在 0.0.0.0 上暴露 | medium | medium | CWE-306, CWE-319, CWE-1327 | README.md:36 |
| 11 | MCP 判定接口无认证/无调用方校验，任意本地进程可调用 gate_decide | low | medium | CWE-306, CWE-862 | README.md:41 |
| 12 | 依赖仅使用 path 且无语义化版本约束，构建依赖离线/无校验 | low | low | CWE-1104, CWE-1357 | Cargo.toml:11 |
| 13 | MCP/Agent 配置与规则被排除出版本控制，安全关键工具链不可审计 | low | medium | CWE-1053, CWE-693 | .gitignore:5 |
| 14 | 忽略 *.mp4/*.mov 可夹带二进制绕过评审，且未忽略密钥/凭证文件 | low | medium | CWE-1053, CWE-1188 | .gitignore:13 |
| 15 | 交接文档明文包含个人真实姓名与交付渠道信息 | low | high | CWE-359, CWE-200 | HANDOFF.md:11 |
| 16 | 入门文档确认存证层仍为 FNV-1a 占位实现 | info | high | CWE-327 | START_HERE.md:11 |
| 17 | 通过 PATH 解析执行外部命令（不安全的搜索路径） | low | medium | CWE-426 | scripts/evidence.sh:20 |
| 18 | 硬编码开发者绝对路径导致信息泄露 | info | high | CWE-200, CWE-540 | scripts/e2e_parity.js:5 |
| 19 | 防篡改封签使用非密码学哈希 FNV-1a，可被碰撞伪造 | medium | high | CWE-328, CWE-327 | docs/ARCHITECTURE.md:38 |
| 20 | 自行手写 SHA-256 实现以替代审计过的密码学库 | low | medium | CWE-327, CWE-1240 | docs/HACKATHON_PLAN.md:34 |
| 21 | 用 python3 -m http.server 直接对外提供 Web 控制台，无鉴权且明文暴露审计数据 | medium | medium | CWE-306, CWE-319, CWE-200, CWE-1188 | docs/交付文档.md:95 |
| 22 | 对外宣称「数学上不可能放过违规」的过度安全断言，可能诱导取消人工复核 | low | medium | CWE-1059 | docs/交付文档.md:24 |
| 23 | 计划一键安装第三方 hooks（借鉴 avakill setup / laya-guard install），引入供应链信任风险 | low | low | CWE-1357, CWE-829 | docs/COMPETITIVE.md:27 |
| 24 | 可信基中工具链仅部分锁版本，Kani/CBMC/rustc 未固定摘要 | low | medium | CWE-1357, CWE-1104 | docs/THREAT_MODEL.md:16 |
| 25 | 仓库文档中记录真实姓名与网盘公开链接的分发方式 | low | high | CWE-359, CWE-200 | docs/HACKATHON_PLAN.md:11 |
| 26 | 决策纪要泄露本机开发路径与内部项目名 | info | high | CWE-200, CWE-538 | docs/DISCUSSION_LOG.md:16 |
| 27 | 浏览器端封签复核未定义脚本完整性校验（SRI/CSP） | low | low | CWE-353, CWE-829 | docs/ARCHITECTURE.md:20 |
| 28 | 合规闸门完全在客户端执行，可被轻易绕过 | medium | medium | CWE-602, CWE-693 | web/index.html:188 |
| 29 | 金额未做非负/范围校验，负数额可能绕过退款上限判定 | medium | low | CWE-20, CWE-1284 | web/index.html:164 |
| 30 | 未知/异常判定码被默认为放行（fail-open），与声明的 fail-closed 原则矛盾 | medium | high | CWE-636 | web/index.html:160 |
| 31 | 审计封签未包含前序封签，所谓“链式封签”不可防篡改 | medium | high | CWE-345, CWE-354 | web/index.html:171 |
| 32 | 使用 innerHTML 拼接 op/yuan 渲染收据与日志，存在 DOM XSS 汇聚点 | low | low | CWE-79 | web/index.html:176 |
| 33 | WASM 判定引擎加载无完整性校验（无 SRI/哈希比对） | low | medium | CWE-345, CWE-353 | web/index.html:144 |
| 34 | OP[op] 直接原型链查找，未知操作码被静默转换为 0（等同于 refund） | low | low | CWE-1321, CWE-20 | web/index.html:165 |
| 35 | WASM 调用与 BigInt 转换缺少异常处理，判定可被静默中断 | low | medium | CWE-703 | web/index.html:162 |
| 36 | 缺少内容安全策略（CSP）等浏览器侧安全头 | info | high | CWE-693, CWE-1021 | web/index.html:4 |
| 37 | 审计日志仅存于浏览器内存/DOM，可任意篡改且刷新即丢失 | low | high | CWE-778 | web/index.html:182 |
| 38 | 内部编排层 crate 未设置 publish = false，存在误发布与包名抢注风险 | low | medium | CWE-16 | crates/cli/Cargo.toml:1 |
| 39 | JSON 解析器无深度限制导致栈溢出拒绝服务 | medium | high | CWE-674, CWE-400 | crates/cli/src/mcp.rs:108 |
| 40 | JSON 字符串解码按字节强转 char 破坏 UTF-8 语义 | low | high | CWE-172, CWE-704 | crates/cli/src/mcp.rs:90 |
| 41 | MCP 服务对单行输入无大小限制导致内存耗尽 | medium | medium | CWE-400 | crates/cli/src/mcp.rs:237 |
| 42 | MCP 闸门接受负数/异常 amount_cents 可能导致金额阈值绕过 | medium | medium | CWE-20, CWE-1284 | crates/cli/src/mcp.rs:204 |
| 43 | decide/receipt 未校验负金额，可能绕过金额上限闸门 | medium | medium | CWE-20, CWE-1284 | crates/cli/src/main.rs:80 |
| 44 | seal/verify/check/audit 对任意路径文件读取并输出封签 | low | medium | CWE-22, CWE-200 | crates/cli/src/main.rs:282 |
| 45 | 响应 JSON 转义不完整，控制字符可产生非法 JSON | low | medium | CWE-838 | crates/cli/src/mcp.rs:174 |
| 46 | 简易 CSV 解析不支持引号转义，可能误判列数规避体检 | info | medium | CWE-20 | crates/cli/src/main.rs:405 |
| 47 | 使用 ../ 相对路径拼接读取基准文件 | info | low | CWE-22 | crates/cli/tests/golden_decisions.rs:23 |
| 48 | 依赖项未锁定版本，存在供应链与构建不可复现风险 | low | medium | CWE-1357, CWE-829, CWE-1104 | crates/web-wasm/Cargo.toml:10 |
| 49 | 仅声明 cdylib，未保留 rlib 导致无法进行单元测试与覆盖率审计 | info | low | CWE-693 | crates/web-wasm/Cargo.toml:7 |
| 50 | 缺少 release profile 加固与 lint 配置 | info | low | CWE-1188, CWE-693 | crates/web-wasm/Cargo.toml:1 |
| 51 | 依赖清单为空：无可用的密码学实现，占位弱哈希将成为唯一实现 | medium | high | CWE-1188, CWE-1104 | crates/evidence/Cargo.toml:8 |
| 52 | crate 元数据公开暴露内部安全实现为占位弱算法 | low | high | CWE-200, CWE-1059 | crates/evidence/Cargo.toml:6 |
| 53 | 内部存证 crate 未禁用发布，存在依赖混淆/仿冒风险 | info | low | CWE-1104, CWE-1357 | crates/evidence/Cargo.toml:1 |
| 54 | 审计链使用无密钥 SHA-256 封签，可被整体重算伪造 | medium | medium | CWE-345, CWE-353 | crates/evidence/src/chain.rs:48 |
| 55 | 封签复核使用非常量时间字符串比较 | low | low | CWE-208 | crates/evidence/src/lib.rs:131 |
| 56 | verify_tagged 算法校验使用非常量时间比较 | low | low | CWE-208 | crates/evidence/src/lib.rs:179 |
| 57 | SHA-256 实现全量复制输入导致内存放大 | low | medium | CWE-400 | crates/evidence/src/lib.rs:49 |
| 58 | 封签规范串未做分隔符转义（规范化歧义隐患） | info | low | CWE-117 | crates/evidence/src/chain.rs:49 |
| 59 | 关键包元数据完全依赖工作区继承，构建与版本不可独立核验 | low | low | CWE-1104, CWE-1357 | crates/core/Cargo.toml:3 |
| 60 | 缺少 unsafe 代码与 clippy 安全 lint 的强制约束 | info | medium | CWE-1127, CWE-1188 | crates/core/Cargo.toml:10 |
| 61 | 未声明依赖审计与锁定策略（供应链完整性） | info | low | CWE-1357, CWE-1104 | crates/core/Cargo.toml:8 |
| 62 | 数字核对对超长输入无长度上限，存在资源耗尽风险 | low | low | CWE-400 | crates/core/src/lib.rs:162 |
| 63 | 包名包含非 ASCII Unicode 字符，存在名称欺骗/规范化不一致风险 | info | low | CWE-1007, CWE-172 | lean/lake-manifest.json:4 |
| 64 | Hardcoded credential detected | low | high | CWE-798 | README.md:38 |
| 65 | Potential SQL injection vulnerability | critical | high | CWE-89 | scripts/evidence.sh:5 |
| 66 | Potential SQL injection vulnerability | critical | high | CWE-89 | scripts/e2e_parity.js:44 |
| 67 | Hardcoded credential detected | low | high | CWE-798 | docs/交付文档.md:95 |
| 68 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:171 |
| 69 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:177 |
| 70 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:178 |
| 71 | Potential SQL injection vulnerability | critical | high | CWE-89 | web/index.html:185 |
| 72 | Potential XSS vulnerability | critical | high | CWE-79 | web/index.html:185 |
| 73 | Potential path traversal vulnerability | critical | high | CWE-22 | crates/cli/tests/golden_decisions.rs:20 |
| 74 | Potential SQL injection vulnerability | critical | high | CWE-89 | crates/core/src/cmdguard.rs:29 |
| 75 | Potential SQL injection vulnerability | critical | high | CWE-89 | crates/core/src/lib.rs:133 |
| 76 | Potential path traversal vulnerability | critical | high | CWE-22 | crates/core/tests/rule_parity.rs:20 |

### 置信度说明

| 级别 | 含义 |
| --- | --- |
| high | 直接证据支持该问题，无重大未解决障碍。
| medium | 证据支持一个合理问题，但运行时或可达性证据仍有缺失。
| low | 证据不完整，仅保留用于后续跟进。

<a id="finding-1"></a>

### [1] 证据包可被任意篡改：无哈希/签名，required_all_pass 为硬编码断言

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-345, CWE-353, CWE-1173 |
| 影响行 | evidence.json:1–11 |
| 来源 | AI_FULL |

#### 概述

项目核心卖点是「每条结论可被第三方重算」，但交付证据 evidence.json 是一个未经签名、未包含自校验哈希的纯文本 JSON，任何人可直接编辑 status 为 pass 并写上 required_all_pass: true，即可伪造「全绿」交付。所谓「可复核」在该文件上不成立，审计链信任根缺失。

**漏洞代码** — `evidence.json:1`

```
"required_all_pass": true,
"generated_at": "2026-12-19T08:28:29Z",
```

#### 修复建议

为证据包生成规范化 JSON 后计算 SHA-256 摘要并用私钥签名（或至少 HMAC），校验方在验证前先重算摘要；同时把完整 40 位 commit 与门禁输出日志摘要一并纳入签名范围。

**建议修复代码**:

```
{
  "commit": "<full-40-hex>",
  "gates_digest": "sha256:...",
  "signature": "ed25519:<base64>"
}
```

<a id="finding-2"></a>

### [2] 证据时间戳位于未来且结论字段为常量，证据可信度不可验证

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-1284, CWE-1173 |
| 影响行 | evidence.json:3–4 |
| 来源 | AI_FULL |

#### 概述

generated_at 为未来的 2026-12-19，说明该文件可能是预先构造/手工编写的模板，而非真实门禁执行产物；required_all_pass 是写死的布尔值而非由门禁结果聚合计算得出，任何人都可以产出「全绿」证据而无需真正跑过测试。

**漏洞代码** — `evidence.json:3`

```
"generated_at": "2026-12-19T08:28:29Z",
"required_all_pass": true,
```

#### 修复建议

由门禁执行器在运行时生成并写入 UTC 时间戳（禁止手写），required_all_pass 由各 gate 的 status 与 required 字段在代码中聚合计算，禁止出现在模板中。

**建议修复代码**:

```
let required_all_pass = gates.iter().filter(|g| g.required).all(|g| g.status == Status::Pass);
```

<a id="finding-3"></a>

### [3] 证据未覆盖形式化验证门禁（kani/lean-build），内存安全命题无证据

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-693, CWE-1059 |
| 影响行 | evidence.json:5–10 |
| 来源 | AI_FULL |

#### 概述

gates.toml 中 kani（有界模型检查，验证「任意输入不 panic、退款必拦」）与 lean-build 在 evidence.json 中完全缺失。由于这两个门禁被标为 required=false 且 slow=true，可以在不运行任何形式化验证的情况下宣称「全绿交付」，使 README 宣传的「三层验证网（缺一有洞）」在实际证据上缺一层。

**漏洞代码** — `evidence.json:5`

```
{"name": "tests", "status": "pass"},
{"name": "lean-parity", "status": "pass"},
{"name": "three-way-e2e", "status": "pass"}
```

#### 修复建议

证据包必须列出 gates.toml 中的全部门禁，未执行的标记为 skipped 并写明原因，同时在报告中区分「必需门禁」与「附带门禁」的证据强度。

**建议修复代码**:

```
{"name":"kani","status":"skipped","reason":"slow gate, run in nightly CI","required":false}
```

<a id="finding-4"></a>

### [4] 形式化验证门禁（kani/lean-build）标为非必需且 slow，可被常态跳过

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-693, CWE-16 |
| 影响行 | gates.toml:28–40 |
| 来源 | AI_FULL |

#### 概述

本项目安全可信的核心论据是 Kani 有界模型检查与 Lean 规格对账，但二者均被配置为 required = false + slow = true，意味着「可交付」判定完全不需要它们通过。攻击者（或被投毒的提交）只要让 4 个快速测试门禁变绿，就能发布违反「退款必拦」不变式的构建。

**漏洞代码** — `gates.toml:28`

```
cmd  = "cd crates/core && CARGO_TARGET_DIR=/tmp/factseal-kani cargo kani",
required = false,
slow = true
```

#### 修复建议

将安全关键门禁（kani、lean-build、rule_parity）在发布流水线中设为 required=true（可只在 release/nightly 运行以控制耗时）；对 gates.toml 启用 CODEOWNERS 评审或签名保护。

**建议修复代码**:

```
[[gate]]
name = "kani"
required = true       # 发布流水线必须执行
slow = true
profile = "release"
```

<a id="finding-5"></a>

### [5] 门禁 cmd 字段为任意 shell 字符串，配置可写即等价代码执行

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_COMMAND_INJECTION |
| CWE | CWE-78, CWE-829 |
| 影响行 | gates.toml:5–33 |
| 来源 | AI_FULL |

#### 概述

gates.toml 中每个 gate 的 cmd 都是完整 shell 命令行（含 && 、环境变量赋值、cd 等），由门禁执行器按原样执行。任何能提交 gates.toml 修改的贡献者（或投毒的依赖/PR）都可以加入 `curl ... | sh`、反弹 shell 等命令，在 CI 与开发者机器上以构建身份执行。

**漏洞代码** — `gates.toml:5`

```
cmd  = "cargo nextest run --offline"
cmd  = "cd crates/core && CARGO_TARGET_DIR=/tmp/factseal-kani cargo kani"
cmd  = "node scripts/e2e_parity.js"
```

#### 修复建议

将 cmd 改为程序 + 参数数组（不经 shell），并对可执行程序名做白名单校验；对 gates.toml 的修改强制代码评审。

**建议修复代码**:

```
[[gate]]
name = "tests"
program = "cargo"
args = ["nextest", "run", "--offline"]
```

<a id="finding-6"></a>

### [6] 门禁使用全局可写 /tmp 作为构建目录，存在符号链接/竞态攻击面

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-377, CWE-367 |
| 影响行 | gates.toml:31–31 |
| 来源 | AI_FULL |

#### 概述

kani 门禁使用 CARGO_TARGET_DIR=/tmp/factseal-kani。多用户或 CI 环境中共用固定 /tmp 路径可被其他本地用户预置符号链接或恶意产物（TOCTOU），导致构建产物被替换、验证结果被污染，甚至覆盖任意文件。

**漏洞代码** — `gates.toml:31`

```
cmd  = "cd crates/core && CARGO_TARGET_DIR=/tmp/factseal-kani cargo kani"
```

#### 修复建议

使用唯一临时目录并在结束时清理。

**建议修复代码**:

```
cmd = "cd crates/core && CARGO_TARGET_DIR=$(mktemp -d) cargo kani"
```

<a id="finding-7"></a>

### [7] 审计链/封签使用非密码学哈希 FNV-1a，却对外宣称 SHA-256

| 字段 | 值 |
| --- | --- |
| 严重级 | high |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-327, CWE-328, CWE-345 |
| 影响行 | README.md:9–25 |
| 来源 | AI_FULL |

#### 概述

README 的架构图与目录说明声称「SHA-256 封签」「crates/evidence 零依赖 SHA-256 + 追加式审计链」，而 HANDOFF.md 与 START_HERE.md 明确写着证据层当前是 FNV-1a 占位。FNV-1a 是非密码学哈希，碰撞与预映像构造极其容易，攻击者可伪造任意封签/审计记录而不被发现，使「第三方可重算复核」的安全承诺完全失效，同时对外披露的安全属性与实际实现不一致（虚假安全声明）。

**漏洞代码** — `README.md:9`

```
Rust 核心：OperationRequest → decide_code → 三态 Decision → SHA-256 封签 → 审计链
- `crates/evidence` 零依赖 SHA-256 + 追加式审计链
```

#### 修复建议

立即以真实 SHA-256（成熟 crate 如 sha2，或经审计的纯 Rust 实现）替换 FNV-1a，并在替换前从所有对外材料中移除 SHA-256 表述；对封签/链条增加 HMAC 或签名以抵抗长度扩展与重放。

**建议修复代码**:

```
use sha2::{Sha256, Digest};
let mut h = Sha256::new();
h.update(prev_seal); h.update(data);
let seal = h.finalize();
```

<a id="finding-8"></a>

### [8] 证据层封签为 FNV-1a 占位，不满足存证完整性要求

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-327, CWE-328 |
| 影响行 | HANDOFF.md:23–42 |
| 来源 | AI_FULL |

#### 概述

交接文档确认 crates/evidence 目前使用 FNV-1a 作为封签算法。对于「原始字节落盘 + 哈希存证 + 第三方可重算」这一安全目标，FNV-1a 可被秒级构造碰撞：攻击者可替换样本数据或篡改审计记录并保持封签一致，审计链形同虚设。该占位实现一旦随交付版本流出，将直接摧毁项目的可信性叙事。

**漏洞代码** — `HANDOFF.md:23`

```
- `crates/evidence`：存证层（现为 **FNV-1a 占位**，待换 SHA-256）
- 骨架封签为 FNV-1a 占位，生产用 SHA-256。
```

#### 修复建议

按文档计划尽快切换 SHA-256，并在 verify 中同时校验链式前序封签，防止条目删除/重排。

**建议修复代码**:

```
seal = sha256(prev_seal_bytes || canonical_json(record))
```

<a id="finding-9"></a>

### [9] 自实现（零依赖）SHA-256，存在实现级密码学缺陷风险

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | low |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-1240, CWE-327 |
| 影响行 | README.md:25–25 |
| 来源 | AI_FULL |

#### 概述

README 强调「零外部依赖」「crates/evidence 零依赖 SHA-256」，而 Cargo.toml 中确实没有任何加密 crate 依赖，说明 SHA-256 是手写实现。手写密码学原语极易出现长度扩展处理错误、填充错误、常量错误或时序侧信道，且不会得到社区审计，风险远高于使用 sha2/ring 等成熟库。

**漏洞代码** — `README.md:25`

```
- `crates/evidence` 零依赖 SHA-256 + 追加式审计链
```

#### 修复建议

改用经过审计的 sha2 crate（纯 Rust、可编 WASM、无 C 依赖），并对自实现版本补充标准测试向量（NIST FIPS 180-4）与差分测试；如坚持自研，必须做常量时间实现与完备测试向量校验。

**建议修复代码**:

```
[dependencies]
sha2 = "0.10"   # 纯 Rust，可编译到 wasm32
```

<a id="finding-10"></a>

### [10] Web 控制台以无鉴权、明文 HTTP 方式在 0.0.0.0 上暴露

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-306, CWE-319, CWE-1327 |
| 影响行 | README.md:36–39 |
| 来源 | AI_FULL |

#### 概述

快速开始提示用 `python3 -m http.server 8765` 启动 Web 控制台。该命令默认监听 0.0.0.0（而非注释所称的仅 127.0.0.1），且 `http.server` 无任何认证、无 TLS、无访问控制。同一局域网内任何人都可访问策略/拦截/审计三屏界面，读取审计记录、查看策略，并可对 WASM 判定内核发起任意判定请求，造成信息泄露与结论篡改演示风险。

**漏洞代码** — `README.md:36`

```
cd web && python3 -m http.server 8765   # 浏览器开 127.0.0.1:8765
```

#### 修复建议

显式绑定回环地址：`python3 -m http.server 8765 --bind 127.0.0.1`；生产演示使用带认证的反向代理 + TLS。

**建议修复代码**:

```
cd web && python3 -m http.server 8765 --bind 127.0.0.1
```

<a id="finding-11"></a>

### [11] MCP 判定接口无认证/无调用方校验，任意本地进程可调用 gate_decide

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_AUTH_FLAW |
| CWE | CWE-306, CWE-862 |
| 影响行 | README.md:41–44 |
| 来源 | AI_FULL |

#### 概述

README 示例直接把 JSON-RPC 请求喂给 `factseal mcp` 的标准输入即可完成判定（如 refund 5000000）。MCP 作为「AI 执行前钩子」属于安全决策点，但接口无任何调用方身份校验、无签名、无速率限制。任何能拉起该进程的本地程序（含被注入的 Agent 工具）都可以反复试探策略边界、枚举阈值，或借用「合规放行」结果绕过人工复核。

**漏洞代码** — `README.md:41`

```
echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gate_decide","arguments":{"op_type":"refund","amount_cents":5000000}}}' | ./target/debug/factseal mcp
```

#### 修复建议

为 MCP 增加调用方令牌（每会话一次性 nonce + HMAC），记录调用方身份到审计链，并对连续探测做速率限制与告警。

**建议修复代码**:

```
params.auth = { token: <session-token>, nonce: <uuid>, sig: hmac_sha256(token, body) }
```

<a id="finding-12"></a>

### [12] 依赖仅使用 path 且无语义化版本约束，构建依赖离线/无校验

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1104, CWE-1357 |
| 影响行 | Cargo.toml:11–13 |
| 来源 | AI_FULL |

#### 概述

workspace.dependencies 仅以 path 形式引用内部 crate，未声明 version，也没有任何外部依赖或校验和策略；README 又强调全流程 `--offline`。这使依赖完整性完全依赖本地目录内容：替换 crates/core 或 crates/evidence 目录即可在不触发任何版本校验的情况下改变安全判定逻辑。同时 Cargo.toml 中并无 sha2 等加密依赖，与 README 的 SHA-256 表述矛盾（见对应发现）。

**漏洞代码** — `Cargo.toml:11`

```
[workspace.dependencies]
factseal-core = { path = "crates/core" }
factseal-evidence = { path = "crates/evidence" }
```

#### 修复建议

为内部依赖补上 version（配合 path），提交并校验 Cargo.lock，在 CI 中执行 `cargo audit` / `cargo deny` 与文件哈希校验。

**建议修复代码**:

```
factseal-core = { path = "crates/core", version = "0.1.0" }
```

<a id="finding-13"></a>

### [13] MCP/Agent 配置与规则被排除出版本控制，安全关键工具链不可审计

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1053, CWE-693 |
| 影响行 | .gitignore:5–12 |
| 来源 | AI_FULL |

#### 概述

`.codeartsdoer/mcp/`、`agent-team/`、`rule/`、`mem-exp-config.json`、`package.json` 等目录被忽略。对一个把「MCP 执行前钩子」作为安全决策点的项目而言，MCP server 定义、工具描述与 Agent 规则正是最需要评审的攻击面（恶意 MCP server / 提示注入 / 工具描述投毒）。将其排除在 git 之外，意味着这些文件可以任意修改而不留痕迹、不触发评审。

**漏洞代码** — `.gitignore:5`

```
.codeartsdoer/mcp/
.codeartsdoer/rule/
.codeartsdoer/mem-exp-config.json
```

#### 修复建议

将 MCP server 定义、工具清单与安全规则纳入仓库（脱敏后）并要求评审；仅忽略真正的临时运行态（缓存、日志、token）。

**建议修复代码**:

```
.codeartsdoer/temp/
.codeartsdoer/*.log
# mcp/ 与 rule/ 纳入版本控制
```

<a id="finding-14"></a>

### [14] 忽略 *.mp4/*.mov 可夹带二进制绕过评审，且未忽略密钥/凭证文件

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1053, CWE-1188 |
| 影响行 | .gitignore:13–15 |
| 来源 | AI_FULL |

#### 概述

项目忽略全部 *.mov/*.mp4 并把大文件改用微信/Release 分发。二进制不可 diff，配合「不评好坏」的叙事，可被用来夹带隐藏载荷或伪造的录屏证据绕过代码评审。另一方面，.gitignore 缺少 `.env`、`*.pem`、`*.key`、`secrets*` 等条目，而项目宣称有签名密钥/封签私钥的场景，容易造成凭证误提交。

**漏洞代码** — `.gitignore:13`

```
# 录屏等大二进制不进 git（用 Release 附件/微信分发）
*.mov
*.mp4
```

#### 修复建议

对交付二进制登记 SHA-256 并附在 evidence.json 中校验；补充 `.env*`、`*.pem`、`*.key`、`*.p12`、`secrets/` 等忽略项，并启用 secret scanning。

**建议修复代码**:

```
.env*
*.pem
*.key
*.p12
secrets/
# 二进制交付物需在 evidence.json 中登记 sha256
```

<a id="finding-15"></a>

### [15] 交接文档明文包含个人真实姓名与交付渠道信息

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-359, CWE-200 |
| 影响行 | HANDOFF.md:11–11 |
| 来源 | AI_FULL |

#### 概述

HANDOFF.md 与 START_HERE.md 中直接写明参赛者真实姓名（乔鹏军）、赛事联络员姓名（叶嘉祺）以及「微信发送」的交付方式，并包含内部 Agent 工作区结构（.codeartsdoer/*）与项目未完成状态。仓库一旦公开（黑客松项目通常公开），将造成个人信息泄露与社工/钓鱼素材暴露。

**漏洞代码** — `HANDOFF.md:11`

```
例如 `AI+安全可信-乔鹏军-数验.docx`；微信发赛事联络员 **叶嘉祺**。
```

#### 修复建议

公开仓库时移除真实姓名与联系方式，替换为占位符；私有交付材料单独存放并做脱敏。

**建议修复代码**:

```
例如 `（命题）-（选手）-（项目名）.docx`；通过赛事官方渠道提交。
```

<a id="finding-16"></a>

### [16] 入门文档确认存证层仍为 FNV-1a 占位实现

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-327 |
| 影响行 | START_HERE.md:11–15 |
| 来源 | AI_FULL |

#### 概述

START_HERE.md 明确标注 `crates/evidence`（存证，现 FNV-1a 占位）并把切换到 SHA-256 列为待办第 1 项。这说明当前可运行版本不具备密码学级别的封签能力，任何基于该版本生成的「可复核证据」都不具备抗伪造性，与 README 的安全叙事直接冲突（详见 README 相关发现）。

**漏洞代码** — `START_HERE.md:11`

```
- 结构：`crates/core`（纯判定，无 IO）/ `crates/evidence`（存证，现 FNV-1a 占位）/ `crates/cli`（check / seal / verify）。
1. `evidence::seal`：FNV-1a → **SHA-256**（接入 `sha2` crate）。
```

#### 修复建议

在公开演示/交付前完成 SHA-256 切换，并在 README 中同步更新能力描述；未完成前不要宣称「可复核封签」。

**建议修复代码**:

```
[dependencies]
sha2 = "0.10"
```

<a id="finding-17"></a>

### [17] 通过 PATH 解析执行外部命令（不安全的搜索路径）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-426 |
| 影响行 | scripts/evidence.sh:20–23 |
| 来源 | AI_FULL |

#### 概述

脚本直接以命令名（git、date、cargo、node）调用外部程序，依赖 PATH 环境变量解析。若在 PATH 中放置同名恶意可执行文件（例如在不可信目录或通过环境变量注入），脚本将执行攻击者控制的程序，导致命令执行。

**漏洞代码** — `scripts/evidence.sh:20`

```
run tests      cargo nextest run --offline
run three-way-e2e node scripts/e2e_parity.js
```

#### 修复建议

对外部工具使用绝对路径或在脚本开头将 PATH 限定为可信目录。

**建议修复代码**:

```
export PATH="/usr/local/bin:/usr/bin:/bin"
command -v cargo >/dev/null || exit 3
```

<a id="finding-18"></a>

### [18] 硬编码开发者绝对路径导致信息泄露

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-200, CWE-540 |
| 影响行 | scripts/e2e_parity.js:5–6 |
| 来源 | AI_FULL |

#### 概述

脚本硬编码了 '/Users/qiaopengjun/Code/Rust/factseal' 绝对路径，泄露了开发者用户名、项目目录结构与操作系统类型。若该脚本随仓库分发，会将内部环境信息暴露给所有可读代码的人，也导致脚本在其他机器上不可移植。

**漏洞代码** — `scripts/e2e_parity.js:5`

```
const ROOT = "/Users/qiaopengjun/Code/Rust/factseal";
const CLI = ROOT + "/target/debug/factseal";
```

#### 修复建议

改为基于脚本所在目录或环境变量解析路径，避免提交个人绝对路径。

**建议修复代码**:

```
const path = require("path");
const ROOT = process.env.FACTSEAL_ROOT || path.resolve(__dirname, "..");
const CLI = path.join(ROOT, "target", "debug", "factseal");
```

<a id="finding-19"></a>

### [19] 防篡改封签使用非密码学哈希 FNV-1a，可被碰撞伪造

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-328, CWE-327 |
| 影响行 | docs/ARCHITECTURE.md:38–39 |
| 来源 | AI_FULL |

#### 概述

架构文档声明存证层当前用 FNV-1a 占位。FNV-1a 是非密码学校验和，任何人都可构造出相同封签的伪造内容，使「改一个数字封签就变」「可审计、防篡改」的核心承诺失效：攻击者可在被审计记录中篡改金额/收益率后重新计算 FNV-1a 封签，审计链与收据将无法暴露篡改。同时该文件写明不做账号体系，任何本地/局域网使用者都能直接改写审计文件并重算封签。

#### 修复建议

立即将封签算法切换为 SHA-256（并对审计链使用 HMAC-SHA256 或对链头做带密钥签名），在文档与 UI 中标注当前构建的算法版本，禁止在演示/交付中使用 FNV-1a 作为可信凭据。

**建议修复代码**:

```
let seal = hmac_sha256(chain_key, canonical_op_bytes); // 替代 fnv1a(canonical_op_bytes)
```

<a id="finding-20"></a>

### [20] 自行手写 SHA-256 实现以替代审计过的密码学库

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-327, CWE-1240 |
| 影响行 | docs/HACKATHON_PLAN.md:34–36 |
| 来源 | AI_FULL |

#### 概述

为避免 cargo 拉取 crates.io 超时，方案选择「纯 Rust、零依赖」自研 SHA-256。密码学原语的自行实现极易出现填充长度错误、字节序错误、消息长度 >2^32 bit 时截断、非恒定时间比较等问题，一旦出错则整条证据链的完整性校验静默失效（校验通过但哈希并不安全），而使用方无法察觉。

#### 修复建议

优先引入 sha2（可 vendor 离线，不依赖网络）；若坚持零依赖，需加 NIST 官方向量集、长消息（>2^32 bit 边界模拟）、随机差分对比 sha2 crate 的测试，并使用恒定时间比较。

**建议修复代码**:

```
assert_eq!(hex(seal(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
// 增加差分测试：随机 1MB 输入与 sha2::Sha256 结果逐一比对
```

<a id="finding-21"></a>

### [21] 用 python3 -m http.server 直接对外提供 Web 控制台，无鉴权且明文暴露审计数据

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-306, CWE-319, CWE-200, CWE-1188 |
| 影响行 | docs/交付文档.md:95–95 |
| 来源 | AI_FULL |

#### 概述

文档指导用户在 web 目录执行 `python3 -m http.server 8765` 打开控制台。该内置服务器默认监听 0.0.0.0（局域网可访问）、无身份认证、无 TLS、且会暴露所在目录的全部文件（含源码、gates.toml 策略、审计封签数据、可能的 .git/备份文件）。同一局域网内的攻击者可直接读取策略规则与全部拦截/放行记录（敏感操作流水），并据此调整绕过或发起社工；文档同时称「不做账号体系」，进一步确认无访问控制。

#### 修复建议

改为绑定回环地址并限定目录，或使用带鉴权与 TLS 的静态服务器；交付时明确告知不得用于生产或不可信网络。

**建议修复代码**:

```
python3 -m http.server 8765 --bind 127.0.0.1 --directory ./public
```

<a id="finding-22"></a>

### [22] 对外宣称「数学上不可能放过违规」的过度安全断言，可能诱导取消人工复核

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-1059 |
| 影响行 | docs/交付文档.md:24–28 |
| 来源 | AI_FULL |

#### 概述

交付文档第 24 行给出「闸门的合规是『数学上不可能放过违规』」这一绝对化安全断言，但同文第 28 行与 THREAT_MODEL.md 明确：形式化只保证「规则定好后实现忠实」，不证明规则本身符合法律，且假定钩子被正确挂载。使用者若据此前置信任而撤掉人工复核流程，在实际策略缺漏（如仅覆盖退款场景、未覆盖 PII 导出变体）时会产生合规事故。属安全能力表述与实际保证范围不一致造成的业务风险。

#### 修复建议

统一表述为「在策略正确、钩子被真实调用的前提下，实现忠实且执行无漏」；在宣传页与产品 UI 中同屏展示 Assumed / Not covered 三栏。

**建议修复代码**:

```
宣称改为："若策略正确且钩子被强制调用，则实现忠实于独立规格、执行无漏；规则合法性不在保证范围内。"
```

<a id="finding-23"></a>

### [23] 计划一键安装第三方 hooks（借鉴 avakill setup / laya-guard install），引入供应链信任风险

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_OTHER |
| CWE | CWE-1357, CWE-829 |
| 影响行 | docs/COMPETITIVE.md:27–29 |
| 来源 | AI_FULL |

#### 概述

路线图规划「一键集成（Claude Code / Cursor / 码道 hooks 安装）」。此类功能通常从网络下载安装脚本并写入本机 AI 工具的配置（hooks/pre-exec 脚本），一旦上游脚本被投毒或分发渠道被劫持，即可在开发者机器上实现任意代码执行与持久化，并可能篡改闸门自身配置使拦截失效（把 BLOCK 改成 ALLOW）。

#### 修复建议

安装脚本内置固定哈希/签名校验，安装前展示将写入的 hook 内容并要求确认，hook 配置使用绝对路径与只读权限。

**建议修复代码**:

```
let expected = "sha256-..."; assert_eq!(sha256(&script_bytes), expected);
```

<a id="finding-24"></a>

### [24] 可信基中工具链仅部分锁版本，Kani/CBMC/rustc 未固定摘要

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1357, CWE-1104 |
| 影响行 | docs/THREAT_MODEL.md:16–16 |
| 来源 | AI_FULL |

#### 概述

威胁模型把工具链列为信任根之一，但只提到锁 `lean-toolchain`，对 rustc/cargo/Kani/CBMC 仅写「版本」。若版本未以哈希固定（如 rust-toolchain.toml + lockfile、Kani 二进制校验），攻击者或环境漂移可替换编译器/验证器，使「VERIFICATION: SUCCESSFUL」与对账结果失去意义（验证链被污染），第三方按文档复核也可能得到不同结论。

#### 修复建议

提交 rust-toolchain.toml（含 channel+components+profile）、Cargo.lock、kani 版本锁定与校验和，并在文档中记录各工具版本与哈希。

**建议修复代码**:

```
# rust-toolchain.toml
[toolchain]
channel = "1.83.0"
components = ["rustfmt", "clippy"]
```

<a id="finding-25"></a>

### [25] 仓库文档中记录真实姓名与网盘公开链接的分发方式

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-359, CWE-200 |
| 影响行 | docs/HACKATHON_PLAN.md:11–11 |
| 来源 | AI_FULL |

#### 概述

作战方案写明「微信发赛事联络员叶嘉祺（录屏可先传网盘发链接）」，交付文档亦含参赛者真实姓名。若仓库公开/开源，将暴露第三方与个人信息，且「网盘公开链接」的分发方式存在链接扩散、录屏中含本机路径/token/账号等敏感画面的二次泄露风险。

#### 修复建议

文档中以角色替代真实姓名，录屏上传前逐帧审查并裁剪含用户名、绝对路径、token 的画面，共享链接设置有效期与访问码。

**建议修复代码**:

```
录屏发布前执行：ffprobe 抽帧 + 人工审查，`HOME` 路径统一替换为 `~`
```

<a id="finding-26"></a>

### [26] 决策纪要泄露本机开发路径与内部项目名

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-200, CWE-538 |
| 影响行 | docs/DISCUSSION_LOG.md:16–16 |
| 来源 | AI_FULL |

#### 概述

讨论记录列出 `~/code/Rust/assay`、`~/code/Rust/moonpub` 等本机路径与内部项目名，并提到录屏文件 `hackathon-recording.mov` 等。公开发布后可用于推断开发者环境结构、账户名与内部资产命名，为社工与针对性攻击提供素材。

#### 修复建议

提交前统一用 `<workspace>/assay` 之类占位替换绝对路径与内部代号。

**建议修复代码**:

```
- 候选：`~/code/Rust/assay` vs `~/code/Rust/moonpub`
+ 候选：既有项目 A（数据分析测评） vs 既有项目 B（发布工作台）
```

<a id="finding-27"></a>

### [27] 浏览器端封签复核未定义脚本完整性校验（SRI/CSP）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-353, CWE-829 |
| 影响行 | docs/ARCHITECTURE.md:20–20 |
| 来源 | AI_FULL |

#### 概述

架构规划 `crates/web` 静态 WASM 视图在浏览器里当场重算封签。若该页面静态托管（如用 python http.server 直接暴露），未启用子资源完整性校验、CSP 与 HTTPS 时，任何能改写页面/注入脚本的攻击者都可以在用户浏览器中伪造「重算通过」的结果，使复核结论与收据失去可信性；同时 WASM 失败时若无 fail-closed 处理会静默放行。

#### 修复建议

静态页启用 CSP + 子资源 integrity 属性，通过 HTTPS 分发，并在页面显著位置显示所校验封签算法版本。

**建议修复代码**:

```
<script type="module" src="/pkg/factseal.js" integrity="sha384-..." crossorigin="anonymous"></script>
<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'wasm-unsafe-eval'">
```

<a id="finding-28"></a>

### [28] 合规闸门完全在客户端执行，可被轻易绕过

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-602, CWE-693 |
| 影响行 | web/index.html:188–193 |
| 来源 | AI_FULL |

#### 概述

整个“AI 动手前先过闸门”的强制逻辑（gate_decide_code 判定 + 拦截提示）都在浏览器 JS/WASM 中完成，没有任何服务端或工具执行侧的强制校验。任何用户只需打开 DevTools 修改代码、直接调用 wasm.gate_decide_code 之外的路径，或绕过本页面直接调用真实的 refund/export/db_delete 接口，即可完全跳过拦截，页面宣称的“已拦截，AI 不得执行”不具备任何约束力。

**漏洞代码** — `web/index.html:188`

```
const code = wasm.gate_decide_code(OP[op], cents, pii ? 1 : 0);
res.textContent = tag + (code===1?" — 已拦截，AI 不得执行":...)
```

#### 修复建议

把 gate 判定下沉到服务端/工具执行前的 hook 中做强制校验（服务端用同一份 Rust 内核），前端只作展示；未通过闸门的请求在服务端一律拒绝。

**建议修复代码**:

```
// 服务端：执行任何 refund/export/db_delete 前强制
if (gate_decide_code(op_code, cents, pii) === 1) { return res.status(403).json({error:'blocked by gate'}); }
```

<a id="finding-29"></a>

### [29] 金额未做非负/范围校验，负数额可能绕过退款上限判定

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | low |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-20, CWE-1284 |
| 影响行 | web/index.html:164–190 |
| 来源 | AI_FULL |

#### 概述

输入框 amount 为 type=number，允许输入负数（如 -50000），JS 直接 parseInt 后转 BigInt 送入闸门，未做任何非负或范围校验。若 Rust 侧规则实现为 cents > 10000_00 才拦截，则 -50000 元将判定为 ALLOW，从而绕过“退款单笔上限 10000 元”的核心合规规则；同时未对超大值设上限。

**漏洞代码** — `web/index.html:164`

```
const yuan = parseInt(document.getElementById("amount").value||"0",10)||0;
const cents = BigInt(yuan) * 100n;
const code = wasm.gate_decide_code(OP[op], cents, pii ? 1 : 0);
```

#### 修复建议

前端与内核双重校验金额必须为非负整数且在合理区间，异常值一律 fail-closed 判为 BLOCK/REVIEW。

**建议修复代码**:

```
<input id="amount" type="number" min="0" step="1" max="100000000" value="50000">
const raw = Number(document.getElementById("amount").value);
if (!Number.isSafeInteger(raw) || raw < 0) { showBlock('金额非法，已拦截'); return; }
```

<a id="finding-30"></a>

### [30] 未知/异常判定码被默认为放行（fail-open），与声明的 fail-closed 原则矛盾

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-636 |
| 影响行 | web/index.html:160–161 |
| 来源 | AI_FULL |

#### 概述

TAG 与 CLS 使用三元表达式，仅把 code===1 视为 BLOCK、code===2 视为 REVIEW，其他一切值（包括 undefined、NaN、0 之外的任意异常返回、WASM 内存错误导致的意外值）都渲染为 ALLOW 放行。这违背了页面反复强调的“拿不准转人工复核（不默认放行）/ fail-closed”原则，任何判定码越界都会造成静默放行。

**漏洞代码** — `web/index.html:160`

```
const TAG = c => c===1?"BLOCK":c===2?"REVIEW":"ALLOW";
const CLS = c => c===1?"block":c===2?"review":"allow";
```

#### 修复建议

改为显式白名单：只有 0 才是 ALLOW，1=BLOCK，2=REVIEW，其余值一律按 BLOCK 处理并记录异常。

**建议修复代码**:

```
function TAG(c){ if(c===0) return "ALLOW"; if(c===1) return "BLOCK"; if(c===2) return "REVIEW"; return "BLOCK"; } // 未知码 fail-closed
function CLS(c){ return c===0?"allow":c===2?"review":"block"; }
```

<a id="finding-31"></a>

### [31] 审计封签未包含前序封签，所谓“链式封签”不可防篡改

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-345, CWE-354 |
| 影响行 | web/index.html:171–173 |
| 来源 | AI_FULL |

#### 概述

页面宣称“封签 v1 · 可第三方重算复核”，但 canon 字符串只包含 op/amount_cents/pii，prevSeal 仅在 UI 中展示却未参与 SHA-256 计算。这意味着审计记录之间没有密码学绑定：任何人都可以重算任意记录的封签、随意删除或重排历史记录而不会被检测出，审计台声称的防篡改能力不成立。

**漏洞代码** — `web/index.html:171`

```
const canon = "factseal-gate/v1|op=" + op + "|amount_cents=" + cents + "|pii=" + (pii?1:0);
const seal = await sha(canon);
const prev = prevSeal; prevSeal = seal;
```

#### 修复建议

将 seq 与 prev_seal 纳入 canonical 串：canon = `factseal-gate/v1|seq=${seq}|prev=${prevSeal}|op=...|amount_cents=...|pii=...`，并对整条链做服务端/可信存储锚定。

**建议修复代码**:

```
const canon = `factseal-gate/v1|seq=${seq}|prev=${prevSeal}|op=${op}|amount_cents=${cents}|pii=${pii?1:0}`;
```

<a id="finding-32"></a>

### [32] 使用 innerHTML 拼接 op/yuan 渲染收据与日志，存在 DOM XSS 汇聚点

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_XSS |
| CWE | CWE-79 |
| 影响行 | web/index.html:176–185 |
| 来源 | AI_FULL |

#### 概述

收据区与审计表格均通过 innerHTML 字符串拼接生成，其中 op 与 yuan 直接拼入 HTML。当前 op 受 <select> 约束、yuan 经 parseInt，但一旦这些值来源扩大（例如改为 URL 参数、localStorage、外部传入的 op 字符串，或被其他 XSS/扩展篡改 DOM），即可注入任意 HTML/事件处理器，在页面上下文执行脚本并伪造判定结果。

**漏洞代码** — `web/index.html:176`

```
'<div class="rc-meta">'+op+' '+yuan+'元'+(pii?' · PII':'')+' → <b class="t-'+CLS(code)+'">'+tag+'</b></div>'+
tr.innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td>...
```

#### 修复建议

改用 textContent 或 createElement 逐节点构造；如需模板，统一走转义函数，并启用 Trusted Types/CSP。

**建议修复代码**:

```
const meta = document.createElement('div'); meta.className='rc-meta'; meta.textContent = `${op} ${yuan}元${pii?' · PII':''} → ${tag}`;
```

<a id="finding-33"></a>

### [33] WASM 判定引擎加载无完整性校验（无 SRI/哈希比对）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-345, CWE-353 |
| 影响行 | web/index.html:144–145 |
| 来源 | AI_FULL |

#### 概述

安全闸门的判定内核 factseal_web_wasm.wasm 通过 fetch 动态加载后直接 WebAssembly.instantiate，未校验响应内容哈希，也未使用 Subresource Integrity。若站点被篡改、CDN/中间人劫持或 HTTP 明文传输，攻击者可替换为一个恒返回 0（ALLOW）的恶意模块，从而在“已验证”的界面下静默放行所有高危操作，且收据仍显示 Proof passed。

**漏洞代码** — `web/index.html:144`

```
const buf = await (await fetch("factseal_web_wasm.wasm")).arrayBuffer();
wasm = (await WebAssembly.instantiate(buf, {})).instance.exports;
```

#### 修复建议

内置期望的 wasm 模块 SHA-256（或 ed25519 公钥签名），加载后用 crypto.subtle.digest 比对，不一致则 fail-closed 禁用操作。

**建议修复代码**:

```
const buf = await (await fetch('factseal_web_wasm.wasm',{cache:'no-store'})).arrayBuffer();
const digest = hex(await crypto.subtle.digest('SHA-256', buf));
if (digest !== EXPECTED_WASM_SHA256) throw new Error('wasm integrity check failed');
```

<a id="finding-34"></a>

### [34] OP[op] 直接原型链查找，未知操作码被静默转换为 0（等同于 refund）

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_PROTOTYPE_POLLUTION |
| CWE | CWE-1321, CWE-20 |
| 影响行 | web/index.html:165–165 |
| 来源 | AI_FULL |

#### 概述

OP 是普通对象字面量，OP[op] 会沿原型链查找：op 为 "constructor"、"__proto__"、"toString" 等时返回函数/对象，传入 wasm i32 参数后经 ToInt32 变为 0（即 refund）；op 为未收录的普通字符串时返回 undefined，同样被转换为 0。即“未知操作”并不 fail-closed，而是被当成 refund 判定，可能导致本应 REVIEW/BLOCK 的操作被错误归类。

**漏洞代码** — `web/index.html:165`

```
const code = wasm.gate_decide_code(OP[op], cents, pii ? 1 : 0);
```

#### 修复建议

使用无原型对象并在查找失败时 fail-closed；显式校验 op 属于白名单。

**建议修复代码**:

```
const OP = Object.freeze(Object.assign(Object.create(null), {refund:0, export:1, db_delete:2, device_cmd:3, other:4}));
if (!(op in OP)) { /* 未知操作 → BLOCK/REVIEW */ }
```

<a id="finding-35"></a>

### [35] WASM 调用与 BigInt 转换缺少异常处理，判定可被静默中断

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-703 |
| 影响行 | web/index.html:162–169 |
| 来源 | AI_FULL |

#### 概述

decideAndLog 未包裹 try/catch：BigInt(yuan) 或 gate_decide_code(BigInt 参数) 在金额过大（超出 i64 范围）时会抛出 RangeError/TypeError，async 函数变成未处理的 Promise rejection，页面既不展示拦截也不展示放行、也不写入审计日志，形成“判定静默失败”的状态，同时审计链出现缺口。另外金额无上限，容易构造该情形。

**漏洞代码** — `web/index.html:162`

```
const cents = BigInt(yuan) * 100n;
const code = wasm.gate_decide_code(OP[op], cents, pii ? 1 : 0);
```

#### 修复建议

金额做安全整数与上下界校验，并用 try/catch 包裹判定，异常一律按 BLOCK 处理并提示。

**建议修复代码**:

```
try { if(!Number.isSafeInteger(yuan)||yuan<0) throw new Error('invalid amount'); const code = wasm.gate_decide_code(OP[op], BigInt(yuan)*100n, pii?1:0); } catch(e){ /* fail-closed: 显示已拦截并记录异常 */ }
```

<a id="finding-36"></a>

### [36] 缺少内容安全策略（CSP）等浏览器侧安全头

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | high |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-693, CWE-1021 |
| 影响行 | web/index.html:4–6 |
| 来源 | AI_FULL |

#### 概述

页面包含大量内联脚本与 innerHTML 拼接，但未设置 Content-Security-Policy、X-Content-Type-Options、Referrer-Policy 等安全策略。一旦出现任意 HTML 注入点，CSP 缺失会使脚本得以完整执行；同时也无法通过 CSP 限制 wasm 模块的来源。

**漏洞代码** — `web/index.html:4`

```
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>鉴真 · 合规闸门</title>
```

#### 修复建议

增加严格的 CSP（default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'none'），并把内联脚本外置为 .js 文件。

**建议修复代码**:

```
<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'">
```

<a id="finding-37"></a>

### [37] 审计日志仅存于浏览器内存/DOM，可任意篡改且刷新即丢失

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-778 |
| 影响行 | web/index.html:182–186 |
| 来源 | AI_FULL |

#### 概述

审计台的记录完全在客户端 DOM 中生成与保存（tb.prepend(tr)），没有持久化与可信存储。用户可以随时通过 DevTools 删除/伪造任意记录、修改“结论”列或刷新页面使全部记录消失，因而该审计台不能被作为事后取证的依据；页面却将其表述为可复核的审计证据。

**漏洞代码** — `web/index.html:182`

```
const tb = document.getElementById("log");
if(tb.dataset.empty !== "0"){ tb.innerHTML=""; tb.dataset.empty="0"; }
tb.prepend(tr);
```

#### 修复建议

将判定记录实时上报到服务端只追加（append-only）存储，并由服务端完成哈希链/签名，浏览器端仅展示服务端返回的封签。

**建议修复代码**:

```
await fetch('/api/audit', {method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify({op, cents: cents.toString(), pii: pii?1:0, prev: prevSeal})});
```

<a id="finding-38"></a>

### [38] 内部编排层 crate 未设置 publish = false，存在误发布与包名抢注风险

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-16 |
| 影响行 | crates/cli/Cargo.toml:1–10 |
| 来源 | AI_FULL |

#### 概述

该 crate 为内部编排层（描述明确说明“不含业务逻辑”），但未设置 `publish = false`。若被意外 `cargo publish` 到 crates.io：1) 内部结构与依赖关系被泄露；2) `factseal-cli` / `factseal` 名称被第三方抢注后，用户可能安装到恶意同名二进制，构成供应链投毒攻击面。

**漏洞代码** — `crates/cli/Cargo.toml:1`

```
name = "factseal-cli"
...
[[bin]]
name = "factseal"
```

#### 修复建议

在包配置中显式禁止发布，并在 CI 中加入防误发布检查。

**建议修复代码**:

```
[package]
name = "factseal-cli"
publish = false
```

<a id="finding-39"></a>

### [39] JSON 解析器无深度限制导致栈溢出拒绝服务

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_OTHER |
| CWE | CWE-674, CWE-400 |
| 影响行 | crates/cli/src/mcp.rs:108–148 |
| 来源 | AI_FULL |

#### 概述

手写 JSON 解析器 parse() 通过 arr()/obj() 递归调用 self.parse()，没有任何最大嵌套深度限制。攻击者（例如被攻陷或不守规矩的 MCP 客户端）只需发送一行形如 [[[[[... 的深层嵌套 JSON，即可让解析栈无限增长直至进程栈溢出崩溃（SIGABRT），使合规闸门服务不可用。若上层 AI 工具在未收到响应时选择放行，则构成“先打崩闸门再执行危险操作”的绕过路径。

**漏洞代码** — `crates/cli/src/mcp.rs:108`

```
v.push(self.parse()?);
...
let val = self.parse()?;
```

#### 修复建议

为解析器增加最大嵌套深度与解析预算，超过即返回 None 并拒绝该请求。

**建议修复代码**:

```
fn parse_depth(&mut self, depth: usize) -> Option<J> {
    if depth > 64 { return None; }
    // 在各分支调用 parse_depth(depth + 1)
}
```

<a id="finding-40"></a>

### [40] JSON 字符串解码按字节强转 char 破坏 UTF-8 语义

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_OTHER |
| CWE | CWE-172, CWE-704 |
| 影响行 | crates/cli/src/mcp.rs:90–92 |
| 来源 | AI_FULL |

#### 概述

str() 逐字节读取并使用 b as char 拼装字符串，多字节 UTF-8 字符（中文、emoji 等）会被错误解码成多个 U+00XX 码点，导致解析出的字符串与原始输入不一致。攻击者可发送经伪造编码的 op_type，使其真实值是某个受限操作但解码后变成别的字符串（或反之），从而绕过/混淆 OpKind::from_str 的规则匹配，令闸门套用错误规则集。

**漏洞代码** — `crates/cli/src/mcp.rs:90`

```
o.push(c as char);
...
_ => e as char,
```

#### 修复建议

将整行输入按合法 UTF-8 解码后再解析，或对字节缓冲使用 std::str::from_utf8 累加多字节序列。

**建议修复代码**:

```
let s = std::str::from_utf8(&self.b[start..self.i]).ok()?.to_string();
```

<a id="finding-41"></a>

### [41] MCP 服务对单行输入无大小限制导致内存耗尽

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-400 |
| 影响行 | crates/cli/src/mcp.rs:237–244 |
| 来源 | AI_FULL |

#### 概述

serve() 通过 stdin.lock().lines() 读取任意长度的行，并一次性构建 Vec<J> 树。攻击者持续发送超长或海量数组/对象（如 [1,1,1,...]），可耗尽进程内存导致 OOM 崩溃或拖垮宿主机，使闸门服务拒绝服务。

**漏洞代码** — `crates/cli/src/mcp.rs:237`

```
for line in stdin.lock().lines() {
    let Ok(line) = line else { break };
```

#### 修复建议

限制单行最大字节数以及数组/对象最大元素个数，超限则丢弃请求。

**建议修复代码**:

```
if line.len() > 64 * 1024 { continue; }
```

<a id="finding-42"></a>

### [42] MCP 闸门接受负数/异常 amount_cents 可能导致金额阈值绕过

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-20, CWE-1284 |
| 影响行 | crates/cli/src/mcp.rs:204–216 |
| 来源 | AI_FULL |

#### 概述

gate_decide 工具直接从请求读取 amount_cents 作为 i64，未做非负校验或合理上限校验，随后传给 decide()。若 core 的规则基于“金额大于阈值则拦截”，攻击者可用负金额或极大值构造操作，使退款/转账等高额操作绕过金额上限判定，从而被误判为 ALLOW。

**漏洞代码** — `crates/cli/src/mcp.rs:204`

```
let am = get(a, "amount_cents")
    .and_then(|v| if let J::Num(n) = v { Some(*n) } else { None })
    .unwrap_or(0);
```

#### 修复建议

在构造 OperationRequest 前拒绝负金额，并限制最大值。

**建议修复代码**:

```
if am < 0 { return error_response(id, "amount_cents 非法"); }
```

<a id="finding-43"></a>

### [43] decide/receipt 未校验负金额，可能绕过金额上限闸门

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-20, CWE-1284 |
| 影响行 | crates/cli/src/main.rs:80–102 |
| 来源 | AI_FULL |

#### 概述

cmd_decide 与 cmd_receipt 使用 other.parse::<i64>() 解析金额，接受负数，随后 amount_yuan.saturating_mul(100) 直接构造 OperationRequest。若 core 规则以“退款金额 > 上限则拦截”实现，负金额会绕过阈值而被判 ALLOW，导致高额操作被错误放行。saturating_mul 对 i64::MAX 饱和为最大值尚属安全，但对负数无任何约束。

**漏洞代码** — `crates/cli/src/main.rs:80`

```
match other.parse::<i64>() {
    Ok(v) => { amount_yuan = v; pos = 2; }
...
amount_cents: amount_yuan.saturating_mul(100),
```

#### 修复建议

解析后校验金额必须 >= 0 且不超过业务上限，否则返回错误。

**建议修复代码**:

```
if v < 0 || v > MAX_AMOUNT_YUAN { eprintln!("金额超出范围"); return ExitCode::from(2); }
```

<a id="finding-44"></a>

### [44] seal/verify/check/audit 对任意路径文件读取并输出封签

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-22, CWE-200 |
| 影响行 | crates/cli/src/main.rs:282–284 |
| 来源 | AI_FULL |

#### 概述

cmd_seal、cmd_verify、cmd_check、cmd_audit 直接以用户提供的路径执行 std::fs::read / read_to_string，没有路径白名单或目录限制。在本项目“供 AI 编排调用”的场景下，若 AI 受恶意提示驱动执行 factseal seal /etc/shadow 等，会读取敏感文件并输出其 SHA-256 封签（可用于确认文件内容或存在性），构成受限的任意文件读取/信息泄露。

**漏洞代码** — `crates/cli/src/main.rs:282`

```
match std::fs::read(path) {
    Ok(bytes) => {
        println!("{}  {}", factseal_evidence::seal(&bytes), path);
```

#### 修复建议

对可访问路径做白名单/根目录收敛校验，或至少提示封签会暴露文件指纹。

**建议修复代码**:

```
let canon = std::fs::canonicalize(path)?;
if !canon.starts_with(allowed_root) { return ExitCode::from(2); }
```

<a id="finding-45"></a>

### [45] 响应 JSON 转义不完整，控制字符可产生非法 JSON

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-838 |
| 影响行 | crates/cli/src/mcp.rs:174–187 |
| 来源 | AI_FULL |

#### 概述

jstr 只转义了 ", \, \n, \r, \t，其余 C0 控制字符（如 \u0000、\u0001 等）原样输出，会造成输出为非法 JSON，下游 MCP 客户端解析失败。当前 text 主要来自决定结果显示，风险有限，但一旦 text/id 来源扩展为不可信输入，可被用于破坏协议或注入。

**漏洞代码** — `crates/cli/src/mcp.rs:174`

```
for c in s.chars() {
    match c {
        ...
        _ => o.push(c),
```

#### 修复建议

对所有 < 0x20 的字符统一输出 \u00XX 转义。

**建议修复代码**:

```
c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
```

<a id="finding-46"></a>

### [46] 简易 CSV 解析不支持引号转义，可能误判列数规避体检

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_LOGIC_FLAW |
| CWE | CWE-20 |
| 影响行 | crates/cli/src/main.rs:405–415 |
| 来源 | AI_FULL |

#### 概述

parse_csv 直接按 split(',') 切分且不做引号转义处理，含逗号的带引号字段会被拆成多列，导致“声明字段数 vs 实际列数”的体检结果失真。若将 check 作为安全/数据质量闸门，构造带逗号字段的 CSV 即可让列数校验被绕过或误报。

**漏洞代码** — `crates/cli/src/main.rs:405`

```
let declared_fields: Vec<String> = header.split(',').map(|s| s.trim().to_string()).collect();
...
.map(|l| l.split(',').map(|s| s.trim().to_string()).collect())
```

#### 修复建议

使用支持引号转义的 CSV 解析库，或明确告知不支持并拒绝含引号的输入。

**建议修复代码**:

```
// 使用 csv crate 解析：let mut rdr = csv::Reader::from_reader(text.as_bytes());
```

<a id="finding-47"></a>

### [47] 使用 ../ 相对路径拼接读取基准文件

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/cli/tests/golden_decisions.rs:23–23 |
| 来源 | AI_FULL |

#### 概述

使用 CARGO_MANIFEST_DIR 与 '../../benchmarks/golden_decisions.csv' 拼接路径读取文件。路径为硬编码，无攻击者输入，但在 CI/沙箱或 CARGO_MANIFEST_DIR 被污染（如通过环境注入的构建路径）时可能读取非预期文件。

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:23`

```
let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/golden_decisions.csv");
```

#### 修复建议

使用工作区根目录常量或 include_str!/include_bytes! 在编译期嵌入基准文件，避免跨目录相对路径读取。

**建议修复代码**:

```
let text = include_str!("../../../benchmarks/golden_decisions.csv");
```

<a id="finding-48"></a>

### [48] 依赖项未锁定版本，存在供应链与构建不可复现风险

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1357, CWE-829, CWE-1104 |
| 影响行 | crates/web-wasm/Cargo.toml:10–11 |
| 来源 | AI_FULL |

#### 概述

factseal-core 以裸 path 依赖方式引入，既无 version 约束也无校验和；同时文件未声明任何依赖锁定策略。一旦该 crate 被发布或在工作区外被复用，Cargo 会回退到注册表解析，可能拉取到名称相似或被劫持的包（依赖混淆），构建结果也不可复现。

**漏洞代码** — `crates/web-wasm/Cargo.toml:10`

```
[dependencies]
factseal-core = { path = "../core" }
```

#### 修复建议

为 path 依赖同时声明 version，并确保 Cargo.lock 提交入库、CI 使用 `cargo build --locked` 与 `cargo audit` 检查。

**建议修复代码**:

```
factseal-core = { path = "../core", version = "0.1.0" }
```

<a id="finding-49"></a>

### [49] 仅声明 cdylib，未保留 rlib 导致无法进行单元测试与覆盖率审计

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-693 |
| 影响行 | crates/web-wasm/Cargo.toml:7–8 |
| 来源 | AI_FULL |

#### 概述

该 crate 仅以 cdylib 形式编译，Rust 单元测试与部分静态分析/模糊测试工具链需要 rlib 目标才能链接本 crate 的代码。缺少可测试目标会降低对 WASM 边界上不安全代码与逻辑缺陷的检测能力，属于可维护性与可审计性削弱。

**漏洞代码** — `crates/web-wasm/Cargo.toml:7`

```
[lib]
crate-type = ["cdylib"]
```

#### 修复建议

同时产出 rlib 目标以支持原生单元测试与静态分析。

**建议修复代码**:

```
crate-type = ["cdylib", "rlib"]
```

<a id="finding-50"></a>

### [50] 缺少 release profile 加固与 lint 配置

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1188, CWE-693 |
| 影响行 | crates/web-wasm/Cargo.toml:1–11 |
| 来源 | AI_FULL |

#### 概述

清单中未定义 [profile.release]（如 overflow-checks、debug-assertions、lto、panic、strip）与 [lints]（如 forbid unsafe_code、deny warnings）。在 WASM 编译到浏览器/边缘执行环境时，整数溢出未检查、panic 展开与保留调试符号会放大内存与信息泄露风险，并使危险的原生代码难以在编译期被拦截。

**漏洞代码** — `crates/web-wasm/Cargo.toml:1`

```
version.workspace = true
edition.workspace = true
license.workspace = true
```

#### 修复建议

在工作区根或本 crate 中显式配置 release 加固参数，并启用 unsafe_code 禁用与警告拒绝的 lint。

**建议修复代码**:

```
[profile.release]
overflow-checks = true
debug-assertions = false
lto = true
panic = "abort"
strip = "symbols"

[lints.rust]
```

<a id="finding-51"></a>

### [51] 依赖清单为空：无可用的密码学实现，占位弱哈希将成为唯一实现

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | high |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1188, CWE-1104 |
| 影响行 | crates/evidence/Cargo.toml:8–8 |
| 来源 | AI_FULL |

#### 概述

crate 声明需要 SHA-256 封签，但 [dependencies] 段完全为空，既没有 sha2/blake3 等密码学库，也没有显式声明任何校验或错误处理依赖。在没有密码学依赖的情况下，仓库只能以 FNV-1a 占位实现交付，导致存证层在构建产物中实际使用弱哈希；同时空依赖也意味着无法引入常量时间比较（subtle）等安全原语，封签比对可能退化为非常量时间的 == 比较，带来时序侧信道。

**漏洞代码** — `crates/evidence/Cargo.toml:8`

```
[dependencies]
```

#### 修复建议

显式添加 sha2（或 blake3）与 subtle 依赖，并通过 cfg(feature) 或编译期断言保证 release 构建必须启用密码学实现；对占位实现加 #[deprecated] 或仅在 #[cfg(test)] 下可用。

**建议修复代码**:

```
[dependencies]
sha2 = "0.10"
subtle = "2.5"

[features]
default = ["crypto"]
crypto = ["dep:sha2"]
```

<a id="finding-52"></a>

### [52] crate 元数据公开暴露内部安全实现为占位弱算法

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | AI_INFO_DISCLOSURE |
| CWE | CWE-200, CWE-1059 |
| 影响行 | crates/evidence/Cargo.toml:6–6 |
| 来源 | AI_FULL |

#### 概述

description 中直接写明「骨架用 FNV-1a 占位，生产换 SHA-256」，该字段会随 cargo publish 发布至 crates.io 等公共索引，向攻击者明确告知当前版本存证封签不具密码学强度，便于其针对性地伪造碰撞/替换存证内容；同时也暴露了内部开发阶段与未完成的安全 TODO。

**漏洞代码** — `crates/evidence/Cargo.toml:6`

```
description = "存证层：给任意字节算一个可复现的封签（骨架用 FNV-1a 占位，生产换 SHA-256）"
```

#### 修复建议

移除 description 中的算法占位说明，改为中性描述；对内部存证 crate 设置 publish = false 防止误发布。

**建议修复代码**:

```
publish = false
description = "存证层：为任意字节计算可复现的密码学封签"
```

<a id="finding-53"></a>

### [53] 内部存证 crate 未禁用发布，存在依赖混淆/仿冒风险

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1104, CWE-1357 |
| 影响行 | crates/evidence/Cargo.toml:1–2 |
| 来源 | AI_FULL |

#### 概述

该 crate 属内部存证核心组件（factseal-evidence），但未设置 publish = false，且 version 继承自 workspace。若名字被第三方在公共 registry 抢先注册，或内部误发布，下游项目在解析依赖时可能拉取到仿冒实现，从而在存证环节植入伪造的封签算法（依赖混淆）。

**漏洞代码** — `crates/evidence/Cargo.toml:1`

```
name = "factseal-evidence"
version.workspace = true
```

#### 修复建议

在 package 段添加 publish = false；内部 registry 中固定来源并提交 Cargo.lock，CI 使用 --locked 构建。

**建议修复代码**:

```
[package]
name = "factseal-evidence"
publish = false
```

<a id="finding-54"></a>

### [54] 审计链使用无密钥 SHA-256 封签，可被整体重算伪造

| 字段 | 值 |
| --- | --- |
| 严重级 | medium |
| 置信度 | medium |
| 分类 | AI_WEAK_CRYPTO |
| CWE | CWE-345, CWE-353 |
| 影响行 | crates/evidence/src/chain.rs:48–52 |
| 来源 | AI_FULL |

#### 概述

封签仅由 sha256(seq|prev_seal|action) 计算，链条完整性完全依赖公开哈希，既无 HMAC 也无外部锚点或签名。攻击者一旦能修改存证数据，可从 GENESIS 起把每一条记录与封签全部重算，得到一条完全'自洽'的伪造链，verify() 仍返回 Ok。所谓'追加式防篡改'只对不重算的简单编辑有效，无法抵御有动机的攻击者，审计的完整性保证被绕过。

**漏洞代码** — `crates/evidence/src/chain.rs:48`

```
let canon = format!("{seq}|{prev_seal}|{action}");
    seal(canon.as_bytes()).0
```

#### 修复建议

改用带密钥的 HMAC-SHA256 计算封签，或对每条记录/链头做数字签名并把最新封签锚定到外部可信处，使无密钥者无法重算。

**建议修复代码**:

```
pub fn entry_seal(seq: u32, prev_seal: &str, action: &str, key: &[u8]) -> String {
    let canon = format!("{seq}|{prev_seal}|{action}");
    hmac_sha256(key, canon.as_bytes()) // 需密钥才能重算
}
```

<a id="finding-55"></a>

### [55] 封签复核使用非常量时间字符串比较

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_OTHER |
| CWE | CWE-208 |
| 影响行 | crates/evidence/src/lib.rs:131–134 |
| 来源 | AI_FULL |

#### 概述

verify() 用 `seal(bytes).0 == expected.0` 直接比较，字符串相等在遇到首个不同字符时提前短路返回，比较耗时与匹配前缀长度相关，形成时间侧信道。作为校验原语，若后续被用于比对敏感（如密钥派生/HMAC 值）时将放大风险。

**漏洞代码** — `crates/evidence/src/lib.rs:131`

```
pub fn verify(bytes: &[u8], expected: &Seal) -> bool {
    seal(bytes).0 == expected.0
```

#### 修复建议

使用常量时间比较（如 subtle crate 的 constant-time eq）比对封签字节。

**建议修复代码**:

```
pub fn verify(bytes: &[u8], expected: &Seal) -> bool {
    let got = sha256(bytes);
    let exp = hex::decode(&expected.0).unwrap_or_default();
    got.len() == exp.len() && got.iter().zip(&exp).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}
```

<a id="finding-56"></a>

### [56] verify_tagged 算法校验使用非常量时间比较

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_OTHER |
| CWE | CWE-208 |
| 影响行 | crates/evidence/src/lib.rs:179–187 |
| 来源 | AI_FULL |

#### 概述

verify_tagged 在匹配到 SEAL_ALGO_V1 时用 `seal(bytes).0 == recorded_sha` 比较，短路比较带来时间侧信道，与 verify() 同类问题。

**漏洞代码** — `crates/evidence/src/lib.rs:179`

```
SEAL_ALGO_V1 => Ok(seal(bytes).0 == recorded_sha),
```

#### 修复建议

改用常量时间比较，先按十六进制解码为字节再逐字节等时比对。

**建议修复代码**:

```
SEAL_ALGO_V1 => Ok(constant_time_eq(seal(bytes).as_bytes(), recorded_sha.as_bytes())),
```

<a id="finding-57"></a>

### [57] SHA-256 实现全量复制输入导致内存放大

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-400 |
| 影响行 | crates/evidence/src/lib.rs:49–52 |
| 来源 | AI_FULL |

#### 概述

sha256() 先用 `bytes.to_vec()` 把完整输入复制一份，再 push 填充并 extend 长度字段，峰值内存约为输入的两倍以上。若对不可信的、无长度上限的大输入计算封签，可被用于内存放大/拒绝服务。

**漏洞代码** — `crates/evidence/src/lib.rs:49`

```
let mut msg = bytes.to_vec();
    msg.push(0x80);
```

#### 修复建议

流式/分块计算填充，避免整体复制；并在入口限制可封签的最大字节数。

**建议修复代码**:

```
// 对超出上限的输入直接拒绝，避免整体复制
if bytes.len() > MAX_SEAL_INPUT { return Err("input too large"); }
```

<a id="finding-58"></a>

### [58] 封签规范串未做分隔符转义（规范化歧义隐患）

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_OTHER |
| CWE | CWE-117 |
| 影响行 | crates/evidence/src/chain.rs:49–51 |
| 来源 | AI_FULL |

#### 概述

entry_seal 用 `format!("{seq}|{prev_seal}|{action}")` 直接拼接，action 中若含 `|` 会进入规范串。当前因 seq 为数字、prev_seal 为定长封签，左向右解析无歧义，暂不可利用；但作为哈希链规范化的最佳实践，缺少长度前缀或转义会在结构约束变化时引入碰撞/歧义风险。

**漏洞代码** — `crates/evidence/src/chain.rs:49`

```
let canon = format!("{seq}|{prev_seal}|{action}");
```

#### 修复建议

采用长度前缀或对字段做不可歧义的编码（如按字段长度前缀拼接）后再哈希。

**建议修复代码**:

```
let canon = format!("{}:{}:{}:{}:{}", seq, prev_seal.len(), prev_seal, action.len(), action);
```

<a id="finding-59"></a>

### [59] 关键包元数据完全依赖工作区继承，构建与版本不可独立核验

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1104, CWE-1357 |
| 影响行 | crates/core/Cargo.toml:3–5 |
| 来源 | AI_FULL |

#### 概述

包版本、edition（编译器语义与安全检查级别）与许可证均通过 *.workspace = true 从根工作区继承。若该 crate 被单独发布或在下游以 path/git 方式复用时，根工作区缺失或不一致会导致 edition 回退、语义差异甚至构建失败；同时攻击者若控制了工作区根文件（例如通过恶意 fork、依赖替换），即可在不改动本文件的情况下改变编译语义（如切换到更旧 edition 影响 unsafe/生命周期相关行为）。

**漏洞代码** — `crates/core/Cargo.toml:3`

```
version.workspace = true
edition.workspace = true
license.workspace = true
```

#### 修复建议

对安全关键 crate 显式固定 edition 与 rust-version（MSRV），并在 CI 中校验工作区清单与 Cargo.lock 的哈希/签名。

**建议修复代码**:

```
edition = "2021"
rust-version = "1.75"
publish = false
```

<a id="finding-60"></a>

### [60] 缺少 unsafe 代码与 clippy 安全 lint 的强制约束

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | medium |
| 分类 | AI_OTHER |
| CWE | CWE-1127, CWE-1188 |
| 影响行 | crates/core/Cargo.toml:10–11 |
| 来源 | AI_FULL |

#### 概述

该「纯判定层」crate 未设置 #![forbid(unsafe_code)] 对应的 lint 配置（如 [lints.rust] unsafe_code = "forbid"），也未启用 clippy 的安全相关 lint 组。对于承担安全判定逻辑的核心库，一旦后续引入 unsafe 或易错代码（整数溢出、裸指针越界），将没有任何编译期兜底，可能引入内存安全或判定错误问题。

**漏洞代码** — `crates/core/Cargo.toml:10`

```
[lints.rust]
unexpected_cfgs = "allow"
```

#### 修复建议

在 crate 根添加 forbid(unsafe_code) 并在 Cargo.toml 中启用 clippy 安全 lint。

**建议修复代码**:

```
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
all = "deny"
integer_arithmetic = "warn"
```

<a id="finding-61"></a>

### [61] 未声明依赖审计与锁定策略（供应链完整性）

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_INSECURE_CONFIG |
| CWE | CWE-1357, CWE-1104 |
| 影响行 | crates/core/Cargo.toml:8–8 |
| 来源 | AI_FULL |

#### 概述

当前 [dependencies] 为空，但文件未提供任何关于依赖来源校验、版本锁定或 cargo-audit/cargo-deny 策略的约定。后续一旦添加 workspace 依赖（*.workspace = true），由于版本由根工作区统一定义，任一上游被投毒或发生依赖混淆（名称抢注）都会直接进入该安全判定核心库，且无编译期或清单层面的校验痕迹。

**漏洞代码** — `crates/core/Cargo.toml:8`

```
[dependencies]
```

#### 修复建议

引入依赖时固定精确版本或使用 vendoring，并在 CI 中启用 cargo-deny（校验来源、许可证与已知漏洞）与 cargo-audit；提交并审查 Cargo.lock。

**建议修复代码**:

```
# CI 中执行
# cargo deny check
# cargo audit
[dependencies]
# 添加依赖时使用精确版本，如 serde = "=1.0.203"
```

<a id="finding-62"></a>

### [62] 数字核对对超长输入无长度上限，存在资源耗尽风险

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | low |
| 分类 | AI_OTHER |
| CWE | CWE-400 |
| 影响行 | crates/core/src/lib.rs:162–172 |
| 来源 | AI_FULL |

#### 概述

extract_numbers 与随后的 contains 比对未对 answer/source 长度设限，超长输入下对每个数字做一次 O(len) 的 contains，整体可达 O(N*M)，可能被用于 CPU 消耗型拒绝服务。

**漏洞代码** — `crates/core/src/lib.rs:162`

```
let source_norm = audit.source.replace(',', "");
let missing: Vec<String> = numbers
```

#### 修复建议

对输入文本设上限，或先对原文建立数字哈希集合再进行 O(N) 比对。

<a id="finding-63"></a>

### [63] 包名包含非 ASCII Unicode 字符，存在名称欺骗/规范化不一致风险

| 字段 | 值 |
| --- | --- |
| 严重级 | info |
| 置信度 | low |
| 分类 | AI_OTHER |
| CWE | CWE-1007, CWE-172 |
| 影响行 | lean/lake-manifest.json:4–4 |
| 来源 | AI_FULL |

#### 概述

Lake 清单中的包名使用了 «factseal-rules» 这种含非 ASCII 字符的写法。若构建/依赖解析工具或下游脚本将该名称用于文件路径、注册表键、日志或包名比较，可能造成同形异义字符欺骗（confusable spoofing）、路径规范化不一致或日志注入。当前仅从该文件无法确认存在实际攻击面，属加固建议级别。

**漏洞代码** — `lean/lake-manifest.json:4`

```
"name": "«factseal-rules»",
```

#### 修复建议

将包名限制为 ASCII 小写字母、数字、下划线和连字符，并在 CI 中对 lake-manifest.json 的 name 字段做正则校验，防止同形字符欺骗。

**建议修复代码**:

```
"name": "factseal-rules",
```

<a id="finding-64"></a>

### [64] Hardcoded credential detected

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | HARDCODED_CREDENTIAL |
| CWE | CWE-798 |
| 影响行 | README.md:38–38 |
| 来源 | RULE_AI |

#### 概述

A hardcoded credential, password, IP address, or connection string was found. Hardcoded credentials can be extracted from source code or decompiled binaries.

**漏洞代码** — `README.md:38`

```
cd web && python3 -m http.server 8765   # 浏览器开 ***REDACTED***:8765
```

#### 修复建议

Move credentials to environment variables or a secret management service. Use configuration files that are not committed to version control.

<a id="finding-65"></a>

### [65] Potential SQL injection vulnerability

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

<a id="finding-66"></a>

### [66] Potential SQL injection vulnerability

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

<a id="finding-67"></a>

### [67] Hardcoded credential detected

| 字段 | 值 |
| --- | --- |
| 严重级 | low |
| 置信度 | high |
| 分类 | HARDCODED_CREDENTIAL |
| CWE | CWE-798 |
| 影响行 | docs/交付文档.md:95–95 |
| 来源 | RULE_AI |

#### 概述

A hardcoded credential, password, IP address, or connection string was found. Hardcoded credentials can be extracted from source code or decompiled binaries.

**漏洞代码** — `docs/交付文档.md:95`

```
`cd web && python3 -m http.server 8765`，浏览器打开 `http://***REDACTED***:8765/`：① 策略台（含 `Proof passed`）② 拦截台（选操作→过闸门→红/绿/黄）③ 审计台（本地 SHA-256 封签、链式相连）。
```

#### 修复建议

Move credentials to environment variables or a secret management service. Use configuration files that are not committed to version control.

<a id="finding-68"></a>

### [68] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:171–171 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: " + o. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:171`

```
const canon = "factseal-gate/v1|op=" + op + "|amount_cents=" + cents + "|pii=" + (pii?1:0);
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-69"></a>

### [69] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:177–177 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: '+s. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:177`

```
'<div class="rc-head">判定收据 <span>v1:'+seal.slice(0,12)+'</span></div>'+
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-70"></a>

### [70] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:178–178 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: '+o. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:178`

```
'<div class="rc-meta">'+op+' '+yuan+'元'+(pii?' · PII':'')+' → <b class="t-'+CLS(code)+'">'+tag+'</b></div>'+
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-71"></a>

### [71] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | web/index.html:185–185 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: "+s. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:185`

```
tr.innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"</td><td class='seal'>v1:"+seal.slice(0,12)+"</td><td class='prev'>"+(prev==="GENESIS"?"GENESIS":prev.slice(0,12))+"</td>";
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-72"></a>

### [72] Potential XSS vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | XSS |
| CWE | CWE-79 |
| 影响行 | web/index.html:185–185 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"</td><td class='seal'>v1:"+seal.slice(0,12)+"</td><td class='prev'>"+(prev==="GENESIS"?"GENESIS":prev.slice(0,12))+. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `web/index.html:185`

```
tr.innerHTML = "<td>"+seq+"</td><td>"+op+" "+yuan+"元 "+(pii?"PII":"")+"</td><td class='t-"+CLS(code)+"'>"+tag+"</td><td class='seal'>v1:"+seal.slice(0,12)+"</td><td class='prev'>"+(prev==="GENESIS"?"GENESIS":prev.slice(0,12))+"</td>";
```

#### 修复建议

Sanitize and encode output. Use textContent instead of innerHTML.

<a id="finding-73"></a>

### [73] Potential path traversal vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/cli/tests/golden_decisions.rs:20–20 |
| 来源 | RULE_AI |

#### 概述

User input is used in file path operations without proper validation. Path traversal allows attackers to access files outside the intended directory.

**漏洞代码** — `crates/cli/tests/golden_decisions.rs:20`

```
let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/golden_decisions.csv");
```

#### 修复建议

Validate and normalize file paths. Use an allowlist of permitted paths. Reject paths containing '../' or absolute paths.

<a id="finding-74"></a>

### [74] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | crates/core/src/cmdguard.rs:29–29 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: ' || c. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `crates/core/src/cmdguard.rs:29`

```
cmd.split(|c| c == ';' || c == '&' || c == '|' || c == '\n')
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-75"></a>

### [75] Potential SQL injection vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | SQL_INJECTION |
| CWE | CWE-89 |
| 影响行 | crates/core/src/lib.rs:133–133 |
| 来源 | RULE_AI |

#### 概述

Pattern matched: ' || c. User input appears to flow into a dangerous operation without proper sanitization.

**漏洞代码** — `crates/core/src/lib.rs:133`

```
} else if (c == '.' || c == ',')
```

#### 修复建议

Use parameterized queries (PreparedStatement) instead of string concatenation.

<a id="finding-76"></a>

### [76] Potential path traversal vulnerability

| 字段 | 值 |
| --- | --- |
| 严重级 | critical |
| 置信度 | high |
| 分类 | PATH_TRAVERSAL |
| CWE | CWE-22 |
| 影响行 | crates/core/tests/rule_parity.rs:20–20 |
| 来源 | RULE_AI |

#### 概述

User input is used in file path operations without proper validation. Path traversal allows attackers to access files outside the intended directory.

**漏洞代码** — `crates/core/tests/rule_parity.rs:20`

```
let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lean/parity_table.csv");
```

#### 修复建议

Validate and normalize file paths. Use an allowlist of permitted paths. Reject paths containing '../' or absolute paths.
