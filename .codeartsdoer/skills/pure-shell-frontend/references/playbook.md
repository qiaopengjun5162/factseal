# Playbook（CSP / SRI / 静态检查 / 门禁）

## CSP meta 模板
```html
<meta http-equiv="Content-Security-Policy"
      content="default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self' http://127.0.0.1:* http://localhost:*; img-src 'self' data:; object-src 'none'; base-uri 'self'">
```
- 运行 WASM：`script-src` 需 `'wasm-unsafe-eval'`。
- 只读 fetch 后端：`connect-src` 列来源（生产收紧，不要 `*`）。
- 无外部资源时可去掉相应指令。

## SRI（sha384）
```bash
h=$(openssl dgst -sha384 -binary app.js | openssl base64 -A)
# <script type="module" src="app.js" integrity="sha384-$h"></script>
```

## 静态检查脚本骨架（Node）
```js
import { readFileSync } from "node:fs";
const BAD = [["crypto.subtle","自算哈希"],["prevSeal","维护审计链"],["/v1|op=","自拼 canonical"]];
function check(name, html) {
  let bad = 0;
  for (const [needle, why] of BAD) if (html.includes(needle)) { console.error(name, why); bad++; }
  if (!html.includes("Content-Security-Policy")) { console.error(name, "缺 CSP"); bad++; }
  return bad;
}
// 遍历页面 + 外部资源 SRI 计数（www 页面 integrity="sha384- 至少 N 处）
process.exit(bad ? 1 : 0);
```

## 负向样本（gate 能红）
- 在页面写入 `crypto.subtle` → 自算哈希命中，失败。
- 删除 `<meta CSP>` → 缺 CSP，失败。
- 去掉外部资源的 `integrity` → SRI 不足，失败。

## 门禁接线
```toml
[[gate]]
name = "pure-shell"
cmd  = "node web/pure_shell_check.mjs"
stage = "ci"
required = true
```
配套 `coverage.toml` 登记负向样本（“注入 crypto.subtle/删 CSP/去 SRI → 应失败”）。

## 纪律
- 业务逻辑（判定/封签/审计链/canonical）只能在 `core`/后端；前端只渲染与调用。
- 每页 CSP、每个外部资源 SRI；新页面同样纳入静态检查。
- 跨域靠后端 CORS 与来源白名单；前端 CSP/SRI 不能替代后端鉴权。
