import GateSpec

open FactSeal.Gate

def opTypes : List OpType := [.refund, .export, .dbDelete, .deviceCmd, .other]
def amounts : List Int := [-5000001, -1000000, -1, 0, 999999, 1000000, 1000001, 5000000]
def piis : List Bool := [false, true]

def opTypeStr : OpType → String
  | .refund => "refund"
  | .export => "export"
  | .dbDelete => "db_delete"
  | .deviceCmd => "device_cmd"
  | .other => "other"

def verdictStr : Verdict → String
  | .allow => "allow"
  | .block _ => "block"
  | .review _ => "review"

def main : IO Unit := do
  IO.println "op_type,amount_cents,contains_pii,verdict"
  for t in opTypes do
    for a in amounts do
      for p in piis do
        let v := decide { opType := t, amountCents := a, containsPii := p }
        IO.println s!"{opTypeStr t},{a},{p},{verdictStr v}"
