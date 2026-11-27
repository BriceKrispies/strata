/-!
# Bulk jobs, query budgets and the archive tier (D-8712, D-8713)

Three small models of what the stores and the bulk runner do:

- **A bulk job resumed after a crash** commits each batch exactly once. A batch is committed whole
  under its key, and a run skips a batch whose key is recorded. A crash stops a run after any
  number of batches; the resume starts from a progress record that may lag the keys. Whatever the
  crash point and the lag, the keys at the end are the batches `0 .. n`, each once.
- **A query budget** admits a read only when its charge fits what is left of the minute, so what
  a minute admits never exceeds the quota.
- **The archive tier** moves records out of the state a synchronous read is given: no row of a
  synchronous read (any read whose rows come from the records it is given) is an archived record,
  and no record is lost. An erasure applies to both tiers alike, so it reaches a record whether it
  was archived before or after the erasure.
-/

namespace Strata
namespace DataTiers

/-! ## A bulk job across a crash -/

/-- One batch of a run: committed, with its key, unless its key is recorded. -/
def step (keys : List Nat) (k : Nat) : List Nat :=
  if k ∈ keys then keys else keys ++ [k]

example : step [0] 1 = [0, 1] ∧ step [0, 1] 1 = [0, 1] := by decide

/-- A run over the batches `ks`, in order, from the keys recorded. -/
def run (keys : List Nat) (ks : List Nat) : List Nat :=
  ks.foldl step keys

example : run [1] [0, 1, 2] = [1, 0, 2] := by decide

/-- The keys after a job of `n` batches crashed after committing `c` of them and was resumed from
    progress record `p` (at or before `c`: the record may lag the commits). -/
def resumed (n c p : Nat) : List Nat :=
  run (run [] (List.range c)) (List.range' p (n - p))

example : resumed 5 3 2 = [0, 1, 2, 3, 4] := by decide

theorem step_nodup (keys : List Nat) (k : Nat) (h : keys.Nodup) : (step keys k).Nodup := by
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

theorem run_nodup : ∀ (ks keys : List Nat), keys.Nodup → (run keys ks).Nodup
  | [], _, h => h
  | k :: ks, keys, h => run_nodup ks (step keys k) (step_nodup keys k h)

theorem mem_step (keys : List Nat) (k x : Nat) : x ∈ step keys k ↔ x ∈ keys ∨ x = k := by
  unfold step
  split
  · rename_i hk
    constructor
    · exact Or.inl
    · rintro (h | h)
      · exact h
      · exact h ▸ hk
  · simp [List.mem_append]

theorem mem_run : ∀ (ks keys : List Nat) (x : Nat), x ∈ run keys ks ↔ x ∈ keys ∨ x ∈ ks
  | [], keys, x => by simp [run]
  | k :: ks, keys, x => by
    show x ∈ run (step keys k) ks ↔ _
    rw [mem_run ks (step keys k) x, mem_step, List.mem_cons]
    constructor
    · rintro ((h | h) | h)
      · exact Or.inl h
      · exact Or.inr (Or.inl h)
      · exact Or.inr (Or.inr h)
    · rintro (h | h | h)
      · exact Or.inl (Or.inl h)
      · exact Or.inl (Or.inr h)
      · exact Or.inr h

/-- A bulk job resumed after a crash at any point, from a progress record that lags its commits,
    commits every batch of the job and no other, each exactly once (D-8712).
    Verifies: SCL-040 -/
theorem resumed_commits_each_batch_once (n c p : Nat) (hp : p ≤ c) (hc : c ≤ n) :
    (resumed n c p).Nodup ∧ ∀ k, k ∈ resumed n c p ↔ k < n := by
  refine ⟨run_nodup _ _ (run_nodup _ _ List.nodup_nil), fun k => ?_⟩
  unfold resumed
  rw [mem_run, mem_run, List.mem_range, List.mem_range'_1]
  constructor
  · rintro ((h | h) | ⟨_, h⟩)
    · simp at h
    · omega
    · omega
  · intro hk
    by_cases hkp : k < p
    · exact Or.inl (Or.inr (by omega))
    · exact Or.inr ⟨by omega, by omega⟩

/-! ## A query budget -/

/-- What a minute has spent after charges `cs`, from `used`: a charge is admitted only when it fits
    what is left of `limit`, and a refused charge spends nothing. -/
def spend (limit : Nat) : Nat → List Nat → Nat
  | used, [] => used
  | used, c :: cs => if used + c ≤ limit then spend limit (used + c) cs else spend limit used cs

example : spend 10 0 [4, 4, 4, 2] = 10 := by decide

/-- A minute never admits more than its quota: whatever the charges, what is spent stays within the
    limit (D-8712).
    Verifies: SCL-042 -/
theorem spend_within_limit (limit : Nat) :
    ∀ (cs : List Nat) (used : Nat), used ≤ limit → spend limit used cs ≤ limit
  | [], _, h => h
  | c :: cs, used, h => by
    unfold spend
    split
    · exact spend_within_limit limit cs (used + c) (by assumption)
    · exact spend_within_limit limit cs used h

/-- A charge is refused exactly when it would take the minute past its limit. -/
theorem refused_at_the_bound (limit used c : Nat) :
    spend limit used [c] = used ↔ (used + c ≤ limit → c = 0) := by
  simp only [spend]
  split <;> constructor <;> intro h <;> omega

/-! ## The archive tier -/

/-- A record: its id and its content. -/
abbrev Row (α : Type) := Nat × α

/-- The two tiers of a tenant: the records loads return, and the archived ones. -/
structure Tiers (α : Type) where
  hot : List (Row α)
  cold : List (Row α)

/-- Move the records whose ids are in `ids` from the state to the archive. -/
def archive {α : Type} (ids : List Nat) (s : Tiers α) : Tiers α :=
  { hot := s.hot.filter (fun x => !(ids.contains x.1)),
    cold := s.cold ++ s.hot.filter (fun x => ids.contains x.1) }

/-- Erase from both tiers alike: `e` rewrites a record's content and keeps its id. -/
def erase {α : Type} (e : α → α) (s : Tiers α) : Tiers α :=
  { hot := s.hot.map (fun x => (x.1, e x.2)), cold := s.cold.map (fun x => (x.1, e x.2)) }

example : (erase (fun _ => "") ({ hot := [(1, "a")], cold := [(2, "b")] } : Tiers String)).cold
    = [(2, "")] := by decide

example : (archive [2] ({ hot := [(1, "a"), (2, "b")], cold := [] } : Tiers String)).cold
    = [(2, "b")] := by decide

/-- No row of a synchronous read is an archived record: a read whose rows come from the records it
    is given (every plan's, `Planner.candidate_sound`) is given the state, from which the archived
    ids are gone (D-8713).
    Verifies: SCL-043 -/
theorem synchronous_reads_exclude_archived {α : Type} (read : List (Row α) → List (Row α))
    (rows_from : ∀ l x, x ∈ read l → x ∈ l) (ids : List Nat) (s : Tiers α) :
    ∀ x ∈ read (archive ids s).hot, x.1 ∉ ids := by
  intro x hx hid
  have hmem := rows_from _ x hx
  simp only [archive, List.mem_filter] at hmem
  simp at hmem
  exact hmem.2 hid

/-- Archiving loses no record: each is in one tier or the other, before and after. -/
theorem archive_keeps_every_record {α : Type} (ids : List Nat) (s : Tiers α) (x : Row α) :
    x ∈ (archive ids s).hot ∨ x ∈ (archive ids s).cold ↔ x ∈ s.hot ∨ x ∈ s.cold := by
  simp only [archive, List.mem_filter, List.mem_append]
  by_cases h : x.1 ∈ ids <;> simp [h, Or.comm]

/-- An erasure reaches archived records: erasing and then archiving gives the tiers that archiving
    and then erasing gives, so a record archived before the erasure is erased as one archived after
    it (D-8713).
    Verifies: SCL-044 -/
theorem erasure_reaches_the_archive {α : Type} (e : α → α) (ids : List Nat) (s : Tiers α) :
    archive ids (erase e s) = erase e (archive ids s) := by
  simp only [archive, erase, List.filter_map, List.map_append]
  rfl

end DataTiers
end Strata
