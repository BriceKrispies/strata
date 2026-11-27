/-
In-commit typed projections, stamped by (generation nonce, revision) (D-8709, SCL-031).

The store of one object type holds records by id, a revision and a generation nonce. A commit is
accepted only at its base revision and raises the revision by one; a restore puts any records at
any revision under a fresh nonce. The projection holds typed rows by id and a stamp. It applies a
commit only when its stamp is the commit's base under the store's nonce, and a read is answered
only from a ready projection whose stamp is the store's. The typed mapping is any function of a
record, so the theorems hold for every mapping.

Feed and Readiness, the outbox-fed lag and build liveness are Exegra claims and property tests,
not theorems here (ST-3 review).
-/

namespace Strata.Query.Projection

/-- A change to the records of one type: put a record at an id, or delete the id. -/
inductive Op (α : Type) where
  | put (id : Nat) (r : α)
  | del (id : Nat)

/-- One change applied to records by id. -/
def Op.apply {α : Type} : Op α → (Nat → Option α) → (Nat → Option α)
  | .put i r, f => fun j => if j = i then some r else f j
  | .del i, f => fun j => if j = i then none else f j

/-- The changes of a commit, in order. -/
def applyOps {α : Type} (ops : List (Op α)) (f : Nat → Option α) : Nat → Option α :=
  ops.foldl (fun g o => o.apply g) f

/-- A commit: the revision it was decided at and its changes. -/
structure Commit (α : Type) where
  base : Nat
  ops : List (Op α)

/-- The records of one type with the store's generation nonce and revision. -/
structure Store (α : Type) where
  nonce : Nat
  rev : Nat
  recs : Nat → Option α

/-- The store accepts a commit only at its base revision. -/
def Store.commit {α : Type} (s : Store α) (c : Commit α) : Option (Store α) :=
  if c.base = s.rev then some { s with rev := s.rev + 1, recs := applyOps c.ops s.recs } else none

/-- What a projection or an answer is stamped with. -/
structure Stamp where
  nonce : Nat
  rev : Nat
  deriving DecidableEq

/-- A projection: typed rows by id, its stamp, and whether a ready commit put it in service. -/
structure Proj (β : Type) where
  stamp : Stamp
  ready : Bool
  rows : Nat → Option β

/-- The typed mapping of every record. -/
def typedMap {α β : Type} (typed : α → β) (f : Nat → Option α) : Nat → Option β :=
  fun i => (f i).map typed

/-- A change of records as a change of rows. -/
def mapOp {α β : Type} (typed : α → β) : Op α → Op β
  | .put i r => .put i (typed r)
  | .del i => .del i

/-- The in-commit step: apply the commit's changes only when the stamp is its base under the
store's nonce; otherwise leave the projection where it is (no advance over a gap). -/
def Proj.apply {α β : Type} (typed : α → β) (p : Proj β) (nonce : Nat) (c : Commit α) : Proj β :=
  if p.stamp = ⟨nonce, c.base⟩ then
    { p with stamp := ⟨nonce, c.base + 1⟩, rows := applyOps (c.ops.map (mapOp typed)) p.rows }
  else p

/-- A build at the store's state: every record mapped, stamped by the store, ready. -/
def build {α β : Type} (typed : α → β) (s : Store α) : Proj β :=
  { stamp := ⟨s.nonce, s.rev⟩, ready := true, rows := typedMap typed s.recs }

/-- A read: the rows and the stamp they answer at, only from a ready projection stamped with the
store's nonce and revision (SCL-031, SCL-046). -/
def serve {α β : Type} (s : Store α) (p : Proj β) : Option (Stamp × (Nat → Option β)) :=
  if p.ready = true ∧ p.stamp = ⟨s.nonce, s.rev⟩ then some (p.stamp, p.rows) else none

/-- What a run of the store does to the pair. -/
inductive Event (α : Type) where
  | commit (c : Commit α)
  | restore (nonce rev : Nat) (recs : Nat → Option α)
  | rebuild

/-- One event: a commit applied in the commit's path, a restore the projection does not see, a
rebuild beside it switched in. -/
def step {α β : Type} (typed : α → β) : Store α × Proj β → Event α → Store α × Proj β
  | (s, p), .commit c =>
    match s.commit c with
    | some s' => (s', p.apply typed s.nonce c)
    | none => (s, p)
  | (_, p), .restore n r recs => ({ nonce := n, rev := r, recs := recs }, p)
  | (s, _), .rebuild => (s, build typed s)

def run {α β : Type} (typed : α → β) (sp : Store α × Proj β) (evs : List (Event α)) :
    Store α × Proj β :=
  evs.foldl (step typed) sp

/-- Every restore draws a nonce never used before. -/
def FreshRun {α : Type} : List Nat → List (Event α) → Prop
  | _, [] => True
  | used, .restore n _ _ :: es => n ∉ used ∧ FreshRun (n :: used) es
  | used, _ :: es => FreshRun used es

/-- The invariant: under the store's nonce the projection is never ahead of the store, and at the
store's stamp it holds the typed mapping of the store's records. -/
def Inv {α β : Type} (typed : α → β) (s : Store α) (p : Proj β) : Prop :=
  (p.stamp.nonce = s.nonce → p.stamp.rev ≤ s.rev) ∧
  (p.stamp = ⟨s.nonce, s.rev⟩ → p.rows = typedMap typed s.recs)

/-- The nonces seen so far: the store's, the projection's, and those of earlier restores. -/
def nonces {α : Type} (used : List Nat) : List (Event α) → List Nat
  | [] => used
  | .restore n _ _ :: es => nonces (n :: used) es
  | _ :: es => nonces used es

theorem apply_map {α β : Type} (typed : α → β) (ops : List (Op α)) (f : Nat → Option α) :
    applyOps (ops.map (mapOp typed)) (typedMap typed f) = typedMap typed (applyOps ops f) := by
  induction ops generalizing f with
  | nil => rfl
  | cons o os ih =>
    have h : (mapOp typed o).apply (typedMap typed f) = typedMap typed (o.apply f) := by
      cases o with
      | put i r =>
        funext j
        simp only [mapOp, Op.apply, typedMap]
        split <;> rfl
      | del i =>
        funext j
        simp only [mapOp, Op.apply, typedMap]
        split <;> rfl
    simp only [applyOps, List.map_cons, List.foldl_cons] at ih ⊢
    rw [h]
    exact ih (o.apply f)

/-- A build is exact at the store it was built from. -/
theorem build_inv {α β : Type} (typed : α → β) (s : Store α) : Inv typed s (build typed s) :=
  ⟨fun _ => Nat.le_refl _, fun _ => rfl⟩

/-- An accepted commit keeps the invariant: an exact projection is advanced with it, and one
behind stays behind. -/
theorem commit_inv {α β : Type} (typed : α → β) (s s' : Store α) (p : Proj β) (c : Commit α)
    (h : Inv typed s p) (hc : s.commit c = some s') : Inv typed s' (p.apply typed s.nonce c) := by
  unfold Store.commit at hc
  split at hc
  · rename_i hb
    cases hc
    unfold Proj.apply
    split
    · rename_i hs
      have hrows : p.rows = typedMap typed s.recs := h.2 (by rw [hs, hb])
      refine ⟨fun _ => by simp [hb], fun _ => ?_⟩
      show applyOps (c.ops.map (mapOp typed)) p.rows = typedMap typed (applyOps c.ops s.recs)
      rw [hrows, apply_map]
    · rename_i hs
      refine ⟨fun hn => ?_, fun he => ?_⟩
      · have hle := h.1 hn
        have hne : p.stamp.rev ≠ s.rev := by
          intro hr
          apply hs
          cases hp : p.stamp
          simp_all
        show p.stamp.rev ≤ s.rev + 1
        omega
      · exfalso
        have hle := h.1 (by rw [he])
        have : p.stamp.rev = s.rev + 1 := by rw [he]
        omega
  · cases hc

/-- The invariant over any run whose restores draw fresh nonces. -/
theorem run_inv {α β : Type} (typed : α → β) (evs : List (Event α)) :
    ∀ (used : List Nat) (s : Store α) (p : Proj β), Inv typed s p → s.nonce ∈ used →
      p.stamp.nonce ∈ used → FreshRun used evs →
      Inv typed (run typed (s, p) evs).1 (run typed (s, p) evs).2 ∧
      (run typed (s, p) evs).1.nonce ∈ nonces used evs ∧
      (run typed (s, p) evs).2.stamp.nonce ∈ nonces used evs := by
  induction evs with
  | nil =>
    intro used s p h hs hp _
    simp only [run, List.foldl_nil, nonces]
    exact ⟨h, hs, hp⟩
  | cons e es ih =>
    intro used s p h hs hp hf
    cases e with
    | commit c =>
      simp only [run, List.foldl_cons, step, FreshRun, nonces] at hf ⊢
      cases hcs : s.commit c with
      | none => exact ih used s p h hs hp hf
      | some s' =>
        have hn : s'.nonce = s.nonce := by
          unfold Store.commit at hcs; split at hcs <;> cases hcs; rfl
        have hpn : (p.apply typed s.nonce c).stamp.nonce ∈ used := by
          unfold Proj.apply; split
          · exact hs
          · exact hp
        exact ih used s' _ (commit_inv typed s s' p c h hcs) (hn ▸ hs) hpn hf
    | restore n r recs =>
      simp only [run, List.foldl_cons, step, FreshRun, nonces] at hf ⊢
      have hne : p.stamp.nonce ≠ n := fun he => hf.1 (he ▸ hp)
      refine ih (n :: used) _ p ⟨fun he => absurd he hne, fun he => ?_⟩
        (by simp) (List.mem_cons_of_mem _ hp) hf.2
      exact absurd (congrArg Stamp.nonce he) hne
    | rebuild =>
      simp only [run, List.foldl_cons, step, FreshRun, nonces] at hf ⊢
      exact ih used s _ (build_inv typed s) hs hs hf

/-- An exact in-commit projection stays exact under every accepted commit: it is stamped with the
store's new revision and holds the typed mapping of the store's new records. This is SCL-031 for
the commit path; a projection left behind by a crash or a restore is covered by `served_exact`,
which never lets it answer.

Verifies: SCL-031
Witness: Strata.Query.Projection.in_commit_exact_witness
Broken: Strata.Query.Projection.apply_unmapped_broken -/
theorem in_commit_exact {α β : Type} (typed : α → β) (s s' : Store α) (p : Proj β) (c : Commit α)
    (hs : p.stamp = ⟨s.nonce, s.rev⟩) (hr : p.rows = typedMap typed s.recs)
    (hc : s.commit c = some s') :
    (p.apply typed s.nonce c).stamp = ⟨s'.nonce, s'.rev⟩ ∧
      (p.apply typed s.nonce c).rows = typedMap typed s'.recs := by
  unfold Store.commit at hc
  split at hc
  · rename_i hb
    cases hc
    have he : p.stamp = ⟨s.nonce, c.base⟩ := by rw [hs, hb]
    unfold Proj.apply
    simp only [he, ite_true]
    refine ⟨by simp [hb], ?_⟩
    show applyOps (c.ops.map (mapOp typed)) p.rows = typedMap typed (applyOps c.ops s.recs)
    rw [hr, apply_map]
  · cases hc

/-- A served answer is the typed mapping of the store's records at the store's stamp: a
projection without a ready commit, or behind the store, answers nothing (SCL-046).

Verifies: SCL-046
Witness: Strata.Query.Projection.served_exact_witness
Broken: Strata.Query.Projection.serve_unstamped_broken -/
theorem served_exact {α β : Type} (typed : α → β) (used : List Nat) (s : Store α) (p : Proj β)
    (evs : List (Event α)) (h : Inv typed s p) (hs : s.nonce ∈ used) (hp : p.stamp.nonce ∈ used)
    (hf : FreshRun used evs) (st : Stamp) (rows : Nat → Option β)
    (ha : serve (run typed (s, p) evs).1 (run typed (s, p) evs).2 = some (st, rows)) :
    rows = typedMap typed (run typed (s, p) evs).1.recs ∧
      st = ⟨(run typed (s, p) evs).1.nonce, (run typed (s, p) evs).1.rev⟩ := by
  have hi := (run_inv typed evs used s p h hs hp hf).1
  unfold serve at ha
  split at ha
  · rename_i hc
    cases ha
    exact ⟨hi.2 hc.2, hc.2⟩
  · cases ha

/-! ### Non-vacuity: each definition on a concrete case -/

/-- The identity mapping of natural-number records. -/
def idTyped : Nat → Nat := fun n => n

/-- An empty store under nonce 1. -/
def s0 : Store Nat := { nonce := 1, rev := 0, recs := fun _ => none }

/-- A commit, then a restore to a fresh nonce, then a rebuild, then another commit. -/
def evs0 : List (Event Nat) :=
  [.commit ⟨0, [.put 3 7]⟩, .restore 2 5 (fun i => if i = 4 then some 8 else none), .rebuild,
    .commit ⟨5, [.put 4 9, .del 3]⟩]

example : (Op.put 3 7).apply (fun _ => none) 3 = some 7 := rfl
example : (Op.del 3).apply (fun _ => some 1) 3 = none := rfl
example : applyOps [Op.put 1 2, .del 1] (fun _ => some 0) 1 = none := rfl
example : (s0.commit ⟨0, [.put 3 7]⟩).isSome = true := rfl
example : (s0.commit ⟨4, [.put 3 7]⟩).isSome = false := rfl
example : typedMap (fun n : Nat => n + 1) (fun _ => some 1) 0 = some 2 := rfl
example : mapOp (fun n : Nat => n + 1) (Op.put 0 1) = Op.put 0 2 := rfl
example : ((build idTyped s0).apply idTyped 1 ⟨0, [.put 3 7]⟩).stamp = ⟨1, 1⟩ := rfl
example : ((build idTyped s0).apply idTyped 1 ⟨4, [.put 3 7]⟩).stamp = ⟨1, 0⟩ := rfl
example : (serve s0 (build idTyped s0)).isSome = true := rfl
example : (serve s0 { build idTyped s0 with ready := false }).isSome = false := rfl
example : (run idTyped (s0, build idTyped s0) evs0).1.rev = 6 := rfl
example : (run idTyped (s0, build idTyped s0) evs0).2.stamp = ⟨2, 6⟩ := rfl
example : FreshRun [1] evs0 := by simp [FreshRun, evs0]
example : ¬ FreshRun [1] [Event.restore (α := Nat) 1 0 (fun _ => none)] := by simp [FreshRun]
example : Inv idTyped s0 (build idTyped s0) := build_inv idTyped s0
example : nonces [1] evs0 = [2, 1] := rfl
example : (step idTyped (s0, build idTyped s0) .rebuild).2.ready = true := rfl
example : (Stamp.mk 1 2 = Stamp.mk 1 2) := rfl
example : (Commit.mk 0 ([] : List (Op Nat))).base = 0 := rfl
example : (Proj.mk (β := Nat) ⟨0, 0⟩ false (fun _ => none)).ready = false := rfl
example : idTyped 3 = 3 := rfl

/-- The theorem at a concrete run: a commit, a restore, a rebuild and a commit, then a read. -/
theorem served_exact_witness :
    (run idTyped (s0, build idTyped s0) evs0).2.rows 4 = some 9 ∧
      (run idTyped (s0, build idTyped s0) evs0).2.rows 3 = none :=
  have h := served_exact idTyped [1] s0 (build idTyped s0) evs0 (build_inv idTyped s0)
    (List.mem_singleton.mpr rfl) (List.mem_singleton.mpr rfl) (by simp [FreshRun, evs0])
    ⟨2, 6⟩ (run idTyped (s0, build idTyped s0) evs0).2.rows rfl
  ⟨by rw [h.1]; rfl, by rw [h.1]; rfl⟩

/-- A read that skips the stamp check. -/
def serveUnstamped {α β : Type} (_s : Store α) (p : Proj β) : Option (Stamp × (Nat → Option β)) :=
  if p.ready = true then some (p.stamp, p.rows) else none

example : (serveUnstamped s0 (build idTyped s0)).isSome = true := rfl

/-- Without the stamp check a projection left behind by a restore answers with records the store
no longer holds. -/
theorem serve_unstamped_broken :
    ¬ ∀ (s : Store Nat) (p : Proj Nat), Inv idTyped s p →
      ∀ st rows, serveUnstamped s p = some (st, rows) → rows = typedMap idTyped s.recs := by
  intro h
  have := h { nonce := 2, rev := 0, recs := fun _ => some 1 } (build idTyped s0)
    ⟨fun hn => absurd hn (by decide), fun he => absurd (congrArg Stamp.nonce he) (by decide)⟩
    ⟨1, 0⟩ (fun _ => none) rfl
  have := congrFun this 0
  simp [typedMap, idTyped] at this

/-- The in-commit theorem at a concrete commit: a put lands in the projection. -/
theorem in_commit_exact_witness :
    ((build idTyped s0).apply idTyped 1 ⟨0, [.put 3 7]⟩).rows 3 = some 7 :=
  have h := in_commit_exact idTyped s0 { nonce := 1, rev := 1, recs := applyOps [.put 3 7] s0.recs }
    (build idTyped s0) ⟨0, [.put 3 7]⟩ rfl rfl rfl
  by
    show (Proj.apply idTyped (build idTyped s0) s0.nonce ⟨0, [.put 3 7]⟩).rows 3 = some 7
    rw [h.2]; rfl

/-- An in-commit step that advances the stamp without applying the commit's changes. -/
def applyUnmapped {α β : Type} (p : Proj β) (nonce : Nat) (c : Commit α) : Proj β :=
  if p.stamp = ⟨nonce, c.base⟩ then { p with stamp := ⟨nonce, c.base + 1⟩ } else p

example : (applyUnmapped (β := Nat) (build idTyped s0) 1 (⟨0, [.put 3 7]⟩ : Commit Nat)).stamp =
    ⟨1, 1⟩ := rfl

/-- Advancing the stamp without the changes leaves a projection stamped exact that is not. -/
theorem apply_unmapped_broken :
    ¬ ∀ (s s' : Store Nat) (p : Proj Nat) (c : Commit Nat), p.stamp = ⟨s.nonce, s.rev⟩ →
      p.rows = typedMap idTyped s.recs → s.commit c = some s' →
      (applyUnmapped p s.nonce c).rows = typedMap idTyped s'.recs := by
  intro h
  have := h s0 { nonce := 1, rev := 1, recs := applyOps [.put 3 7] s0.recs } (build idTyped s0)
    ⟨0, [.put 3 7]⟩ rfl rfl rfl
  have := congrFun this 3
  simp [applyUnmapped, build, typedMap, idTyped, s0, applyOps, Op.apply] at this

end Strata.Query.Projection
