# 包契约模板（PACKAGE CONTRACT · 25.2）

每个组件（见 `registry/components.toml`）应满足以下契约；`./target/debug/factseal-xtask registry-check` 机读校验关键项。

## 契约项

| 项 | 要求 |
|---|---|
| README | 该组件做什么、owner、范围、命令 |
| manifest（机读） | 在 `registry/components.toml` 登记：name/path/entry/depends_on/evidence/boundary/decommission |
| 测试/证据 | `evidence` 指向可复核的测试或证明（golden/kani/对账/单测） |
| 生产边界 | 说明该组件**能/不能**影响什么（衔接 `docs/HONESTY_MATRIX.md`、blast radius） |
| 退役/回滚 | 触及运行态时给出回滚或退役说明（衔接 `docs/DEPLOY.md`） |

## 纪律

- 改动组件须同步其 `evidence` 与生产边界；`registry_check` 校验路径可达。
- 新组件 = 新增 `[[component]]` + 上述契约，否则视为未闭环。
- 依赖方向须单向、显式（`depends_on`），`registry_check` 校验依赖 id 存在。

## 示例

```
[[component]]
name = "service"
path = "crates/service"
entry = "crates/service/src/lib.rs"
depends_on = ["core", "evidence"]
evidence = ["crates/service/tests/pg_it.rs"]
boundary = "HTTP/存储；存储与网络在服务层（非 core）"
decommission = "端点/表结构变更须迁移 + 读回校验"
```
