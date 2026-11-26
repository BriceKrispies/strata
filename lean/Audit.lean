/-
The gate's Lean audit (D-8700). Lean, not the gate's lexer, finds every declaration of a Strata
module whose doc comment says Verifies:, and prints one AUDIT line per declaration with its name,
module, doc comment and the axioms it depends on.
-/
import Strata
import Lean

open Lean Elab Command in
run_cmd do
  let env ← getEnv
  let mut rows : Array (String × Json) := #[]
  for (name, _) in env.constants.toList do
    let some idx := env.getModuleIdxFor? name | continue
    let some mod := env.header.moduleNames[idx.toNat]? | continue
    unless (`Strata).isPrefixOf mod do continue
    let some doc ← findDocString? env name | continue
    unless (doc.splitOn "Verifies:").length > 1 do continue
    let axioms ← collectAxioms name
    let user := (privateToUserName? name).getD name
    let row := Json.mkObj [("name", toJson user.toString), ("module", toJson mod.toString),
      ("private", toJson (isPrivateName name)), ("doc", toJson doc),
      ("axioms", toJson ((axioms.map (·.toString)).qsort (· < ·)))]
    rows := rows.push (user.toString, row)
  for (_, row) in rows.qsort (·.1 < ·.1) do
    IO.println s!"AUDIT {row.compress}"
