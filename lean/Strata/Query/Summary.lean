import Strata.Aggregates

/-!
# Maintained summaries (D-8707, D-8708, SCL-022 to SCL-030, SCL-049)

The kernel's `crates/kernel/src/summary.rs`. A maintained summary is kept by the deltas of the
commits: each write adds the contribution of the record as it is after the commit and takes away the
contribution of the record it replaces. The theorems here are stated against an unbounded reference
aggregate, `recount`, which folds the contribution of every record of the store, with no scan bound.

What is modelled:
- A contribution depends on the record alone (`Def`: membership, group keys and the measured value
  are functions of the record). For the executable model's aggregate, `selected_same_for_class`
  shows that a reader of an eligible class selects exactly the records the system selects.
- Accumulators are exact integers (`Acc`): the kernel keeps sums in 128 bits and narrows them when
  read; `sum_fits_i128` bounds a sum of `i64` values over fewer than `2^64` records below `2^127`.
- Counts, sums and the counted multiset of values are kept whatever the aggregate's kind; the kernel
  keeps only those its kind reads, which is a projection of these.
- A delta carries the schema version it was computed under; a delta applied under another version
  leaves the summary not ready until a rebuild (`World`, `ready_sound`).

Abstractions: the definition `d` is fixed for a run, and a schema change that changes it is a reset
(`Step.schema _ true`); the erasure of a subject is one operation that removes the subject's records,
as the kernel's erasure commit deletes or rewrites each of them in one delta.
-/

namespace Strata.Summary

open Strata

/-! ## Accumulators -/

/-- The accumulators of one group: the member records, those with a value, the exact sum of the
integer values, and the counted multiset of the values. -/
structure Acc where
  count : Int
  valued : Int
  sum : Int
  mult : Val → Int

namespace Acc

def zero : Acc := ⟨0, 0, 0, fun _ => 0⟩

def add (a b : Acc) : Acc :=
  ⟨a.count + b.count, a.valued + b.valued, a.sum + b.sum, fun v => a.mult v + b.mult v⟩

def neg (a : Acc) : Acc := ⟨-a.count, -a.valued, -a.sum, fun v => -a.mult v⟩

/-- `n` copies of an accumulator. -/
def smul (n : Int) (a : Acc) : Acc := ⟨n * a.count, n * a.valued, n * a.sum, fun v => n * a.mult v⟩

theorem ext' {a b : Acc} (h1 : a.count = b.count) (h2 : a.valued = b.valued) (h3 : a.sum = b.sum)
    (h4 : ∀ v, a.mult v = b.mult v) : a = b := by
  cases a; cases b
  simp only [Acc.mk.injEq]
  exact ⟨h1, h2, h3, funext h4⟩

theorem add_assoc (a b c : Acc) : add (add a b) c = add a (add b c) :=
  ext' (by simp [add]; omega) (by simp [add]; omega) (by simp [add]; omega)
    (fun v => by simp [add]; omega)

theorem add_comm (a b : Acc) : add a b = add b a :=
  ext' (by simp [add]; omega) (by simp [add]; omega) (by simp [add]; omega)
    (fun v => by simp [add]; omega)

theorem zero_add (a : Acc) : add zero a = a :=
  ext' (by simp [add, zero]) (by simp [add, zero]) (by simp [add, zero]) (fun v => by simp [add, zero])

theorem add_zero (a : Acc) : add a zero = a := by rw [add_comm]; exact zero_add a

theorem add_neg (a : Acc) : add a (neg a) = zero :=
  ext' (by simp only [add, neg, zero]; omega) (by simp only [add, neg, zero]; omega)
    (by simp only [add, neg, zero]; omega) (fun v => by simp only [add, neg, zero]; omega)

/-- The identity behind a put: what is written, plus the rest. -/
theorem put_identity (c w wi : Acc) : add c w = add (add wi w) (add c (neg wi)) :=
  ext' (by simp only [add, neg]; omega) (by simp only [add, neg]; omega)
    (by simp only [add, neg]; omega) (fun v => by simp only [add, neg]; omega)

/-- The identity behind a delete. -/
theorem del_identity (wi w : Acc) : w = add (add wi w) (neg wi) :=
  ext' (by simp only [add, neg]; omega) (by simp only [add, neg]; omega)
    (by simp only [add, neg]; omega) (fun v => by simp only [add, neg]; omega)

theorem neg_add (a b : Acc) : neg (add a b) = add (neg a) (neg b) :=
  ext' (by simp [add, neg]; omega) (by simp [add, neg]; omega) (by simp [add, neg]; omega)
    (fun v => by simp [add, neg]; omega)

theorem neg_zero : neg zero = zero :=
  ext' (by simp [neg, zero]) (by simp [neg, zero]) (by simp [neg, zero]) (fun v => by simp [neg, zero])

end Acc

/-- The sum of a list of accumulators. -/
def total : List Acc → Acc
  | [] => Acc.zero
  | a :: rest => Acc.add a (total rest)

theorem total_append (xs ys : List Acc) : total (xs ++ ys) = Acc.add (total xs) (total ys) := by
  induction xs with
  | nil => simp [total, Acc.zero_add]
  | cons a rest ih => simp [total, ih, Acc.add_assoc]

/-! ## A summary over the records of a store -/

variable {K : Type} [DecidableEq K]

/-- What a summary reads of a record: whether the record is a member (the query filter), the group keys
it falls in (one, or one per parent of a roll-up), and the value it measures. -/
structure Def (K : Type) where
  member : Record → Bool
  keys : Record → List K
  value : Record → Option Val

/-- A summary: the accumulators of every group key. -/
abbrev Summ (K : Type) := K → Acc

def Summ.zero : Summ K := fun _ => Acc.zero
def Summ.add (a b : Summ K) : Summ K := fun k => Acc.add (a k) (b k)
def Summ.neg (a : Summ K) : Summ K := fun k => Acc.neg (a k)

/-- What one record with a value adds to a group it falls in. -/
def unitOf (v : Option Val) : Acc :=
  match v with
  | none => ⟨1, 0, 0, fun _ => 0⟩
  | some x =>
    ⟨1, 1, (match x with | .int i => i | _ => 0), fun y => if y = x then 1 else 0⟩

/-- The contribution of one record to each group: nothing unless it is a member, and its unit once for
each time the group's key is among its keys. -/
def contrib (d : Def K) (r : Record) : Summ K := fun k =>
  if d.member r then Acc.smul ((d.keys r).count k) (unitOf (d.value r)) else Acc.zero

/-- The reference aggregate: every record's contribution, with no bound on how many records are read. -/
def recount (d : Def K) (s : Records) : Summ K := fun k => total (s.map (fun e => contrib d e.2 k))

/-- A write of a commit: put a record under an id (a create or an update), delete one, or erase the
records of a subject. -/
inductive Op where
  | put (id : RecordId) (r : Record)
  | del (id : RecordId)
  | erase (owned : Record → Bool)

/-- The records whose id is `id`, and the others. -/
def withId (s : Records) (id : RecordId) : Records := s.filter (fun e => e.1 == id)
def without (s : Records) (id : RecordId) : Records := s.filter (fun e => !(e.1 == id))

/-- The store after a write. -/
def applyOp (s : Records) : Op → Records
  | .put id r => (id, r) :: without s id
  | .del id => without s id
  | .erase owned => s.filter (fun e => !owned e.2)

/-- The delta a write carries: the contribution of what it writes, less the contribution of the records
it replaces or removes. It reads only those records (the record it writes and the stored records of its
id, or of its subject): membership is local to the commit. -/
def delta (d : Def K) (s : Records) : Op → Summ K
  | .put id r => Summ.add (contrib d r) (Summ.neg (recount d (withId s id)))
  | .del id => Summ.neg (recount d (withId s id))
  | .erase owned => Summ.neg (recount d (s.filter (fun e => owned e.2)))

theorem recount_split (d : Def K) (s : Records) (p : RecordId × Record → Bool) (k : K) :
    recount d s k = Acc.add (recount d (s.filter p) k) (recount d (s.filter (fun e => !p e)) k) := by
  induction s with
  | nil => simp [recount, total, Acc.add_zero]
  | cons e rest ih =>
    simp only [recount] at ih ⊢
    by_cases h : p e = true
    · simp [List.filter_cons, h, total, ih, Acc.add_assoc]
    · simp [List.filter_cons, h, total, ih]
      rw [← Acc.add_assoc, Acc.add_comm (contrib d e.2 k), Acc.add_assoc]

/-- Applying a write to the store changes the reference aggregate by exactly the write's delta. -/
theorem recount_applyOp (d : Def K) (s : Records) (op : Op) (k : K) :
    recount d (applyOp s op) k = Acc.add (recount d s k) (delta d s op k) := by
  cases op with
  | put id r =>
    have hs := recount_split d s (fun e => e.1 == id) k
    show Acc.add (contrib d r k) (recount d (without s id) k) =
      Acc.add (recount d s k) (Acc.add (contrib d r k) (Acc.neg (recount d (withId s id) k)))
    rw [hs]
    exact Acc.put_identity _ _ _
  | del id =>
    have hs := recount_split d s (fun e => e.1 == id) k
    show recount d (without s id) k = Acc.add (recount d s k) (Acc.neg (recount d (withId s id) k))
    rw [hs]
    exact Acc.del_identity _ _
  | erase owned =>
    have hs := recount_split d s (fun e => owned e.2) k
    show recount d (s.filter (fun e => !owned e.2)) k =
      Acc.add (recount d s k) (Acc.neg (recount d (s.filter (fun e => owned e.2)) k))
    rw [hs]
    exact Acc.del_identity _ _

/-- The store and the summary after a run of writes, each summary change the write's delta. -/
def run (d : Def K) : Records × Summ K → List Op → Records × Summ K
  | w, [] => w
  | (s, sm), op :: rest => run d (applyOp s op, Summ.add sm (delta d s op)) rest

/-- After any sequence of writes, a summary kept by the deltas of the writes equals the aggregate
recomputed without a bound over the records of the store.

Verifies: SCL-022
Witness: Strata.Summary.summary_tracks_recount_witness
Broken: Strata.Summary.summary_tracks_recount_broken -/
theorem summary_tracks_recount (d : Def K) (s : Records) (ops : List Op) :
    (run d (s, recount d s) ops).2 = recount d (run d (s, recount d s) ops).1 := by
  suffices h : ∀ (s : Records) (sm : Summ K), sm = recount d s →
      (run d (s, sm) ops).2 = recount d (run d (s, sm) ops).1 from h s _ rfl
  induction ops with
  | nil => intro s sm h; simp [run, h]
  | cons op rest ih =>
    intro s sm h
    simp only [run]
    apply ih
    funext k
    simp [Summ.add, h, recount_applyOp]

/-! ## Schema versions and readiness (SCL-022, SCL-024) -/

/-- The summary as a store holds it: the schema version it was made at, whether it is ready to be
served, and its groups. -/
structure State (K : Type) where
  version : Nat
  ready : Bool
  acc : Summ K

/-- The store, the schema version in force, and the summary. -/
structure World (K : Type) where
  schema : Nat
  store : Records
  sum : State K

/-- A step: a write whose delta was computed under schema version `ver`; a schema change to version `v`
that redefines the summary or not; the rebuild that replaces the summary by the recount. -/
inductive Step where
  | write (op : Op) (ver : Nat)
  | schema (v : Nat) (redefines : Bool)
  | rebuild

/-- One step. A delta computed under a version other than the one in force is dropped and the summary
is left not ready (SCL-024); a redefinition resets it, not ready; a rebuild makes it the recount. -/
def step (d : Def K) (w : World K) : Step → World K
  | .write op ver =>
    { w with
      store := applyOp w.store op
      sum := if ver = w.schema then { w.sum with acc := Summ.add w.sum.acc (delta d w.store op) }
             else { w.sum with ready := false } }
  | .schema v true => { w with schema := v, sum := ⟨v, false, Summ.zero⟩ }
  | .schema v false => { w with schema := v }
  | .rebuild => { w with sum := ⟨w.schema, true, recount d w.store⟩ }

def steps (d : Def K) (w : World K) : List Step → World K
  | [] => w
  | st :: rest => steps d (step d w st) rest

/-- A ready summary equals the recount of the store. -/
def Sound (d : Def K) (w : World K) : Prop := w.sum.ready = true → w.sum.acc = recount d w.store

/-- After any sequence of commits, schema changes and rebuilds, a summary that is ready equals the
aggregate recomputed without a bound; a delta computed under a stale schema version never reaches a
ready summary.

Verifies: SCL-022, SCL-024
Witness: Strata.Summary.ready_sound_witness
Broken: Strata.Summary.ready_sound_broken -/
theorem ready_sound (d : Def K) (w : World K) (sts : List Step) (h : Sound d w) :
    Sound d (steps d w sts) := by
  induction sts generalizing w with
  | nil => exact h
  | cons st rest ih =>
    apply ih
    cases st with
    | write op ver =>
      intro hr
      simp only [step] at hr ⊢
      by_cases hv : ver = w.schema
      · simp only [hv, if_true] at hr ⊢
        funext k
        rw [h hr]
        simp [Summ.add, recount_applyOp]
      · simp [hv] at hr
    | schema v redefines =>
      cases redefines with
      | true => intro hr; simp [step] at hr
      | false => exact h
    | rebuild => intro _; rfl

/-- A delta computed under another schema version than the one in force leaves the summary not ready.

Verifies: SCL-024
Witness: Strata.Summary.stale_delta_unready_witness
Broken: Strata.Summary.stale_delta_unready_broken -/
theorem stale_delta_unready (d : Def K) (w : World K) (op : Op) (ver : Nat) (h : ver ≠ w.schema) :
    (step d w (.write op ver)).sum.ready = false := by
  simp [step, h]

/-! ## Summaries are inert (SCL-023) -/

/-- The fan-out cap of a roll-up: a member record counts toward at most `cap` groups. -/
def capOk (d : Def K) (cap : Option Nat) : Op → Bool
  | .put _ r => match cap with
    | some c => !d.member r || decide ((d.keys r).length ≤ c)
    | none => true
  | _ => true

/-- A commit with a summary declared: the business decision `allow` on the store alone, the fan-out cap,
and the summary's delta. -/
def commit (allow : Records → Op → Bool) (d : Def K) (cap : Option Nat) (w : Records × Summ K)
    (op : Op) : Option (Records × Summ K) :=
  if allow w.1 op && capOk d cap op then some (applyOp w.1 op, Summ.add w.2 (delta d w.1 op)) else none

/-- Declaring a summary never changes which writes are accepted, except a refusal for its own fan-out
cap: acceptance is the decision on the store and the cap, whatever the summary holds, and with no cap it
is the decision on the store alone. An accepted write leaves the store as it would without the summary.

Verifies: SCL-023
Witness: Strata.Summary.summaries_inert_witness
Broken: Strata.Summary.summaries_inert_broken -/
theorem summaries_inert (allow : Records → Op → Bool) (d : Def K) (cap : Option Nat)
    (s : Records) (sm : Summ K) (op : Op) :
    (commit allow d cap (s, sm) op).isSome = (allow s op && capOk d cap op) ∧
    (commit allow d none (s, sm) op).isSome = allow s op ∧
    ∀ w', commit allow d cap (s, sm) op = some w' → w'.1 = applyOp s op := by
  refine ⟨?_, ?_, ?_⟩
  · unfold commit; split <;> simp_all
  · have : ∀ op, capOk d none op = true := by intro op; cases op <;> rfl
    unfold commit; simp [this]; split <;> simp_all
  · intro w' hw
    unfold commit at hw
    split at hw
    · cases hw; rfl
    · cases hw

/-! ## Who a summary is served to (SCL-029, SCL-049) -/

/-- A read policy: the role it is for and its condition, if any. -/
structure Pol where
  role : Nat
  cond : Option (Principal → Record → Bool)

/-- Whether a reader holding `roles` may read a record: some policy of one of its roles allows it. -/
def reads (pols : List Pol) (roles : List Nat) (p : Principal) (r : Record) : Bool :=
  pols.any (fun pol => roles.contains pol.role && match pol.cond with
    | none => true
    | some c => c p r)

/-- A summary may be held for an audience when the audience names a role, every role of it has a read
policy free of conditions and none with a condition, and no field the summary names has a read rule. -/
def Eligible (pols : List Pol) (aud : List Nat) (fieldRules : List (Principal → Record → Bool)) : Prop :=
  aud ≠ [] ∧ fieldRules = [] ∧
    ∀ ρ ∈ aud, (∃ pol ∈ pols, pol.role = ρ ∧ pol.cond = none) ∧ ∀ pol ∈ pols, pol.role = ρ → pol.cond = none

/-- The aggregate a reader computes over what it may read: the records it may read whose named fields'
read rules all hold. -/
def readerRecount (d : Def K) (pols : List Pol) (rules : List (Principal → Record → Bool))
    (roles : List Nat) (p : Principal) (s : Records) : Summ K :=
  recount d (s.filter (fun e => reads pols roles p e.2 && rules.all (fun rule => rule p e.2)))

/-- For an eligible audience, every reader holding one of its roles computes, over what it may read, the
aggregate over every record: the summary shared by the class equals each member's own answer.

Verifies: SCL-029, SCL-049
Witness: Strata.Summary.summary_eligibility_witness
Broken: Strata.Summary.summary_eligibility_broken -/
theorem summary_eligibility (d : Def K) (pols : List Pol) (aud : List Nat)
    (rules : List (Principal → Record → Bool)) (he : Eligible pols aud rules)
    (roles : List Nat) (p : Principal) (ρ : Nat) (hρ : ρ ∈ aud) (held : ρ ∈ roles) (s : Records) :
    readerRecount d pols rules roles p s = recount d s := by
  obtain ⟨_, hrules, hall⟩ := he
  obtain ⟨⟨pol, hpol, hrole, hcond⟩, _⟩ := hall ρ hρ
  have hreads : ∀ r, reads pols roles p r = true := by
    intro r
    simp only [reads, List.any_eq_true]
    exact ⟨pol, hpol, by simp [hrole, hcond, List.contains_iff_mem, held]⟩
  have : s.filter (fun e => reads pols roles p e.2 && rules.all (fun rule => rule p e.2)) = s := by
    rw [List.filter_eq_self]
    intro e _
    simp [hreads, hrules]
  simp [readerRecount, this]

/-- On the executable model's aggregate (`Strata.selectedBy`): a reader who may read every record of the
type, under a request with no filter, whose query filter reads only the record (it evaluates for the
reader as for the system) and whose named fields have no read rule, selects exactly the records the
system selects (SCL-049). -/
theorem selected_same_for_class (src : Src) (spec : ReadSpec) (p : Principal) (q : QueryDef)
    (req : AggReq) (named : List FieldId) (hfilter : req.filter = [])
    (hread : ∀ e ∈ src.recs q.ty, src.canRead p q.ty e.2 = true ∧ src.canRead .system q.ty e.2 = true)
    (hlocal : ∀ r, condHolds (readEnv p r) q.filter = condHolds (readEnv .system r) q.filter)
    (hrules : ∀ f ∈ named, spec.rules.rule q.ty f = none) :
    (src.recs q.ty).filter (selectedBy src spec p q req named) =
      (src.recs q.ty).filter (selectedBy src spec .system q req named) := by
  apply List.filter_congr
  intro e he
  obtain ⟨h1, h2⟩ := hread e he
  have hl := hlocal e.2
  unfold selectedBy
  rw [h1, h2, hl, hfilter]
  cases p <;> simp (config := { contextual := true }) [List.all_eq_true, hrules]

/-! ## Erasure (SCL-030) -/

/-- After the erasure of a subject, a summary kept by deltas equals the recount of the store without the
subject's records: the erasure subtracts them.

Verifies: SCL-030
Witness: Strata.Summary.erasure_subtracts_witness
Broken: Strata.Summary.erasure_subtracts_broken -/
theorem erasure_subtracts (d : Def K) (s : Records) (owned : Record → Bool) :
    Summ.add (recount d s) (delta d s (.erase owned)) = recount d (s.filter (fun e => !owned e.2)) := by
  funext k
  have := recount_applyOp d s (.erase owned) k
  simp only [applyOp] at this
  simp [Summ.add, this]

/-! ## Sums fit 128 bits -/

/-- A record's values are 64-bit integers: within `2^63` of zero. -/
def I64 (d : Def K) (s : Records) : Prop :=
  ∀ e ∈ s, ∀ i, d.value e.2 = some (.int i) →
    -9223372036854775808 ≤ i ∧ i ≤ 9223372036854775808

theorem unit_sum_bound (v : Option Val)
    (hv : ∀ i, v = some (.int i) → -9223372036854775808 ≤ i ∧ i ≤ 9223372036854775808) :
    -9223372036854775808 ≤ (unitOf v).sum ∧ (unitOf v).sum ≤ 9223372036854775808 := by
  cases v with
  | none => simp [unitOf]
  | some x =>
    cases x with
    | int i => simp only [unitOf]; exact hv i rfl
    | _ => simp [unitOf]

theorem contrib_sum_bound (d : Def K) (r : Record) (k : K) (hc : (d.keys r).count k ≤ 1)
    (hv : ∀ i, d.value r = some (.int i) → -9223372036854775808 ≤ i ∧ i ≤ 9223372036854775808) :
    -9223372036854775808 ≤ (contrib d r k).sum ∧ (contrib d r k).sum ≤ 9223372036854775808 := by
  have hu := unit_sum_bound (d.value r) hv
  unfold contrib
  split
  · show -9223372036854775808 ≤ ((d.keys r).count k : Int) * (unitOf (d.value r)).sum ∧
      ((d.keys r).count k : Int) * (unitOf (d.value r)).sum ≤ 9223372036854775808
    have : ((d.keys r).count k : Int) = 0 ∨ ((d.keys r).count k : Int) = 1 := by omega
    rcases this with h0 | h1
    · rw [h0]; omega
    · rw [h1]; omega
  · show -9223372036854775808 ≤ (0 : Int) ∧ (0 : Int) ≤ 9223372036854775808
    omega

/-- When every record counts toward a group at most once, the sum of a group over a store of `n`
records of 64-bit values lies within `n · 2^63` of zero; with `fits_below_2_127`, a store of fewer than
`2^64` records never overflows the kernel's 128-bit accumulator (SCL-022). -/
theorem sum_fits_i128 (d : Def K) (s : Records) (k : K) (h64 : I64 d s)
    (hkeys : ∀ e ∈ s, (d.keys e.2).count k ≤ 1) :
    -((s.length : Int) * 9223372036854775808) ≤ (recount d s k).sum ∧
      (recount d s k).sum ≤ (s.length : Int) * 9223372036854775808 := by
  induction s with
  | nil => simp [recount, total, Acc.zero]
  | cons e rest ih =>
    have ih' := ih (fun e' he' => h64 e' (List.mem_cons_of_mem _ he'))
      (fun e' he' => hkeys e' (List.mem_cons_of_mem _ he'))
    have hc := contrib_sum_bound d e.2 k (hkeys e (List.mem_cons_self ..))
      (h64 e (List.mem_cons_self ..))
    have hstep : (recount d (e :: rest) k).sum = (contrib d e.2 k).sum + (recount d rest k).sum := rfl
    rw [hstep, List.length_cons]
    omega

theorem fits_below_2_127 (n : Nat) (hn : n < 18446744073709551616) :
    (n : Int) * 9223372036854775808 < 170141183460469231731687303715884105728 := by
  omega

/-! ## Non-vacuity, witnesses and broken variants -/

/-- A record with one field, for the examples. -/
def recEx (v : Int) : Record := { owner := none, version := 1, fields := [(1, .int v)] }

/-- A summary grouped by nothing that sums field 1 of every record. -/
def dEx : Def Unit := { member := fun _ => true, keys := fun _ => [()], value := fun r => some (Fields.get r.fields 1) }

def sEx : Records := [(1, recEx 5), (2, recEx 7)]

example : (recount dEx sEx ()).sum = 12 := by decide
example : (recount dEx sEx ()).count = 2 := by decide
example : (contrib dEx (recEx 3) ()).sum = 3 := by decide
example : (delta dEx sEx (.put 1 (recEx 9)) ()).sum = 4 := by decide
example : (delta dEx sEx (.del 2) ()).sum = -7 := by decide
example : (applyOp sEx (.erase (fun r => r.fields == [(1, .int 5)]))).length = 1 := by decide
example : ((run dEx (sEx, recount dEx sEx) [.del 1]).2 ()).sum = 7 := by decide
example : (total [Acc.zero, ⟨1, 1, 2, fun _ => 0⟩]).sum = 2 := by decide
example : (withId sEx 1).length = 1 ∧ (without sEx 1).length = 1 := by decide
example : capOk dEx (some 0) (.put 1 (recEx 1)) = false := by decide
example : reads [⟨1, none⟩] [1] .system (recEx 1) = true := by decide
example : (Summ.neg (recount dEx sEx) ()).sum = -12 := by decide
example : ((Summ.zero : Summ Unit) ()).count = 0 := by decide
example : (unitOf (some (.int 4))).sum = 4 := by decide
example : (Acc.smul 2 (unitOf (some (.int 4)))).sum = 8 := by decide

def wEx : World Unit := { schema := 1, store := sEx, sum := ⟨1, true, recount dEx sEx⟩ }

example : (step dEx wEx (.write (.del 1) 1)).sum.ready = true := by decide
example : (steps dEx wEx [.write (.del 1) 0, .rebuild]).sum.ready = true := by decide
example : (commit (fun _ _ => true) dEx none (sEx, recount dEx sEx) (.del 1)).isSome = true := by decide

theorem eligibleEx : Eligible [⟨1, none⟩] [1] [] :=
  ⟨by decide, rfl, fun ρ hρ => by
    simp at hρ; subst hρ
    exact ⟨⟨⟨1, none⟩, by simp, rfl, rfl⟩, fun pol hp _ => by simp at hp; subst hp; rfl⟩⟩

example : Sound dEx wEx := fun _ => rfl
example : I64 dEx sEx := by
  intro e he i hi
  simp [sEx] at he
  rcases he with rfl | rfl <;> simp [dEx, recEx, Fields.get] at hi <;> subst hi <;> decide

theorem summary_tracks_recount_witness :
    (run dEx (sEx, recount dEx sEx) [.put 3 (recEx 4), .del 1]).2 =
      recount dEx (run dEx (sEx, recount dEx sEx) [.put 3 (recEx 4), .del 1]).1 :=
  summary_tracks_recount dEx sEx [.put 3 (recEx 4), .del 1]

/-- Keeping a summary by adding what a write puts, without taking away what it replaces, drifts. -/
theorem summary_tracks_recount_broken :
    ¬ ∀ (s : Records) (id : RecordId) (r : Record),
      Summ.add (recount dEx s) (contrib dEx r) = recount dEx (applyOp s (.put id r)) := by
  intro h
  have := congrArg (fun f => (f ()).sum) (h sEx 1 (recEx 9))
  revert this
  decide

theorem ready_sound_witness :
    (steps dEx wEx [.write (.del 1) 1, .schema 2 false, .write (.del 2) 2]).sum.acc =
      recount dEx (steps dEx wEx [.write (.del 1) 1, .schema 2 false, .write (.del 2) 2]).store :=
  ready_sound dEx wEx [.write (.del 1) 1, .schema 2 false, .write (.del 2) 2] (fun _ => rfl) rfl

/-- Applying a delta whatever version it was computed under, as an unversioned store would, keeps the
summary ready over a store it does not describe once the definition changed. -/
theorem ready_sound_broken :
    ¬ ∀ (w : World Unit), Sound dEx w →
      Sound dEx { w with schema := 2, sum := ⟨2, true, Summ.zero⟩ } := by
  intro h
  have := h wEx (fun _ => rfl) rfl
  have := congrArg (fun f => (f ()).sum) this
  revert this
  decide

theorem stale_delta_unready_witness : (step dEx wEx (.write (.del 1) 0)).sum.ready = false :=
  stale_delta_unready dEx wEx (.del 1) 0 (by decide)

/-- Without the version check a stale delta is applied and the summary stays ready. -/
theorem stale_delta_unready_broken :
    ¬ ((step dEx wEx (.write (.del 1) 1)).sum.ready = false) := by decide

theorem summaries_inert_witness :
    (commit (fun _ _ => true) dEx (some 1) (sEx, recount dEx sEx) (.del 1)).isSome =
        ((fun _ _ => true : Records → Op → Bool) sEx (.del 1) && capOk dEx (some 1) (.del 1)) ∧
      (commit (fun _ _ => true) dEx none (sEx, recount dEx sEx) (.del 1)).isSome =
        (fun _ _ => true : Records → Op → Bool) sEx (.del 1) ∧
      ∀ w', commit (fun _ _ => true) dEx (some 1) (sEx, recount dEx sEx) (.del 1) = some w' →
        w'.1 = applyOp sEx (.del 1) :=
  summaries_inert (fun _ _ => true) dEx (some 1) sEx (recount dEx sEx) (.del 1)

/-- A commit that refuses a write when the summary's sum would leave 64 bits makes acceptance depend
on the summary: two summary states decide the same write on the same store differently. -/
def commitGuarded (s : Records) (sm : Summ Unit) (op : Op) : Bool :=
  decide ((Summ.add sm (delta dEx s op) ()).sum ≤ 2 ^ 63 - 1)

theorem summaries_inert_broken :
    ¬ ∀ (s : Records) (sm sm' : Summ Unit) (op : Op),
      commitGuarded s sm op = commitGuarded s sm' op := by
  intro h
  have := h sEx (recount dEx sEx) (fun _ => ⟨0, 0, 2 ^ 63, fun _ => 0⟩) (.put 3 (recEx 1))
  revert this
  decide

theorem summary_eligibility_witness :
    readerRecount dEx [⟨1, none⟩] [] [1] .system sEx = recount dEx sEx :=
  summary_eligibility dEx [⟨1, none⟩] [1] [] eligibleEx [1] .system 1 (by simp) (by simp) sEx

/-- With a read policy whose condition hides a record, a reader of the class computes another
aggregate than the summary over every record. -/
theorem summary_eligibility_broken :
    ¬ ∀ (pols : List Pol) (roles : List Nat) (p : Principal) (s : Records),
      readerRecount dEx pols [] roles p s = recount dEx s := by
  intro h
  have := congrArg (fun f => (f ()).sum)
    (h [⟨1, some (fun _ r => r.fields == [(1, .int 5)])⟩] [1] .system sEx)
  revert this
  decide

theorem erasure_subtracts_witness :
    Summ.add (recount dEx sEx) (delta dEx sEx (.erase (fun r => r.fields == [(1, .int 5)]))) =
      recount dEx (sEx.filter (fun e => !(fun r : Record => r.fields == [(1, .int 5)]) e.2)) :=
  erasure_subtracts dEx sEx (fun r => r.fields == [(1, .int 5)])

/-- An erasure that removes the subject's records and leaves the summary as it was keeps counting them. -/
theorem erasure_subtracts_broken :
    ¬ ∀ (s : Records) (owned : Record → Bool),
      recount dEx s = recount dEx (s.filter (fun e => !owned e.2)) := by
  intro h
  have := congrArg (fun f => (f ()).sum) (h sEx (fun r => r.fields == [(1, .int 5)]))
  revert this
  decide

end Strata.Summary
