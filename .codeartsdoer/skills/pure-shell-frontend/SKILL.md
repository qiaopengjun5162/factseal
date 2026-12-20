---
name: pure-shell-frontend
description: >-
  让前端保持「纯壳」：页面只做渲染与调用（WASM/core/HTTP），业务判定/封签/审计逻辑一律留在后端内核；为每个页面加 CSP、为外部资源加 SRI，并用静态断言脚本检查「CSP 存在 + SRI 到位 + 无业务算法特征」，纳入 CI 门禁（能红）。Use when a repo needs to (1) keep business logic out of the frontend, (2) harden pages with CSP/SRI, (3) prove frontend purity by a failing-capable static check, (4) wire it as a CI gate. Triggers on "纯壳", "前端无业务算法", "CSP", "SRI", "pure shell", "frontend hardening", "确保判定在后端".
metadata:
  id: "2d7f6b9a-1c3e-4f5a-8b9d-0e1f2a3b4c5d"
  version: "1.0.0"
  author: "Paxon Qiao"
  author_email: "qiaopengjun0@gmail.com"
  github: "https://github.com/qiaopengjun5162"
  repository: "https://github.com/qiaopengjun5162/factseal"
  license: "Apache-2.0"
---

# Pure Shell Frontend（纯壳前端门禁）

## Overview

把“业务逻辑只在内核、前端只渲染”落成**可机检**的纪律：每个页面有 CSP、每个外部资源有 SRI、页面不出现业务算法特征（如自算哈希、自拼 canonical、维护审计链），并用一个静态断言脚本在 CI 里强制——脚本必须**能失败**（负向样本）。

## 落地步骤

1. **业务留在内核**：判定/封签/审计链/canonical 一律在 `core`/后端；前端只展示与调用（WASM 导出、HTTP 接口）。禁止在页面里复制这些算法。
2. **每页 CSP**：`<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'unsafe-inline' [wasm-unsafe-eval]; style-src 'self' 'unsafe-inline'; connect-src 'self' [允许的来源]; object-src 'none'; base-uri 'self'">`。运行 WASM 需 `'wasm-unsafe-eval'`；只读 fetch 后端则加 `connect-src` 白名单（生产收紧）。
3. **外部资源 SRI**：对 `<script src>`/`<link href>` 加 `integrity="sha384-…"`（`shasum -a 384 … | base64`）。
4. **静态断言脚本**：遍历页面文件，检查 ①含 CSP；②外部资源带 SRI（计数达标）；③不含业务算法特征。任一不满足 → 非零退出。
5. **纳入门禁**：`gates.toml` 加 `pure-shell` gate（stage=ci, required=true），由统一运行器执行；负向样本登记到 `coverage.toml`。
6. **诚实边界**：CSP/SRI 只加固交付层；不证后端逻辑；跨域需后端 CORS 与来源白名单，不能靠前端绕过。

## 纪律
- 前端出现 `crypto.subtle` 自算哈希、自拼 canonical、维护审计链 = 违规（应调用内核/WASM）。
- 每个新页面都要 CSP；每个外部资源都要 SRI。
- 静态检查必须 `--selftest`：注入违规样例时应变红。

## Resources
- `references/playbook.md`：CSP 模板、SRI 计算、静态检查脚本骨架、禁用特征清单与门禁接线。
