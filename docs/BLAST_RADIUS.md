# 组件 blast radius（权威边界 · BLAST_RADIUS）

逐组件「能破坏什么 / 不能破坏什么 / 证明边界」（12.12 / R-LEAN-2，源自 percolator-lean 的 blast radius 纪律）。机读：`proofs/blast_radius.json`；校验：`./target/debug/factseal-xtask blast-radius`；组件清单：`registry/components.toml`。

| 组件 | 能破坏什么 | 不能破坏什么 | 证明边界 |
|---|---|---|---|
| core | 判定结果、canonical | 网络/存储/外部、他组件内存 | 纯函数核，无 I/O；Kani+Lean+对账 |
| evidence | 封签/审计链一致性 | 判定逻辑、网络/存储 | 哈希链结构；无网络 |
| cli | 宿主命令/文件/数据流（若 guard 失效） | 远程服务端、他进程内存 | 进程内 guard（启发式）+ 判定 |
| web-wasm | 浏览器内判定/封签展示 | 服务端/存储、宿主 OS | WASM 纯壳；判定复用 core |
| service | HTTP 判定/审计/策略/配置/workflow、其存储数据 | core 判定语义、跨租户数据 | 服务层；存储/网络在此；样例对账+演练 |
| sdk | 客户端调用/解析 | 服务端/存储、判定逻辑 | 传输适配；不承载判定 |
| lean | （仅）规格层建模正确性 | 运行时代码执行、网络/存储 | 独立规格，不运行 |

> 纪律：这是**权威边界**，不是「组件可被任意替换字节码仍成立」的定理；边界随组件变更须同步更新（见 `docs/CHANGE_ROUTING.md`）。
