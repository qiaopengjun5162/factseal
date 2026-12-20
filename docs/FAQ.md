# 常见问题（FAQ）

> 定位：面向**使用者**的问答（怎么上手、结论怎么看、怎么反馈、隐私边界）。
> 与 `docs/TROUBLESHOOTING.md` 分工：**技术排障**（安装/构建/运行报错）以 TROUBLESHOOTING 为权威；
> 本 FAQ 只做「问题 + 简短答案」，深入细节**链接过去**，不复制正文。
> 工程取舍/踩坑经验见 [`EXPERIENCE.md`](EXPERIENCE.md)；用户角色与入口见 [`PRODUCT.md`](PRODUCT.md)。

## Bilingual quick entry

- 中文：技术人员运行 `just doctor && just demo`；非技术用户运行 `just web-serve` 后点击「自动演示」。
- English: technical users run `just doctor && just demo`; non-technical users run `just web-serve` and click “Auto demo”.
- `ALLOW` = 放行 / permits；`BLOCK` = 拦截 / stops；`REVIEW` = 人工复核 / human review。

## 1. 上手

**Q：我是第一次用，最短路径是什么？**
A：看 [`PRODUCT.md`](PRODUCT.md) 选角色入口。
技术人员：`just doctor && just demo`（约 3 分钟看到 BLOCK/ALLOW/审计链）。
非技术：`just web-serve` 打开页面，点「▶ 自动演示」看首张红色拦截卡。
详见 [`../QUICKSTART.md`](../QUICKSTART.md)。

**Q：需要装数据库吗？**
A：桌面演示不需要；**生产默认 PostgreSQL**，本地/离线演示可用 SQLite（`FACTSEAL_STORAGE=sqlite`，仅演示，不进生产）。见 [`DEPLOY.md`](DEPLOY.md)。

## 2. 判定结论

**Q：allow / block / review 分别是什么意思？**
A：`allow` 放行；`block` 拦截；`review` 转人工复核（**不等于放行，也不等于拦截**）。三者都带封签与收据。

**Q：为什么说“证明过”却还会被绕过？**
A：我们证明的是「规则定好后，实现忠实、执行无漏、代码健壮」，**不证规则本身合法**；命令行/数据流护栏是启发式规则层，可被新变体绕过。见 [`HONESTY_MATRIX.md`](HONESTY_MATRIX.md)。

**Q：负金额/异常输入会怎样？**
A：一律 `review`（fail-closed），绝不默认放行。

## 3. 反馈

**Q：遇到问题或想提需求去哪说？**
A：GitHub Issues（bug/feature/question 三类模板）。页面右上「复制诊断信息」可附上环境（**不含敏感数据**）。可选邮箱反馈地址目前为 **TBD**，暂以 Issues 为准。

**Q：多久会回复？**
A：不承诺硬 SLA；处理流程见 [`../CONTRIBUTING.md`](../CONTRIBUTING.md)。

## 4. 隐私

**Q：会采集我的数据吗？**
A：**不会。默认零遥测、完全不采集**，无 opt-in、无聚合、无远端发送。见 [`PRIVACY.md`](PRIVACY.md)。

**Q：我可以离线用吗？**
A：可以。判定核零依赖，Web 为本地 WASM，无需联网。

## 5. 部署与运维（深链）

- 安装/构建/运行报错 → [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md)
- 部署与 TLS → [`DEPLOY.md`](DEPLOY.md)
- 升级/回滚/备份 → [`OPERATIONS.md`](OPERATIONS.md)

> 归属规则：技术排障 → TROUBLESHOOTING；理解/流程/隐私 → 本 FAQ；工程取舍/踩坑 → EXPERIENCE。
