/-
The gate's Lean audit (D-8700). Lean, not the gate's lexer, finds every declaration of a Strata
module whose doc comment says Verifies:, and prints one AUDIT line per declaration: its name,
module, doc comment, statement, a hash of the Strata definitions the statement rests on, its
axioms, and the checks of the Witness: and Broken: it names.
-/
import Strata.Claims
import Lean

open Lean Meta Elab Command

/-- The arguments a statement takes once definitions and lets are unfolded. A final `→ False` is
the statement of a negation, not an argument a witness can supply. -/
def auditArity (type : Expr) : MetaM Nat := do
  forallTelescopeReducing type fun xs body => do
    let body ← whnf body
    if body.isConstOf ``False && xs.size > 0 then return xs.size - 1 else return xs.size

/-- The one line of the doc comment that starts with `key`, or why there is not exactly one. -/
def auditDocName (doc key : String) : Except String (Option Name) :=
  let lines := doc.splitOn "\n"
  if lines.any (fun line => !line.startsWith key && line.trimAscii.toString.startsWith key) then
    .error s!"a {key} line of the doc comment is indented"
  else match lines.filter (fun line => line.startsWith key) with
  | [] => .ok none
  | [line] => .ok (some (line.drop key.length).trimAscii.toString.toName)
  | _ => .error s!"the doc comment has more than one {key} line"

/-- `¬ A`, or `A → False` with `A` not depending on its binder: the proposition `A`. -/
def auditNeg? (e : Expr) : Option Expr :=
  match e.not? with
  | some p => some p
  | none => match e with
    | .forallE _ a b _ => if b.isConstOf ``False && !b.hasLooseBVars then some a else none
    | _ => none

/-- A witness proves a closed proposition by applying the theorem to every argument, hypotheses
included, with no variable left free: so the hypotheses hold of at least one concrete case. -/
def auditWitness (thm w : Name) : MetaM String := do
  let some info := (← getEnv).find? w | return s!"{w} does not exist"
  let some value := info.value? (allowOpaque := true) | return s!"{w} has no proof term"
  unless ← isProp info.type do return s!"{w} is not a proof"
  let wt ← whnf info.type
  -- a concrete negation witnesses a theorem that concludes False
  let closed := match auditNeg? wt with | some p => !p.hasLooseBVars | none => !wt.isForall
  unless closed do return s!"{w} states a proposition with binders, not a concrete case"
  let n ← auditArity (← getConstInfo thm).type
  if n == 0 then return s!"{thm} takes no arguments once unfolded, so a witness shows nothing"
  let full := value.find? fun e => e.isAppOf thm && e.getAppNumArgs ≥ n && !e.hasLooseBVars
  return if full.isSome then "" else s!"{w} does not apply {thm} to all {n} arguments with none free"

/-- A broken variant proves a negation over a definition the theorem's statement uses, without
using the theorem. -/
def auditBroken (thm b : Name) : MetaM String := do
  let some info := (← getEnv).find? b | return s!"{b} does not exist"
  let some p := auditNeg? info.type | return s!"{b} does not state a negation"
  if let some v := info.value? (allowOpaque := true) then
    if v.getUsedConstants.contains thm then return s!"{b} is proved from {thm}"
  let mine := (← getConstInfo thm).type.getUsedConstants.filter (`Strata).isPrefixOf
  return if p.getUsedConstants.any mine.contains then "" else s!"{b} shares no Strata definition with {thm}"

/-- The Strata definitions reachable from `todo`, each with its type, value and constructors. -/
partial def auditVisit (env : Environment) : List Name → NameSet → Array String → Array String
  | [], _, acc => acc
  | n :: rest, seen, acc =>
    if seen.contains n || !(`Strata).isPrefixOf n then auditVisit env rest seen acc
    else
      let seen := seen.insert n
      match env.find? n with
      | none => auditVisit env rest seen acc
      | some info =>
        let body := match info with
          | .defnInfo d => [d.value]
          | .opaqueInfo d => [d.value]
          | _ => []
        let ctors := match info with | .inductInfo d => d.ctors | _ => []
        let parts := [info.type] ++ body ++ ctors.filterMap (fun c => (env.find? c).map (·.type))
        let used := parts.foldl (fun us e => us ++ e.getUsedConstants.toList) []
        auditVisit env (used ++ ctors ++ rest) seen (acc.push s!"{n}:{parts.map toString}")

/-- A hash of every Strata definition a statement rests on, through the definitions they use:
changing one changes what the theorem claims. -/
def auditDeps (env : Environment) (type : Expr) : String :=
  let acc := auditVisit env type.getUsedConstants.toList {} #[]
  s!"{("\n".intercalate (acc.qsort (· < ·)).toList).hash}"

def auditCheck (thm : Name) (key : String) (doc : String) (check : Name → Name → MetaM String) : CommandElabM Json := do
  match auditDocName doc key with
  | .error e => return Json.mkObj [("name", toJson ""), ("problem", toJson e), ("axioms", toJson ([] : List String))]
  | .ok none => return Json.null
  | .ok (some w) =>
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
    let statement ← liftTermElabM <| withOptions (fun o => (o.setBool `pp.explicit true).setBool `pp.universes true) do
      return (← ppExpr info.type).pretty 100000
    let deps := auditDeps env info.type
    let user := (privateToUserName? name).getD name
    let row := Json.mkObj [("name", toJson user.toString), ("module", toJson mod.toString),
      ("doc", toJson doc), ("statement", toJson statement), ("deps", toJson deps),
      ("axioms", toJson ((axioms.map (·.toString)).qsort (· < ·))),
      ("witness", ← auditCheck name "Witness:" doc auditWitness),
      ("broken", ← auditCheck name "Broken:" doc auditBroken)]
    rows := rows.push (user.toString, row)
  for (_, row) in rows.qsort (·.1 < ·.1) do
    IO.println s!"AUDIT {row.compress}"
  -- Every theorem of a Strata module, for the proof obligations of `crates/verification`.
  let mut theorems : Array (String × Json) := #[]
  for (name, info) in env.constants.toList do
    let .thmInfo _ := info | continue
    let some idx := env.getModuleIdxFor? name | continue
    let some mod := env.header.moduleNames[idx.toNat]? | continue
    unless (`Strata).isPrefixOf mod && !name.isInternal do continue
    let axioms ← collectAxioms name
    let user := (privateToUserName? name).getD name
    theorems := theorems.push (user.toString, Json.mkObj [("name", toJson user.toString),
      ("axioms", toJson ((axioms.map (·.toString)).qsort (· < ·)))])
  for (_, row) in theorems.qsort (·.1 < ·.1) do
    IO.println s!"AXIOMS {row.compress}"
