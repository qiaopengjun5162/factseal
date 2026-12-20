import Lake
open Lake DSL

-- 合规闸门的 Lean 独立规格与穷举对账生成器。刻意零依赖（不引 Mathlib/Batteries/aesop），
-- 让断网也能 `lake build` 复核。规格只描述判定语义，不引用任何 Rust 代码。
package «factseal-rules»

@[default_target]
lean_lib GateSpec

@[default_target]
lean_exe parity where
  root := `Parity

@[default_target]
lean_exe cmdparity where
  root := `CmdParity
