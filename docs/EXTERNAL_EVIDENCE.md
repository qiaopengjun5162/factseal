# 外部佐证：Rust 基金会圆桌（memory safe≠secure / 只保安全底线 / 形式化验证）

> 记录来自 Rust 中文社区圆桌的**外部观点**，用于支撑 factseal 的立论与诚实边界。**只借观点，不借代码**（座谈无幻灯片/无开源实现）。
> 来源：https://www.bilibili.com/video/BV1B8k6zAEPj/ （bili:BV1B8k6zAEPj）；逐字稿：vault `10-RAW/音视频转写/BV1B8k6zAEPj/transcript.txt`。
> 讲者：Rebecca Rumbul（Rust Foundation CEO）、Jack Kui（Rust Foundation 工程师）、张汉东、Allen Wyma。

## 三条可用佐证
1. **memory safe ≠ secure**（~17:24）：常被外界混淆"内存安全=安全"。Rust 只解决内存安全，逻辑正确、无安全 bug、安全实践仍要自己做。
   - 对 factseal：支撑"Ai 生成/执行 ≠ 合规，必须在执行前过闸门判定"。
2. **Rust 只给安全底线，不保证业务逻辑正确**（~19:29 / 20:08）：语言层面能保证的是安全底线，业务逻辑正确性不在其内。
   - 对 factseal：与我们"只证实现忠实/执行无漏，**不证规则本身合法**"的诚实边界一致（见 `THREAT_MODEL.md`）。
3. **AI 生成代码需形式化验证；编译器验证廉价、不耗 LLM token**（~14:10 / 19:39）。
   - 对 factseal：支撑我们采用 Lean 独立规格+穷举对账、Kani 离线预跑（不消耗大模型 token）的选型合理性。

## 使用建议
- 答辩/Word 引用这三点作为外部背书，比自证更有说服力；强调"我们边界划得准"（只证实现忠实，不证规则合法）。
- 不移植：圆桌为座谈，无代码/幻灯片可复制；不属于可搬实现。

## 判决记录
见 vault 案例：`20-WIKI/案例库/factseal/2026-12-19-Rust圆桌-AI生成代码形式化验证-外部佐证.md`（判决：部分采纳—叙事/边界佐证采纳，无代码移植）。
