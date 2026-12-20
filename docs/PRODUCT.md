# 产品与用户分层（单一事实源）

> 本表是「**谁、用什么入口、能做什么、不适用什么**」的唯一事实源。README / USER_GUIDE / FAQ / Web 引导**只引用，不复制**。
> 角色不是按“技术/非技术”贴标签，而是按**任务**选择入口。

## 1. 分层矩阵

| 角色 | 典型任务 | 首选入口 | 首个可见效果 | 能做 | 不适用 |
|---|---|---|---|---|---|
| **A1 Rust 开发者** | 嵌入自有 Agent/服务 | CLI `factseal decide` / `factseal-core` | 终端 `BLOCK` + 封签 | 本地判定、收据、SDK | 规则设计本身 |
| **A2 DevOps / SRE** | 上线前拦截留痕 | CLI / HTTP + MCP | `/decide` block、`/audit` 校验 | 部署、配凭证/授权、接网关 | 主机加固（部署方） |
| **A3 AI 平台/工具链** | 给 Agent 加执行前钩子 | MCP（stdio）`factseal mcp` | Agent 收 `isError=true` 停 | 非 Allow 一律阻断、给收据 | 模型训练/推理 |
| **B1 合规官 / 风控** | 复核“为什么拦/放” | Web 三态可视化 + 时间线 | 红/黄/绿卡 + 命中原因 | 查看判定、导出收据、核对策略 | 写代码/命令 |
| **B2 业务/演示观众** | 快速理解价值 | Web 首页「▶ 自动演示」 | 首张红色拦截卡 | 一键演示、看三态/链 | 生产配置/运维 |

> 说明：B 类用户不需要安装或读懂 Rust；A 类用户不需要 Web。**两条轨互不依赖**（见 `QUICKSTART.md`）。

## 2. 每个入口的边界

- **CLI**：最全能力（decide/receipt/guard/demo/policy/audit），适合自动化与脚本。
- **HTTP 服务**：生产权威判定；默认 PostgreSQL + credential + Capability；必须置于 TLS 网关之后。
- **MCP**：执行前钩子，非 Allow（含 Review）一律 `isError=true`，交人工复核。
- **Web（Rust→WASM 纯壳）**：只渲染与调用，不做业务判定；无网络也可用。

## 3. 不适用场景（诚实）

- 本产品**不证规则本身合法**（归合规官/法务）；
- 命令/数据流/文件护栏为**启发式规则层**，不构成形式化保证；
- 不替代主机加固、WAF、身份提供商（见 `DEPLOYER_HARDENING.md`）；
- 非技术**专用简化视图**为 P2 预留（本次仅提供引导与 Web 演示）。

## 4. 引用关系

`README*` / `QUICKSTART.md` / `docs/USER_GUIDE.md` / `docs/FAQ.md` / `web/index.html` 引导区均引用本表；修改分层请只改本文件并同步链接。

## 5. 中英入口对照 / Bilingual entry map

| 中文 | English |
|---|---|
| 技术轨：`just doctor && just demo`，查看 `BLOCK` / `ALLOW` / `REVIEW` 与审计链 | Technical path: run `just doctor && just demo` and inspect `BLOCK` / `ALLOW` / `REVIEW` plus the audit chain |
| 非技术轨：`just web-serve`，点击「自动演示」 | Non-technical path: run `just web-serve` and click “Auto demo” |
| `ALLOW` 放行；`BLOCK` 拦截；`REVIEW` 转人工复核 | `ALLOW` permits; `BLOCK` stops; `REVIEW` requires human review |

两种语言的入口、命令和三态含义必须保持等价；详细角色分层仍以本表为准。
