import Strata.Reads

/-!
# What a planned read returns

Every row a named query returns, whatever its plan (window, index, pair or scan) and cursor, is a stored
record of the query's type that the reader may read, given as the reader receives it (redacted), on which
the query's filter, with the request's parameters, is exactly `true`.
-/

namespace Strata
namespace Planner

theorem mem_ins {α : Type} (c : α → α → Ordering) (x y : α) :
    ∀ l : List α, y ∈ sortWith.ins c x l ↔ y = x ∨ y ∈ l
  | [] => by simp [sortWith.ins]
  | z :: zs => by
    unfold sortWith.ins
    split
    · rw [List.mem_cons, mem_ins c x y zs, List.mem_cons, or_left_comm]
    · rw [List.mem_cons]

theorem mem_sortWith {α : Type} (c : α → α → Ordering) (y : α) :
    ∀ l : List α, y ∈ sortWith c l ↔ y ∈ l
  | [] => by simp [sortWith]
  | x :: xs => by
    show y ∈ sortWith.ins c x (sortWith c xs) ↔ _
    rw [mem_ins, mem_sortWith c y xs, List.mem_cons]

theorem mem_records (c : Ctx) (x : Row) : x ∈ c.records ↔ x ∈ c.src.recs c.q.ty := by
  unfold Ctx.records byId
  exact mem_sortWith _ x _

/-- A row the reader may be given: a stored record of the query's type that the reader may read,
    redacted, on which the filter with the request's parameters is exactly `true`. -/
def RowSound (c : Ctx) (x : Row) : Prop :=
  ∃ r, (x.1, r) ∈ c.src.recs c.q.ty ∧ c.src.canRead c.reader c.q.ty r = true ∧
    x.2 = redact c.spec.rules c.reader c.q.ty r ∧ c.passes x.2 = true

theorem candidate_sound (c : Ctx) (cand : Row) (hc : cand ∈ c.records) (hv : c.visible cand.2 = true)
    (hp : c.passes (c.shown cand.2) = true) : RowSound c (cand.1, c.shown cand.2) :=
  ⟨cand.2, (mem_records c cand).mp hc, hv, rfl, hp⟩

/-! ## The scan -/

theorem scanRowsOn_sound (src : Src) (spec : ReadSpec) (p : Principal) (q : QueryDef)
    (x : RecordId × Record) (hx : x ∈ scanRowsOn src spec p q) :
    ∃ r, (x.1, r) ∈ src.recs q.ty ∧ src.canRead p q.ty r = true ∧
      x.2 = redact spec.rules p q.ty r ∧ condHolds (readEnv p x.2) q.filter = true := by
  unfold scanRowsOn at hx
  obtain ⟨⟨id, r⟩, hmem, hx⟩ := List.mem_filterMap.mp hx
  dsimp only at hx
  split at hx
  · rename_i hv
    split at hx
    · rename_i hf
      cases hx
      exact ⟨r, hmem, hv, rfl, hf⟩
    · cases hx
  · cases hx

theorem scan_rows_sound (c : Ctx) (x : Row)
    (hx : x ∈ queryAllOn c.src.toSrc c.spec c.reader (c.q.bind c.params)) : RowSound c x := by
  unfold queryAllOn at hx
  exact scanRowsOn_sound _ _ _ _ x (List.mem_mergeSort.mp hx)

theorem scanAt_sound (c : Ctx) (off size : Nat) (r : ReadResult) (h : scanAt c off size = .ok r) :
    ∀ x ∈ r.rows, RowSound c x := by
  unfold scanAt at h
  split at h
  · cases h
  · cases h
    intro x hx
    exact scan_rows_sound c x (List.mem_of_mem_drop (List.mem_of_mem_take hx))

theorem scanFrom_sound (c : Ctx) (ip : IPlan) (st : Start) (size : Nat) (r : ReadResult)
    (h : scanFrom c ip st size = .ok r) : ∀ x ∈ r.rows, RowSound c x := by
  unfold scanFrom at h
  split at h
  · cases h
  · cases h
    intro x hx
    exact scan_rows_sound c x (List.mem_of_mem_drop (List.mem_of_mem_take hx))

/-! ## The window -/

theorem planQuery_window {sch : Option Schema} {rules : FieldRules} {q : QueryDef}
    (h : planQuery sch rules q = .window) : q.filter = none := by
  cases hf : q.filter with
  | none => rfl
  | some flt =>
    exfalso
    unfold planQuery at h
    rw [hf] at h
    split at h
    · cases h
    · cases sch with
      | none => cases h
      | some s =>
        dsimp only at h
        repeat' split at h
        all_goals cases h

theorem window_sound (c : Ctx) (hf : c.q.filter = none) (after : Option RecordId) (size : Nat) :
    ∀ x ∈ (window c after size).rows, RowSound c x := by
  intro x hx
  unfold window at hx
  dsimp only at hx
  obtain ⟨q, hq, rfl⟩ := List.mem_map.mp hx
  obtain ⟨hw, hv⟩ := List.mem_filter.mp (List.mem_of_mem_take hq)
  obtain ⟨hr, _⟩ := List.mem_filter.mp (List.mem_of_mem_take hw)
  refine candidate_sound c q hr hv ?_
  simp [Ctx.passes, QueryDef.bind, hf, condHolds]

/-! ## The merge loop -/

/-- Every candidate a stream holds, still to come or in its buffer, is a record of the type. -/
def StreamsIn (c : Ctx) (ss : List Stream) : Prop :=
  ∀ s ∈ ss, ∀ x, (x ∈ s.remaining ∨ x ∈ s.buffer) → x ∈ c.records

theorem fill_in (c : Ctx) (ss : List Stream) (h : StreamsIn c ss) :
    StreamsIn c (ss.map Stream.fill) := by
  intro s' hs' x hx
  obtain ⟨s, hs, rfl⟩ := List.mem_map.mp hs'
  apply h s hs x
  unfold Stream.fill at hx
  split at hx
  · dsimp only at hx
    rcases hx with hx | hx
    · exact Or.inl (List.mem_of_mem_drop hx)
    · exact Or.inl (List.mem_of_mem_take hx)
  · exact hx

theorem popAt_in (c : Ctx) : ∀ (ss : List Stream) (i : Nat), StreamsIn c ss → StreamsIn c (popAt ss i)
  | [], _, _ => by simp [popAt, StreamsIn]
  | s :: ss, 0, h => by
    intro s' hs' x hx
    simp only [popAt, List.mem_cons] at hs'
    rcases hs' with rfl | hs'
    · apply h s List.mem_cons_self x
      dsimp only at hx
      rcases hx with hx | hx
      · exact Or.inl hx
      · exact Or.inr (List.mem_of_mem_drop hx)
    · exact h s' (List.mem_cons_of_mem _ hs') x hx
  | s :: ss, i + 1, h => by
    intro s' hs' x hx
    simp only [popAt, List.mem_cons] at hs'
    rcases hs' with rfl | hs'
    · exact h s' List.mem_cons_self x hx
    · exact popAt_in c ss i (fun t ht => h t (List.mem_cons_of_mem _ ht)) s' hs' x hx

theorem front_in (c : Ctx) (ss : List Stream) (i : Nat) (cand : Row) (h : StreamsIn c ss)
    (hc : ss[i]?.bind (·.buffer.head?) = some cand) : cand ∈ c.records := by
  cases hs : ss[i]? with
  | none => rw [hs] at hc; cases hc
  | some s =>
    rw [hs] at hc
    have hmem : s ∈ ss := List.mem_of_getElem? hs
    cases hb : s.buffer with
    | nil => simp [hb] at hc
    | cons y ys =>
      simp only [Option.bind_some, hb, List.head?_cons, Option.some.injEq] at hc
      subst hc
      exact h s hmem y (Or.inr (by rw [hb]; exact List.mem_cons_self))

theorem takeCand_streams (c : Ctx) (ip : IPlan) (size : Nat) (run : Run) (ss : List Stream)
    (cand : Row) : (takeCand c ip size run ss cand).1.streams = ss := by
  unfold takeCand
  dsimp only
  split
  · split <;> rfl
  · rfl

theorem takeCand_rows (c : Ctx) (ip : IPlan) (size : Nat) (run : Run) (ss : List Stream) (cand : Row)
    (hc : cand ∈ c.records) (hr : ∀ x ∈ run.rows, RowSound c x) :
    ∀ x ∈ (takeCand c ip size run ss cand).1.rows, RowSound c x := by
  unfold takeCand
  dsimp only
  split
  · rename_i hv
    split
    · rename_i hp
      intro x hx
      dsimp only at hx
      rcases List.mem_append.mp hx with hx | hx
      · exact hr x hx
      · rw [List.mem_singleton] at hx
        subst hx
        exact candidate_sound c cand hc hv hp
    · exact hr
  · exact hr

theorem indexLoop_sound (c : Ctx) (ip : IPlan) (size : Nat) :
    ∀ fuel run, StreamsIn c run.streams → (∀ x ∈ run.rows, RowSound c x) →
      ∀ x ∈ (indexLoop c ip size fuel run).2.rows, RowSound c x := by
  intro fuel
  induction fuel with
  | zero => intro run _ hr; exact hr
  | succ n ih =>
    intro run hs hr
    have hf := fill_in c run.streams hs
    unfold indexLoop
    dsimp only
    split
    · exact hr
    · rename_i i _
      split
      · exact hr
      · rename_i cand hcand
        have hc := front_in c _ i cand hf hcand
        have hs' : StreamsIn c (takeCand c ip size run (popAt (run.streams.map Stream.fill) i) cand).1.streams := by
          rw [takeCand_streams]; exact popAt_in c _ i hf
        have hr' := takeCand_rows c ip size run (popAt (run.streams.map Stream.fill) i) cand hc hr
        rcases hT : takeCand c ip size run (popAt (run.streams.map Stream.fill) i) cand with ⟨run', full⟩
        rw [hT] at hs' hr'
        dsimp only
        split
        · exact hr'
        · split
          · exact hr'
          · exact ih run' hs' hr'

theorem candidates_in (c : Ctx) (ip : IPlan) (lo hi : Bound) (after : Option Position) (x : Row)
    (hx : x ∈ candidates ip c.records lo hi after) : x ∈ c.records := by
  unfold candidates at hx
  exact (List.mem_filter.mp ((mem_sortWith _ x _).mp hx)).1

theorem index_sound (c : Ctx) (ip : IPlan) (bs : List (Bound × Bound)) (st : Start) (size : Nat)
    (r : ReadResult) (h : index c ip bs st size = .ok r) : ∀ x ∈ r.rows, RowSound c x := by
  have hs : StreamsIn c (bs.map fun (lo, hi) =>
      ({ remaining := candidates ip c.records lo hi (match st with
          | .beginning => none
          | .afterId id => some { v := lo.v.getD .null, id := id }
          | .atPos pos => some pos), buffer := [], done := false } : Stream)) := by
    intro s hs' x hx
    obtain ⟨⟨lo, hi⟩, _, rfl⟩ := List.mem_map.mp hs'
    rcases hx with hx | hx
    · exact candidates_in c ip lo hi _ x hx
    · simp at hx
  have hl := fun fuel => indexLoop_sound c ip size fuel
    { streams := _, rows := [], examined := 0, lastExamined := none, lastVisible := none, lastRow := none }
    hs (by intro x hx; simp at hx)
  unfold index at h
  dsimp only at h
  repeat' (first
    | exact scanFrom_sound c ip _ size r h
    | (cases h <;> exact hl _)
    | split at h)

/-! ## Every plan -/

/-- Every row of a planned page is one the reader may be given. -/
theorem pageOf_sound (c : Ctx) (size : Nat) (cursor : Option Cursor) (r : ReadResult)
    (h : pageOf c size cursor = .ok r) : ∀ x ∈ r.rows, RowSound c x := by
  unfold pageOf at h
  generalize hp : planQuery (c.src.schema c.q.ty) c.spec.rules c.q = plan at h
  cases plan with
  | window =>
    have hf := planQuery_window hp
    rcases cursor with _ | (_ | _ | ⟨_, _⟩) <;> dsimp only at h <;>
      first
      | (cases h; exact window_sound c hf _ _)
      | cases h
  | scan =>
    rcases cursor with _ | (_ | _ | ⟨_, _⟩) <;> dsimp only at h <;>
      first
      | exact scanAt_sound c _ _ r h
      | cases h
  | index ip =>
    dsimp only at h
    repeat' split at h
    all_goals first
      | exact scanAt_sound c _ _ r h
      | exact index_sound c ip _ _ _ r h
      | (cases h; intro x hx; cases hx)
      | cases h

/-! ## `in` probes (ST-21)

`field in [list]` and `field in $p` plan as list probes, as `atom_of` makes them; their streams are
merged by `indexLoop`, which `index_sound` and `pageOf_sound` cover. -/

theorem atomOf_in_list (q : QueryDef) (s : Scope) (f : FieldId) (es : List Elem) :
    atomOf q (.mem (.field s f) (.lit (.list es))) = some (f, .inp (.inList (es.map Elem.toVal))) := rfl

theorem atomOf_in_param (q : QueryDef) (s : Scope) (f : FieldId) (n : String)
    (h : q.params.contains n = true) :
    atomOf q (.mem (.field s f) (.param n)) = some (f, .inp (.inParam n)) := by
  have h' : n ∈ q.params := by simpa using h
  simp [atomOf, fieldOf, h']

/-- A list that resolves to streams has one to sixteen of them (`MAX_IN_VALUES`). -/
theorem listStreams_bounded (items : List Val) (bs : List (Bound × Bound))
    (h : listStreams items = .streams bs) : 0 < bs.length ∧ bs.length ≤ 16 := by
  unfold listStreams at h
  dsimp only at h
  split at h
  · cases h
  · split at h
    · cases h
    · rename_i hne
      split at h
      · cases h
      · rename_i hle
        cases h
        simp only [List.length_map]
        refine ⟨?_, by omega⟩
        cases hv : (List.foldl (fun acc v => insertSorted v acc) [] (List.filter (· != .null) items)) with
        | nil => simp [hv] at hne
        | cons _ _ => simp

end Planner

/-- Every row of a named query's page, whatever its plan and cursor, is a stored record of the query's
    type that the reader may read, redacted by the read rules, on which the query's filter with the
    request's parameters is exactly `true`. -/
theorem queryPageOn_rows_sound (src : QSrc) (spec : ReadSpec) (p : Principal) (qid : QueryId)
    (params : List (String × Val)) (page : Option Nat) (cursor : Option Cursor) (r : ReadResult)
    (h : queryPageOn src spec p qid params page cursor = .ok r) :
    ∃ q, spec.queries.lookup qid = some q ∧ ∀ x ∈ r.rows, ∃ rec, (x.1, rec) ∈ src.recs q.ty ∧
      src.canRead p q.ty rec = true ∧ x.2 = redact spec.rules p q.ty rec ∧
      condHolds (readEnv p x.2) (q.bind params).filter = true := by
  unfold queryPageOn at h
  cases hq : spec.queries.lookup qid with
  | none => rw [hq] at h; cases h
  | some q =>
    rw [hq] at h
    dsimp only at h
    refine ⟨q, rfl, ?_⟩
    split at h
    · cases h
    · split at h
      · cases h
      · split at h
        · cases h
        · exact Planner.pageOf_sound _ _ _ r h

/-- The same for a tenant's read. -/
theorem queryPage_rows_sound (t : Tenant) (spec : ReadSpec) (p : Principal) (qid : QueryId)
    (params : List (String × Val)) (page : Option Nat) (cursor : Option Cursor) (r : ReadResult)
    (h : queryPage t spec p qid params page cursor = .ok r) :
    ∃ q, spec.queries.lookup qid = some q ∧ ∀ x ∈ r.rows, ∃ rec, (x.1, rec) ∈ t.recordsOf q.ty ∧
      t.canRead p q.ty rec = true ∧ x.2 = redact spec.rules p q.ty rec ∧
      condHolds (readEnv p x.2) (q.bind params).filter = true :=
  queryPageOn_rows_sound (QSrc.ofTenant t) spec p qid params page cursor r h

end Strata
