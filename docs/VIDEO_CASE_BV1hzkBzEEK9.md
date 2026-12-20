---
title: 借面向 Agent 的 JSON 数据库强化 factseal 的结构化事实契约
date: 2026-12-20
type: 视频借鉴判决
project: factseal
source: https://www.bilibili.com/video/BV1hzkBzEEK9
source_id: bili:BV1hzkBzEEK9
status: 评估完成
decision: 部分采纳
implemented: false
evidence:
  - /Users/qiaopengjun/Library/Mobile Documents/com~apple~CloudDocs/ObsidianMain/20-WIKI/视频笔记/面向Agent的JSON数据库-开发笔记.md
  - /Users/qiaopengjun/Library/Mobile Documents/com~apple~CloudDocs/ObsidianMain/10-RAW/视频逐字稿/2026-12-03_面向Agent的JSON数据库_逐字稿.md
---

# 借面向 Agent 的 JSON 数据库强化 factseal 的结构化事实契约

## 判决

**部分采纳：采纳“机器可发现、类型可依赖、读取有边界”的数据契约思想；拒绝引入 JSON2、Arrow、Parquet、SQL 类型推断和 StringView 等数据库实现。当前不改代码，仅作为后续收据/诊断/API 契约的设计依据。**

视频讨论的核心不是“把 JSON 存得更快”，而是 Agent 作为查询者时，必须获得可发现的字段、稳定的类型和受控的读取范围。这个问题与 factseal 的目标相通：Agent 或集成方不能只看到一段人类文案，而要能读取结构化结论、理解边界并独立复核。

## 视频要点

视频以 OpenTelemetry 调查场景说明三个问题：字段不可发现、类型不稳定会导致查询失败和重试、Agent 并行探索可能放大只读负载。GreptimeDB 的 JSON2 方案采用三块布局：

1. 重要路径显式声明并固定类型。
2. 预算内自动展开高频且类型稳定的字段。
3. 冲突、低频和未知内容保留在 Variant remainder 中。

Rust 贯穿 JSON 的写入、查询、读取和执行阶段，核心取舍是让确定的信息进入可依赖路径，把不确定内容圈定在可控余量中。

## 与 factseal 的映射

| 视频模式 | factseal 对应物 | 判决 |
|---|---|---|
| Schema 参与 Agent 执行 | `receipt`、`evidence.json`、API JSON、审计条目和文档中的结构化字段 | 采纳理念 |
| 高价值路径固定、类型固定 | `verdict`、`decision`、`seal`、`proven`、`assumed`、`not_covered` 等稳定收据字段 | 采纳并保持 |
| 未知内容保留在 remainder | `assumed` / `not_covered` 和诊断信息中的明确边界 | 采纳理念，不复制实现 |
| 有界自动展开 | 诊断只展示封签前缀、最近结论和有限状态字段；前端收据摘录只取固定字段 | 部分采纳，继续收紧 |
| JSON2 混合列式布局 | factseal 没有在线 JSON 数据库或列式查询引擎 | 拒绝 |
| SQL 上下文类型推断 | factseal 判定是 Rust 纯函数，不生成 SQL | 拒绝 |
| Arrow / Parquet / StringView 优化 | 当前瓶颈不是列式扫描或字符串重排 | 拒绝 |

## 采纳内容

### 1. 把收据当作机器契约

后续扩展收据或 API 时，优先保留稳定字段和明确类型，避免让 Agent 从自然语言中猜测结论。至少应继续保证：

- `verdict` 只使用 `allow` / `block` / `review` 等稳定枚举值。
- `decision` 保留人可读原因，但不能替代机器字段。
- `seal`、`proven`、`assumed`、`not_covered` 保持可解析结构。
- 新增字段只增不改旧字段语义；需要破坏性变化时升级版本。

这与项目已有的收据、三端同源和诚实矩阵一致，不需要改变判定内核。

### 2. 对诊断和前端读取设置预算

视频把“有价值的字段展开”与“未知内容保留”分开。对 factseal，应继续限制前端和诊断读取范围：

- 只渲染状态、结论、原因、封签前缀和收据固定摘要。
- 不把完整请求体、凭据、PII 或内部对象倾倒给前端。
- 详情展开仍来自已有 WASM/服务端结果，前端不重新推导判定。

### 3. 把不确定性显式分栏

视频的 remainder 体现了“保留但不假装已结构化理解”。factseal 可继续用 `assumed` 和 `not_covered` 表达相同纪律：未知规则现实正确性、客户端是否绕过钩子、工具链缺陷等内容必须保留为边界，不得被 UI 文案包装成证明结论。

## 不采纳内容

- 不引入 JSON2 或新的数据库存储层。factseal 的核心是执行前判定、封签和审计，不是海量 Agent trace 查询。
- 不把 SQL 类型推断引入判定路径。判定必须继续由 Rust 纯函数和现有策略模型给出。
- 不为视频中的 Arrow / Parquet / StringView 优化增加抽象或依赖。当前没有证据表明它们解决本项目的实际瓶颈。
- 不因为“Agent 需要查询”而新增遥测、远端采集或前端业务算法，继续遵守零遥测和纯壳约束。

## 后续建议

| 优先级 | 建议 | 状态 | 验收方向 |
|---|---|---|---|
| P1 | 在 API/收据文档中明确字段类型、枚举值和版本兼容规则 | 建议 | 文档字段表与现有 JSON 输出一致 |
| P1 | 为诊断信息建立固定字段白名单 | 已有基础，待核对 | 白名单覆盖字段；无凭据、PII、请求体 |
| P2 | 如未来开放 Agent 查询审计数据，先提供 schema discovery，再开放有界只读查询 | 仅触发条件 | 查询字段、行数、时间范围和并发均有上限 |

## 翻案条件

只有当 factseal 新增在线审计数据查询、面向 Agent 的大量 trace 检索，且实测瓶颈来自 JSON 路径扫描、列式读取或并发只读放大时，才重新评估 JSON2/列式布局相关技术。届时先做基准和威胁模型，再决定是否引入，不能由视频方案直接驱动架构升级。

## 结论摘要

这条视频**能借鉴，但借鉴的是结构化事实契约和有界读取原则，不是数据库实现**。对当前 factseal 最合适的动作是保持并文档化稳定收据字段、显式三态和诚实边界；暂不新增代码、依赖、后端服务或遥测。
