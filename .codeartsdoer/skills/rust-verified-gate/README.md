# rust-verified-gate

> 作者 / Author: **Paxon Qiao** · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · 仓库 / Repo: [factseal](https://github.com/qiaopengjun5162/factseal)

构建「用 Rust 实现、可形式化验证的执行前合规/安全闸门」的 skill，沉淀自鉴真·合规闸门（FactSeal Gate）项目。

## 它帮你做什么
- 把「AI/程序执行敏感操作前的判定」做成**纯函数内核 + 三态 fail-closed**。
- 用**测试 + Kani + Lean 三层验证网**给出可证明的保证。
- 一份核心**多 target**，同时供 CLI / MCP / Web(WASM) 使用且三端一致。
- **版本化封签 + 追加式审计链**，任何人可重算复核。

## 适用
合规闸门、权限/风控前置校验、任何需要「不可绕过 + 可证明 + 跨端一致 + 可复核」的判定。

## 结构
```
SKILL.md                               主流程与不变量
references/three-layer-verification.md 测试 / Kani / Lean 三层细节
references/pitfalls.md                 踩坑清单（先读）
references/templates.md                可复制骨架
```

## 使用
当任务涉及「用 Rust 做执行前判定 / 合规拦截 / 形式化保证 / 同一判定跨 CLI-MCP-Web」时触发本 skill，按 `SKILL.md` 工作流推进。
