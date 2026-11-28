/-
Plan soundness on the Need contract (ST-4, former ST-5 and ST-6; D-8703, D-8705, D-8706).

A paged read of a named query, as the kernel runs it over an adapter: the adapter answers a plan's
candidates strictly after a position, in the plan's order (the Need contract: `after`); a page
examines candidates in that order until it holds `n` rows or has examined its bound `B`, and the
next page resumes after the last candidate it examined (`page`). The reader may read some records
(`vis`); only those are candidates, so the bound counts records the reader may read.

The order is any strict total order on positions (`POrd`); a position names the plan's key and the
record id, so the candidates of a plan are strictly sorted. A plan is a candidate condition
(`Plan.cand`): an index range, an equality on a pair or composite index, a folded prefix. It is
sound for a filter when every record that passes the filter is a candidate. The planner chooses
among sound plans with any statistics it likes (`choose`).

The theorems:
- `pages_concat`: with no write between pages, the concatenation of the pages is the unbounded
  scan: the visible records in order that pass the filter (SCL-005).
- `plan_eq_scan` and `stats_never_change_rows`: every sound plan gives the scan's rows, whatever
  statistics chose it (SCL-018).
- `exactly_once`: with writes between pages, a record present and passing on every page, never
  moved across the cursor, is returned exactly once by a read that finishes (SCL-006).
- `cost_le_bound`: a page examines at most its bound of records the reader may read (SCL-013).
- `refused_reads_nothing`: a refused read examines no record, and the refusal is decided by the
  number of records the reader may read (SCL-010 in `Strata.Query.Redaction`).
- `composite_sound`: a composite plan over folded keys, with a marker for keys over the limit, is
  sound for a filter of folded equalities on its leading fields and a condition on the next
  (D-8706). A model of the plan only: no store builds composite indexes yet, so it verifies no
  store requirement (SCL-019 needs the stores' marker rows); that the bytes of a key order as its
  folded values is tested (`crates/kernel/tests/composite.rs`), not proved.

This is a model of the contract, not of `Strata.Reads`' executable planner (`queryPageOn`, whose
row soundness is `queryPageOn_rows_sound`): connecting the two, and the four-way differential, is
ST-16's Need contract. No `sorry`, no added axioms.
-/

namespace Strata.Query

/-- A strict total order on positions. -/
structure POrd (P : Type) where
  lt : P → P → Bool
  irrefl : ∀ a, lt a a = false
  trans : ∀ a b c, lt a b = true → lt b c = true → lt a c = true
  total : ∀ a b, a ≠ b → lt a b = true ∨ lt b a = true

variable {α P : Type}

/-- Strictly increasing positions. -/
def Sorted (o : POrd P) (pos : α → P) (xs : List α) : Prop :=
  List.Pairwise (fun a b => o.lt (pos a) (pos b) = true) xs

/-- The Need contract: the candidates strictly after a position, in order. -/
def after (o : POrd P) (pos : α → P) (cands : List α) : Option P → List α
  | none => cands
  | some c => cands.filter (fun y => o.lt c (pos y))

/-- Examine candidates in order: stop with `n` rows or after `B` examined. The rows kept, and how
    many were examined. -/
def walk (pass : α → Bool) : List α → Nat → Nat → List α × Nat
  | [], _, _ => ([], 0)
  | x :: xs, n, B =>
    if B = 0 ∨ n = 0 then ([], 0)
    else
      let r := walk pass xs (if pass x then n - 1 else n) (B - 1)
      (if pass x then x :: r.1 else r.1, r.2 + 1)

/-- One page: its rows, the cursor it hands back (the last candidate examined), whether the
    candidates are exhausted, and how many it examined. -/
structure Page (α P : Type) where
  rows : List α
  cursor : Option P
  done : Bool
  examined : Nat

def page (o : POrd P) (pos : α → P) (pass : α → Bool) (cands : List α) (n B : Nat)
    (cur : Option P) : Page α P :=
  let xs := after o pos cands cur
  let r := walk pass xs n B
  { rows := r.1,
    cursor := if r.2 = 0 then cur else (xs[r.2 - 1]?).map pos,
    done := decide (r.2 = xs.length),
    examined := r.2 }

/-- A read of pages, each on its own candidate list (a write may come between pages), until a
    page is done or the lists run out. The rows, and whether the last page was done. -/
def readOver (o : POrd P) (pos : α → P) (pass : α → Bool) (n B : Nat) :
    List (List α) → Option P → List α × Bool
  | [], _ => ([], false)
  | cs :: rest, cur =>
    let p := page o pos pass cs n B cur
    if p.done then (p.rows, true)
    else
      let r := readOver o pos pass n B rest p.cursor
      (p.rows ++ r.1, r.2)

/-- A read with no write between pages: the same candidates on every page, `fuel` pages at most. -/
def read (o : POrd P) (pos : α → P) (pass : α → Bool) (n B fuel : Nat) (cands : List α) :
    List α × Bool :=
  readOver o pos pass n B (List.replicate fuel cands) none

/-! ## The walk -/

theorem walk_spec (pass : α → Bool) : ∀ (xs : List α) (n B : Nat),
    (walk pass xs n B).1 = (xs.take (walk pass xs n B).2).filter pass ∧
    (walk pass xs n B).2 ≤ B ∧ (walk pass xs n B).2 ≤ xs.length ∧
    (xs ≠ [] → 0 < n → 0 < B → 0 < (walk pass xs n B).2)
  | [], _, _ => by simp [walk]
  | x :: xs, n, B => by
    by_cases h : B = 0 ∨ n = 0
    · rcases h with h | h <;> simp [walk, h]
    · have hB : B ≠ 0 := fun e => h (Or.inl e)
      have hn : n ≠ 0 := fun e => h (Or.inr e)
      have hw : walk pass (x :: xs) n B =
          (if pass x then x :: (walk pass xs (if pass x then n - 1 else n) (B - 1)).1
           else (walk pass xs (if pass x then n - 1 else n) (B - 1)).1,
           (walk pass xs (if pass x then n - 1 else n) (B - 1)).2 + 1) := by
        simp only [walk, hB, hn, or_self, ite_false]
      rw [hw]
      obtain ⟨h1, h2, h3, _⟩ := walk_spec pass xs (if pass x then n - 1 else n) (B - 1)
      generalize walk pass xs (if pass x then n - 1 else n) (B - 1) = r at h1 h2 h3 ⊢
      refine ⟨?_, by omega, by simp only [List.length_cons]; omega, fun _ _ _ => by omega⟩
      cases hp : pass x
      · simp only [List.take_succ_cons, List.filter_cons, hp, Bool.false_eq_true, ite_false]
        exact h1
      · simp only [List.take_succ_cons, List.filter_cons, hp, ite_true]
        rw [h1]

/-! ## Sorted candidates and the resume rule -/

theorem sorted_filter (o : POrd P) (pos : α → P) (f : α → Bool) (xs : List α)
    (h : Sorted o pos xs) : Sorted o pos (xs.filter f) :=
  List.Pairwise.filter f h

theorem filter_after_sorted (o : POrd P) (pos : α → P) : ∀ (xs : List α) (k : Nat) (hk : k < xs.length),
    Sorted o pos xs → xs.filter (fun z => o.lt (pos xs[k]) (pos z)) = xs.drop (k + 1)
  | [], _, hk, _ => by simp at hk
  | x :: xs, 0, _, h => by
    simp only [List.getElem_cons_zero, List.drop_succ_cons, List.drop_zero, List.filter_cons,
      o.irrefl, Bool.false_eq_true, ite_false]
    have hp := (List.pairwise_cons.mp h).1
    exact List.filter_eq_self.mpr (fun z hz => hp z hz)
  | x :: xs, k + 1, hk, h => by
    have hp := List.pairwise_cons.mp h
    have hk' : k < xs.length := by simp at hk; omega
    simp only [List.getElem_cons_succ, List.drop_succ_cons, List.filter_cons]
    have hlt : o.lt (pos (xs[k]'hk')) (pos x) = false := by
      cases hc : o.lt (pos (xs[k]'hk')) (pos x) with
      | false => rfl
      | true =>
        have := o.trans _ _ _ (hp.1 (xs[k]'hk') (List.getElem_mem _)) hc
        rw [o.irrefl] at this; cases this
    simp only [hlt, Bool.false_eq_true, ite_false]
    exact filter_after_sorted o pos xs k hk' hp.2

theorem after_sorted (o : POrd P) (pos : α → P) (cands : List α) (h : Sorted o pos cands)
    (cur : Option P) : Sorted o pos (after o pos cands cur) := by
  cases cur with
  | none => exact h
  | some c => exact sorted_filter o pos _ cands h

/-- Resuming after a later position of a sorted list's candidates is resuming in the list. -/
theorem filter_after_after (o : POrd P) (pos : α → P) (cands : List α) (c q : P)
    (hcq : o.lt c q = true) :
    cands.filter (fun z => o.lt q (pos z)) =
      (cands.filter (fun z => o.lt c (pos z))).filter (fun z => o.lt q (pos z)) := by
  rw [List.filter_filter]
  apply List.filter_congr
  intro z _
  cases hcz : o.lt c (pos z) with
  | true => simp
  | false =>
    cases hqz : o.lt q (pos z) with
    | false => rfl
    | true =>
      have := o.trans _ _ _ hcq hqz
      rw [hcz] at this; cases this

/-- The candidates after the cursor a page hands back are the ones it did not examine. -/
theorem after_page (o : POrd P) (pos : α → P) (pass : α → Bool) (cands : List α) (n B : Nat)
    (cur : Option P) (h : Sorted o pos cands) :
    after o pos cands (page o pos pass cands n B cur).cursor =
      (after o pos cands cur).drop (page o pos pass cands n B cur).examined := by
  have hs : Sorted o pos (after o pos cands cur) := after_sorted o pos cands h cur
  obtain ⟨_, _, hle, _⟩ := walk_spec pass (after o pos cands cur) n B
  have hex : (page o pos pass cands n B cur).examined = (walk pass (after o pos cands cur) n B).2 :=
    rfl
  by_cases hk : (walk pass (after o pos cands cur) n B).2 = 0
  · have hc : (page o pos pass cands n B cur).cursor = cur := by simp [page, hk]
    rw [hc, hex, hk, List.drop_zero]
  · have hlt : (walk pass (after o pos cands cur) n B).2 - 1 < (after o pos cands cur).length := by
      omega
    have hcur : (page o pos pass cands n B cur).cursor =
        some (pos (after o pos cands cur)[(walk pass (after o pos cands cur) n B).2 - 1]) := by
      simp only [page, hk, ite_false, List.getElem?_eq_getElem hlt, Option.map_some]
    rw [hcur, hex]
    have key := filter_after_sorted o pos (after o pos cands cur) _ hlt hs
    have hk1 : (walk pass (after o pos cands cur) n B).2 - 1 + 1 =
        (walk pass (after o pos cands cur) n B).2 := by omega
    rw [hk1] at key
    rw [← key]
    cases cur with
    | none => rfl
    | some c =>
      have hm : (after o pos cands (some c))[(walk pass (after o pos cands (some c)) n B).2 - 1] ∈
          cands.filter (fun z => o.lt c (pos z)) := List.getElem_mem hlt
      exact filter_after_after o pos cands c _ (List.mem_filter.mp hm).2

/-! ## Pages concatenate to the scan -/

theorem readOver_same (o : POrd P) (pos : α → P) (pass : α → Bool) (n B : Nat) (hn : 0 < n)
    (hB : 0 < B) (cands : List α) (h : Sorted o pos cands) :
    ∀ (fuel : Nat) (cur : Option P), (after o pos cands cur).length < fuel →
      readOver o pos pass n B (List.replicate fuel cands) cur =
        ((after o pos cands cur).filter pass, true)
  | 0, _, hf => by simp at hf
  | fuel + 1, cur, hf => by
    obtain ⟨h1, _, hle, hpos⟩ := walk_spec pass (after o pos cands cur) n B
    have hrows : (page o pos pass cands n B cur).rows =
        ((after o pos cands cur).take (walk pass (after o pos cands cur) n B).2).filter pass := h1
    simp only [List.replicate_succ, readOver]
    by_cases hd : (page o pos pass cands n B cur).done = true
    · simp only [hd, ite_true]
      have hk : (walk pass (after o pos cands cur) n B).2 = (after o pos cands cur).length := by
        simpa [page] using hd
      rw [hrows, hk, List.take_length]
    · simp only [hd, Bool.false_eq_true, ite_false]
      have hne : (walk pass (after o pos cands cur) n B).2 ≠ (after o pos cands cur).length := by
        simpa [page] using hd
      have hxs : after o pos cands cur ≠ [] := by
        intro e; apply hne; rw [e]; simp [walk]
      have hpos' := hpos hxs hn hB
      have ha := after_page o pos pass cands n B cur h
      have hex : (page o pos pass cands n B cur).examined =
          (walk pass (after o pos cands cur) n B).2 := rfl
      have ih := readOver_same o pos pass n B hn hB cands h fuel
        (page o pos pass cands n B cur).cursor (by
          rw [ha, List.length_drop, hex]
          omega)
      rw [ih, ha, hrows, hex, ← List.filter_append, List.take_append_drop]

/-- **Pages concatenate to the scan.** With no write between pages, `n` rows a page, a bound of
    `B` candidates a page, and enough pages, a read finishes and its rows are the scan: the
    candidates in order that pass the filter.
Verifies: SCL-005
Witness: Strata.Query.pages_concat_witness
Broken: Strata.Query.pages_without_resume_repeat -/
theorem pages_concat (o : POrd P) (pos : α → P) (pass : α → Bool) (n B fuel : Nat) (hn : 0 < n)
    (hB : 0 < B) (cands : List α) (h : Sorted o pos cands) (hf : cands.length < fuel) :
    read o pos pass n B fuel cands = (cands.filter pass, true) :=
  readOver_same o pos pass n B hn hB cands h fuel none hf

/-- **Cost within the bound.** A page examines at most `B` candidates, and candidates are only
    records the reader may read.
Verifies: SCL-013
Witness: Strata.Query.cost_le_bound_witness
Broken: Strata.Query.pages_without_resume_repeat -/
theorem cost_le_bound (o : POrd P) (pos : α → P) (pass vis : α → Bool) (records : List α)
    (n B : Nat) (cur : Option P) :
    (page o pos pass (records.filter vis) n B cur).examined ≤ B ∧
      ∀ x ∈ after o pos (records.filter vis) cur, vis x = true := by
  refine ⟨(walk_spec pass _ n B).2.1, ?_⟩
  intro x hx
  cases cur with
  | none => exact (List.mem_filter.mp hx).2
  | some c => exact (List.mem_filter.mp (List.mem_filter.mp hx).1).2

/-! ## Plans and statistics -/

/-- A plan: the candidate condition of its index. Its order is the query's (the position). -/
structure Plan (α : Type) where
  cand : α → Bool

/-- A plan is sound for a filter when every record that passes is a candidate. -/
def Plan.Sound (p : Plan α) (pass : α → Bool) : Prop := ∀ x, pass x = true → p.cand x = true

/-- The candidates of a plan: the records the reader may read, in order, that it names. -/
def candsOf (p : Plan α) (vis : α → Bool) (ordered : List α) : List α :=
  ordered.filter (fun x => vis x && p.cand x)

/-- The scan: the records the reader may read, in order, that pass the filter. -/
def scan (vis pass : α → Bool) (ordered : List α) : List α :=
  ordered.filter (fun x => vis x && pass x)

theorem plan_rows (p : Plan α) (vis pass : α → Bool) (ordered : List α) (hp : p.Sound pass) :
    (candsOf p vis ordered).filter pass = scan vis pass ordered := by
  simp only [candsOf, scan, List.filter_filter]
  apply List.filter_congr
  intro x _
  cases hx : pass x <;> simp [hx, hp x]

/-- **Every sound plan reads the scan.** A paged read through any sound plan finishes with the
    rows of the unbounded scan. -/
theorem plan_eq_scan (o : POrd P) (pos : α → P) (p : Plan α) (vis pass : α → Bool)
    (ordered : List α) (h : Sorted o pos ordered) (hp : p.Sound pass) (n B fuel : Nat)
    (hn : 0 < n) (hB : 0 < B) (hf : ordered.length < fuel) :
    read o pos pass n B fuel (candsOf p vis ordered) = (scan vis pass ordered, true) := by
  have hs : Sorted o pos (candsOf p vis ordered) := sorted_filter o pos _ ordered h
  have hl : (candsOf p vis ordered).length < fuel :=
    Nat.lt_of_le_of_lt (List.length_filter_le _ _) hf
  rw [pages_concat o pos pass n B fuel hn hB (candsOf p vis ordered) hs hl,
    plan_rows p vis pass ordered hp]

/-- The planner: the plan at any index the statistics pick, falling back to the scan's plan
    (every record a candidate). -/
def choose {S : Type} (pick : S → List (Plan α) → Nat) (stats : S) (plans : List (Plan α)) :
    Plan α :=
  plans[pick stats plans]?.getD ⟨fun _ => true⟩

/-- **Statistics never change the rows.** Whatever the statistics and however the planner picks
    among sound plans, a read returns the scan's rows.
Verifies: SCL-018
Witness: Strata.Query.stats_never_change_rows_witness
Broken: Strata.Query.unsound_plan_changes_rows -/
theorem stats_never_change_rows {S : Type} (o : POrd P) (pos : α → P)
    (pick : S → List (Plan α) → Nat) (s1 s2 : S) (plans : List (Plan α))
    (vis pass : α → Bool) (hs : ∀ p ∈ plans, p.Sound pass) (ordered : List α)
    (h : Sorted o pos ordered) (n B fuel : Nat) (hn : 0 < n) (hB : 0 < B)
    (hf : ordered.length < fuel) :
    read o pos pass n B fuel (candsOf (choose pick s1 plans) vis ordered) =
      read o pos pass n B fuel (candsOf (choose pick s2 plans) vis ordered) := by
  have sound : ∀ s, (choose pick s plans).Sound pass := by
    intro s
    unfold choose
    cases hq : plans[pick s plans]? with
    | none => intro _ _; rfl
    | some q => exact hs q (List.mem_of_getElem? hq)
  rw [plan_eq_scan o pos _ vis pass ordered h (sound s1) n B fuel hn hB hf,
    plan_eq_scan o pos _ vis pass ordered h (sound s2) n B fuel hn hB hf]


/-! ## Writes between pages: exactly once -/

/-- In a sorted list, a member not after the `k`-th element is among the first `k + 1`. -/
theorem mem_take_of_not_after (o : POrd P) (pos : α → P) (xs : List α) (k : Nat)
    (hk : k < xs.length) (hs : Sorted o pos xs) (x : α) (hx : x ∈ xs)
    (hn : o.lt (pos xs[k]) (pos x) = false) : x ∈ xs.take (k + 1) := by
  rw [← List.take_append_drop (k + 1) xs] at hx
  rcases List.mem_append.mp hx with h | h
  · exact h
  · rw [← filter_after_sorted o pos xs k hk hs] at h
    rw [(List.mem_filter.mp h).2] at hn; cases hn

/-- A member of the first `k + 1` is the `k`-th or before it. -/
theorem le_of_mem_take (o : POrd P) (pos : α → P) (xs : List α) (k : Nat) (hk : k < xs.length)
    (hs : Sorted o pos xs) (y : α) (hy : y ∈ xs.take (k + 1)) (z : P)
    (hz : o.lt (pos xs[k]) z = true) : o.lt (pos y) z = true := by
  obtain ⟨j, hj, rfl⟩ := List.getElem_of_mem hy
  have hj' : j ≤ k := by simp at hj; omega
  simp only [List.getElem_take]
  rcases Nat.lt_or_eq_of_le hj' with h | h
  · have := List.pairwise_iff_getElem.mp hs j k (by omega) hk h
    exact o.trans _ _ _ this hz
  · subst h; exact hz

/-- The cursor a page hands back when it examined `k > 0` candidates. -/
theorem page_cursor (o : POrd P) (pos : α → P) (pass : α → Bool) (cs : List α) (n B : Nat)
    (cur : Option P) (hk : (walk pass (after o pos cs cur) n B).2 ≠ 0)
    (hlt : (walk pass (after o pos cs cur) n B).2 - 1 < (after o pos cs cur).length) :
    (page o pos pass cs n B cur).cursor =
      some (pos (after o pos cs cur)[(walk pass (after o pos cs cur) n B).2 - 1]) := by
  simp only [page, hk, ite_false, List.getElem?_eq_getElem hlt, Option.map_some]

/-- The rows of a read are strictly sorted and all after its incoming cursor. -/
theorem readOver_sorted (o : POrd P) (pos : α → P) (pass : α → Bool) (n B : Nat) :
    ∀ (css : List (List α)) (cur : Option P), (∀ cs ∈ css, Sorted o pos cs) →
      Sorted o pos (readOver o pos pass n B css cur).1 ∧
        ∀ y ∈ (readOver o pos pass n B css cur).1, ∀ c, cur = some c → o.lt c (pos y) = true
  | [], _, _ => by simp [readOver, Sorted]
  | cs :: rest, cur, hall => by
    have hsort := hall cs (List.mem_cons_self ..)
    have hsx : Sorted o pos (after o pos cs cur) := after_sorted o pos cs hsort cur
    obtain ⟨h1, _, hle, _⟩ := walk_spec pass (after o pos cs cur) n B
    have rows_eq : (page o pos pass cs n B cur).rows =
        ((after o pos cs cur).take (walk pass (after o pos cs cur) n B).2).filter pass := by
      simp only [page, h1]
    have rows_sorted : Sorted o pos (page o pos pass cs n B cur).rows := by
      rw [rows_eq]; exact List.Pairwise.filter _ (List.Pairwise.take hsx)
    have rows_after : ∀ y ∈ (page o pos pass cs n B cur).rows, ∀ c, cur = some c →
        o.lt c (pos y) = true := by
      intro y hy c hc
      rw [rows_eq] at hy
      have hy' := List.mem_of_mem_take (List.mem_filter.mp hy).1
      subst hc
      exact (List.mem_filter.mp hy').2
    by_cases hdn : (page o pos pass cs n B cur).done = true
    · simp only [readOver, hdn, ite_true]
      exact ⟨rows_sorted, rows_after⟩
    · simp only [readOver, hdn, Bool.false_eq_true, ite_false]
      obtain ⟨ihs, iha⟩ := readOver_sorted o pos pass n B rest
        (page o pos pass cs n B cur).cursor (fun c h => hall c (List.mem_cons_of_mem _ h))
      by_cases hk : (walk pass (after o pos cs cur) n B).2 = 0
      · have hc0 : (page o pos pass cs n B cur).cursor = cur := by simp [page, hk]
        have hr0 : (page o pos pass cs n B cur).rows = [] := by rw [rows_eq, hk]; simp
        rw [hr0, List.nil_append]
        exact ⟨ihs, fun y hy c hc => iha y hy c (hc0.trans hc)⟩
      · have hlt : (walk pass (after o pos cs cur) n B).2 - 1 < (after o pos cs cur).length := by
          omega
        have hcur := page_cursor o pos pass cs n B cur hk hlt
        have hk1 : (walk pass (after o pos cs cur) n B).2 - 1 + 1 =
            (walk pass (after o pos cs cur) n B).2 := by omega
        refine ⟨List.pairwise_append.mpr ⟨rows_sorted, ihs, ?_⟩, ?_⟩
        · intro y hy z hz
          rw [rows_eq] at hy
          have hy' := (List.mem_filter.mp hy).1
          rw [← hk1] at hy'
          exact le_of_mem_take o pos _ _ hlt hsx y hy' _ (iha z hz _ hcur)
        · intro y hy c hc
          rcases List.mem_append.mp hy with h | h
          · exact rows_after y h c hc
          · have hm := List.getElem_mem hlt
            subst hc
            exact o.trans _ _ _ (List.mem_filter.mp hm).2 (iha y h _ hcur)

/-- A record on every page's candidates that passes, and lies after the incoming cursor, is in the
    rows of a read that finishes. -/
theorem readOver_mem (o : POrd P) (pos : α → P) (pass : α → Bool) (n B : Nat) (x : α)
    (hx : pass x = true) :
    ∀ (css : List (List α)) (cur : Option P), (∀ cs ∈ css, Sorted o pos cs ∧ x ∈ cs) →
      (∀ c, cur = some c → o.lt c (pos x) = true) →
      (readOver o pos pass n B css cur).2 = true → x ∈ (readOver o pos pass n B css cur).1
  | [], _, _, _, hd => by simp [readOver] at hd
  | cs :: rest, cur, hall, hcur, hd => by
    obtain ⟨hsort, hmem⟩ := hall cs (List.mem_cons_self ..)
    have hxs : x ∈ after o pos cs cur := by
      cases cur with
      | none => exact hmem
      | some c => exact List.mem_filter.mpr ⟨hmem, hcur c rfl⟩
    have hsx : Sorted o pos (after o pos cs cur) := after_sorted o pos cs hsort cur
    obtain ⟨h1, _, hle, _⟩ := walk_spec pass (after o pos cs cur) n B
    have rows_eq : (page o pos pass cs n B cur).rows =
        ((after o pos cs cur).take (walk pass (after o pos cs cur) n B).2).filter pass := by
      simp only [page, h1]
    have hrest : ∀ c', (page o pos pass cs n B cur).cursor = c' →
        (∀ c, c' = some c → o.lt c (pos x) = true) →
        (readOver o pos pass n B rest c').2 = true → x ∈ (readOver o pos pass n B rest c').1 :=
      fun c' _ h h' => readOver_mem o pos pass n B x hx rest c'
        (fun c hc => hall c (List.mem_cons_of_mem _ hc)) h h'
    by_cases hdn : (page o pos pass cs n B cur).done = true
    · simp only [readOver, hdn, ite_true]
      have hk : (walk pass (after o pos cs cur) n B).2 = (after o pos cs cur).length := by
        simpa [page] using hdn
      rw [rows_eq, hk, List.take_length]
      exact List.mem_filter.mpr ⟨hxs, hx⟩
    · simp only [readOver, hdn, Bool.false_eq_true, ite_false] at hd ⊢
      by_cases hk : (walk pass (after o pos cs cur) n B).2 = 0
      · have hc0 : (page o pos pass cs n B cur).cursor = cur := by simp [page, hk]
        exact List.mem_append_right _ (hrest _ rfl (fun c h => hcur c (hc0.symm.trans h)) hd)
      · have hlt : (walk pass (after o pos cs cur) n B).2 - 1 < (after o pos cs cur).length := by
          omega
        have hcur' := page_cursor o pos pass cs n B cur hk hlt
        cases hl : o.lt (pos (after o pos cs cur)[(walk pass (after o pos cs cur) n B).2 - 1]) (pos x) with
        | true =>
          exact List.mem_append_right _
            (hrest _ rfl (fun c hc => by rw [hcur'] at hc; cases hc; exact hl) hd)
        | false =>
          apply List.mem_append_left
          have hin := mem_take_of_not_after o pos _ _ hlt hsx x hxs hl
          have hk1 : (walk pass (after o pos cs cur) n B).2 - 1 + 1 =
              (walk pass (after o pos cs cur) n B).2 := by omega
          rw [hk1] at hin
          rw [rows_eq]
          exact List.mem_filter.mpr ⟨hin, hx⟩

/-- **Exactly once under writes.** A page may read candidates changed by writes since the page
    before. A record that is a candidate of every page and passes on each (it exists for the whole
    read and is never moved across the cursor), in a read that finishes, is returned exactly once.
Verifies: SCL-006
Witness: Strata.Query.exactly_once_witness
Broken: Strata.Query.pages_without_resume_repeat -/
theorem exactly_once [DecidableEq α] (o : POrd P) (pos : α → P) (pass : α → Bool) (n B : Nat) (x : α)
    (hx : pass x = true) (css : List (List α)) (hall : ∀ cs ∈ css, Sorted o pos cs ∧ x ∈ cs)
    (hd : (readOver o pos pass n B css none).2 = true) :
    (readOver o pos pass n B css none).1.count x = 1 := by
  have hs := (readOver_sorted o pos pass n B css none (fun cs h => (hall cs h).1)).1
  have hnd : (readOver o pos pass n B css none).1.Nodup := by
    refine hs.imp ?_
    intro a b hab e; subst e; rw [o.irrefl] at hab; cases hab
  exact hnd.count_of_mem
    (readOver_mem o pos pass n B x hx css none hall (fun _ h => by cases h) hd)

/-! ## Refusals -/

/-- A read through a plan, refused before any page when it would have to examine more records the
    reader may read than `limit` allows (the scan fallback's bound): the refusal is decided by the
    count of candidates only. The rows, whether it finished, and what its first page examined. -/
def readRefusing (o : POrd P) (pos : α → P) (pass : α → Bool) (n B fuel limit : Nat)
    (cands : List α) : Except Unit (List α × Bool × Nat) :=
  if limit < cands.length then .error ()
  else .ok ((read o pos pass n B fuel cands).1, (read o pos pass n B fuel cands).2,
    (page o pos pass cands n B none).examined)

/-- **A refusal reads nothing.** A refused read is decided before any page, so it returns no row
    and examines no record; it is decided by the number of candidates alone, so two candidate
    lists of the same length are refused alike. -/
theorem refused_reads_nothing (o : POrd P) (pos : α → P) (pass : α → Bool)
    (n B fuel limit : Nat) (c1 c2 : List α)
    (hr : readRefusing o pos pass n B fuel limit c1 = .error ()) (hl : c1.length = c2.length) :
    limit < c1.length ∧ readRefusing o pos pass n B fuel limit c2 = .error () := by
  unfold readRefusing at hr ⊢
  by_cases h : limit < c1.length
  · exact ⟨h, by rw [← hl]; simp [h]⟩
  · simp [h] at hr

/-! ## Composite and folded keys -/

/-- A record of the composite model: an id and its field values. -/
structure Rec (F V : Type) where
  id : Nat
  val : F → V

/-- The composite index of fields `fs` over values folded by `fold`: a key is the folded values
    of the fields, and a key over the limit (`long`) keeps only a marker row, so its record is a
    candidate of every plan of the index and is answered from the records. -/
structure Composite (F V : Type) where
  fs : List F
  fold : V → V
  long : List V → Bool

def Composite.key {F V : Type} (ix : Composite F V) (r : Rec F V) : List V :=
  ix.fs.map (fun f => ix.fold (r.val f))

/-- A plan of a composite index: folded equality on the leading fields, then a condition on the
    next key component (a range or a folded prefix), as a test on the folded value. -/
def Composite.plan {F V : Type} [DecidableEq V] (ix : Composite F V) (eqs : List V)
    (next : V → Bool) : Plan (Rec F V) :=
  ⟨fun r => ix.long (ix.key r) ||
    ((ix.key r).take eqs.length == eqs.map ix.fold &&
      match (ix.key r)[eqs.length]? with
      | some v => next v
      | none => true)⟩

/-- The filter a composite plan serves: each leading field equal to its value after folding (a
    case-insensitive equality), and the next field's folded value meeting `next`. -/
def Composite.filter {F V : Type} [DecidableEq V] (ix : Composite F V) (eqs : List V)
    (next : V → Bool) (r : Rec F V) : Bool :=
  (List.zip (ix.fs.take eqs.length) eqs).all (fun p => ix.fold (r.val p.1) == ix.fold p.2) &&
    decide (eqs.length ≤ ix.fs.length) &&
    match ix.fs[eqs.length]? with
    | some f => next (ix.fold (r.val f))
    | none => true

theorem take_map_zip {F V : Type} [DecidableEq V] (g : F → V) (fold : V → V) :
    ∀ (fs : List F) (eqs : List V), eqs.length ≤ fs.length →
      (List.zip (fs.take eqs.length) eqs).all (fun p => fold (g p.1) == fold p.2) = true →
      (fs.map (fun f => fold (g f))).take eqs.length = eqs.map fold
  | _, [], _, _ => by simp
  | [], _ :: _, h, _ => by simp at h
  | f :: fs, e :: es, h, ha => by
    simp only [List.length_cons, List.take_succ_cons, List.zip_cons_cons, List.all_cons,
      Bool.and_eq_true, beq_iff_eq] at ha
    simp only [List.map_cons, List.length_cons, List.take_succ_cons, List.cons.injEq]
    exact ⟨ha.1, take_map_zip g fold fs es (by simp at h; omega) ha.2⟩

/-- **Composite plans are sound.** A plan of a composite index over folded keys, with markers for
    keys over the limit, names every record that passes its filter: folded equality on the leading
    fields and a condition on the next. With `plan_eq_scan` its pages are the scan ordered by the
    same folded key, and a record whose key is over the limit is found through its marker. The
    model's plan, not a store's: see the module note.
Witness: Strata.Query.composite_sound_witness
Broken: Strata.Query.unfolded_plan_unsound -/
theorem composite_sound {F V : Type} [DecidableEq V] (ix : Composite F V) (eqs : List V)
    (next : V → Bool) : (ix.plan eqs next).Sound (ix.filter eqs next) := by
  intro r hr
  simp only [Composite.filter, Bool.and_eq_true, decide_eq_true_eq] at hr
  obtain ⟨⟨hall, hlen⟩, hnext⟩ := hr
  simp only [Composite.plan, Bool.or_eq_true, Bool.and_eq_true, beq_iff_eq]
  right
  refine ⟨take_map_zip r.val ix.fold ix.fs eqs hlen hall, ?_⟩
  simp only [Composite.key, List.getElem?_map]
  cases h : ix.fs[eqs.length]? with
  | none => simp
  | some f => simp only [h] at hnext; simpa using hnext

/-- A record whose key is over the limit is a candidate of every plan of the index: the marker. -/
theorem marker_candidate {F V : Type} [DecidableEq V] (ix : Composite F V) (eqs : List V)
    (next : V → Bool) (r : Rec F V) (h : ix.long (ix.key r) = true) :
    (ix.plan eqs next).cand r = true := by
  simp [Composite.plan, h]

/-! ## Concrete cases and broken variants -/

/-- Positions are numbers. -/
def natOrd : POrd Nat where
  lt a b := decide (a < b)
  irrefl a := by simp
  trans a b c h1 h2 := by simp at *; omega
  total a b h := by
    rcases Nat.lt_or_gt_of_ne h with h | h
    · left; simpa using h
    · right; simpa using h

/-- Rows are (position, value); a row passes when its value is even. -/
def evenPass (x : Nat × Nat) : Bool := x.2 % 2 == 0

def rows5 : List (Nat × Nat) := [(1, 2), (2, 3), (3, 4), (5, 6), (8, 7)]

theorem rows5_sorted : Sorted natOrd Prod.fst rows5 := by
  simp [Sorted, rows5, natOrd]

theorem pages_concat_witness :
    read natOrd Prod.fst evenPass 1 2 6 rows5 = (rows5.filter evenPass, true) :=
  pages_concat natOrd Prod.fst evenPass 1 2 6 (by decide) (by decide) rows5 rows5_sorted
    (by decide)

theorem cost_le_bound_witness :
    (page natOrd Prod.fst evenPass (rows5.filter (fun _ => true)) 3 2 none).examined ≤ 2 ∧
      ∀ x ∈ after natOrd Prod.fst (rows5.filter (fun _ => true)) none, (fun _ => true) x = true :=
  cost_le_bound natOrd Prod.fst evenPass (fun _ => true) rows5 3 2 none

/-- A write between pages: later pages see a new row (4, 10) before the cursor and (9, 12) after
    it; (3, 4) is on every page's candidates and comes once. -/
def racing : List (List (Nat × Nat)) :=
  [rows5, [(1, 2), (2, 3), (3, 4), (4, 10), (5, 6), (8, 7), (9, 12)],
   [(1, 2), (2, 3), (3, 4), (4, 10), (5, 6), (8, 7), (9, 12)],
   [(1, 2), (2, 3), (3, 4), (4, 10), (5, 6), (8, 7), (9, 12)],
   [(1, 2), (2, 3), (3, 4), (4, 10), (5, 6), (8, 7), (9, 12)]]

theorem exactly_once_witness :
    (readOver natOrd Prod.fst evenPass 1 2 racing none).1.count (3, 4) = 1 :=
  exactly_once natOrd Prod.fst evenPass 1 2 (3, 4) (by decide) racing
    (by
      intro cs h
      simp only [racing, List.mem_cons, List.not_mem_nil, or_false] at h
      rcases h with rfl | rfl | rfl | rfl | rfl <;> simp [Sorted, natOrd, rows5])
    (by decide)

/-- **Broken variant.** A pager that starts each page again from the first candidate (no resume
    after the cursor) repeats rows: its concatenation is not the scan. -/
theorem pages_without_resume_repeat :
    ¬ (Sorted natOrd Prod.fst rows5 →
        (page natOrd Prod.fst evenPass rows5 1 2 none).rows ++
          (page natOrd Prod.fst evenPass rows5 1 2 none).rows ++
          (page natOrd Prod.fst evenPass rows5 1 2 none).rows = rows5.filter evenPass) := by
  intro h
  have := h rows5_sorted
  revert this
  decide

/-- **Broken variant.** A plan that is not sound for the filter (rows with a position below 3)
    loses rows the scan returns. -/
theorem unsound_plan_changes_rows :
    ¬ ((candsOf (α := Nat × Nat) ⟨fun x => decide (x.1 < 3)⟩ (fun _ => true) rows5).filter evenPass =
        scan (fun _ => true) evenPass rows5) := by
  decide

/-- The statistics are a number; the planner picks the plan at that index. -/
def pickAt (s : Nat) (_ : List (Plan (Nat × Nat))) : Nat := s

/-- Two sound plans for `evenPass`: every row a candidate, or the rows with an even value. -/
def twoPlans : List (Plan (Nat × Nat)) := [⟨fun _ => true⟩, ⟨fun x => x.2 % 2 == 0⟩]

theorem twoPlans_sound : ∀ p ∈ twoPlans, p.Sound evenPass := by
  intro p hp x hx
  simp only [twoPlans, List.mem_cons, List.not_mem_nil, or_false] at hp
  rcases hp with rfl | rfl
  · rfl
  · simpa [evenPass] using hx

theorem stats_never_change_rows_witness :
    read natOrd Prod.fst evenPass 1 2 6 (candsOf (choose pickAt 0 twoPlans) (fun _ => true) rows5) =
      read natOrd Prod.fst evenPass 1 2 6 (candsOf (choose pickAt 1 twoPlans) (fun _ => true) rows5) :=
  stats_never_change_rows natOrd Prod.fst pickAt 0 1 twoPlans (fun _ => true) evenPass
    twoPlans_sound rows5 rows5_sorted 1 2 6 (by decide) (by decide) (by decide)

/-- Two string fields as lists of letters, folded to lower case by `Char.toLower`. -/
def nameIx : Composite Bool (List Char) :=
  { fs := [true, false], fold := fun s => s.map Char.toLower,
    long := fun k => decide (k.length > 4) }

def bob : Rec Bool (List Char) := { id := 1, val := fun b => if b then ['B', 'o', 'b'] else ['x'] }

theorem composite_sound_witness :
    (nameIx.plan [['b', 'o', 'b']] (fun _ => true)).cand bob = true :=
  composite_sound nameIx [['b', 'o', 'b']] (fun _ => true) bob (by decide)

/-- **Broken variant.** An index on the unfolded value misses "Bob" for a case-insensitive "bob". -/
theorem unfolded_plan_unsound :
    ¬ (({ nameIx with fold := id } : Composite Bool (List Char)).plan [['b', 'o', 'b']]
        (fun _ => true)).cand bob = nameIx.filter [['b', 'o', 'b']] (fun _ => true) bob := by
  decide

end Strata.Query
