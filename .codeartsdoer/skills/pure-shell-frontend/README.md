# pure-shell-frontend

> 作者 / Author: **Paxon Qiao** · GitHub: [@qiaopengjun5162](https://github.com/qiaopengjun5162) · 仓库 / Repo: [factseal](https://github.com/qiaopengjun5162/factseal)

让前端保持「纯壳」：**业务判定/封签/审计只在内核**，页面只渲染与调用；并用 **CSP + SRI + 静态断言**把这套纪律做成能红的 CI 门禁。

## 何时使用
- 前端不应承载业务算法（判定、封签、canonical、审计链）。
- 想用 CSP/SRI 加固页面，并证明“外部资源已被固定摘要”。
- 想让“前端偷偷写了业务逻辑”在 CI 里被拦下（静态断言能红）。

## 组成
| 项 | 要求 |
|---|---|
| CSP | 每页 `<meta http-equiv="Content-Security-Policy">`；WASM 需 `'wasm-unsafe-eval'`；fetch 后端用 `connect-src` 白名单 |
| SRI | 外部 `<script>/<link>` 带 `integrity="sha384-…"` |
| 静态检查 | Node 脚本：CSP 存在 + SRI 计数 + 无业务算法特征（`crypto.subtle`/自拼 canonical/`prevSeal`） |
| 门禁 | `gates.toml[pure-shell]` stage=ci required=true；负向样本进 `coverage.toml` |

## 禁止特征（示例）
- `crypto.subtle`（前端自算哈希）
- 自拼 canonical（如 `xxx/v1|op=` 之类）
- 维护审计链（如 `prevSeal`）

## 快速自检
```bash
node web/pure_shell_check.mjs      # 期望 ok；注入一个违规特征应变红
```

## 诚实边界
- CSP/SRI 是交付层加固，不保证后端正确；跨域依赖后端 CORS 与来源白名单。
- 静态检查只证明“页面未见业务算法特征”，不等于形式化证明。

## 资源
- `references/playbook.md`

## 许可
见 `LICENSE.txt`。
