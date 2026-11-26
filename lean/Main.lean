/-
The abstract model as a program. Reads scenarios from the file named on the command line,
runs each through `Strata.step`, and prints every outcome and the final state.

The Rust kernel is run on the same scenarios and must print the same text. See
`crates/verification/src/lean.rs` for the other half and the file format.
-/

import Strata.Model
import Strata.Read

open Strata

/-- The two tenants every scenario starts from, each with an owner, an editor and two writers.
    Their fields, in field id order as the kernel's schema is:
    `0` an optional list of references that restricts the delete of an element's target;
    `1` a required string; `2` an optional integer; `3` an optional boolean;
    `4` an optional reference cleared when its target is deleted (`set-null`);
    `5` an optional reference that restricts the delete (`restrict`);
    `6` an optional integer whose default is the constant `7`;
    `7` an optional list of strings;
    `8` an optional list of references that loses an element when its target is deleted
    (`set-null`).
    The size limits are the kernel's. -/
def initialTenant (n : Nat) : Tenant :=
  { schema := [(0, { ty := .list (.ref .restrict), required := false }),
               (1, { ty := .str, required := true }), (2, { ty := .int, required := false }),
               (3, { ty := .bool, required := false }),
               (4, { ty := .ref .setNull, required := false }),
               (5, { ty := .ref .restrict, required := false }),
               (6, { ty := .int, required := false, default := .int 7 }),
               (7, { ty := .list .str, required := false }),
               (8, { ty := .list (.ref .setNull), required := false })],
    owner := n * 100,
    editors := [n * 100 + 1],
    writers := [n * 100 + 2, n * 100 + 3],
    records := [],
    nextId := 1,
    limits := Limits.kernel }

/-- The fields of the fixture schema. An `update` line names each of them, as `null` when the line
    does not, so it replaces the record (`patch` patches). -/
def fixtureFields : List FieldId := [0, 1, 2, 3, 4, 5, 6, 7, 8]

def initialWorld : World := fun x =>
  if x = 1 then some (initialTenant 1) else if x = 2 then some (initialTenant 2) else none

/-- The string without its first `n` characters. -/
def dropChars (s : String) (n : Nat) : String :=
  String.ofList (s.toList.drop n)

/-- The string without trailing spaces or carriage returns. -/
def trimEnd (s : String) : String :=
  String.ofList (s.toList.reverse.dropWhile (fun c => c == ' ' || c == '')).reverse

/-- `<count>:<rest>`, split at the first colon. -/
def splitCount (s : String) : Option (Nat × String) :=
  match s.splitOn ":" with
  | k :: rest@(_ :: _) => k.toNat?.map (fun n => (n, ":".intercalate rest))
  | _ => none

/-- `text` written `n` times. -/
def repeatStr (n : Nat) (text : String) : String :=
  String.join (List.replicate n text)

/-- A scalar or reference: `n`, `i:<int>`, `s:<text>`, `s*<count>:<text>` (the text repeated),
    `b:1`, `b:0`, `r:<id>`. -/
def parseElem (s : String) : Option Elem :=
  if s = "n" then some .null
  else if s.startsWith "i:" then (dropChars s 2).toInt?.map Elem.int
  else if s.startsWith "s*" then (splitCount (dropChars s 2)).map (fun p => .str (repeatStr p.1 p.2))
  else if s.startsWith "s:" then some (.str (dropChars s 2))
  else if s = "b:1" then some (.bool true)
  else if s = "b:0" then some (.bool false)
  else if s.startsWith "r:" then (dropChars s 2).toNat?.map Elem.ref
  else none

def Elem.toVal : Elem → Val
  | .null => .null
  | .int i => .int i
  | .str s => .str s
  | .bool b => .bool b
  | .ref id => .ref id

/-- A value: an element token, or a list: `l:` followed by element tokens separated by commas
    (`l:` alone is the empty list), or `l*<count>:<element>` (the element repeated). -/
def parseVal (s : String) : Option Val :=
  if s.startsWith "l*" then do
    let (n, e) ← splitCount (dropChars s 2)
    let e ← parseElem e
    pure (.list (List.replicate n e))
  else if s.startsWith "l:" then
    let body := dropChars s 2
    if body = "" then some (.list [])
    else ((body.splitOn ",").mapM parseElem).map Val.list
  else (parseElem s).map Elem.toVal

/-- An optional expected version, `v=<n>`, at the head of the tokens. -/
def parseExpected : List String → Option (Option Nat × List String)
  | t :: rest =>
    if t.startsWith "v=" then (dropChars t 2).toNat?.map (fun n => (some n, rest))
    else some (none, t :: rest)
  | [] => some (none, [])

/-- An `update` line replaces the record: it is the patch that names every field of the fixture
    schema, the ones the line leaves out as `null`. -/
def replacement (fs : Fields) : Fields :=
  fs ++ (fixtureFields.filter (fun f => !fs.any (fun fv => fv.1 == f))).map (fun f => (f, .null))

def parseField (s : String) : Option (FieldId × Val) :=
  match s.splitOn "=" with
  | [f, v] => do
    let f ← f.toNat?
    let v ← parseVal v
    pure (f, v)
  | _ => none

def parseFields (tokens : List String) : Option Fields :=
  tokens.mapM parseField

def parseOp (tokens : List String) : Option (Ctx × Intent) :=
  match tokens with
  | "op" :: t :: p :: rest => do
    let c : Ctx := { tenant := ← t.toNat?, principal := ← p.toNat? }
    match rest with
    | "create" :: fields => pure (c, .create (← parseFields fields))
    | "update" :: id :: rest => do
      let (ev, fields) ← parseExpected rest
      pure (c, .update (← id.toNat?) (replacement (← parseFields fields)) ev)
    | "patch" :: id :: rest => do
      let (ev, fields) ← parseExpected rest
      pure (c, .update (← id.toNat?) (← parseFields fields) ev)
    | "delete" :: id :: rest => do
      let (ev, more) ← parseExpected rest
      if more.isEmpty then pure (c, .delete (← id.toNat?) ev) else none
    | ["require", f, "strict"] => pure (c, .setRequired (← f.toNat?) true)
    | ["require", f, "lax"] => pure (c, .setRequired (← f.toNat?) false)
    | _ => none
  | _ => none

/-- A string of at least 100 characters that repeats one character prints as `s*<count>:<c>`;
    any other as `s:<text>`. -/
def showStr (s : String) : String :=
  match s.toList with
  | c :: cs => if decide (100 ≤ s.length) && cs.all (· == c) then s!"s*{s.length}:{c}" else s!"s:{s}"
  | [] => "s:"

def showElem : Elem → String
  | .null => "n"
  | .int i => s!"i:{i}"
  | .str s => showStr s
  | .bool true => "b:1"
  | .bool false => "b:0"
  | .ref id => s!"r:{id}"

/-- A list of at least 100 equal elements prints as `l*<count>:<element>`; any other as `l:`
    followed by its elements separated by commas. -/
def showVal : Val → String
  | .null => "n"
  | .int i => s!"i:{i}"
  | .str s => showStr s
  | .bool true => "b:1"
  | .bool false => "b:0"
  | .ref id => s!"r:{id}"
  | .list vs =>
    match vs with
    | e :: es =>
      if decide (100 ≤ vs.length) && es.all (· == e) then s!"l*{vs.length}:{showElem e}"
      else "l:" ++ ",".intercalate (vs.map showElem)
    | [] => "l:"

def showErr : Err → String
  | .noTenant => "no_tenant"
  | .unauthorized => "unauthorized"
  | .notFound => "not_found"
  | .invalid => "invalid"
  | .migrationRejected => "migration_rejected"
  | .danglingReference => "dangling_reference"
  | .stillReferenced => "still_referenced"
  | .versionConflict => "version_conflict"
  | .limitExceeded => "limit_exceeded"

/-- Insertion sort on a key; the lists here are a handful of elements. -/
def sortBy {α : Type} (key : α → Nat) : List α → List α
  | [] => []
  | x :: xs =>
    let rest := sortBy key xs
    (rest.filter (fun y => key y < key x)) ++ [x] ++ (rest.filter (fun y => ¬ key y < key x))

def showRecord (q : RecordId × Record) : String :=
  let fields := (sortBy (fun (fv : FieldId × Val) => fv.1) q.2.fields).map fun fv => s!"{fv.1}={showVal fv.2}"
  trimEnd s!"{q.1} owner={q.2.owner} v={q.2.version} {" ".intercalate fields}"

def showTenant (id : Nat) (t : Tenant) : List String :=
  let required := (sortBy (fun (fd : FieldId × FieldDef) => fd.1) (t.schema.filter (fun fd => fd.2.required))).map
    (fun fd => toString fd.1)
  let header := s!"tenant {id} next={t.nextId} required={",".intercalate required}"
  let records := (sortBy (fun (q : RecordId × Record) => q.1) t.records).map fun q => s!"record {showRecord q}"
  header :: records

def showWorld (w : World) : List String :=
  [1, 2].flatMap fun id =>
    match w id with
    | some t => showTenant id t
    | none => [s!"tenant {id} absent"]

/-! ## Reads: the fixture's read rules and named queries (`crates/verification/src/lean.rs`) -/

open Strata.Read in
/-- Tenant `n`'s viewer is `n*100+4`, who reads a record whose field 3 is true; fields 6 and 7 are
    shown only to the record's creator. -/
def fixtureRules (n : Nat) : ReadRules := { viewers := [n * 100 + 4], viewField := 3, hidden := [6, 7] }

open Strata.Read in
def fixtureQueries : List (String × Query) :=
  let q (atoms : List Atom) (order : List (Attr × Bool)) (params : List String) (limit : Option Nat := none) : Query :=
    { atoms := atoms, order := order, limit := limit, params := params }
  [("all", q [] [] []),
   ("lim3", q [] [] [] (some 3)),
   ("by2", q [] [(.field 2, false)] []),
   ("eq", q [.cmp .eq 2 (.param "a")] [] ["a"]),
   ("in", q [.inParam 2 "vs"] [] ["vs"]),
   ("range", q [.cmp .ge 2 (.param "lo"), .cmp .lt 2 (.param "hi")] [(.field 2, false)] ["lo", "hi"]),
   ("rdesc", q [.cmp .gt 2 (.param "lo")] [(.field 2, true)] ["lo"]),
   ("pair", q [.cmp .eq 3 (.param "b")] [(.field 2, true)] ["b"]),
   ("pstr", q [.cmp .eq 1 (.param "s")] [(.field 2, false)] ["s"]),
   ("gt", q [.cmp .gt 2 (.param "lo")] [] ["lo"]),
   ("iddesc", q [.cmp .eq 3 (.param "b")] [(.id, true)] ["b"]),
   ("two", q [] [(.field 2, false), (.field 1, true)] []),
   ("lit", q [.cmp .eq 3 (.lit (.bool true))] [] []),
   ("inlit", q [.inList 2 [.int 1, .int 2, .null]] [(.field 2, false)] []),
   ("eq6", q [.cmp .eq 6 (.param "a")] [] ["a"]),
   ("by6", q [] [(.field 6, false)] []),
   ("pin", q [.inList 3 [.bool true, .bool false]] [(.field 2, false)] []),
   ("eqf", q [.cmp .eq 2 (.param "a")] [(.field 2, false)] ["a"]),
   ("lo2", q [.cmp .gt 2 (.param "lo"), .cmp .ge 2 (.param "a")] [(.field 2, false)] ["lo", "a"])]

open Strata.Read in
def showCursor : Option Cursor → String
  | none => "none"
  | some (.after id) => s!"after:{id}"
  | some (.offset n) => s!"offset:{n}"
  | some (.atPos p) => s!"at:{showVal p.v}@{p.id}"

open Strata.Read in
/-- `window`, `scan`, or `index f<field> eq|inlist|inparam|range id|asc|desc|by:f<field>:asc|desc`. -/
def showPlan : Plan → String
  | .window => "window"
  | .scan => "scan"
  | .index p =>
    let probe := match p.probe with
      | .eq _ => "eq" | .inList _ => "inlist" | .inParam _ => "inparam" | .range _ => "range"
    let dir (d : Bool) := if d then "desc" else "asc"
    let order := match p.order with
      | .id => "id" | .field d => dir d | .by a d => s!"by:f{a}:{dir d}"
    s!"index f{p.field} {probe} {order}"

open Strata.Read in
def showReadErr : ReadErr → String
  | .noTenant => "no_tenant"
  | .unknownQuery => "unknown_query"
  | .invalid => "invalid"
  | .limitExceeded => "limit_exceeded"

open Strata.Read in
/-- `after:<id>`, `offset:<n>` or `at:<value>@<id>`. -/
def parseCursor (s : String) : Option Cursor :=
  if s.startsWith "after:" then (dropChars s 6).toNat?.map .after
  else if s.startsWith "offset:" then (dropChars s 7).toNat?.map .offset
  else if s.startsWith "at:" then
    match (dropChars s 3).splitOn "@" with
    | [v, id] => do pure (.atPos { v := ← parseVal v, id := ← id.toNat? })
    | _ => none
  else none

open Strata.Read in
/-- The tokens after `query <name>`: `size=<n>`, `cursor=prev|<cursor>`, `<param>=<value>`. The
    result is the page size, the cursor (`prev` is the next cursor of the previous read) and the
    parameters, or `none` when a token does not parse. A later token wins over an earlier one of
    the same name, and a token splits at its first `=`, as in the kernel's runner. -/
def parseRead (prev : Option Cursor) (tokens : List String) : Option (Option Nat × Option Cursor × Params) :=
  tokens.foldlM (init := (none, none, [])) fun (size, cur, ps) t =>
    match t.splitOn "=" with
    | k :: v :: more =>
      let v := "=".intercalate (v :: more)
      if k == "size" then do pure (some (← v.toNat?), cur, ps)
      else if k == "cursor" then
        if v == "prev" then pure (size, prev, ps) else do pure (size, some (← parseCursor v), ps)
      else do pure (size, cur, (k, ← parseVal v) :: ps.filter (·.1 != k))
    | _ => none

open Strata.Read in
def runRead (w : World) (t p : Nat) (name : String) (prev : Option Cursor) (args : List String) :
    Option (Except ReadErr Page) := do
  let (size, cur, ps) ← parseRead prev args
  pure <| match w t with
    | none => .error .noTenant
    | some tenant => match fixtureQueries.lookup name with
      | none => .error .unknownQuery
      | some q => readNamed tenant.schema { tenant := tenant, rules := fixtureRules t, reader := p, params := ps } q size cur

/-- A fill token for record `i` of the fill: `f=seq:<start>:<step>` is `f=i:<start + i*step>`, so a
    fill can hold distinct values; any other token is itself. -/
def seqToken (i : Nat) (t : String) : String :=
  match t.splitOn "=" with
  | [f, v] =>
    if v.startsWith "seq:" then
      match (dropChars v 4).splitOn ":" with
      | [a, b] => match a.toInt?, b.toInt? with
        | some a, some b => s!"{f}=i:{a + (i : Int) * b}"
        | _, _ => t
      | _ => t
    else t
  | _ => t

/-- `fill <count> <tokens>`: `count` creates, record `i` of them with `seqToken i` of each token. -/
def runFill (w : World) (c : Ctx) (tokens : List String) : Nat → World × Nat
  | 0 => (w, 0)
  | n + 1 =>
    let (w, k) := runFill w c tokens n
    match parseFields (tokens.map (seqToken n)) with
    | none => (w, k)
    | some fs => match step w (.create fs) c with
      | .ok w' => (w', k + 1)
      | .error _ => (w, k)

open Strata.Read in
partial def runLines (lines : List String) (w : World) (prev : Option Cursor) (out : Array String) : Array String :=
  match lines with
  | [] => out
  | line :: rest =>
    let tokens := ((line.splitOn " ").flatMap (·.splitOn "\t")).filter (· ≠ "")
    match tokens with
    | [] => runLines rest w prev out
    | "scenario" :: name => runLines rest initialWorld none (out.push s!"scenario {" ".intercalate name}")
    | ["end"] => runLines rest initialWorld none ((out.push "state" ++ (showWorld w).toArray).push "end")
    | "op" :: t :: p :: "query" :: name :: args =>
      match t.toNat?, p.toNat? with
      | some t, some p =>
        match runRead w t p name prev args with
        | none => runLines rest w prev (out.push s!"unparsed {line}")
        | some (.error e) => runLines rest w prev (out.push s!"err {showReadErr e}")
        | some (.ok page) =>
          let rows := "; ".intercalate (page.rows.map showRecord)
          runLines rest w page.next (out.push s!"read [{rows}] next={showCursor page.next}")
      | _, _ => runLines rest w prev (out.push s!"unparsed {line}")
    | ["op", t, _, "plan", name] =>
      let line := match t.toNat?.bind w with
        | none => "err no_tenant"
        | some tenant => match fixtureQueries.lookup name with
          | none => "err unknown_query"
          | some q => s!"plan {showPlan (planQuery tenant.schema (fixtureRules t.toNat!) q)}"
      runLines rest w prev (out.push line)
    | "op" :: t :: p :: "fill" :: n :: fields =>
      match t.toNat?, p.toNat?, n.toNat?, parseFields (fields.map (seqToken 0)) with
      | some t, some p, some n, some _ =>
        let (w', k) := runFill w { tenant := t, principal := p } fields n
        runLines rest w' prev (out.push s!"filled {k}")
      | _, _, _, _ => runLines rest w prev (out.push s!"unparsed {line}")
    -- Define the fixture's queries again, over the records that exist: the schema is unchanged.
    | ["op", t, p, "redefine"] =>
      let line := match t.toNat?.bind w with
        | none => "err no_tenant"
        | some tenant => if p.toNat? == some tenant.owner then "ok" else "err unauthorized"
      runLines rest w prev (out.push line)
    | _ =>
      match parseOp tokens with
      | none => runLines rest w prev (out.push s!"unparsed {line}")
      | some (c, i) =>
        match step w i c with
        | .ok w' => runLines rest w' prev (out.push "ok")
        | .error e => runLines rest w prev (out.push s!"err {showErr e}")

def main (args : List String) : IO UInt32 := do
  match args with
  | [path] =>
    let text ← IO.FS.readFile path
    let lines := (text.splitOn "\n").map trimEnd
    for line in runLines lines initialWorld none #[] do
      IO.println line
    pure 0
  | _ =>
    IO.eprintln "usage: strata_model <scenarios file>"
    pure 2
