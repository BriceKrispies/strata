/-
Named query reads, as the kernel answers them today (`crates/kernel/src/query_plan.rs`): the plan
of a query, how a request's parameters resolve it, the window, the sorted scan, the planned read
that merges streams of index candidates under the candidate bound, the fall back to the scan, and
the cursor of the next page. The read differential (ST-16) runs this against the kernel, so it
copies the kernel's behaviour, including what D-8703 later corrects.

The fragment: a filter is a conjunction of comparisons and `in` tests on fields; an order is a list
of fields or the record id. Read policy and field read rules are the fixture's (`ReadRules`).
-/
import Strata.Model

namespace Strata

/-! ## The kernel's order on values: by variant (null, bool, int, str, time, ref, list), then contents. -/

def Elem.rank : Elem → Nat
  | .null => 0 | .bool _ => 1 | .int _ => 2 | .str _ => 3 | .ref _ => 5

def cmpBool (a b : Bool) : Ordering :=
  match a, b with
  | false, true => .lt
  | true, false => .gt
  | _, _ => .eq

def Elem.cmp : Elem → Elem → Ordering
  | .bool a, .bool b => cmpBool a b
  | .int a, .int b => compare a b
  | .str a, .str b => compare a b
  | .ref a, .ref b => compare a b
  | a, b => compare a.rank b.rank

def elemsCmp : List Elem → List Elem → Ordering
  | [], [] => .eq
  | [], _ :: _ => .lt
  | _ :: _, [] => .gt
  | a :: as, b :: bs => (Elem.cmp a b).then (elemsCmp as bs)

def Val.rank : Val → Nat
  | .null => 0 | .bool _ => 1 | .int _ => 2 | .str _ => 3 | .ref _ => 5 | .list _ => 6

def Val.cmp : Val → Val → Ordering
  | .bool a, .bool b => cmpBool a b
  | .int a, .int b => compare a b
  | .str a, .str b => compare a b
  | .ref a, .ref b => compare a b
  | .list a, .list b => elemsCmp a b
  | a, b => compare a.rank b.rank

/-- A value an index holds one key for: not `null` and not a list. -/
def Val.scalar : Val → Bool
  | .null => false | .list _ => false | _ => true

/-- The bytes serde_json writes for one character of a string: `"` and `\` and the five named
    controls take two, other controls six (`\u00XX`), anything else its UTF-8 size. -/
def jsonCharLen (c : Char) : Nat :=
  if c == '"' || c == '\\' || c == '\n' || c == '\r' || c == '\t' || c.toNat == 8 || c.toNat == 12 then 2
  else if c.toNat < 32 then 6
  else c.utf8Size

/-- The length of the kernel's JSON encoding of a value (`limits::encoded_len`), for the 240-byte
    key limit. -/
def Val.encodedLen : Val → Nat
  | .null => 6
  | .bool true => 13
  | .bool false => 14
  | .int i => 8 + (toString i).length
  | .str s => 10 + (s.toList.map jsonCharLen).sum
  | .ref id => 8 + (toString id).length
  | .list _ => 1000

end Strata

namespace Strata.Read

open Strata

def keyable (v : Val) : Bool := decide (v.encodedLen ≤ 240)

/-! ## The fixture's read rules -/

/-- Who reads which record, and which fields only their creator sees. The owner, editors and
    writers read every record; a viewer reads a record whose `viewField` is `true`. -/
structure ReadRules where
  viewers : List PrincipalId
  viewField : FieldId
  hidden : List FieldId
  deriving Repr

def visible (t : Tenant) (rr : ReadRules) (p : PrincipalId) (r : Record) : Bool :=
  p == t.owner || t.editors.contains p || t.writers.contains p ||
    (rr.viewers.contains p && r.fields.get rr.viewField == .bool true)

/-- The record as the reader receives it: a hidden field is removed unless the reader created it. -/
def shown (rr : ReadRules) (p : PrincipalId) (r : Record) : Record :=
  if r.owner == p then r else { r with fields := r.fields.filter (fun fv => !rr.hidden.contains fv.1) }

/-! ## Queries -/

inductive Operand where
  | lit (v : Val)
  | param (name : String)
  deriving Repr, DecidableEq

inductive CmpOp where
  | eq | lt | le | gt | ge
  deriving Repr, DecidableEq

/-- A conjunct of a filter, with the field on the left. -/
inductive Atom where
  | cmp (op : CmpOp) (f : FieldId) (o : Operand)
  | inList (f : FieldId) (vs : List Val)
  | inParam (f : FieldId) (p : String)
  deriving Repr

inductive Attr where
  | field (f : FieldId)
  | id
  deriving Repr, DecidableEq

/-- A named query: no atoms is no filter. -/
structure Query where
  atoms : List Atom
  order : List (Attr × Bool)
  limit : Option Nat
  params : List String
  deriving Repr

abbrev Params := List (String × Val)

def Operand.value (ps : Params) : Operand → Val
  | .lit v => v
  | .param n => (ps.lookup n).getD .null

/-- A comparison holds between two integers or two strings; equality also between two truth
    values or references. A `null` side, or sides of different kinds, do not hold. -/
def cmpHolds (op : CmpOp) (a b : Val) : Bool :=
  match a, b with
  | .int x, .int y => match op with
    | .eq => x == y | .lt => decide (x < y) | .le => decide (x ≤ y) | .gt => decide (x > y) | .ge => decide (x ≥ y)
  | .str x, .str y => match op with
    | .eq => x == y | .lt => decide (x < y) | .le => decide (x ≤ y) | .gt => decide (x > y) | .ge => decide (x ≥ y)
  | .bool x, .bool y => op == .eq && x == y
  | .ref x, .ref y => op == .eq && x == y
  | _, _ => false

def Atom.holds (ps : Params) (r : Record) : Atom → Bool
  | .cmp op f o => cmpHolds op (r.fields.get f) (o.value ps)
  | .inList f vs => let v := r.fields.get f; v != .null && vs.contains v
  | .inParam f p => match ps.lookup p with
    | some (.list es) => let v := r.fields.get f; v != .null && (es.map elemVal).contains v
    | _ => false
where
  elemVal : Elem → Val
    | .null => .null | .int i => .int i | .str s => .str s | .bool b => .bool b | .ref id => .ref id

def passes (q : Query) (ps : Params) (r : Record) : Bool := q.atoms.all (·.holds ps r)

/-! ## Plans -/

inductive Probe where
  | eq (o : Operand)
  | inList (vs : List Val)
  | inParam (p : String)
  | range (bounds : List (CmpOp × Operand))
  deriving Repr

inductive POrder where
  | id
  | field (desc : Bool)
  | by (attr : FieldId) (desc : Bool)
  deriving Repr

structure IPlan where
  field : FieldId
  probe : Probe
  order : POrder
  deriving Repr

inductive Plan where
  | window
  | scan
  | index (p : IPlan)
  deriving Repr

def POrder.desc : POrder → Bool
  | .id => false | .field d => d | .by _ d => d

/-- A field an index may use: in the schema, without a read rule, not a list. -/
def indexable (s : Schema) (rr : ReadRules) (f : FieldId) : Bool :=
  match s.lookup f with
  | some d => !rr.hidden.contains f && !(match d.ty with | .list _ => true | _ => false)
  | none => false

def rangeable (s : Schema) (f : FieldId) : Bool :=
  match s.lookup f with
  | some d => d.ty == .int
  | none => false

def eqProbe : Atom → Option (FieldId × Probe)
  | .cmp .eq f o => some (f, .eq o)
  | _ => none

def inProbe : Atom → Option (FieldId × Probe)
  | .inList f vs => some (f, .inList vs)
  | .inParam f p => some (f, .inParam p)
  | _ => none

def boundOn (f : FieldId) : Atom → Option (CmpOp × Operand)
  | .cmp op g o => if g == f && op != .eq then some (op, o) else none
  | _ => none

/-- The first equality, then the first list, on a field `ok` accepts. -/
def firstProbe (atoms : List Atom) (ok : FieldId → Bool) : Option (FieldId × Probe) :=
  match (atoms.filterMap eqProbe).find? (fun fp => ok fp.1) with
  | some fp => some fp
  | none => (atoms.filterMap inProbe).find? (fun fp => ok fp.1)

/-- The plan of a query (`plan_query`). -/
def planQuery (s : Schema) (rr : ReadRules) (q : Query) : Plan :=
  let key : Option (Option (Attr × Bool)) := match q.order with
    | [] => some none
    | [(.id, false)] => some none
    | [k] => some (some k)
    | _ => none
  match key with
  | none => .scan
  | some none =>
    if q.atoms.isEmpty then .window
    else match firstProbe q.atoms (indexable s rr) with
      | some (f, p) => .index { field := f, probe := p, order := .id }
      | none => .scan
  | some (some (.id, _)) => .scan
  | some (some (.field f, desc)) =>
    if q.atoms.isEmpty then .scan
    else
      let pair : Plan :=
        if indexable s rr f && rangeable s f then
          match firstProbe q.atoms (fun g => g != f && indexable s rr g) with
          | some (g, p) => .index { field := g, probe := p, order := .by f desc }
          | none => .scan
        else .scan
      if indexable s rr f then
        match firstProbe (q.atoms.filter (fun a => match a with
            | .cmp _ g _ => g == f | .inList g _ => g == f | .inParam g _ => g == f)) (fun _ => true) with
        | some (_, p) => .index { field := f, probe := p, order := .field desc }
        | none =>
          let bounds := q.atoms.filterMap (boundOn f)
          if !bounds.isEmpty && rangeable s f then .index { field := f, probe := .range bounds, order := .field desc }
          else pair
      else pair

/-! ## Resolving a plan against a request -/

/-- A bound of an index stream; `none` is the least or greatest integer. -/
structure Bound where
  v : Option Val
  incl : Bool
  deriving Repr

inductive Resolved where
  | empty
  | degraded
  | streams (bs : List (Bound × Bound))
  deriving Repr

def exactly (v : Val) : Bound × Bound := ({ v := some v, incl := true }, { v := some v, incl := true })

/-- Insert into a list sorted by `Val.cmp`, keeping it free of duplicates. -/
def insertSorted (v : Val) : List Val → List Val
  | [] => [v]
  | w :: ws => match Val.cmp v w with
    | .lt => v :: w :: ws
    | .eq => w :: ws
    | .gt => w :: insertSorted v ws

def listStreams (items : List Val) : Resolved :=
  let bad := items.any (fun v => match v with | .list _ => true | .null => false | v => !keyable v)
  if bad then .degraded
  else
    let vs := (items.filter (· != .null)).foldl (fun acc v => insertSorted v acc) []
    if vs.isEmpty then .empty else if vs.length > 16 then .degraded else .streams (vs.map exactly)

def tighterLower (cur : Option Bound) (b : Bound) : Bound :=
  match cur with
  | none => b
  | some c => match Val.cmp (b.v.getD .null) (c.v.getD .null) with
    | .gt => b | .lt => c | .eq => { c with incl := c.incl && b.incl }

def tighterUpper (cur : Option Bound) (b : Bound) : Bound :=
  match cur with
  | none => b
  | some c => match Val.cmp (b.v.getD .null) (c.v.getD .null) with
    | .lt => b | .gt => c | .eq => { c with incl := c.incl && b.incl }

/-- A range over integers: the tightest bounds, or empty when a bound is `null`, a truth value or
    a reference; a string bound is not served by the index. -/
def rangeStreams (bounds : List (CmpOp × Operand)) (ps : Params) : Resolved :=
  let step : Option (Option Bound × Option Bound) → CmpOp × Operand → Option (Option Bound × Option Bound)
    | none, _ => none
    | some (lo, hi), (op, o) =>
      let b : Bound := { v := some (o.value ps), incl := op == .le || op == .ge }
      match op with
      | .gt | .ge => some (some (tighterLower lo b), hi)
      | .lt | .le => some (lo, some (tighterUpper hi b))
      | .eq => some (lo, hi)
  let kinds := bounds.map (fun b => b.2.value ps)
  if kinds.any (fun v => match v with | .str _ => true | _ => false) then
    -- a string before any non-integer degrades; the kernel stops at the first of either
    match kinds.find? (fun (v : Val) => match v with | .int _ => false | _ => true) with
    | some (Val.str _) => .degraded
    | _ => .empty
  else if bounds.isEmpty || kinds.any (fun v => match v with | .int _ => false | _ => true) then .empty
  else match bounds.foldl step (some (none, none)) with
    | some (lo, hi) => .streams [(lo.getD { v := none, incl := true }, hi.getD { v := none, incl := true })]
    | none => .empty

def resolve (p : IPlan) (ps : Params) : Resolved :=
  match p.probe with
  | .eq o => match o.value ps with
    | .null => .empty
    | .list _ => .degraded
    | v => if keyable v then .streams [exactly v] else .degraded
  | .inList vs => listStreams vs
  | .inParam n => match ps.lookup n with
    | some (.list es) => listStreams (es.map Atom.holds.elemVal)
    | _ => .empty
  | .range bs => rangeStreams bs ps

/-! ## Reading -/

structure Position where
  v : Val
  id : RecordId
  deriving Repr, DecidableEq

inductive Cursor where
  | after (id : RecordId)
  | offset (n : Nat)
  | atPos (p : Position)
  deriving Repr, DecidableEq

inductive ReadErr where
  | noTenant | unknownQuery | invalid | limitExceeded
  deriving Repr, DecidableEq

abbrev Row := RecordId × Record

structure Page where
  rows : List Row
  next : Option Cursor
  deriving Repr

def maxPage : Nat := 200
def maxScan : Nat := 10000
def maxCandidates : Nat := 8 * maxPage
def defaultPage : Nat := 50

/-- Insertion sort, stable, on a comparison. -/
def sortWith {α : Type} (c : α → α → Ordering) : List α → List α
  | [] => []
  | x :: xs => ins x (sortWith c xs)
where
  ins (x : α) : List α → List α
    | [] => [x]
    | y :: ys => if c x y == .gt then y :: ins x ys else x :: y :: ys

def byId (rs : List Row) : List Row := sortWith (fun a b => compare a.1 b.1) rs

def indexCmp (a : Val) (aid : RecordId) (b : Val) (bid : RecordId) (desc : Bool) : Ordering :=
  let o := Val.cmp a b
  (if desc then o.swap else o).then (compare aid bid)

def isAfter (v : Val) (id : RecordId) (p : Position) (desc : Bool) : Bool :=
  indexCmp v id p.v p.id desc == .gt

def planValue (p : IPlan) (r : Record) : Val :=
  match p.order with
  | .by a _ => r.fields.get a
  | _ => r.fields.get p.field

def position (p : IPlan) (q : Row) : Position := { v := planValue p q.2, id := q.1 }

def within (v : Val) (lo hi : Bound) : Bool :=
  let above := match lo.v with
    | none => true
    | some l => match Val.cmp v l with | .gt => true | .eq => lo.incl | .lt => false
  let below := match hi.v with
    | none => true
    | some h => match Val.cmp v h with | .lt => true | .eq => hi.incl | .gt => false
  above && below

/-- Every candidate of one stream, in the plan's order, after `after` (`index_page`, `pair_page`). -/
def candidates (p : IPlan) (rs : List Row) (lo hi : Bound) (after : Option Position) : List Row :=
  let desc := p.order.desc
  let ok (q : Row) : Bool :=
    let v := planValue p q.2
    let inStream := match p.order with
      | .by _ _ => (lo.v.getD .null).scalar && q.2.fields.get p.field == lo.v.getD .null
      | _ => v.scalar && within v lo hi
    inStream && (match after with | none => true | some a => isAfter v q.1 a desc)
  sortWith (fun a b => indexCmp (planValue p a.2) a.1 (planValue p b.2) b.1 desc) (rs.filter ok)

inductive Start where
  | beginning
  | afterId (id : RecordId)
  | atPos (p : Position)

def startOf (o : POrder) : Option Cursor → Option Start
  | none => some .beginning
  | some (.after id) => match o with | .id => some (.afterId id) | _ => none
  | some (.atPos p) => match o with | .id => none | _ => some (.atPos p)
  | some (.offset _) => none

structure Stream where
  remaining : List Row
  buffer : List Row
  done : Bool

def Stream.fill (s : Stream) : Stream :=
  if s.buffer.isEmpty && !s.done then
    let page := s.remaining.take maxPage
    { remaining := s.remaining.drop maxPage, buffer := page, done := decide (page.length < maxPage) }
  else s

structure Ctx where
  tenant : Tenant
  rules : ReadRules
  reader : PrincipalId
  params : Params

def Ctx.records (c : Ctx) : List Row := byId c.tenant.records

def Ctx.visible (c : Ctx) (r : Record) : Bool := Strata.Read.visible c.tenant c.rules c.reader r
def Ctx.shown (c : Ctx) (r : Record) : Record := Strata.Read.shown c.rules c.reader r

/-- The window of the object type in id order (`Reader::window`). -/
def window (c : Ctx) (after : Option RecordId) (size : Nat) : Page :=
  let win := (c.records.filter (fun q => match after with | none => true | some a => decide (q.1 > a))).take maxPage
  let windowEnd := if win.length == maxPage then win.getLast?.map (·.1) else none
  let seen := win.filter (fun q => c.visible q.2)
  let next := if seen.length > size then (seen[size - 1]?).map (·.1) else windowEnd
  { rows := (seen.take size).map (fun q => (q.1, c.shown q.2)), next := next.map .after }

def keyOf (shownRec : Row) : Attr → Val
  | .field f => shownRec.2.fields.get f
  | .id => .ref shownRec.1

def keysCmp (order : List (Attr × Bool)) (a b : List Val × Row) : Ordering :=
  let rec go : List (Attr × Bool) → List Val → List Val → Ordering
    | (_, d) :: os, x :: xs, y :: ys => let o := Val.cmp x y; let o := if d then o.swap else o
                                        if o != .eq then o else go os xs ys
    | _, _, _ => compare a.2.1 b.2.1
  go order a.1 b.1

/-- Every row of the query, sorted, or the refusal of the scan bound (`Reader::keyed`). -/
def keyed (c : Ctx) (q : Query) : Except ReadErr (List Row) :=
  let win := c.records.take (maxScan + 1)
  if win.length > maxScan then .error .limitExceeded
  else
    let rows := (win.filter (fun r => c.visible r.2)).map (fun r => (r.1, c.shown r.2))
      |>.filter (fun r => passes q c.params r.2)
    .ok ((sortWith (keysCmp q.order) (rows.map (fun r => (q.order.map (fun o => keyOf r o.1), r)))).map (·.2))

def scan (c : Ctx) (q : Query) (offset size : Nat) : Except ReadErr Page := do
  let ks ← keyed c q
  pure { rows := (ks.drop offset).take size,
         next := if offset + size < ks.length then some (.offset (offset + size)) else none }

def scanFrom (c : Ctx) (q : Query) (p : IPlan) (start : Start) (size : Nat) : Except ReadErr Page := do
  let ks ← keyed c q
  let beyond (r : Row) : Bool := match start with
    | .beginning => true
    | .afterId id => decide (r.1 > id)
    | .atPos pos => isAfter (planValue p r.2) r.1 pos p.order.desc
  let before := (ks.takeWhile (fun r => !beyond r)).length
  pure { rows := (ks.drop before).take size,
         next := if before + size < ks.length then some (.offset (before + size)) else none }

inductive End where
  | exhausted | full | bound

structure Run where
  streams : List Stream
  rows : List Row
  examined : Nat
  lastExamined : Option Position
  lastVisible : Option Position
  lastRow : Option Position

/-- The front candidate that comes first in the plan's order, as a stream index. -/
def firstFront (p : IPlan) (ss : List Stream) : Option Nat :=
  let fronts := (ss.zipIdx.filterMap fun (s, i) => s.buffer.head?.map (fun r => (i, r)))
  let better (a b : Nat × Row) : Bool := match p.order with
    | .id => decide (a.2.1 < b.2.1)
    | o => indexCmp (planValue p a.2.2) a.2.1 (planValue p b.2.2) b.2.1 o.desc == .lt
  (fronts.foldl (fun best x => match best with
    | none => some x
    | some b => if better x b then some x else some b) none).map (·.1)

def popAt (ss : List Stream) (i : Nat) : List Stream :=
  ss.modify i (fun s => { s with buffer := s.buffer.drop 1 })

/-- The merge loop of `Reader::index`; `fuel` exceeds the candidates, one is taken per round. -/
def indexLoop (c : Ctx) (q : Query) (p : IPlan) (size : Nat) : Nat → Run → End × Run
  | 0, run => (.exhausted, run)
  | fuel + 1, run =>
    let ss := run.streams.map Stream.fill
    match firstFront p ss with
    | none => (.exhausted, { run with streams := ss })
    | some i =>
      let rec_ := (ss[i]?.bind (·.buffer.head?)).getD (0, { owner := 0, version := 0, fields := [] })
      let ss := popAt ss i
      let here := position p rec_
      let run := { run with streams := ss, examined := run.examined + 1, lastExamined := some here }
      let (run, full) :=
        if c.visible rec_.2 then
          let run := { run with lastVisible := some here }
          let s := c.shown rec_.2
          if passes q c.params s then
            let run := { run with rows := run.rows ++ [(rec_.1, s)], lastRow := some here }
            (run, run.rows.length == size)
          else (run, false)
        else (run, false)
      if full then (.full, run)
      else if run.examined ≥ maxCandidates then (.bound, run)
      else indexLoop c q p size fuel run

def index (c : Ctx) (q : Query) (p : IPlan) (bounds : List (Bound × Bound)) (start : Start) (size : Nat) :
    Except ReadErr Page :=
  let streams := bounds.map fun (lo, hi) =>
    let after : Option Position := match start with
      | .beginning => none
      | .afterId id => some { v := lo.v.getD .null, id := id }
      | .atPos pos => some pos
    ({ remaining := candidates p c.records lo hi after, buffer := [], done := false } : Stream)
  let fuel := (streams.map (·.remaining.length)).sum + streams.length + 2
  let (e, run) := indexLoop c q p size fuel
    { streams := streams, rows := [], examined := 0, lastExamined := none, lastVisible := none, lastRow := none }
  -- as the kernel: no fetch after the loop, so a stream that ended on a page boundary is not done
  let exhausted := run.streams.all (fun s => s.done && s.buffer.isEmpty)
  let cursor (pos : Position) : Cursor := match p.order with | .id => .after pos.id | _ => .atPos pos
  match e with
  | .exhausted => .ok { rows := run.rows, next := none }
  | .full => .ok { rows := run.rows, next := if exhausted then none else run.lastRow.map cursor }
  | .bound =>
    if exhausted then .ok { rows := run.rows, next := none }
    else match p.order with
      | .id => .ok { rows := run.rows, next := run.lastExamined.map cursor }
      | _ => match run.lastVisible with
        | some pos => .ok { rows := run.rows, next := some (cursor pos) }
        | none => scanFrom c q p start size

/-- The page size of a request: asked, else the query's, else the default; at least 1, at most 200. -/
def pageSize (q : Query) (asked : Option Nat) : Except ReadErr Nat :=
  let n := asked.getD (q.limit.getD defaultPage)
  if n == 0 then .error .invalid else if n > maxPage then .error .limitExceeded else .ok n

/-- A named query read (`read_named`). -/
def readNamed (s : Schema) (c : Ctx) (q : Query) (asked : Option Nat) (cursor : Option Cursor) :
    Except ReadErr Page := do
  if c.params.any (fun pv => !q.params.contains pv.1) then throw .invalid
  let size ← pageSize q asked
  match planQuery s c.rules q, cursor with
  | .window, none => pure (window c none size)
  | .window, some (.after a) => pure (window c (some a) size)
  | .window, some _ => throw .invalid
  | .scan, none => scan c q 0 size
  | .scan, some (.offset o) => scan c q o size
  | .scan, some _ => throw .invalid
  | .index p, cur =>
    match resolve p c.params, cur with
    | _, some (.offset o) => scan c q o size
    | .degraded, none => scan c q 0 size
    | .degraded, some _ => throw .invalid
    | .empty, _ => pure { rows := [], next := none }
    | .streams bs, cur => match startOf p.order cur with
      | some st => index c q p bs st size
      | none => throw .invalid

end Strata.Read
