---
name: ops-change-safety
description: 为「会改变运行状态」的运维动作（数据库迁移、升级、发布、回滚）建立 fail-closed 安全链：部署 manifest 单一事实源、preflight 多闸准入、DRY 彩排（生产零变更证据）、事后读回校验、产物↔来源↔证明三方绑定（certify-strict）、只读 monitor/canary。Use when the user wants to (1) prevent unsafe deploys/migrations/upgrades, (2) require reviewed-commit + artifact digest + proof binding before apply, (3) rehearse changes dry-run before touching prod, (4) verify by read-back and roll back safely. Triggers on "上线前检查", "preflight", "DRY 预演", "发布/回滚安全", "migrate safely", "certify strict", "deploy manifest", "read-back verification", "monitor canary".
metadata:
  id: "9b2e4c1d-3a5f-4d6b-8c7e-2f1a0b9c8d7e"
  version: "1.0.0"
  author: "Paxon Qiao"
  author_email: "qiaopengjun0@gmail.com"
  github: "https://github.com/qiaopengjun5162"
  repository: "https://github.com/qiaopengjun5162/factseal"
  license: "Apache-2.0"
---

# Ops Change Safety（改状态运维安全链）

## Overview

任何会改变运行状态的运维动作（`migrate` / `upgrade` / `release` / `rollback`）都必须先过一条 **fail-closed 安全链**：单一 manifest → preflight 多闸 → DRY 彩排 → 执行 → 读回校验 →（必要时）回滚；并给出只读 monitor/canary。任一闸失败或“无法判定”即中止，绝不默认放行。

## 落地步骤

1. **deploy manifest（单一事实源，JSON）**：记录 `env` / `commit`(reviewed SHA) / `artifact`+`artifact_sha256` / `storage`+连接信息 / `addr` / `health` 路径 / `backup_dir` / `rollback` 脚本。启动与部署只读这一份。
2. **preflight 准入（多闸，fail-closed）**：① manifest 结构合法；② `manifest.commit == HEAD`（reviewed-commit 准入）；③ 构建来源/证明收据新鲜（provenance + proof receipt verify）；④ 备份目录可写；⑤ 对应操作脚本存在；⑥ 任一无法判定 → 失败。
3. **DRY 彩排**：不改任何生产状态；记录“计划步骤 + preflight 结果 + 生产零变更指纹（前后一致）”，产出彩排报告；不过则不部署。
4. **执行 + 读回校验**：动作后读回关键状态（健康/就绪/审计链/数据校验），不符即中止并按 rollback 处理。
5. **certify-strict（三方绑定，默认严格）**：产物 sha256 ↔ provenance(源码/Cargo.lock/工具链/registry 摘要) ↔ 证明收据(source_hash) 必须一致；来源不明或无收据 → 拒绝发布（debug 环境可标注放行）。
6. **只读 monitor / canary（permissionless）**：仅 GET 健康/就绪/告警/指标；不写数据、不带特权键；供任何人巡检。

## 纪律
- 失败语义处处 fail-closed：缺文件/不匹配/无法判定 → 中止，绝不降级放行。
- 钩子/脚本可被绕过，故 CI 与部署流水线须无条件执行同一 preflight。
- manifest / preflight / certify 相关文件设 CODEOWNERS；在隔离、无 secrets 的 Runner 跑 PR 校验。

## Resources
- `references/playbook.md`：manifest 样例、preflight 六闸脚本骨架、DRY/读回/certify-strict、monitor/canary、回滚与陷阱。
