/-!
# Bulk jobs, query budgets and the archive tier (D-8712, D-8713)

Three small models of what the stores and the bulk runner do:

- **A bulk job resumed after a crash** commits each batch exactly once. A batch is committed whole
  under its key, and a run skips a batch whose key is recorded. The key is the job's and the
  batch's, never the principal's, so whoever resumes the job finds what was committed before. A
  crash stops a run after any number of batches; the resume starts from a progress record that may
  lag the keys.
- **A query budget** charges a read before it runs and adds its time when it ends. A read is
  admitted only when its charge fits what is left of the minute and time is left; a refused read is
  throttled with the start of the next minute, at which it is admitted, unless its charge alone is
  past the quota, which no minute admits.
- **The archive tier** moves records out of the state that loads answer from. Archived records keep
  the shape of their type: a schema change that would reshape it is refused while the archive holds
  records, so an erasure after any accepted change still reads every archived record.
-/

namespace Strata
namespace DataTiers

/-! ## A bulk job across a crash -/

/-- The key batch `k` of job `job` is recorded under when principal `_by` runs it: the job's scope
    and the batch (`bulk::job_scope`). The principal is a parameter to show it is not in the key. -/
def batchKey (job : Nat) (_by : Nat) (k : Nat) : Nat × Nat := (job, k)

/-- One batch of a run: committed, with its key, unless its key is recorded. -/
def step (key : Nat → Nat × Nat) (keys : List (Nat × Nat)) (k : Nat) : List (Nat × Nat) :=
  if key k ∈ keys then keys else keys ++ [key k]

example : step (batchKey 7 1) [(7, 0)] 1 = [(7, 0), (7, 1)] ∧
    step (batchKey 7 2) [(7, 0), (7, 1)] 1 = [(7, 0), (7, 1)] := by decide

/-- A run over the batches `ks`, in order, from the keys recorded. -/
def run (key : Nat → Nat × Nat) (keys : List (Nat × Nat)) (ks : List Nat) : List (Nat × Nat) :=
  ks.foldl (step key) keys

/-- The keys after job `job` of `n` batches, run by `p₁`, crashed after committing `c` batches and
    was resumed by `p₂` from progress record `p` (at or before `c`: the record may lag). -/
def resumed (job p₁ p₂ n c p : Nat) : List (Nat × Nat) :=
  run (batchKey job p₂) (run (batchKey job p₁) [] (List.range c)) (List.range' p (n - p))

example : resumed 7 1 2 5 3 2 = [(7, 0), (7, 1), (7, 2), (7, 3), (7, 4)] := by decide

/-- Keys scoped to the principal instead: a resume by another principal commits batch 0 again. -/
example : run (fun k => (2, k)) (run (fun k => (1, k)) [] [0]) [0] = [(1, 0), (2, 0)] := by
  decide

theorem step_nodup (key : Nat → Nat × Nat) (keys : List (Nat × Nat)) (k : Nat)
    (h : keys.Nodup) : (step key keys k).Nodup := by
  unfold step
  split
  · exact h
  · rename_i hk
    rw [List.nodup_append]
    refine ⟨h, List.nodup_cons.mpr ⟨by simp, List.nodup_nil⟩, ?_⟩
    intro a ha b hb
    rw [List.mem_singleton] at hb
    subst hb
    intro hab
    subst hab
    exact hk ha

theorem run_nodup (key : Nat → Nat × Nat) :
    ∀ (ks : List Nat) (keys : List (Nat × Nat)), keys.Nodup → (run key keys ks).Nodup
  | [], _, h => h
  | k :: ks, keys, h => run_nodup key ks (step key keys k) (step_nodup key keys k h)

theorem mem_step (key : Nat → Nat × Nat) (keys : List (Nat × Nat)) (k : Nat) (x : Nat × Nat) :
    x ∈ step key keys k ↔ x ∈ keys ∨ x = key k := by
  unfold step
  split
  · rename_i hk
    constructor
    · exact Or.inl
    · rintro (h | h)
      · exact h
      · exact h ▸ hk
  · simp [List.mem_append]

theorem mem_run (key : Nat → Nat × Nat) :
    ∀ (ks : List Nat) (keys : List (Nat × Nat)) (x : Nat × Nat),
      x ∈ run key keys ks ↔ x ∈ keys ∨ ∃ k ∈ ks, x = key k
  | [], keys, x => by simp [run]
  | k :: ks, keys, x => by
    show x ∈ run key (step key keys k) ks ↔ _
    rw [mem_run key ks (step key keys k) x, mem_step]
    constructor
    · rintro ((h | h) | ⟨j, hj, h⟩)
      · exact Or.inl h
      · exact Or.inr ⟨k, List.mem_cons_self, h⟩
      · exact Or.inr ⟨j, List.mem_cons_of_mem _ hj, h⟩
    · rintro (h | ⟨j, hj, h⟩)
      · exact Or.inl (Or.inl h)
      · rcases List.mem_cons.mp hj with hj | hj
        · exact Or.inl (Or.inr (hj ▸ h))
        · exact Or.inr ⟨j, hj, h⟩

/-- A bulk job crashed at any point and resumed by any principal, from a progress record that lags
    its commits, commits every batch of the job and no other, each exactly once: the batch keys are
    the job's, so the resume finds the batches committed by whoever ran them (D-8712).
    Verifies: SCL-040 -/
theorem resumed_commits_each_batch_once (job p₁ p₂ n c p : Nat) (hp : p ≤ c) (hc : c ≤ n) :
    (resumed job p₁ p₂ n c p).Nodup ∧
      ∀ x, x ∈ resumed job p₁ p₂ n c p ↔ x.1 = job ∧ x.2 < n := by
  refine ⟨run_nodup _ _ _ (run_nodup _ _ _ List.nodup_nil), fun x => ?_⟩
  obtain ⟨a, b⟩ := x
  unfold resumed
  rw [mem_run, mem_run]
  simp only [batchKey, Prod.mk.injEq, List.mem_range, List.mem_range'_1, List.not_mem_nil,
    false_or]
  constructor
  · rintro (⟨k, hk, ha, hb⟩ | ⟨k, hk, ha, hb⟩)
    · exact ⟨ha, by omega⟩
    · exact ⟨ha, by omega⟩
  · rintro ⟨ha, hb⟩
    by_cases hbp : b < p
    · exact Or.inl ⟨b, by omega, ha, rfl⟩
    · exact Or.inr ⟨b, ⟨by omega, by omega⟩, ha, rfl⟩

/-! ## A query budget

One charged quota (scan and plan cost are alike) and the time quota, in minute windows of
60000 ms, as `query_budget::Meter` keeps them. -/

/-- The window a tenant's reads are counted in: its start and what it has spent. -/
structure Window where
  start : Nat
  cost : Nat
  time : Nat
deriving DecidableEq, Repr

/-- The start of the minute `now` is in. -/
def windowStart (now : Nat) : Nat := now / 60000 * 60000

/-- The window of `now`: the one held, or a fresh one when a new minute has begun. -/
def current (m : Window) (now : Nat) : Window :=
  if m.start = windowStart now then m else ⟨windowStart now, 0, 0⟩

/-- What a read is told. -/
inductive Verdict where
  | admitted
  /-- Refused until `retryAt`, the start of the next minute. -/
  | throttled (retryAt : Nat)
  /-- Refused in every minute: the charge alone is past the quota. -/
  | tooLarge
deriving DecidableEq, Repr

/-- Admit a read charged `c` in window `h` under the quota `cl` and the time quota `tl`, or
    refuse it with nothing charged. -/
def admitIn (cl tl : Nat) (h : Window) (c : Nat) : Verdict × Window :=
  if cl < c then (.tooLarge, h)
  else if tl ≤ h.time then (.throttled (h.start + 60000), h)
  else if cl < h.cost + c then (.throttled (h.start + 60000), h)
  else (.admitted, { h with cost := h.cost + c })

/-- Admit a read charged `c` at `now` (`query_budget::Meter::admit`). -/
def admitRead (cl tl : Nat) (m : Window) (now c : Nat) : Verdict × Window :=
  admitIn cl tl (current m now) c

/-- A read that took `t` ms ends at `now`: its time is added (`Meter::spend_time`). -/
def finish (m : Window) (now t : Nat) : Window :=
  { current m now with time := (current m now).time + t }

example : (admitRead 10 5 ⟨0, 6, 0⟩ 100 4).1 = .admitted ∧
    (admitRead 10 5 ⟨0, 7, 0⟩ 100 4).1 = .throttled 60000 ∧
    (admitRead 10 5 ⟨0, 0, 5⟩ 100 1).1 = .throttled 60000 ∧
    (admitRead 10 5 ⟨0, 0, 0⟩ 100 11).1 = .tooLarge ∧
    (finish ⟨0, 3, 2⟩ 100 4).time = 6 := by decide

theorem current_start (m : Window) (now : Nat) : (current m now).start = windowStart now := by
  unfold current
  split
  · assumption
  · rfl

theorem current_cost (m : Window) (now : Nat) : (current m now).cost ≤ m.cost := by
  unfold current
  split
  · exact Nat.le_refl _
  · exact Nat.zero_le _

theorem admitIn_start (cl tl : Nat) (h : Window) (c : Nat) :
    (admitIn cl tl h c).2.start = h.start := by
  unfold admitIn
  repeat' split
  all_goals rfl

theorem admitIn_cost (cl tl : Nat) (h : Window) (c : Nat) (hh : h.cost ≤ cl) :
    (admitIn cl tl h c).2.cost ≤ cl := by
  unfold admitIn
  repeat' split
  all_goals simp only []
  all_goals omega

theorem admitIn_admitted (cl tl : Nat) (h : Window) (c : Nat)
    (ha : (admitIn cl tl h c).1 = .admitted) : h.time < tl := by
  unfold admitIn at ha
  repeat' split at ha
  all_goals first | omega | (simp at ha)

theorem admitIn_throttled (cl tl : Nat) (h : Window) (c r : Nat)
    (ht : (admitIn cl tl h c).1 = .throttled r) : r = h.start + 60000 ∧ c ≤ cl := by
  unfold admitIn at ht
  repeat' split at ht
  all_goals (simp at ht; try (constructor <;> omega))

theorem admitIn_fresh (cl tl s c : Nat) (hc : c ≤ cl) (htl : 0 < tl) :
    (admitIn cl tl ⟨s, 0, 0⟩ c).1 = .admitted := by
  unfold admitIn
  repeat' split
  all_goals first | rfl | (dsimp only at *; omega)

/-- A minute never admits more than its quota, and admits a read only while it has time left; so
    the time spent passes its quota by at most the time of the reads admitted before it was spent
    (D-8712).
    Verifies: SCL-042 -/
theorem spend_within_limit (cl tl : Nat) (m : Window) (hm : m.cost ≤ cl) (now c t : Nat) :
    (admitRead cl tl m now c).2.cost ≤ cl ∧ (finish m now t).cost ≤ cl ∧
      ((admitRead cl tl m now c).1 = .admitted → (current m now).time < tl) :=
  ⟨admitIn_cost cl tl _ c (Nat.le_trans (current_cost m now) hm),
   Nat.le_trans (current_cost m now) hm,
   admitIn_admitted cl tl _ c⟩

/-- A refused read is throttled with the start of the next minute, after `now`, and the same read
    asked again then, with nothing else in between, is admitted (D-8712).
    Verifies: SCL-042 -/
theorem throttled_names_the_next_minute (cl tl : Nat) (m : Window) (now c r : Nat) (htl : 0 < tl)
    (h : (admitRead cl tl m now c).1 = .throttled r) :
    now < r ∧ r = windowStart now + 60000 ∧
      (admitRead cl tl (admitRead cl tl m now c).2 r c).1 = .admitted := by
  obtain ⟨hr, hc⟩ := admitIn_throttled cl tl _ c r h
  rw [current_start] at hr
  have hlt : now < r := by rw [hr]; unfold windowStart; omega
  have hw : windowStart r = r := by rw [hr]; unfold windowStart; omega
  have hs : (admitRead cl tl m now c).2.start ≠ windowStart r := by
    unfold admitRead
    rw [admitIn_start, current_start, hw, hr]
    omega
  refine ⟨hlt, hr, ?_⟩
  have hfresh : current (admitRead cl tl m now c).2 r = ⟨windowStart r, 0, 0⟩ := by
    unfold current
    split
    · contradiction
    · rfl
  show (admitIn cl tl (current (admitRead cl tl m now c).2 r) c).1 = .admitted
  rw [hfresh]
  exact admitIn_fresh cl tl _ c hc htl

/-- A charge past the quota is refused as too large in every window, never with a retry time:
    no minute admits it (D-8712). -/
theorem too_large_is_never_admitted (cl tl : Nat) (m : Window) (now c : Nat) (h : cl < c) :
    (admitRead cl tl m now c).1 = .tooLarge := by
  simp [admitRead, admitIn, h]

/-! ## The archive tier -/

/-- A record: its id, the shape of the type it was written under, and its content. -/
structure Rec (α : Type) where
  id : Nat
  shape : Nat
  body : α
deriving DecidableEq, Repr

/-- The two tiers of a tenant, the records loads answer from and the archived ones, and the shape
    the schema now gives the type. -/
structure Tiers (α : Type) where
  hot : List (Rec α)
  cold : List (Rec α)
  shape : Nat
deriving Repr

/-- Move the records whose ids are in `ids` from the state to the archive. -/
def archive {α : Type} (ids : List Nat) (s : Tiers α) : Tiers α :=
  { hot := s.hot.filter (fun x => !(ids.contains x.id)),
    cold := s.cold ++ s.hot.filter (fun x => ids.contains x.id),
    shape := s.shape }

/-- Erase with `e` from both tiers alike. Erasure reads a record through the schema now in force:
    a record of another shape is not understood, and is left as it is. -/
def erase {α : Type} (e : α → α) (s : Tiers α) : Tiers α :=
  let one := fun (x : Rec α) => if x.shape = s.shape then { x with body := e x.body } else x
  { hot := s.hot.map one, cold := s.cold.map one, shape := s.shape }

/-- A schema change to shape `to`, migrating the records of the state with `μ` (the stores migrate
    only the state). One that changes the shape is refused while the archive holds records
    (`archive::schema_refusal`); one that keeps it migrates nothing. -/
def change {α : Type} (to : Nat) (μ : α → α) (s : Tiers α) : Option (Tiers α) :=
  if to = s.shape then some s
  else if s.cold = [] then
    some { hot := s.hot.map (fun x => { x with shape := to, body := μ x.body }), cold := [],
           shape := to }
  else none

/-- The same change without the refusal: what the stores did before it. -/
def changeUnchecked {α : Type} (to : Nat) (μ : α → α) (s : Tiers α) : Tiers α :=
  { hot := s.hot.map (fun x => { x with shape := to, body := μ x.body }), cold := s.cold,
    shape := to }

/-- Every record has the shape the schema now gives its type. -/
def Shaped {α : Type} (s : Tiers α) : Prop :=
  ∀ x, x ∈ s.hot ∨ x ∈ s.cold → x.shape = s.shape

/-- A rename after archiving, unrefused: the archived record keeps its old shape, and the erasure
    leaves it as it was. -/
example : (erase (fun _ => "") (changeUnchecked 1 id
    (archive [2] ({ hot := [⟨2, 0, "a@x"⟩], cold := [], shape := 0 } : Tiers String)))).cold
    = [⟨2, 0, "a@x"⟩] := by decide

/-- The same rename with the refusal is not made. -/
example : (change 1 id
    (archive [2] ({ hot := [⟨2, 0, "a@x"⟩], cold := [], shape := 0 } : Tiers String))).isNone
    = true := by decide

theorem archive_shaped {α : Type} (ids : List Nat) (s : Tiers α) (h : Shaped s) :
    Shaped (archive ids s) := by
  intro x hx
  simp only [archive, List.mem_filter, List.mem_append] at hx
  exact h x (by rcases hx with ⟨h1, _⟩ | h1 | ⟨h1, _⟩ <;> simp_all)

theorem change_shaped {α : Type} (to : Nat) (μ : α → α) (s s' : Tiers α) (h : Shaped s)
    (hc : change to μ s = some s') : Shaped s' := by
  unfold change at hc
  split at hc
  · cases hc; exact h
  · split at hc
    · cases hc
      intro x hx
      simp only [List.mem_map, List.not_mem_nil, or_false] at hx
      obtain ⟨y, _, rfl⟩ := hx
      rfl
    · cases hc

/-- No row of a synchronous read is an archived record. A load answers each need by scanning the
    records of the state (`need_by_scan`, which every adapter's load is checked against), and a
    read's rows come from what its loads return (every plan's, `Planner.candidate_sound`); the
    archived ids are gone from the state (D-8713).
    Verifies: SCL-043 -/
theorem synchronous_reads_exclude_archived {α : Type} (read : List (Rec α) → List (Rec α))
    (rows_from : ∀ l x, x ∈ read l → x ∈ l) (needs : List (Rec α → Bool)) (ids : List Nat)
    (s : Tiers α) :
    ∀ x ∈ read (needs.flatMap (fun need => (archive ids s).hot.filter need)), x.id ∉ ids := by
  intro x hx hid
  have hmem := rows_from _ x hx
  simp only [archive, List.mem_flatMap, List.mem_filter] at hmem
  obtain ⟨_, _, ⟨_, hnot⟩, _⟩ := hmem
  simp_all

/-- Archiving loses no record: each is in one tier or the other, before and after. -/
theorem archive_keeps_every_record {α : Type} (ids : List Nat) (s : Tiers α) (x : Rec α) :
    x ∈ (archive ids s).hot ∨ x ∈ (archive ids s).cold ↔ x ∈ s.hot ∨ x ∈ s.cold := by
  simp only [archive, List.mem_filter, List.mem_append]
  by_cases h : x.id ∈ ids <;> simp [h, Or.comm]

/-- An erasure reaches archived records across schema changes: from tiers whose records all have
    the schema's shape, archive some, make any schema change that is accepted, archive again, and
    every archived record is erased as a record of the state is (D-8713).
    Verifies: SCL-044 -/
theorem erasure_reaches_the_archive {α : Type} (e : α → α) (ids ids' : List Nat) (to : Nat)
    (μ : α → α) (s s' : Tiers α) (h : Shaped s) (hc : change to μ (archive ids s) = some s') :
    (erase e (archive ids' s')).cold
      = (archive ids' s').cold.map (fun x => { x with body := e x.body }) := by
  have hs : Shaped (archive ids' s') :=
    archive_shaped ids' s' (change_shaped to μ _ s' (archive_shaped ids s h) hc)
  simp only [erase]
  apply List.map_congr_left
  intro x hx
  simp [hs x (Or.inr hx)]

end DataTiers
end Strata
