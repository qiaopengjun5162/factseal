# 完整性与信任分开报（trust-report）规格

来源：encypher-c2pa-cli 1.11.1（2026-12-28 发布，动态转述，未逐行核验上游实现，只借分开报形状，不引依赖、不复制代码）。它把 integrity 与 trust 分成两个字段，并明说离线时 freshness 只能是 unknown，因为内置信任快照有固定日期、从不联网更新。

人话：文件没被改过（完整性）和签名者可信（信任）是两件事，不能合成一个 trusted。结论是按哪天的信任名单判的，必须写出来；名单过期，结论降级。

## 验收标准

1. 完整性与信任分开字段：integrity（pass/fail/unknown）与 trust（trusted/untrusted/unknown）各自必填合法值；只给合并结论不给两字段的记录拒绝。
2. 判定器具名带版本：validator 与 validator_version 均非空，缺一拒绝。
3. policy 具名：所选 policy 非空，缺失拒绝（同一文件不同 policy 结论可不同，不写 policy 的结论不可复现）。
4. 信任快照日期必填：trust_snapshot_date 与 evaluated_on 均为合法 YYYY-MM-DD，快照日期晚于判定日期拒绝。
5. 快照过期降级：快照年龄超过声明的 max_snapshot_age_days 时，结论只能是 stale_trust_snapshot（按旧名单判定）；仍宣称 trusted 拒绝。max 必须为正数显式声明。
6. 离线 freshness 只能 unknown：未联网核查（online_freshness_checked=false）却宣称 freshness=fresh 拒绝。
7. 结论不高于证据：integrity 非 pass 或 trust 非 trusted 时宣称 trusted 拒绝；integrity=pass、trust=unknown 时结论至多 integrity_only。
8. 空集、空 id、重复 id 拒绝；问题逐条点名 id。

## 边界

纯校验：不解析 C2PA 文件、不执行验签、不维护信任名单、不联网。接真实解析与回执生成是后续缺口。
