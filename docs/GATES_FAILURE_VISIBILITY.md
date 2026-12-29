# Gates 失败可观测性

状态：规格。背景：#81 纯文档 PR 的 `gates` 两次红（2026-12-28、
2026-12-29 重跑），main 同一提交 2026-12-22 为绿，期间 stable
工具链升版（assay #458 已确认 1.101 判据变化）。只读 API 只能看到
`Process completed with exit code 1`，看不到是哪道 required 门禁红，
定位被迫靠猜。

## 规格

- `gates` 运行器判定失败时，除既有 `FAILED: [...]` 外，在
  GitHub Actions 环境额外输出 `::error::gates FAILED: [...]`
  annotation，只读 check-runs annotations API 即可定位。
- `provenance verify` 陈旧时逐键打印存档值与当前值，并输出
  annotation；`proofs/provenance.json` 绑定 rustc 版本串，
  stable 升版必然触发 fail-closed，刷新前必须先看清当前值。
- 本地运行不输出 annotation；判定、退出码、required 集合零变化，
  不放宽任何闸门。

## 验收

- 本 PR 的 CI annotation 能指出具体失败门禁（预期含
  `provenance`，工具链版本串陈旧）。
- 按 annotation 给出的当前 rustc 版本串刷新
  `proofs/provenance.json` 后，`gates` 全绿再合并；若还有其他
  门禁红，逐项修，不绕分支保护。
