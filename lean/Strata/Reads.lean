import Strata.ModelBase

/-!
# Reads (slice 10, first half): record visibility, field read rules, record reads and named queries

The kernel's second entry point. `read` never changes state: it answers a request on a tenant for
a principal, and what it returns is only what the principal may read, with the fields the read
rules hide taken out.

The read declarations of the schema (a field's read rule, a named query) are held beside the write
model, in a `ReadSpec`, rather than inside `FieldDef` or `ObjType`. The write codec and its
theorems are therefore unchanged; the codec of the read declarations is a later step (see the
slice 10 review note in `docs/verification.md`).

Abstractions, all listed in the review note:
- A named query is served by the kernel's plan (`crates/kernel/src/query_plan.rs`): the window of
  200 records in id order, an index plan that merges streams of candidates under the candidate
  bound and falls back to the scan, or the scan of every record sorted by the order keys, then by id.
  The model copies the kernel's paging, including what D-8703 later corrects. There is no `$id` or
  `$created_at` order key, and no time field.
- A query's parameters are checked as declared (an undeclared name is refused), and its filter reads
  them: a parameter the request does not give reads as `null`, as in the kernel.
- Conditions see the record, the principal and nothing else: no clock, no lookups through
  references, no scopes, so `InsufficientState` does not arise.
- Order keys are compared by `Val.leb`, the model's order on values: the kernel's derived order (by kind, then by payload, lists element by element).
-/

namespace Strata

/-! ## The declarations -/

/-- The read rules of the schema, one per field that has one (the kernel's `field.read`): a present
    field of the object type is shown to a reader only when its rule is exactly `true` on the stored
    record. Keyed by object type and field. -/
abbrev FieldRules := List (TypeId × FieldId × Expr)

/-- A named query is identified by its name. -/
abbrev QueryId := String

/-- The kinds of aggregate the model has (the kernel's `AggregateKind`, without `average` and without a
    second group field, which the fixture does not use; see the slice 10 review note). -/
inductive AggKind where
  | count
  | sum
  | minimum
  | maximum
  | top
  deriving DecidableEq, Repr

/-- An aggregate a named query declares (the kernel's `AggregateDef`): its kind, the field it reads
    (absent for a count), the field it groups by (absent for one group), the length of a top list, the
    order of a top list (descending when `true`), and the most records it may examine. -/
structure AggDef where
  kind : AggKind
  field : Option FieldId := none
  groupBy : Option FieldId := none
  n : Option Nat := none
  descending : Bool := false
  scanBound : Nat
  deriving Repr

/-- A named query (the kernel's `QueryDef`, in its scan form): the records of one object type that
    `filter` holds of on their redacted copy, sorted by the order keys (a field and whether it is
    descending), then by id, and paged. `limit` is the default page size. `declared` are the fields a
    request may filter an aggregate on, and `aggregates` the aggregates the query declares, by id. -/
structure QueryDef where
  ty : TypeId
  params : List String := []
  filter : Option Expr := none
  order : List (FieldId × Bool) := []
  limit : Option Nat := none
  declared : List FieldId := []
  aggregates : List (String × AggDef) := []
  deriving Repr

/-- The read declarations of a tenant's schema. `searchable` lists, for each object type, the fields its
    search index holds (the kernel's `searchable`). -/
structure ReadSpec where
  rules : FieldRules := []
  queries : List (QueryId × QueryDef) := []
  searchable : List (TypeId × List FieldId) := []
  deriving Repr

/-- The errors a read can give (the kernel's `LimitExceeded`, `UnknownObject`, `UnknownQuery` and
    `InvalidIntent`). Kept apart from `Err` so that the write codec is unchanged. -/
inductive ReadErr where
  | unknownObject
  | unknownQuery
  | invalidIntent
  | limitExceeded
  deriving DecidableEq, Repr

/-- A page cursor (the kernel's `PageCursor`): a scan issues offsets, a window and an index plan in
    record id order a record id, an index plan in another order a position in that order. -/
inductive Cursor where
  | offset (n : Nat)
  | after (id : RecordId)
  | atPos (v : Val) (id : RecordId)
  deriving DecidableEq, Repr

/-- A read request (the kernel's `ReadRequest`). -/
inductive ReadReq where
  /-- Named records of one object type. -/
  | records (ty : TypeId) (ids : List RecordId)
  /-- A named query with its parameters, page size and cursor. -/
  | named (q : QueryId) (params : List (String × Val)) (page : Option Nat) (cursor : Option Cursor)

/-- The answer to a read: the rows, in order, each with its id and its redacted record, and the cursor
    of the next page when there is one. -/
structure ReadResult where
  rows : List (RecordId × Record)
  next : Option Cursor
  deriving Repr

/-- The bound on the ids of one record read (the kernel's `MAX_READ_IDS`). -/
def maxReadIds : Nat := 200
/-- The bound on a page size (the kernel's `MAX_PAGE_SIZE`). -/
def maxPage : Nat := 200
/-- The bound on the records a named query may scan (the kernel's `MAX_SCAN_RECORDS`). -/
def maxScan : Nat := 10000
/-- The page size of a query that declares none and is asked for none (the kernel's `DEFAULT_PAGE_SIZE`). -/
def defaultPage : Nat := 50

/-! ## Values in order keys

The kernel sorts by its `Value` order, which is the derived order of the enum: by variant (null, bool,
int, str, time, ref, list), then by payload; two lists compare lexicographically, element by element,
a prefix before its extension. The model has no time, and its order on the other kinds is the same. -/

/-- The position of an element's kind in the order of values. -/
def Elem.rank : Elem → Nat
  | .null => 0
  | .bool _ => 1
  | .int _ => 2
  | .str _ => 3
  | .ref _ => 4

/-- The order of two elements: `true` when the first is at most the second. -/
def Elem.leb : Elem → Elem → Bool
  | .null, .null => true
  | .bool x, .bool y => decide (x.toNat ≤ y.toNat)
  | .int x, .int y => decide (x ≤ y)
  | .str x, .str y => decide (x ≤ y)
  | .ref x, .ref y => decide (x ≤ y)
  | a, b => decide (a.rank < b.rank)

theorem Elem.leb_total (a b : Elem) : (a.leb b || b.leb a) = true := by
  cases a <;> cases b <;> simp only [Elem.leb, Elem.rank, Bool.or_eq_true, decide_eq_true_eq] <;>
    simp_all [Nat.le_total, Int.le_total, String.le_total] <;> omega

theorem Elem.leb_trans {a b c : Elem} (h1 : a.leb b = true) (h2 : b.leb c = true) :
    a.leb c = true := by
  cases a <;> cases b <;> cases c <;>
    simp only [Elem.leb, Elem.rank, decide_eq_true_eq, Bool.toNat] at h1 h2 ⊢ <;>
    first
    | exact Nat.le_trans h1 h2
    | exact Int.le_trans h1 h2
    | exact String.le_trans h1 h2
    | simp_all
    | omega

/-- The lexicographic order of two lists, given an order on their elements: the first position at
    which they differ decides, and a list that is a prefix of the other comes first. -/
def lexLe {α : Type} (le : α → α → Bool) : List α → List α → Bool
  | [], _ => true
  | _ :: _, [] => false
  | x :: xs, y :: ys => if le x y && le y x then lexLe le xs ys else le x y

theorem lexLe_total {α : Type} (le : α → α → Bool) (ht : ∀ a b, (le a b || le b a) = true) :
    ∀ xs ys : List α, (lexLe le xs ys || lexLe le ys xs) = true
  | [], _ => by simp [lexLe]
  | _ :: _, [] => by simp [lexLe]
  | x :: xs, y :: ys => by
      have ih := lexLe_total le ht xs ys
      have hxy := ht x y
      simp only [lexLe]
      cases h1 : le x y <;> cases h2 : le y x <;> simp_all

theorem lexLe_trans {α : Type} (le : α → α → Bool) (ht : ∀ a b, (le a b || le b a) = true)
    (htr : ∀ {a b c}, le a b = true → le b c = true → le a c = true) :
    ∀ xs ys zs : List α, lexLe le xs ys = true → lexLe le ys zs = true → lexLe le xs zs = true
  | [], _, _, _, _ => by simp [lexLe]
  | _ :: _, [], _, h, _ => by simp [lexLe] at h
  | _ :: _, _ :: _, [], _, h => by simp [lexLe] at h
  | x :: xs, y :: ys, z :: zs, h1, h2 => by
      have ih := lexLe_trans le ht htr xs ys zs
      simp only [lexLe] at h1 h2 ⊢
      have k1 : le x y = true → le y z = true → le x z = true := fun a b => htr a b
      have k2 : le x z = true → le z y = true → le x y = true := fun a b => htr a b
      have k3 : le y x = true → le x z = true → le y z = true := fun a b => htr a b
      have k4 : le y z = true → le z x = true → le y x = true := fun a b => htr a b
      have k5 : le z x = true → le x y = true → le z y = true := fun a b => htr a b
      have k6 : le z y = true → le y x = true → le z x = true := fun a b => htr a b
      have t1 : (le x y || le y x) = true := ht x y
      have t2 : (le y z || le z y) = true := ht y z
      have t3 : (le x z || le z x) = true := ht x z
      cases hxy : le x y <;> cases hyx : le y x <;> cases hyz : le y z <;>
        cases hzy : le z y <;> cases hxz : le x z <;> cases hzx : le z x <;>
        simp_all

/-- The position of a kind in the order of values. -/
def Val.rank : Val → Nat
  | .null => 0
  | .bool _ => 1
  | .int _ => 2
  | .str _ => 3
  | .ref _ => 4
  | .list _ => 5

/-- The order of two values: `true` when the first is at most the second. -/
def Val.leb : Val → Val → Bool
  | .null, .null => true
  | .bool x, .bool y => decide (x.toNat ≤ y.toNat)
  | .int x, .int y => decide (x ≤ y)
  | .str x, .str y => decide (x ≤ y)
  | .ref x, .ref y => decide (x ≤ y)
  | .list xs, .list ys => lexLe Elem.leb xs ys
  | a, b => decide (a.rank < b.rank)

theorem Val.leb_total (a b : Val) : (a.leb b || b.leb a) = true := by
  cases a <;> cases b <;>
    first
    | exact lexLe_total Elem.leb Elem.leb_total _ _
    | (simp only [Val.leb, Val.rank, Bool.or_eq_true, decide_eq_true_eq]
       simp_all [Nat.le_total, Int.le_total, String.le_total] <;> omega)

theorem Val.leb_trans {a b c : Val} (h1 : a.leb b = true) (h2 : b.leb c = true) :
    a.leb c = true := by
  cases a <;> cases b <;> cases c <;>
    simp only [Val.leb, Val.rank, decide_eq_true_eq, Bool.toNat] at h1 h2 ⊢ <;>
    first
    | exact Nat.le_trans h1 h2
    | exact Int.le_trans h1 h2
    | exact String.le_trans h1 h2
    | exact lexLe_trans Elem.leb Elem.leb_total Elem.leb_trans _ _ _ h1 h2
    | simp_all
    | omega

/-- The order of one order key: ascending compares `a` with `b`, descending compares them the other way. -/
def dirLe : Bool → Val → Val → Bool
  | false, a, b => a.leb b
  | true, a, b => b.leb a

theorem dirLe_total (d : Bool) (a b : Val) : (dirLe d a b || dirLe d b a) = true := by
  cases d
  · exact Val.leb_total a b
  · exact Val.leb_total b a

theorem dirLe_trans (d : Bool) {a b c : Val} (h1 : dirLe d a b = true) (h2 : dirLe d b c = true) :
    dirLe d a c = true := by
  cases d
  · exact Val.leb_trans h1 h2
  · exact Val.leb_trans h2 h1

/-- The lexicographic order of keys, given the direction of each position. Keys of different
    lengths are never compared: a row's keys all have one length, the number of its order keys
    plus one for the id. -/
def keysLe : List Bool → List Val → List Val → Bool
  | [], _, _ => true
  | _ :: _, [], _ => false
  | _ :: _, _ :: _, [] => false
  | d :: ds, x :: xs, y :: ys =>
      if dirLe d x y && dirLe d y x then keysLe ds xs ys else dirLe d x y

theorem keysLe_total : ∀ (ds : List Bool) (xs ys : List Val),
    xs.length = ds.length → ys.length = ds.length →
    (keysLe ds xs ys || keysLe ds ys xs) = true
  | [], _, _, _, _ => by simp [keysLe]
  | d :: ds, [], _, h, _ => by simp at h
  | d :: ds, _ :: _, [], _, h => by simp at h
  | d :: ds, x :: xs, y :: ys, hx, hy => by
      have ih := keysLe_total ds xs ys (by simpa using hx) (by simpa using hy)
      have hxy := dirLe_total d x y
      have hyx := dirLe_total d y x
      simp only [keysLe]
      cases h1 : dirLe d x y <;> cases h2 : dirLe d y x <;> simp_all

theorem keysLe_trans : ∀ (ds : List Bool) (xs ys zs : List Val),
    xs.length = ds.length → ys.length = ds.length → zs.length = ds.length →
    keysLe ds xs ys = true → keysLe ds ys zs = true → keysLe ds xs zs = true
  | [], _, _, _, _, _, _, _, _ => by simp [keysLe]
  | d :: ds, [], _, _, h, _, _, _, _ => by simp at h
  | d :: ds, _ :: _, [], _, _, h, _, _, _ => by simp at h
  | d :: ds, _ :: _, _ :: _, [], _, _, h, _, _ => by simp at h
  | d :: ds, x :: xs, y :: ys, z :: zs, hx, hy, hz, h1, h2 => by
      have ih := keysLe_trans ds xs ys zs (by simpa using hx) (by simpa using hy)
        (by simpa using hz)
      simp only [keysLe] at h1 h2 ⊢
      -- The chains among x, y and z, each as a conditional rewrite with no free variables.
      have k1 : dirLe d x y = true → dirLe d y z = true → dirLe d x z = true :=
        fun h₁ h₂ => dirLe_trans d h₁ h₂
      have k2 : dirLe d x z = true → dirLe d z y = true → dirLe d x y = true :=
        fun h₁ h₂ => dirLe_trans d h₁ h₂
      have k3 : dirLe d y x = true → dirLe d x z = true → dirLe d y z = true :=
        fun h₁ h₂ => dirLe_trans d h₁ h₂
      have k4 : dirLe d y z = true → dirLe d z x = true → dirLe d y x = true :=
        fun h₁ h₂ => dirLe_trans d h₁ h₂
      have k5 : dirLe d z x = true → dirLe d x y = true → dirLe d z y = true :=
        fun h₁ h₂ => dirLe_trans d h₁ h₂
      have k6 : dirLe d z y = true → dirLe d y x = true → dirLe d z x = true :=
        fun h₁ h₂ => dirLe_trans d h₁ h₂
      have t1 : (dirLe d x y || dirLe d y x) = true := dirLe_total d x y
      have t2 : (dirLe d y z || dirLe d z y) = true := dirLe_total d y z
      have t3 : (dirLe d x z || dirLe d z x) = true := dirLe_total d x z
      cases hxy : dirLe d x y <;> cases hyx : dirLe d y x <;> cases hyz : dirLe d y z <;>
        cases hzy : dirLe d z y <;> cases hxz : dirLe d x z <;> cases hzx : dirLe d z x <;>
        simp_all

/-! ## Visibility and redaction -/

/-- The records of an object type of the tenant, with their ids. -/
def Tenant.recordsOf (t : Tenant) (ty : TypeId) : Records :=
  ((t.typ? ty).map ObjType.records).getD []

/-- The rule of a field of an object type, if it has one. -/
def FieldRules.rule (rs : FieldRules) (ty : TypeId) (f : FieldId) : Option Expr :=
  (rs.find? (fun e => e.1 == ty && e.2.1 == f)).map (fun e => e.2.2)

/-- The environment a read rule or a query filter is evaluated in: the stored record in every
    scope, the principal. -/
def readEnv (p : Principal) (r : Record) : ExprEnv :=
  { record := some r, old := some r, new := some r, principal := p.userId? }

/-- Whether a field of a stored record is shown to the principal (the kernel's `redact`, per
    field). The system reads everything; any other reader sees a field unless its rule is not exactly
    `true` on the record. -/
def shownField (rs : FieldRules) (p : Principal) (ty : TypeId) (r : Record) (f : FieldId) : Bool :=
  match p with
  | .system => true
  | _ => match rs.rule ty f with
    | none => true
    | some e => condHolds (readEnv p r) (some e)

/-- The record as the principal reads it: the fields the read rules hide are taken out. -/
def redact (rs : FieldRules) (p : Principal) (ty : TypeId) (r : Record) : Record :=
  { r with fields := r.fields.filter (fun fv => shownField rs p ty r fv.1) }

/-- Whether a principal may read a stored record of an object type (the kernel's `visible`): the
    `Read` decision of `Tenant.allows` on the record. -/
def Tenant.canRead (t : Tenant) (p : Principal) (ty : TypeId) (r : Record) : Bool :=
  t.allows p .read (.object ty) (readEnv p r)

/-- The row of a record id as the principal reads it: the redacted record, when the tenant holds the
    record and the principal may read it. A missing record and an invisible one give `none` alike, so
    the answer does not show which ids exist. -/
def rowOf (t : Tenant) (rs : FieldRules) (p : Principal) (ty : TypeId) (id : RecordId) :
    Option (RecordId × Record) :=
  match t.recordAt ty id with
  | some r => if t.canRead p ty r then some (id, redact rs p ty r) else none
  | none => none

/-- Where the records a search or an aggregate reads come from: the records of each object type, and who may
    read a stored record of a type. A spec tenant gives `Src.ofTenant`; the executable tenant gives its
    slots (`Strata/Impl/Search.lean`, `Strata/Impl/Aggregates.lean`). -/
structure Src where
  recs : TypeId → Records
  canRead : Principal → TypeId → Record → Bool

/-- The source of a spec tenant: its records and its read decision. -/
def Src.ofTenant (t : Tenant) : Src :=
  { recs := t.recordsOf, canRead := fun p ty r => t.canRead p ty r }

/-! ## Record reads -/

/-- Read the records named by the ids, in the request's order (the kernel's `Records`): more than
    `maxReadIds` ids is refused before the type is looked at; an unknown type is refused; a missing
    or invisible record is left out silently. -/
def readRecords (t : Tenant) (spec : ReadSpec) (p : Principal) (ty : TypeId)
    (ids : List RecordId) : Except ReadErr (List (RecordId × Record)) :=
  if maxReadIds < ids.length then .error .limitExceeded
  else if (t.typ? ty).isNone then .error .unknownObject
  else .ok (ids.filterMap (rowOf t spec.rules p ty))

/-! ## Named queries -/

/-- The unsorted rows of a named query: each record of its type that the principal may read, redacted,
    and whose redacted copy makes the filter exactly `true`. -/
def scanRows (t : Tenant) (spec : ReadSpec) (p : Principal) (q : QueryDef) :
    List (RecordId × Record) :=
  (t.recordsOf q.ty).filterMap (fun e =>
    if t.canRead p q.ty e.2 then
      let shown := redact spec.rules p q.ty e.2
      if condHolds (readEnv p shown) q.filter then some (e.1, shown) else none
    else none)

/-- The order keys of a row: the values of the order fields on the redacted copy (absent fields
    read as `null`), then the id. -/
def orderKey (q : QueryDef) (row : RecordId × Record) : List Val :=
  q.order.map (fun e => Fields.get row.2.fields e.1) ++ [.int row.1]

/-- The direction of each key of `orderKey`: the order fields' directions, then ascending for the id. -/
def orderDirs (q : QueryDef) : List Bool :=
  q.order.map (fun e => e.2) ++ [false]

/-- Every row of a named query, in order: sorted by the order keys, then by id. -/
def queryAll (t : Tenant) (spec : ReadSpec) (p : Principal) (q : QueryDef) :
    List (RecordId × Record) :=
  (scanRows t spec p q).mergeSort (fun a b => keysLe (orderDirs q) (orderKey q a) (orderKey q b))

/-! ## Where a named query reads from -/

/-- What a named query reads: the records and read decision of `Src`, each type's fields, and how
    many records each type holds (for the scan bound). -/
structure QSrc extends Src where
  schema : TypeId → Option Schema
  count : TypeId → Nat

/-- The source of a spec tenant. -/
def QSrc.ofTenant (t : Tenant) : QSrc :=
  { Src.ofTenant t with
    schema := fun ty => (t.typ? ty).map ObjType.schema
    count := fun ty => ((t.typ? ty).map (fun o => o.records.length)).getD 0 }

/-- `scanRows` on a source. -/
def scanRowsOn (src : Src) (spec : ReadSpec) (p : Principal) (q : QueryDef) :
    List (RecordId × Record) :=
  (src.recs q.ty).filterMap (fun e =>
    if src.canRead p q.ty e.2 then
      let shown := redact spec.rules p q.ty e.2
      if condHolds (readEnv p shown) q.filter then some (e.1, shown) else none
    else none)

/-- `queryAll` on a source. -/
def queryAllOn (src : Src) (spec : ReadSpec) (p : Principal) (q : QueryDef) :
    List (RecordId × Record) :=
  (scanRowsOn src spec p q).mergeSort (fun a b => keysLe (orderDirs q) (orderKey q a) (orderKey q b))

theorem queryAll_eq_on (t : Tenant) (spec : ReadSpec) (p : Principal) (q : QueryDef) :
    queryAll t spec p q = queryAllOn (Src.ofTenant t) spec p q := rfl

/-! ## Parameters

A filter reads a request's parameters (`Expr.param`); one the request does not give reads as `null`,
the kernel's read evaluation. The model binds them into the filter before it is evaluated. -/

/-- The expression with each parameter replaced by its value, `null` when not given. -/
def Expr.bindParams (ps : List (String × Val)) : Expr → Expr
  | .param n => .lit ((ps.lookup n).getD .null)
  | .cmp op a b => .cmp op (a.bindParams ps) (b.bindParams ps)
  | .and a b => .and (a.bindParams ps) (b.bindParams ps)
  | .or a b => .or (a.bindParams ps) (b.bindParams ps)
  | .not a => .not (a.bindParams ps)
  | .isNull a => .isNull (a.bindParams ps)
  | .mem a b => .mem (a.bindParams ps) (b.bindParams ps)
  | e => e

/-- The query with the request's parameters bound into its filter. -/
def QueryDef.bind (q : QueryDef) (ps : List (String × Val)) : QueryDef :=
  { q with filter := q.filter.map (Expr.bindParams ps) }

/-! ## Plans (the kernel's `plan_query`) -/

namespace Planner

/-- The bytes serde_json writes for one character of a string. -/
def jsonCharLen (c : Char) : Nat :=
  if c == '"' || c == '\\' || c == '\n' || c == '\r' || c == '\t' || c.toNat == 8 || c.toNat == 12 then 2
  else if c.toNat < 32 then 6
  else c.utf8Size

/-- The length of the kernel's index key of a value (`limits::encoded_len`). -/
def encodedLen : Val → Nat
  | .null => 6
  | .bool true => 13
  | .bool false => 14
  | .int i => 8 + (toString i).length
  | .str s => 10 + (s.toList.map jsonCharLen).sum
  | .ref id => 8 + (toString id).length
  | .list _ => 1000

/-- A value the index holds a key for: at most 240 bytes encoded (`INDEX_KEY_BYTES`). -/
def keyable (v : Val) : Bool := decide (encodedLen v ≤ 240)

/-- The kernel's comparison of two values, from the model's order. -/
def Val.cmp (a b : Val) : Ordering :=
  if a.leb b then (if b.leb a then .eq else .lt) else .gt

/-- What an index probe compares the field with. -/
inductive Operand where
  | lit (v : Val)
  | param (name : String)
  | principal
  deriving Repr, DecidableEq

/-- The condition of an index plan. -/
inductive Probe where
  | eq (o : Operand)
  | inList (vs : List Val)
  | inParam (p : String)
  | range (bounds : List (CmpOp × Operand))
  deriving Repr

/-- The order an index plan returns rows in: the id, the plan's field, or another field (pair). -/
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

/-- One top-level condition of a filter, as an index sees it. -/
inductive Atom where
  | eq (o : Operand)
  | inp (p : Probe)
  | bound (op : CmpOp) (o : Operand)
  deriving Repr

/-- The conjuncts of a filter's top-level `and`s. -/
def conjuncts : Expr → List Expr
  | .and a b => conjuncts a ++ conjuncts b
  | e => [e]

def fieldOf : Expr → Option FieldId
  | .field _ f => some f
  | _ => none

def operandOf (q : QueryDef) : Expr → Option Operand
  | .lit v => if v.keyed then some (.lit v) else none
  | .param n => if q.params.contains n then some (.param n) else none
  | .principal => some .principal
  | _ => none

def flip : CmpOp → CmpOp
  | .lt => .gt | .le => .ge | .gt => .lt | .ge => .le | op => op

def mkAtom (f : FieldId) (op : CmpOp) (o : Operand) : Option (FieldId × Atom) :=
  match op with
  | .eq => some (f, .eq o)
  | .ne => none
  | op => some (f, .bound op o)

def atomOf (q : QueryDef) : Expr → Option (FieldId × Atom)
  | .cmp op a b =>
    match fieldOf a, fieldOf b with
    | some f, none => (operandOf q b).bind (mkAtom f op)
    | none, some f => (operandOf q a).bind (mkAtom f (flip op))
    | _, _ => none
  | .mem a b =>
    match fieldOf a, b with
    | some f, .lit (.list es) => some (f, .inp (.inList (es.map Elem.toVal)))
    | some f, .param n => if q.params.contains n then some (f, .inp (.inParam n)) else none
    | _, _ => none
  | _ => none

/-- A field an index may use: declared, without a read rule, not a list. -/
def indexable (sch : Schema) (rules : FieldRules) (ty : TypeId) (f : FieldId) : Bool :=
  match sch.lookup f with
  | some d => (rules.rule ty f).isNone && !(match d.ty with | .list _ => true | _ => false)
  | none => false

/-- The index orders integer fields (and times, which the model has not). -/
def rangeable (sch : Schema) (f : FieldId) : Bool :=
  match sch.lookup f with
  | some d => d.ty == .int
  | none => false

def eqProbe : FieldId × Atom → Option (FieldId × Probe)
  | (f, .eq o) => some (f, .eq o)
  | _ => none

def inProbe : FieldId × Atom → Option (FieldId × Probe)
  | (f, .inp p) => some (f, p)
  | _ => none

/-- The first equality, then the first list of values, on a field `ok` accepts. -/
def firstProbe (atoms : List (FieldId × Atom)) (ok : FieldId → Bool) : Option (FieldId × Probe) :=
  match (atoms.filterMap eqProbe).find? (fun fp => ok fp.1) with
  | some fp => some fp
  | none => (atoms.filterMap inProbe).find? (fun fp => ok fp.1)

def boundOf : Atom → Option (CmpOp × Operand)
  | .bound op o => some (op, o)
  | _ => none

/-- The plan of a named query (`plan_query`): a function of the schema, the read rules and the query. -/
def planQuery (sch : Option Schema) (rules : FieldRules) (q : QueryDef) : Plan :=
  match q.order with
  | _ :: _ :: _ => .scan
  | order =>
    match q.filter, sch with
    | none, _ => if order.isEmpty then .window else .scan
    | some _, none => .scan
    | some flt, some sch =>
      let atoms := (conjuncts flt).filterMap (atomOf q)
      let ok := indexable sch rules q.ty
      match order with
      | [] => match firstProbe atoms ok with
        | some (f, p) => .index { field := f, probe := p, order := .id }
        | none => .scan
      | (k, desc) :: _ =>
        let pair : Plan :=
          if ok k && rangeable sch k then
            match firstProbe atoms (fun g => g != k && ok g) with
            | some (g, p) => .index { field := g, probe := p, order := .by k desc }
            | none => .scan
          else .scan
        if ok k then
          match firstProbe (atoms.filter (fun a => a.1 == k)) (fun _ => true) with
          | some (_, p) => .index { field := k, probe := p, order := .field desc }
          | none =>
            let bounds := (atoms.filter (fun a => a.1 == k)).filterMap (fun a => boundOf a.2)
            if !bounds.isEmpty && rangeable sch k then
              .index { field := k, probe := .range bounds, order := .field desc }
            else pair
        else pair

/-! ### Resolving a plan against a request -/

def Operand.value (ps : List (String × Val)) (p : Principal) : Operand → Val
  | .lit v => v
  | .param n => (ps.lookup n).getD .null
  | .principal => match p.userId? with
    | some u => .str ("p" ++ toString u)
    | none => .null

def elemVal : Elem → Val
  | .null => .null | .int i => .int i | .str s => .str s | .bool b => .bool b | .ref id => .ref id

/-- The least and greatest integers the kernel holds (`i64`): the open ends of a range. -/
def i64Min : Int := -9223372036854775808
def i64Max : Int := 9223372036854775807

/-- A bound of an index stream; `none` is below or above every value. The planner gives an open end
    of a range as `i64Min` or `i64Max`, as the kernel does, so a value of another kind a schema
    change kept (a string, a reference) is outside the range, not a candidate. -/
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

/-- The streams of a list of values: one per distinct value, `null` dropped, at most 16. -/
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

def rangeStep (ps : List (String × Val)) (p : Principal) :
    Option (Option Bound × Option Bound) → CmpOp × Operand → Option (Option Bound × Option Bound)
  | none, _ => none
  | some (lo, hi), (op, o) =>
    let b : Bound := { v := some (o.value ps p), incl := op == .le || op == .ge }
    match op with
    | .gt | .ge => some (some (tighterLower lo b), hi)
    | .lt | .le => some (lo, some (tighterUpper hi b))
    | _ => some (lo, hi)

/-- A range over integers: the tightest bounds; a string bound degrades to the scan, any other
    non-integer bound matches nothing, whichever comes first. -/
def rangeStreams (bounds : List (CmpOp × Operand)) (ps : List (String × Val)) (p : Principal) : Resolved :=
  let kinds := bounds.map (fun b => b.2.value ps p)
  match kinds.find? (fun (v : Val) => match v with | .int _ => false | _ => true) with
  | some (.str _) => .degraded
  | some _ => .empty
  | none =>
    if bounds.isEmpty then .empty
    else match bounds.foldl (rangeStep ps p) (some (none, none)) with
      | some (lo, hi) => .streams [(lo.getD { v := some (.int i64Min), incl := true },
          hi.getD { v := some (.int i64Max), incl := true })]
      | none => .empty

def resolve (ip : IPlan) (ps : List (String × Val)) (p : Principal) : Resolved :=
  match ip.probe with
  | .eq o => match o.value ps p with
    | .null => .empty
    | .list _ => .degraded
    | v => if keyable v then .streams [exactly v] else .degraded
  | .inList vs => listStreams vs
  | .inParam n => match ps.lookup n with
    | some (.list es) => listStreams (es.map elemVal)
    | _ => .empty
  | .range bs => rangeStreams bs ps p

/-! ### Reading a plan -/

structure Position where
  v : Val
  id : RecordId
  deriving Repr, DecidableEq

abbrev Row := RecordId × Record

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

def isAfter (v : Val) (id : RecordId) (pos : Position) (desc : Bool) : Bool :=
  indexCmp v id pos.v pos.id desc == .gt

def planValue (ip : IPlan) (r : Record) : Val :=
  match ip.order with
  | .by a _ => r.fields.get a
  | _ => r.fields.get ip.field

def position (ip : IPlan) (q : Row) : Position := { v := planValue ip q.2, id := q.1 }

def within (v : Val) (lo hi : Bound) : Bool :=
  let above := match lo.v with
    | none => true
    | some l => match Val.cmp v l with | .gt => true | .eq => lo.incl | .lt => false
  let below := match hi.v with
    | none => true
    | some h => match Val.cmp v h with | .lt => true | .eq => hi.incl | .gt => false
  above && below

/-- Every candidate of one stream, in the plan's order, after `after` (`index_page`, `pair_page`). -/
def candidates (ip : IPlan) (rs : List Row) (lo hi : Bound) (after : Option Position) : List Row :=
  let desc := ip.order.desc
  let ok (q : Row) : Bool :=
    let v := planValue ip q.2
    let inStream := match ip.order with
      | .by _ _ => (lo.v.getD .null).keyed && q.2.fields.get ip.field == lo.v.getD .null
      | _ => v.keyed && within v lo hi
    inStream && (match after with | none => true | some a => isAfter v q.1 a desc)
  sortWith (fun a b => indexCmp (planValue ip a.2) a.1 (planValue ip b.2) b.1 desc) (rs.filter ok)

inductive Start where
  | beginning
  | afterId (id : RecordId)
  | atPos (pos : Position)

def startOf (o : POrder) : Option Cursor → Option Start
  | none => some .beginning
  | some (.after id) => match o with | .id => some (.afterId id) | _ => none
  | some (.atPos v id) => match o with | .id => none | _ => some (.atPos { v := v, id := id })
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

/-- A read in progress: the source, the declarations, the reader, the query with its parameters
    bound, and the request's parameters. -/
structure Ctx where
  src : QSrc
  spec : ReadSpec
  reader : Principal
  q : QueryDef
  params : List (String × Val)

def Ctx.records (c : Ctx) : List Row := byId (c.src.recs c.q.ty)
def Ctx.visible (c : Ctx) (r : Record) : Bool := c.src.canRead c.reader c.q.ty r
def Ctx.shown (c : Ctx) (r : Record) : Record := redact c.spec.rules c.reader c.q.ty r
def Ctx.passes (c : Ctx) (r : Record) : Bool := condHolds (readEnv c.reader r) (c.q.bind c.params).filter

/-- The window of the object type in id order (`Reader::window`). -/
def window (c : Ctx) (after : Option RecordId) (size : Nat) : ReadResult :=
  let win := (c.records.filter (fun q => match after with | none => true | some a => decide (q.1 > a))).take maxPage
  let windowEnd := if win.length == maxPage then win.getLast?.map (·.1) else none
  let seen := win.filter (fun q => c.visible q.2)
  let next := if seen.length > size then (seen[size - 1]?).map (·.1) else windowEnd
  { rows := (seen.take size).map (fun q => (q.1, c.shown q.2)), next := next.map .after }

/-- The scan's page at an offset, or the refusal of the scan bound. -/
def scanAt (c : Ctx) (off size : Nat) : Except ReadErr ReadResult :=
  if maxScan < c.src.count c.q.ty then .error .limitExceeded
  else
    let rows := queryAllOn c.src.toSrc c.spec c.reader (c.q.bind c.params)
    .ok { rows := (rows.drop off).take size,
          next := if off + size < rows.length then some (.offset (off + size)) else none }

/-- The scan from where a planned read started, with an offset cursor (`Reader::scan_from`). -/
def scanFrom (c : Ctx) (ip : IPlan) (start : Start) (size : Nat) : Except ReadErr ReadResult :=
  if maxScan < c.src.count c.q.ty then .error .limitExceeded
  else
    let ks := queryAllOn c.src.toSrc c.spec c.reader (c.q.bind c.params)
    let beyond (r : Row) : Bool := match start with
      | .beginning => true
      | .afterId id => decide (r.1 > id)
      | .atPos pos => isAfter (planValue ip r.2) r.1 pos ip.order.desc
    let before := (ks.takeWhile (fun r => !beyond r)).length
    .ok { rows := (ks.drop before).take size,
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
def firstFront (ip : IPlan) (ss : List Stream) : Option Nat :=
  let fronts := (ss.zipIdx.filterMap fun (s, i) => s.buffer.head?.map (fun r => (i, r)))
  let better (a b : Nat × Row) : Bool := match ip.order with
    | .id => decide (a.2.1 < b.2.1)
    | o => indexCmp (planValue ip a.2.2) a.2.1 (planValue ip b.2.2) b.2.1 o.desc == .lt
  (fronts.foldl (fun best x => match best with
    | none => some x
    | some b => if better x b then some x else some b) none).map (·.1)

/-- The streams with the front of stream `i` taken off. -/
def popAt : List Stream → Nat → List Stream
  | [], _ => []
  | s :: ss, 0 => { s with buffer := s.buffer.drop 1 } :: ss
  | s :: ss, i + 1 => s :: popAt ss i

/-- One round of the merge with candidate `cand` taken from the streams `ss`: the run after it, and
    whether the page is full. -/
def takeCand (c : Ctx) (ip : IPlan) (size : Nat) (run : Run) (ss : List Stream) (cand : Row) :
    Run × Bool :=
  let here := position ip cand
  let run := { run with streams := ss, examined := run.examined + 1, lastExamined := some here }
  if c.visible cand.2 then
    let run := { run with lastVisible := some here }
    let s := c.shown cand.2
    if c.passes s then
      let run := { run with rows := run.rows ++ [(cand.1, s)], lastRow := some here }
      (run, run.rows.length == size)
    else (run, false)
  else (run, false)

/-- The merge loop of `Reader::index`; `fuel` exceeds the candidates, one is taken per round. -/
def indexLoop (c : Ctx) (ip : IPlan) (size : Nat) : Nat → Run → End × Run
  | 0, run => (.exhausted, run)
  | fuel + 1, run =>
    let ss := run.streams.map Stream.fill
    match firstFront ip ss with
    | none => (.exhausted, { run with streams := ss })
    | some i =>
      -- `firstFront` names a stream with a front, so the `none` case is not reached
      match ss[i]?.bind (·.buffer.head?) with
      | none => (.exhausted, { run with streams := ss })
      | some cand =>
        let (run, full) := takeCand c ip size run (popAt ss i) cand
        if full then (.full, run)
        else if 8 * maxPage ≤ run.examined then (.bound, run)
        else indexLoop c ip size fuel run

/-- A planned read (`Reader::index`): the streams merged in the plan's order, under the bound of
    `8 * maxPage` candidates examined. -/
def index (c : Ctx) (ip : IPlan) (bounds : List (Bound × Bound)) (start : Start) (size : Nat) :
    Except ReadErr ReadResult :=
  let streams := bounds.map fun (lo, hi) =>
    let after : Option Position := match start with
      | .beginning => none
      | .afterId id => some { v := lo.v.getD .null, id := id }
      | .atPos pos => some pos
    ({ remaining := candidates ip c.records lo hi after, buffer := [], done := false } : Stream)
  let fuel := (streams.map (·.remaining.length)).sum + streams.length + 2
  let (e, run) := indexLoop c ip size fuel
    { streams := streams, rows := [], examined := 0, lastExamined := none, lastVisible := none, lastRow := none }
  -- as the kernel: no fetch after the loop, so a stream that ended on a page boundary is not done
  let exhausted := run.streams.all (fun s => s.done && s.buffer.isEmpty)
  let cursor (pos : Position) : Cursor := match ip.order with
    | .id => .after pos.id
    | _ => .atPos pos.v pos.id
  match e with
  | .exhausted => .ok { rows := run.rows, next := none }
  | .full => .ok { rows := run.rows, next := if exhausted then none else run.lastRow.map cursor }
  | .bound =>
    if exhausted then .ok { rows := run.rows, next := none }
    else match ip.order with
      | .id => .ok { rows := run.rows, next := run.lastExamined.map cursor }
      | _ => match run.lastVisible with
        | some pos => .ok { rows := run.rows, next := some (cursor pos) }
        | none => scanFrom c ip start size

/-- The page of a planned query once the size is known (`read_named` after its checks). -/
def pageOf (c : Ctx) (size : Nat) (cursor : Option Cursor) : Except ReadErr ReadResult :=
  match planQuery (c.src.schema c.q.ty) c.spec.rules c.q, cursor with
  | .window, none => .ok (window c none size)
  | .window, some (.after a) => .ok (window c (some a) size)
  | .window, some _ => .error .invalidIntent
  | .scan, none => scanAt c 0 size
  | .scan, some (.offset o) => scanAt c o size
  | .scan, some _ => .error .invalidIntent
  | .index ip, cur =>
    match resolve ip c.params c.reader, cur with
    | _, some (.offset o) => scanAt c o size
    | .degraded, none => scanAt c 0 size
    | .degraded, some _ => .error .invalidIntent
    | .empty, _ => .ok { rows := [], next := none }
    | .streams bs, cur => match startOf ip.order cur with
      | some st => index c ip bs st size
      | none => .error .invalidIntent

end Planner

/-- The page of a named query on a source. The checks come in the kernel's order: the query, its
    parameters, the page size, then the plan with the cursor. -/
def queryPageOn (src : QSrc) (spec : ReadSpec) (p : Principal) (qid : QueryId)
    (params : List (String × Val)) (page : Option Nat) (cursor : Option Cursor) :
    Except ReadErr ReadResult :=
  match spec.queries.lookup qid with
  | none => .error .unknownQuery
  | some q =>
    if params.any (fun kv => !(q.params.contains kv.1)) then .error .invalidIntent
    else
      let size := (page.or q.limit).getD defaultPage
      if size = 0 then .error .invalidIntent
      else if maxPage < size then .error .limitExceeded
      else Planner.pageOf { src := src, spec := spec, reader := p, q := q, params := params } size cursor

/-- The page of a named query (the kernel's `read_named`). -/
def queryPage (t : Tenant) (spec : ReadSpec) (p : Principal) (qid : QueryId)
    (params : List (String × Val)) (page : Option Nat) (cursor : Option Cursor) :
    Except ReadErr ReadResult :=
  queryPageOn (QSrc.ofTenant t) spec p qid params page cursor

/-! ## The read -/

/-- The rows of a chain of pages over `L`, read from offset `off` in pages of `size`: the page at each
    offset is the rows there, `size` long, and the chain goes on to the next offset exactly when the
    scan issues a next cursor (`off + size < length`). With a page size of 0 the chain stops. Only a query
    the kernel plans as a scan pages by offsets. -/
def walk {α : Type} (L : List α) (size off : Nat) : List α :=
  if h : 0 < size ∧ off + size < L.length then
    (L.drop off).take size ++ walk L size (off + size)
  else (L.drop off).take size
termination_by L.length - off
decreasing_by omega

/-- Answer a read request on a tenant for a principal (the kernel's `read`). Total and computable. -/
def read (t : Tenant) (spec : ReadSpec) (p : Principal) : ReadReq → Except ReadErr ReadResult
  | .records ty ids => (readRecords t spec p ty ids).map (fun rs => { rows := rs, next := none })
  | .named q params page cursor => queryPage t spec p q params page cursor

end Strata
