# START HERE · 给新会话 / 码道读我

如果你是在 `factseal` 项目里新开的会话，**先读这一份**，再读 `HANDOFF.md`、`README.md`、`docs/ARCHITECTURE.md`，即可无缝接手。

## 一句话背景
我在参加「软件谷首届 OPC 黑客松」，命题「AI + 安全可信」，作品「鉴真 · FactSeal」，代码即本仓库（Rust workspace）。

## 现状
- 定位：给 AI / 数据平台的每条结论打「可复核的事实封签」——原始字节落盘 + 哈希存证 + 按规则核验「声明 vs 实际」，结论可被第三方重算。
- 叙事钩子：AI 会在 0 字节文档上「编」出「数据条数 382」——我们要回答：**它说的和它给的，是不是一回事？而且你自己能验。**
- 结构：`crates/core`（纯判定，无 IO）/ `crates/evidence`（存证，现 FNV-1a 占位）/ `crates/cli`（check / seal / verify）。
- 已完成：骨架可跑，`cargo build / test / check / seal / verify` 全绿（9 个单测通过）。

## 下一步（请从第 1 步开始，每步展示：需求 → 改的代码 → 编译 → 运行结果）
1. `evidence::seal`：FNV-1a → **SHA-256**（接入 `sha2` crate）。
2. `core`：新增「**空值率**」规则（样例空值比例超阈值 → FAIL）。
3. 跑 `cargo run -p factseal-cli -- check samples/sample.csv` 看结论变化。

## 比赛交付（详见 HANDOFF.md）
Word 说明文档 4 章节（项目介绍 / 技术架构含「码道在开发全流程的覆盖度」/ 功能说明及截图 / 录屏含码道开发与提示词画面），文件名 `AI+安全可信-乔鹏军-xxx.docx`，微信发赛事联络员叶嘉祺。评审维度：技术架构、功能完备度、创新性、商业前景。