/-
What a reader observes of a read (ST-4, former ST-5; D-8703).

Over the paged read of `Strata.Query.Plan`, a reader observes a declared set: the records it may
read (`vis`), each as redacted for it (`redact`), in order, and the count of them. A read whose
filter, plan candidate condition and order read only fields the reader may read (`ReadsVisible`:
each gives the same answer on a record and on its redaction, so no policy condition or filter
reads an unreadable field, and no index is on a field with a read condition) is a function of
that set: its rows as redacted, its cursors, where its pages end, and its refusals.

- `redaction`: two orderings equal on the observable set give every page the same redacted rows,
  cursor, end and count examined, and the whole read the same redacted rows (SCL-008).
- `refusal_visible`: a refusal for the candidate bound is decided by records the reader may read
  only (SCL-010).
- `explain_system_only`: the kernel's guard of explain-query refuses every principal but the
  system, whatever the statistics. It is the guard only: the operator route, its refusal of a
  tenant session and the slow-query line are verified by the backend's tests (SCL-011 is an
  example requirement), not here.
- `readsVisible_of_redacted`: `ReadsVisible` holds of a read whose filter and order are evaluated
  on the record as redacted for the reader and whose plan is on a field redaction never removes.
  That is how the kernel reads (KRN-2522: every named query is evaluated on the redacted record,
  and no index is on a field with a read condition), so the hypothesis is discharged by that
  behaviour, not by the schema refusal SCL-009 describes, which the kernel does not make.
- `hidden_filter_leaks`: a filter that reads a hidden field breaks `redaction`.

No `sorry`, no added axioms.
-/
import Strata.Query.Plan
import Strata.ModelBase

namespace Strata.Query

variable {α P : Type}

/-- A reader: the records it may read and how each is redacted for it. -/
structure Reader (α : Type) where
  vis : α → Bool
  redact : α → α

/-- The filter, the plan and the order read only what the reader may read. -/
structure ReadsVisible (r : Reader α) (pos : α → P) (pass : α → Bool) (p : Plan α) : Prop where
  pass_eq : ∀ x, pass (r.redact x) = pass x
  cand_eq : ∀ x, p.cand (r.redact x) = p.cand x
  pos_eq : ∀ x, pos (r.redact x) = pos x

/-- What the reader observes of a type's records: those it may read, as redacted, in order. -/
def observable (r : Reader α) (ordered : List α) : List α := (ordered.filter r.vis).map r.redact

theorem walk_map (pass : α → Bool) (g : α → α) (hg : ∀ x, pass (g x) = pass x) :
    ∀ (xs : List α) (n B : Nat),
      walk pass (xs.map g) n B = ((walk pass xs n B).1.map g, (walk pass xs n B).2)
  | [], _, _ => by simp [walk]
  | x :: xs, n, B => by
    simp only [List.map_cons, walk, hg]
    split
    · simp
    · rw [walk_map pass g hg xs]
      cases pass x <;> simp

theorem after_map (o : POrd P) (pos : α → P) (g : α → α) (hg : ∀ x, pos (g x) = pos x)
    (xs : List α) (cur : Option P) : after o pos (xs.map g) cur = (after o pos xs cur).map g := by
  cases cur with
  | none => rfl
  | some c => simp [after, List.filter_map, Function.comp_def, hg]

/-- A page over redacted candidates is the page over the records, redacted. -/
theorem page_map (o : POrd P) (pos : α → P) (pass : α → Bool) (g : α → α)
    (hp : ∀ x, pass (g x) = pass x) (hq : ∀ x, pos (g x) = pos x) (xs : List α) (n B : Nat)
    (cur : Option P) :
    page o pos pass (xs.map g) n B cur =
      { page o pos pass xs n B cur with rows := (page o pos pass xs n B cur).rows.map g } := by
  simp only [page, after_map o pos g hq, walk_map pass g hp, List.length_map]
  congr 1
  split
  · rfl
  · rw [List.getElem?_map, Option.map_map]
    congr 1
    funext x
    exact hq x

theorem readOver_map (o : POrd P) (pos : α → P) (pass : α → Bool) (g : α → α)
    (hp : ∀ x, pass (g x) = pass x) (hq : ∀ x, pos (g x) = pos x) (n B : Nat) :
    ∀ (css : List (List α)) (cur : Option P),
      readOver o pos pass n B (css.map (List.map g)) cur =
        ((readOver o pos pass n B css cur).1.map g, (readOver o pos pass n B css cur).2)
  | [], _ => by simp [readOver]
  | cs :: rest, cur => by
    simp only [List.map_cons, readOver, page_map o pos pass g hp hq]
    split
    · simp
    · rw [readOver_map o pos pass g hp hq n B rest]
      simp

/-- The candidates of a plan, redacted, are the plan's candidates among what the reader observes. -/
theorem cands_observable (r : Reader α) (pos : α → P) (pass : α → Bool) (p : Plan α)
    (h : ReadsVisible r pos pass p) (ordered : List α) :
    (candsOf p r.vis ordered).map r.redact = (observable r ordered).filter p.cand := by
  simp only [candsOf, observable, List.filter_map, Function.comp_def, h.cand_eq, List.filter_filter]
  congr 1
  apply List.filter_congr
  intro x _
  exact Bool.and_comm _ _

/-- **What a reader observes depends only on what it may see.** For two orderings of a type's
    records equal on the reader's observable set (the records it may read, as redacted, in order),
    every page of a read through a plan that reads only visible fields has the same redacted rows,
    cursor, end and count examined, and the whole read the same redacted rows and end.
Verifies: SCL-008
Witness: Strata.Query.redaction_witness
Broken: Strata.Query.hidden_filter_leaks -/
theorem redaction (o : POrd P) (pos : α → P) (pass : α → Bool) (p : Plan α) (r : Reader α)
    (h : ReadsVisible r pos pass p) (o1 o2 : List α) (he : observable r o1 = observable r o2)
    (n B fuel : Nat) (cur : Option P) :
    ({ page o pos pass (candsOf p r.vis o1) n B cur with
        rows := (page o pos pass (candsOf p r.vis o1) n B cur).rows.map r.redact } : Page α P) =
      { page o pos pass (candsOf p r.vis o2) n B cur with
        rows := (page o pos pass (candsOf p r.vis o2) n B cur).rows.map r.redact } ∧
    ((read o pos pass n B fuel (candsOf p r.vis o1)).1.map r.redact,
        (read o pos pass n B fuel (candsOf p r.vis o1)).2) =
      ((read o pos pass n B fuel (candsOf p r.vis o2)).1.map r.redact,
        (read o pos pass n B fuel (candsOf p r.vis o2)).2) := by
  constructor
  · rw [← page_map o pos pass r.redact h.pass_eq h.pos_eq, ← page_map o pos pass r.redact
      h.pass_eq h.pos_eq, cands_observable r pos pass p h, cands_observable r pos pass p h, he]
  · unfold read
    rw [← readOver_map o pos pass r.redact h.pass_eq h.pos_eq,
      ← readOver_map o pos pass r.redact h.pass_eq h.pos_eq]
    simp only [List.map_replicate, cands_observable r pos pass p h, he]

/-- **A refusal counts only what the reader may read.** Whether a read is refused for its bound,
    and what it answers otherwise as redacted, is the same for two orderings equal on the
    observable set.
Verifies: SCL-010
Witness: Strata.Query.refusal_visible_witness
Broken: Strata.Query.hidden_filter_leaks -/
theorem refusal_visible (o : POrd P) (pos : α → P) (pass : α → Bool) (p : Plan α) (r : Reader α)
    (h : ReadsVisible r pos pass p) (o1 o2 : List α) (he : observable r o1 = observable r o2)
    (n B fuel limit : Nat) :
    (readRefusing o pos pass n B fuel limit (candsOf p r.vis o1)).map
        (fun x => (x.1.map r.redact, x.2)) =
      (readRefusing o pos pass n B fuel limit (candsOf p r.vis o2)).map
        (fun x => (x.1.map r.redact, x.2)) := by
  have hl : (candsOf p r.vis o1).length = (candsOf p r.vis o2).length := by
    rw [← List.length_map (f := r.redact), ← List.length_map (as := candsOf p r.vis o2) (f := r.redact),
      cands_observable r pos pass p h, cands_observable r pos pass p h, he]
  have hr := (redaction o pos pass p r h o1 o2 he n B fuel none)
  unfold readRefusing
  rw [hl]
  split
  · rfl
  · have h2 := hr.2
    simp only [Prod.mk.injEq] at h2
    have h1 := congrArg Page.examined hr.1
    simp only at h1
    simp only [Except.map, h2.1, h2.2, h1]

/-- explain-query: the plan the planner would choose from the statistics, for the system principal
    only. -/
def explain {S : Type} (who : Principal) (planOf : S → Plan α) (stats : S) : Except Unit (Plan α) :=
  match who with
  | .system => .ok (planOf stats)
  | _ => .error ()

/-- **The kernel's explain guard.** Every principal but the system is refused, and the refusal is
    the same whatever the statistics and the planner. True of `explain` by its definition; it says
    nothing of the route or the slow-query log, which the backend's tests check.
Witness: Strata.Query.explain_system_only_witness
Broken: Strata.Query.explain_open_leaks -/
theorem explain_system_only {S : Type} (who : Principal) (hw : who ≠ .system)
    (planOf planOf' : S → Plan α) (s1 s2 : S) :
    explain who planOf s1 = .error () ∧ explain who planOf s1 = explain who planOf' s2 := by
  cases who with
  | system => exact absurd rfl hw
  | _ => exact ⟨rfl, rfl⟩

/-- A read evaluated on the redacted record: its filter and order are `f ∘ redact` and
    `g ∘ redact`, and its plan's candidate condition does not change under redaction. -/
def Reader.Idem (r : Reader α) : Prop := ∀ x, r.redact (r.redact x) = r.redact x

/-- **The kernel's reads read only what the reader may read.** With an idempotent redaction, a
    filter and an order evaluated on the redacted record and a plan on a field redaction keeps,
    the read satisfies `ReadsVisible`. -/
theorem readsVisible_of_redacted (r : Reader α) (hr : r.Idem) (f : α → Bool) (g : α → P)
    (p : Plan α) (hp : ∀ x, p.cand (r.redact x) = p.cand x) :
    ReadsVisible r (fun x => g (r.redact x)) (fun x => f (r.redact x)) p :=
  { pass_eq := fun x => by simp only [hr x]
    cand_eq := hp
    pos_eq := fun x => by simp only [hr x] }

/-! ## Concrete cases and broken variants -/

/-- Records are (position, value, hidden flag): a hidden record is invisible, and redaction
    clears the value's low bit, which the reader may not read. -/
def rdr : Reader (Nat × Nat × Bool) :=
  { vis := fun x => !x.2.2, redact := fun x => (x.1, x.2.1 / 2 * 2, x.2.2) }

def tpos (x : Nat × Nat × Bool) : Nat := x.1

/-- The filter reads the visible part of the value only. -/
def bigPass (x : Nat × Nat × Bool) : Bool := decide (x.2.1 ≥ 4)

theorem rdr_reads_visible : ReadsVisible rdr tpos bigPass ⟨fun _ => true⟩ :=
  { pass_eq := fun x => by
      show decide (x.2.1 / 2 * 2 ≥ 4) = decide (x.2.1 ≥ 4)
      by_cases h : x.2.1 ≥ 4
      · have h2 : x.2.1 / 2 * 2 ≥ 4 := by omega
        simp [h, h2]
      · have h2 : ¬ (x.2.1 / 2 * 2 ≥ 4) := by omega
        simp [h, h2]
    cand_eq := fun _ => rfl
    pos_eq := fun _ => rfl }

/-- Two states the reader cannot tell apart: a hidden record differs, and a low bit differs. -/
def stateA : List (Nat × Nat × Bool) := [(1, 4, false), (2, 9, true), (3, 6, false)]
def stateB : List (Nat × Nat × Bool) := [(1, 5, false), (2, 0, true), (3, 7, false), (4, 8, true)]

theorem stateAB_obs : observable rdr stateA = observable rdr stateB := by decide

theorem redaction_witness :
    ({ page natOrd tpos bigPass (candsOf ⟨fun _ => true⟩ rdr.vis stateA) 1 2 none with
        rows := (page natOrd tpos bigPass (candsOf ⟨fun _ => true⟩ rdr.vis stateA) 1 2 none).rows.map rdr.redact } : Page _ _) =
      { page natOrd tpos bigPass (candsOf ⟨fun _ => true⟩ rdr.vis stateB) 1 2 none with
        rows := (page natOrd tpos bigPass (candsOf ⟨fun _ => true⟩ rdr.vis stateB) 1 2 none).rows.map rdr.redact } ∧
    ((read natOrd tpos bigPass 1 2 4 (candsOf ⟨fun _ => true⟩ rdr.vis stateA)).1.map rdr.redact,
        (read natOrd tpos bigPass 1 2 4 (candsOf ⟨fun _ => true⟩ rdr.vis stateA)).2) =
      ((read natOrd tpos bigPass 1 2 4 (candsOf ⟨fun _ => true⟩ rdr.vis stateB)).1.map rdr.redact,
        (read natOrd tpos bigPass 1 2 4 (candsOf ⟨fun _ => true⟩ rdr.vis stateB)).2) :=
  redaction natOrd tpos bigPass ⟨fun _ => true⟩ rdr rdr_reads_visible stateA stateB stateAB_obs
    1 2 4 none

theorem refusal_visible_witness :
    (readRefusing natOrd tpos bigPass 1 2 4 1 (candsOf ⟨fun _ => true⟩ rdr.vis stateA)).map
        (fun x => (x.1.map rdr.redact, x.2)) =
      (readRefusing natOrd tpos bigPass 1 2 4 1 (candsOf ⟨fun _ => true⟩ rdr.vis stateB)).map
        (fun x => (x.1.map rdr.redact, x.2)) :=
  refusal_visible natOrd tpos bigPass ⟨fun _ => true⟩ rdr rdr_reads_visible stateA stateB
    stateAB_obs 1 2 4 1

theorem explain_system_only_witness :
    explain (α := Nat) (.user 7) (fun (_ : Nat) => ⟨fun _ => true⟩) 3 = .error () ∧
      explain (α := Nat) (.user 7) (fun (_ : Nat) => ⟨fun _ => true⟩) 3 =
        explain (.user 7) (fun (_ : Nat) => ⟨fun _ => false⟩) 4 :=
  explain_system_only (.user 7) (by decide) _ _ 3 4

/-- A filter on the low bit, which the reader may not read. -/
def oddPass (x : Nat × Nat × Bool) : Bool := x.2.1 % 2 == 1

/-- **Broken variant.** A filter that reads a hidden field gives two states the reader cannot tell
    apart different redacted rows. -/
theorem hidden_filter_leaks :
    ¬ ((read natOrd tpos oddPass 1 2 4 (candsOf ⟨fun _ => true⟩ rdr.vis stateA)).1.map rdr.redact =
        (read natOrd tpos oddPass 1 2 4 (candsOf ⟨fun _ => true⟩ rdr.vis stateB)).1.map rdr.redact ∧
      observable rdr stateA = observable rdr stateB) := by
  decide

theorem rdr_idem : rdr.Idem := by
  intro x
  show (x.1, x.2.1 / 2 * 2 / 2 * 2, x.2.2) = (x.1, x.2.1 / 2 * 2, x.2.2)
  congr 2
  omega

/-- A filter on the hidden low bit, evaluated on the redacted record, reads only what is visible. -/
theorem odd_on_redacted_reads_visible :
    ReadsVisible rdr (fun x => tpos (rdr.redact x)) (fun x => oddPass (rdr.redact x))
      ⟨fun _ => true⟩ :=
  readsVisible_of_redacted rdr rdr_idem oddPass tpos ⟨fun _ => true⟩ (fun _ => rfl)

/-- An explain open to every principal. -/
def explainOpen {S : Type} (planOf : S → Plan α) (stats : S) : Except Unit (Plan α) :=
  .ok (planOf stats)

/-- **Broken variant.** An explain open to a user answers it, so statistics reach it. -/
theorem explain_open_leaks :
    ¬ (explainOpen (α := Nat) (fun (_ : Nat) => ⟨fun _ => true⟩) 3 = .error () ∧
        explain (α := Nat) .system (fun (_ : Nat) => ⟨fun _ => true⟩) 3 = .error ()) := by
  simp [explainOpen, explain]

end Strata.Query
