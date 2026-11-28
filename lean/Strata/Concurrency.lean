/-
Concurrency scope (ST-4, D-8704): commits conflict by what they read, and stay serializable.

A model of the store's scoped commit (`crates/storage-api/src/scope.rs`), over any world that
answers keys and any deltas whose written keys are stated soundly (`Sys.frame`, the `InvSound`
criterion of `Strata.WorkingSet`). A transaction reads under a condition (`Txn.reads`): a condition
holds keys, possibly keys no record has yet, so a lookup by value or a uniqueness check conflicts
with an insert that matches it (no phantom). Its decision depends on nothing else (`Txn.congr`),
validates, and returns a template that takes the counter at commit: record ids, revision and
outbox position are allocated after validation, in commit order.

A run interleaves `begin` (a transaction takes its view of the current world) and `commit` (the
store validates: no delta committed since the view hits the transaction's condition; then the
decision made on the view is applied with the current counter). The theorems:

- `serializable`: the final world, counter, outbox and accepted decisions of every run equal the
  serial run of the accepted transactions in commit order, each accepted there too, after the
  ones before it ("each is still accepted after the other"). Verifies SCL-014.
- `conflict_on_condition`: a transaction whose condition holds a key a concurrent commit wrote
  is refused. Verifies SCL-015.
- `counters_after_validation`: the counter ranges of accepted commits are disjoint and increase
  in commit order. Verifies SCL-016.
- `outbox_prefix`: the outbox of a run is a prefix of the outbox of every longer run.
- `ws_instance`: the WorkingSet model's decisions (`decideOn`, `applyWorld`, `touchedIn`) are an
  instance, under the condition of the whole tenant (`decideOn_congr`).
- `unchecked_not_serializable`: without validation, a lost update is accepted.

The gap to `runWS_faithful`: the instance's condition is the whole tenant, because `decideTenant`
reads the record tables and the id counter (the `.all` and `.counters` keys) for every intent. A
per-intent condition finer than the tenant, and the counter read moved behind validation in
`decideTenant`, are not proved here; the Rust read set (`scope::read_keys`: the object types of a
decision's needs, with the header) is checked by the conformance suite (`scoped_commits_conform`).

No `sorry`, no added axioms.
-/
import Strata.WorkingSet

namespace Strata.Concurrency

/-- A world that answers keys, deltas with a sound statement of the keys they write, and read
    conditions (`C`) with the keys each holds and a check, sound for those keys, of whether a delta
    writes one of them. -/
structure Sys (W K P D C : Type) where
  fetch : W → K → P
  apply : W → D → W
  writes : D → K → Bool
  frame : ∀ w d k, writes d k = false → fetch (apply w d) k = fetch w k
  holds : C → K → Bool
  hits : C → D → Bool
  hits_sound : ∀ c d k, holds c k = true → writes d k = true → hits c d = true

/-- A transaction: a read condition, a decision that validates on the keys the condition holds
    and returns a delta for the counter at commit, and how many counter values it takes. -/
structure Txn (K P D E C : Type) (holds : C → K → Bool) where
  reads : C
  decide : (K → P) → Except E (Nat → D)
  uses : Nat
  congr : ∀ g g', (∀ k, holds reads k = true → g k = g' k) → decide g = decide g'

/-- What a run holds: the world, the counter, each transaction's view and the deltas committed
    since it (none before `begin`), the accepted transactions in commit order with the counter
    each took, and the outbox. -/
structure Run (W D : Type) where
  w : W
  c : Nat
  view : Nat → Option (W × List D)
  log : List (Nat × Nat)
  outbox : List (Nat × Nat)

inductive Ev where
  | begin (i : Nat)
  | commit (i : Nat)
  deriving DecidableEq, Repr

variable {W K P D E C : Type}

/-- A delta committed since the view hits the transaction's read condition. -/
def stale (S : Sys W K P D C) (t : Txn K P D E C S.holds) (ds : List D) : Bool :=
  ds.any (S.hits t.reads)

/-- The events one commit puts in the outbox: one per counter value it took, in order. -/
def eventsOf (i c n : Nat) : List (Nat × Nat) := (List.range n).map (fun j => (i, c + j))

/-- The empty run at a world and a counter. -/
def Run.start (w : W) (c : Nat) : Run W D :=
  { w := w, c := c, view := fun _ => none, log := [], outbox := [] }

/-- One event. A commit that is stale, refused or not begun changes nothing but ends the view. -/
def stepE (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) (r : Run W D) : Ev → Run W D
  | .begin i => { r with view := fun j => if j = i then some (r.w, []) else r.view j }
  | .commit i =>
    match r.view i with
    | none => r
    | some (snap, ds) =>
      if stale S (txs i) ds then { r with view := fun j => if j = i then none else r.view j }
      else match (txs i).decide (S.fetch snap) with
        | .error _ => { r with view := fun j => if j = i then none else r.view j }
        | .ok f =>
          { w := S.apply r.w (f r.c), c := r.c + (txs i).uses,
            view := fun j => if j = i then none else
              (r.view j).map (fun v => (v.1, v.2 ++ [f r.c])),
            log := r.log ++ [(i, r.c)],
            outbox := r.outbox ++ eventsOf i r.c (txs i).uses }

def runE (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) (r : Run W D)
    (evs : List Ev) : Run W D :=
  evs.foldl (stepE S txs) r

/-- What the serial run holds: the world, the counter, the counter each took, the outbox. -/
abbrev SState (W : Type) := W × Nat × List (Nat × Nat) × List (Nat × Nat)

/-- The serial run of transactions in order, each decided on the world it finds: `none` when one
    is refused. -/
def serial (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) :
    SState W → List Nat → Option (SState W)
  | st, [] => some st
  | (w, c, log, out), i :: rest =>
    match (txs i).decide (S.fetch w) with
    | .error _ => none
    | .ok f => serial S txs (S.apply w (f c), c + (txs i).uses, log ++ [(i, c)],
        out ++ eventsOf i c (txs i).uses) rest

/-- A world reached from `w` by deltas that write no key a condition holds answers those keys as
    `w` does. -/
theorem fetch_fold (S : Sys W K P D C) (cond : C) :
    ∀ (ds : List D) (w : W), (∀ d ∈ ds, S.hits cond d = false) →
      ∀ k, S.holds cond k = true → S.fetch (ds.foldl S.apply w) k = S.fetch w k
  | [], _, _, _, _ => rfl
  | d :: ds, w, h, k, hk => by
    simp only [List.foldl_cons]
    rw [fetch_fold S cond ds (S.apply w d) (fun d' hd' => h d' (List.mem_cons_of_mem _ hd')) k hk]
    apply S.frame
    cases hw : S.writes d k with
    | false => rfl
    | true =>
      have := S.hits_sound cond d k hk hw
      rw [h d (List.mem_cons_self ..)] at this
      cases this

/-- The run's invariant: every open view is the world before the deltas committed since it. -/
def Inv (S : Sys W K P D C) (r : Run W D) : Prop :=
  ∀ i s ds, r.view i = some (s, ds) → r.w = ds.foldl S.apply s

theorem inv_step (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) (r : Run W D) (e : Ev)
    (h : Inv S r) : Inv S (stepE S txs r e) := by
  cases e with
  | begin i =>
    intro j s ds hv
    by_cases hj : j = i
    · simp [stepE, hj] at hv; obtain ⟨rfl, rfl⟩ := hv; rfl
    · simp [stepE, hj] at hv; exact h j s ds hv
  | commit i =>
    cases hvi : r.view i with
    | none => simpa [stepE, hvi] using h
    | some p =>
      obtain ⟨snap, ds0⟩ := p
      by_cases hs : stale S (txs i) ds0 = true
      · intro j s ds hv
        by_cases hj : j = i
        · simp [stepE, hvi, hs, hj] at hv
        · simp [stepE, hvi, hs, hj] at hv ⊢; exact h j s ds hv
      · cases hd : (txs i).decide (S.fetch snap) with
        | error e =>
          intro j s ds hv
          by_cases hj : j = i
          · simp [stepE, hvi, hs, hd, hj] at hv
          · simp [stepE, hvi, hs, hd, hj] at hv ⊢; exact h j s ds hv
        | ok f =>
          intro j s ds hv
          by_cases hj : j = i
          · simp [stepE, hvi, hs, hd, hj] at hv
          · simp only [stepE, hvi, hs, hd, hj, Bool.false_eq_true, ite_false] at hv
            cases hvj : r.view j with
            | none => simp [hvj] at hv
            | some q =>
              obtain ⟨s', es⟩ := q
              simp only [hvj, Option.map_some, Option.some.injEq, Prod.mk.injEq] at hv
              obtain ⟨rfl, rfl⟩ := hv
              simp only [stepE, hvi, hs, hd, Bool.false_eq_true, ite_false]
              rw [List.foldl_append, ← h j s' es hvj]
              rfl

/-- A view that passed validation answers the transaction's reads as the current world does. -/
theorem fresh_view (S : Sys W K P D C) (t : Txn K P D E C S.holds) (r : Run W D) (h : Inv S r)
    (i : Nat) (snap : W) (ds : List D) (hv : r.view i = some (snap, ds))
    (hs : stale S t ds = false) :
    t.decide (S.fetch snap) = t.decide (S.fetch r.w) := by
  apply t.congr
  intro k hk
  rw [h i snap ds hv]
  refine (fetch_fold S t.reads ds snap ?_ k hk).symm
  intro d hd
  unfold stale at hs
  cases hh : S.hits t.reads d with
  | false => rfl
  | true =>
    have : ds.any (S.hits t.reads) = true := List.any_eq_true.mpr ⟨d, hd, hh⟩
    rw [hs] at this
    cases this

theorem serial_append (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) :
    ∀ (st : SState W) (xs : List Nat) (i : Nat),
      serial S txs st (xs ++ [i]) = (serial S txs st xs).bind (fun st' => serial S txs st' [i])
  | _, [], _ => rfl
  | (w, c, log, out), x :: xs, i => by
    simp only [List.cons_append, serial]
    split
    · rfl
    · exact serial_append S txs _ xs i

/-- **Serializability.** From a run with no open view, every run of begins and commits leaves the
    world, the counter, the counters taken and the outbox of the serial run of the accepted
    transactions in commit order, and every accepted transaction is accepted there, after the ones
    before it.
Verifies: SCL-014
Witness: Strata.Concurrency.serializable_witness
Broken: Strata.Concurrency.unchecked_not_serializable -/
theorem serializable (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) (w : W) (c : Nat)
    (evs : List Ev) :
    serial S txs (w, c, [], []) ((runE S txs (Run.start w c) evs).log.map Prod.fst) =
      some ((runE S txs (Run.start w c) evs).w, (runE S txs (Run.start w c) evs).c,
        (runE S txs (Run.start w c) evs).log, (runE S txs (Run.start w c) evs).outbox) := by
  suffices H : ∀ (evs : List Ev) (r0 : Run W D), Inv S r0 →
      serial S txs (w, c, [], []) (r0.log.map Prod.fst) = some (r0.w, r0.c, r0.log, r0.outbox) →
      Inv S (runE S txs r0 evs) ∧
      serial S txs (w, c, [], []) ((runE S txs r0 evs).log.map Prod.fst) =
        some ((runE S txs r0 evs).w, (runE S txs r0 evs).c, (runE S txs r0 evs).log,
          (runE S txs r0 evs).outbox) by
    exact (H evs _ (fun _ _ _ hv => by simp [Run.start] at hv) rfl).2
  intro evs
  induction evs with
  | nil => intro r0 hi hs; exact ⟨hi, hs⟩
  | cons e rest ih =>
    intro r0 hi hs
    apply ih (stepE S txs r0 e) (inv_step S txs r0 e hi)
    cases e with
    | begin i => exact hs
    | commit i =>
      cases hvi : r0.view i with
      | none => simpa [stepE, hvi] using hs
      | some p =>
        obtain ⟨snap, ds⟩ := p
        by_cases hst : stale S (txs i) ds = true
        · simpa [stepE, hvi, hst] using hs
        · have hst' : stale S (txs i) ds = false := by simpa using hst
          have hf := fresh_view S (txs i) r0 hi i snap ds hvi hst'
          cases hd : (txs i).decide (S.fetch snap) with
          | error e => simpa [stepE, hvi, hst, hd] using hs
          | ok f =>
            have hw : (txs i).decide (S.fetch r0.w) = .ok f := by rw [← hf, hd]
            simp only [stepE, hvi, hst, hd, Bool.false_eq_true, ite_false, List.map_append,
              List.map_cons, List.map_nil]
            rw [serial_append, hs]
            simp only [Option.bind_some, serial, hw]

/-- **Conflict on a condition.** A transaction whose view saw a commit that wrote a key its read
    condition holds (an insert that matches its lookup, say) is not accepted: its commit changes
    neither the world nor the log.
Verifies: SCL-015
Witness: Strata.Concurrency.conflict_on_condition_witness
Broken: Strata.Concurrency.unchecked_not_serializable -/
theorem conflict_on_condition (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds)
    (r : Run W D) (i : Nat) (snap : W) (ds : List D) (hv : r.view i = some (snap, ds)) (d : D)
    (hd : d ∈ ds) (k : K) (hr : S.holds (txs i).reads k = true) (hw : S.writes d k = true) :
    (stepE S txs r (.commit i)).w = r.w ∧ (stepE S txs r (.commit i)).log = r.log := by
  have hs : stale S (txs i) ds = true :=
    List.any_eq_true.mpr ⟨d, hd, S.hits_sound _ d k hr hw⟩
  simp [stepE, hv, hs]

/-- The counters taken, in commit order, are each at least the end of the one before. -/
def Ordered {holds : C → K → Bool} (txs : Nat → Txn K P D E C holds) :
    List (Nat × Nat) → Prop :=
  List.Pairwise (fun a b => a.2 + (txs a.1).uses ≤ b.2)

/-- The counter facts a run keeps. -/
def Counted {holds : C → K → Bool} (txs : Nat → Txn K P D E C holds) (c : Nat)
    (r : Run W D) : Prop :=
  c ≤ r.c ∧ Ordered txs r.log ∧ ∀ a ∈ r.log, c ≤ a.2 ∧ a.2 + (txs a.1).uses ≤ r.c

theorem counted_step (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) (c : Nat)
    (r : Run W D) (e : Ev) (h : Counted txs c r) : Counted txs c (stepE S txs r e) := by
  obtain ⟨h0, h1, h2⟩ := h
  cases e with
  | begin i => exact ⟨h0, h1, h2⟩
  | commit i =>
    cases hvi : r.view i with
    | none =>
      have e1 : (stepE S txs r (.commit i)).c = r.c := by simp [stepE, hvi]
      have e2 : (stepE S txs r (.commit i)).log = r.log := by simp [stepE, hvi]
      unfold Counted; rw [e1, e2]; exact ⟨h0, h1, h2⟩
    | some p =>
      obtain ⟨snap, ds⟩ := p
      by_cases hst : stale S (txs i) ds = true
      · have e1 : (stepE S txs r (.commit i)).c = r.c := by simp [stepE, hvi, hst]
        have e2 : (stepE S txs r (.commit i)).log = r.log := by simp [stepE, hvi, hst]
        unfold Counted; rw [e1, e2]; exact ⟨h0, h1, h2⟩
      · cases hd : (txs i).decide (S.fetch snap) with
        | error e =>
          have e1 : (stepE S txs r (.commit i)).c = r.c := by simp [stepE, hvi, hst, hd]
          have e2 : (stepE S txs r (.commit i)).log = r.log := by simp [stepE, hvi, hst, hd]
          unfold Counted; rw [e1, e2]; exact ⟨h0, h1, h2⟩
        | ok f =>
          simp only [stepE, hvi, hst, hd, Bool.false_eq_true, ite_false]
          refine ⟨Nat.le_trans h0 (Nat.le_add_right _ _), ?_, ?_⟩
          · unfold Ordered
            refine List.pairwise_append.mpr ⟨h1, List.pairwise_singleton _ _, ?_⟩
            intro a ha b hb
            simp only [List.mem_singleton] at hb
            subst hb
            exact (h2 a ha).2
          · intro a ha
            simp only [List.mem_append, List.mem_singleton] at ha
            rcases ha with ha | rfl
            · exact ⟨(h2 a ha).1, Nat.le_trans (h2 a ha).2 (Nat.le_add_right _ _)⟩
            · exact ⟨h0, Nat.le_refl _⟩

/-- **Counters after validation.** The counter ranges of accepted commits are disjoint and
    increase in commit order, and all lie at or above the starting counter and below the run's:
    ids, revisions and outbox positions are allocated after validation, each greater than every
    earlier commit's.
Verifies: SCL-016
Witness: Strata.Concurrency.counters_after_validation_witness
Broken: Strata.Concurrency.unchecked_not_serializable -/
theorem counters_after_validation (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds)
    (w : W) (c : Nat) (evs : List Ev) : Counted txs c (runE S txs (Run.start w c) evs) := by
  suffices H : ∀ (evs : List Ev) (r0 : Run W D), Counted txs c r0 →
      Counted txs c (runE S txs r0 evs) by
    exact H evs _ ⟨Nat.le_refl _, List.Pairwise.nil, fun a ha => by simp [Run.start] at ha⟩
  intro evs
  induction evs with
  | nil => intro r0 h; exact h
  | cons e rest ih => intro r0 h; exact ih _ (counted_step S txs c r0 e h)

/-- **Outbox prefix.** Running more events only appends to the outbox: what a consumer has read
    of it is never rewritten. -/
theorem outbox_prefix (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) :
    ∀ (evs : List Ev) (r : Run W D), r.outbox <+: (runE S txs r evs).outbox := by
  intro evs
  induction evs with
  | nil => intro r; exact List.prefix_refl _
  | cons e rest ih =>
    intro r
    refine List.IsPrefix.trans ?_ (ih (stepE S txs r e))
    cases e with
    | begin i => exact List.prefix_refl _
    | commit i =>
      cases hvi : r.view i with
      | none => simp [stepE, hvi]
      | some p =>
        obtain ⟨snap, ds⟩ := p
        by_cases hst : stale S (txs i) ds = true
        · simp [stepE, hvi, hst]
        · cases hd : (txs i).decide (S.fetch snap) with
          | error e => simp [stepE, hvi, hst, hd]
          | ok f =>
            simp only [stepE, hvi, hst, hd, Bool.false_eq_true, ite_false]
            exact List.prefix_append _ _

/-! ## A concrete case, and what breaks without validation -/

/-- Keys are numbers, the world maps them to numbers, a delta sets one key, a condition holds
    one key. -/
def toy : Sys (Nat → Nat) Nat Nat (Nat × Nat) Nat where
  fetch w k := w k
  apply w d := fun k => if k = d.1 then d.2 else w k
  writes d k := k == d.1
  frame w d k h := by
    have : k ≠ d.1 := by simpa using h
    simp [this]
  holds c k := k == c
  hits c d := d.1 == c
  hits_sound c d k h1 h2 := by
    have e1 : k = c := by simpa using h1
    have e2 : k = d.1 := by simpa using h2
    simp [← e2, e1]

/-- What transaction `n` reads: key 10 for transaction 7, its own key otherwise. -/
def toyRead (n : Nat) : Nat := if n = 7 then 10 else n

/-- Transaction `n` reads `toyRead n` and writes `n + 10` with the value read plus one. -/
def toyTx (n : Nat) : Txn Nat Nat (Nat × Nat) Unit Nat toy.holds where
  reads := toyRead n
  decide g := .ok (fun _ => (n + 10, g (toyRead n) + 1))
  uses := 1
  congr g g' h := by
    have : g (toyRead n) = g' (toyRead n) := h (toyRead n) (by simp [toy])
    simp [this]

/-- Two transactions with disjoint reads, both begun before either commits: the whole-tenant guard
    would refuse the second, the scoped one accepts both. -/
def toyEvs : List Ev := [.begin 0, .begin 1, .commit 0, .commit 1]

example : (runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs).log = [(0, 0), (1, 1)] := by
  decide

theorem serializable_witness :
    serial toy toyTx ((fun _ => 0), 0, [], [])
      ((runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs).log.map Prod.fst) =
      some ((runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs).w,
        (runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs).c,
        (runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs).log,
        (runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs).outbox) :=
  serializable toy toyTx (fun _ => 0) 0 toyEvs

/-- The run in which transaction 0 writes key 10 after transaction 7 took its view. -/
def toyRace : Run (Nat → Nat) (Nat × Nat) :=
  runE toy toyTx (Run.start (fun _ => 0) 0) [.begin 7, .begin 0, .commit 0]

theorem toyRace_view : toyRace.view 7 = some ((fun _ => 0), [(10, 1)]) := by
  simp [toyRace, runE, stepE, Run.start, stale, toy, toyTx, toyRead]

theorem conflict_on_condition_witness :
    (stepE toy toyTx toyRace (.commit 7)).w = toyRace.w ∧
      (stepE toy toyTx toyRace (.commit 7)).log = toyRace.log :=
  conflict_on_condition toy toyTx toyRace 7 (fun _ => 0) [(10, 1)] toyRace_view (10, 1)
    (List.mem_singleton_self _) 10 (by decide) (by decide)

theorem counters_after_validation_witness :
    Counted toyTx 0 (runE toy toyTx (Run.start (fun _ => 0) 0) toyEvs) :=
  counters_after_validation toy toyTx (fun _ => 0) 0 toyEvs

/-- The run with validation dropped: a commit always applies its view's decision. -/
def stepUnchecked (S : Sys W K P D C) (txs : Nat → Txn K P D E C S.holds) (r : Run W D) :
    Ev → Run W D
  | .begin i => { r with view := fun j => if j = i then some (r.w, []) else r.view j }
  | .commit i =>
    match r.view i with
    | none => r
    | some (snap, _) =>
      match (txs i).decide (S.fetch snap) with
      | .error _ => r
      | .ok f => { r with w := S.apply r.w (f r.c), c := r.c + (txs i).uses,
                          log := r.log ++ [(i, r.c)],
                          outbox := r.outbox ++ eventsOf i r.c (txs i).uses }

/-- **Broken variant.** Without validation a lost update is accepted: transaction 7 decides on key
    10 before transaction 0 writes it, and key 17 is not what the serial run leaves. -/
theorem unchecked_not_serializable :
    ¬ ((serial toy toyTx ((fun _ => 0), 0, [], [])
          (([Ev.begin 7, .begin 0, .commit 0, .commit 7].foldl (stepUnchecked toy toyTx)
            (Run.start (fun _ => 0) 0)).log.map Prod.fst)).map (fun st => st.1 17) =
        some (([Ev.begin 7, .begin 0, .commit 0, .commit 7].foldl (stepUnchecked toy toyTx)
            (Run.start (fun _ => 0) 0)).w 17)) := by
  decide

/-! ## The WorkingSet model is an instance -/

open Strata.WorkingSet in
/-- The store of `Strata.WorkingSet`: worlds, its keys and payloads, deltas of one tenant, and
    `touchedIn` as the written keys (sound by `touchedIn_sound`). A condition is a tenant: every
    key of it. -/
def wsSys : Sys World Key Payload (TenantId × Delta) TenantId where
  fetch := fetch
  apply w d := applyWorld w d.1 d.2
  writes d k := decide (k.tenant = d.1) && touchedIn d.2 k
  frame w d k h := by
    by_cases hx : k.tenant = d.1
    · simp only [hx, decide_true, Bool.true_and] at h
      exact touchedIn_sound w d.1 d.2 k hx h
    · exact fetch_applyWorld_other w d.1 d.2 k hx
  holds x k := decide (k.tenant = x)
  hits x d := decide (d.1 = x)
  hits_sound x d k h1 h2 := by
    simp only [decide_eq_true_eq] at h1
    simp only [Bool.and_eq_true, decide_eq_true_eq] at h2
    simp [← h2.1, h1]

open Strata.WorkingSet in
/-- An intent of a principal on a tenant, decided by `decideOn` under the condition of the whole
    tenant (`decideOn_congr`). The model's decision reads its counter itself, so the template
    ignores the counter taken. -/
def wsTxn (x : TenantId) (p : Principal) (i : Intent) :
    Txn Key Payload (TenantId × Delta) Err TenantId wsSys.holds where
  reads := x
  decide g := (decideOn g x p i).map (fun d _ => (x, d))
  uses := 0
  congr g g' h := by
    rw [decideOn_congr g g' x p i (fun k hk => h k (by simp [wsSys, hk]))]

/-- **The instance.** Runs of WorkingSet decisions under scoped validation are serializable: two
    tenants' commits never conflict, and one tenant's are serial. -/
theorem ws_instance (txs : Nat → TenantId × Principal × Intent) (w : World) (evs : List Ev) :
    serial wsSys (fun n => wsTxn (txs n).1 (txs n).2.1 (txs n).2.2) (w, 0, [], [])
      ((runE wsSys (fun n => wsTxn (txs n).1 (txs n).2.1 (txs n).2.2) (Run.start w 0) evs).log.map
        Prod.fst) =
      some ((runE wsSys (fun n => wsTxn (txs n).1 (txs n).2.1 (txs n).2.2) (Run.start w 0) evs).w,
        (runE wsSys (fun n => wsTxn (txs n).1 (txs n).2.1 (txs n).2.2) (Run.start w 0) evs).c,
        (runE wsSys (fun n => wsTxn (txs n).1 (txs n).2.1 (txs n).2.2) (Run.start w 0) evs).log,
        (runE wsSys (fun n => wsTxn (txs n).1 (txs n).2.1 (txs n).2.2) (Run.start w 0) evs).outbox) :=
  serializable wsSys _ w 0 evs

end Strata.Concurrency
