import GateSpec

open FactSeal.Gate

/-- 事实维度穷举（10.2）：对 4 个 Bool 事实做 2^4=16 全组合，只调用规格 `verdictOf`。 -/
def bools : List Bool := [false, true]

def vstr : Verdict → String
  | .allow => "allow"
  | .block _ => "block"
  | .review _ => "review"

def main : IO Unit := do
  IO.println "catastrophic_rm,pipe_to_shell,secret_read,git_destructive,verdict"
  for a in bools do
    for b in bools do
      for c in bools do
        for d in bools do
          let f : CmdFacts :=
            { catastrophicRm := a, pipeToShell := b, secretRead := c, gitDestructive := d }
          IO.println s!"{a},{b},{c},{d},{vstr (verdictOf f)}"