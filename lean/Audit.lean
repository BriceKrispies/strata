/-
The gate's Lean audit (D-8700). Lean, not the gate's lexer, finds every declaration of a Strata
module whose doc comment says Verifies:, and prints one AUDIT line per declaration: its name,
module, doc comment, statement and axioms, and the checks of the Witness: and Broken: it names.
-/
import Strata
import Lean

open Lean Meta Elab Command

/-- The arity of a statement: its leading binders, hypotheses included. -/
def auditArity : Expr → Nat
  | .forallE _ _ b _ => auditArity b + 1
  | _ => 0

/-- The name after `key` on a line of the doc comment. -/
def auditDocName (doc key : String) : Option Name :=
  (doc.splitOn "\n").findSome? fun line =>
    let t := line.trimAscii.toString
    if t.startsWith key then some (t.drop key.length).trimAscii.toString.toName else none

/-- A witness applies the theorem to every argument, hypotheses included, with no variable left free,
and states a closed proposition: so the hypotheses hold of at least one concrete case. -/
def auditWitness (thm w : Name) : MetaM String := do
  let some info := (← getEnv).find? w | return s!"{w} does not exist"
  let some value := info.value? (allowOpaque := true) | return s!"{w} has no proof term"
  if info.type.isForall then return s!"{w} states a proposition with binders, not a concrete case"
  let n := auditArity (← getConstInfo thm).type
  let full := value.find? fun e => e.isAppOf thm && e.getAppNumArgs ≥ n && !e.hasLooseBVars
  return if full.isSome then "" else s!"{w} does not apply {thm} to all {n} arguments with none free"

/-- A broken variant proves a negation over a definition the theorem's statement also uses. -/
def auditBroken (thm b : Name) : MetaM String := do
  let some info := (← getEnv).find? b | return s!"{b} does not exist"
  let some p := info.type.not? | return s!"{b} does not state a negation"
  let mine := (← getConstInfo thm).type.getUsedConstants.filter (`Strata).isPrefixOf
  return if p.getUsedConstants.any mine.contains then "" else s!"{b} shares no Strata definition with {thm}"

def auditCheck (thm : Name) (key : String) (doc : String) (check : Name → Name → MetaM String) : CommandElabM Json := do
  let some w := auditDocName doc key | return Json.null
  let problem ← liftTermElabM (check thm w)
  let axioms ← if ((← getEnv).find? w).isSome then collectAxioms w else pure #[]
  return Json.mkObj [("name", toJson w.toString), ("problem", toJson problem),
    ("axioms", toJson ((axioms.map (·.toString)).qsort (· < ·)))]

run_cmd do
  let env ← getEnv
  let mut rows : Array (String × Json) := #[]
  for (name, info) in env.constants.toList do
    let some idx := env.getModuleIdxFor? name | continue
    let some mod := env.header.moduleNames[idx.toNat]? | continue
    unless (`Strata).isPrefixOf mod do continue
    let some doc ← findDocString? env name | continue
    unless (doc.splitOn "Verifies:").length > 1 do continue
    let axioms ← collectAxioms name
    let statement ← liftTermElabM do return (← ppExpr info.type).pretty 100000
    let user := (privateToUserName? name).getD name
    let row := Json.mkObj [("name", toJson user.toString), ("module", toJson mod.toString),
      ("doc", toJson doc), ("statement", toJson statement),
      ("axioms", toJson ((axioms.map (·.toString)).qsort (· < ·))),
      ("witness", ← auditCheck name "Witness:" doc auditWitness),
      ("broken", ← auditCheck name "Broken:" doc auditBroken)]
    rows := rows.push (user.toString, row)
  for (_, row) in rows.qsort (·.1 < ·.1) do
    IO.println s!"AUDIT {row.compress}"
