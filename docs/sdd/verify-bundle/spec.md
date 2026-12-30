# 结论复现包（verify bundle）

来源：science-audit issue #23 的提交形状（finding.json + verify.py 对原始文件重跑），动态转述，未逐行核验上游，只借形状。

## 已有机制（先查后建，不重复）
- assay 已有 `docs/sdd/verify_family_receipts.py`：验四项目回执封条与闸门自洽，含篡改自测。
- factseal 已有封签 `verify` / `verify_tagged` 与 proof receipt 绑定。
- 缺口：外部结论提交没有「带可执行复核程序 + 钉死原始输入 + 沙箱运行结果」这一闸门。

## Rust 还是 Python
- 闸门用 Rust：与 factseal/assay 同工具链、类型安全、确定性，不给流水线加 Python 依赖。
- 提交程序语言不限：外部报告者写 verify.py 完全可以，强制 Rust 只会抬高提交门槛。
- 执行不可信程序与语言无关：必须沙箱、断网、限时；本模块只校验包与结果，不执行代码。

## 验收
- AC-1 finding 与程序均以 SHA-256 钉死，原始输入清单非空且逐项钉哈希、不得重复。
- AC-2 宣称已复现须声明沙箱且断网，退出码与预期一致。
- AC-3 未运行/未复现/沙箱失败只记未核实，宣称可信恒拒绝。
- AC-4 程序语言不限，Python 提交合法。

## 缺口
沙箱执行器接线、finding.json 解析、assay 评级流水线消费、运行日志留档。
