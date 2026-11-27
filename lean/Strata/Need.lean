import Strata.PlanProofs

/-!
# The Need contract: what a store answers to `Need::IndexPage` and `Need::PairPage`

The kernel's planned read does not read records itself: each stream of candidates asks the store for
pages (`crates/kernel/src/query_plan.rs`, `index_need` and `fetch`; the stores in `crates/storage-api`,
`storage-sqlite`, `storage-postgres`). This module states what an answer to one such Need must be, as
properties a store can be held to, and shows that the planner model (`Planner.index`, whose streams take
`candidates` 200 at a time) relies on nothing else:

- **Record set** (`Need.holds`): an index page holds the records whose value of the field is a single
  value (not `null`, not a list) between the bounds; a pair page the records whose value of the field is
  the page's one value, which is itself a single value.
- **Order** (`Need.cmp`): the key (the field's value, or for a pair page the value of the order field,
  `null` when missing), reversed when descending, then the record id ascending.
- **Resume rule** (`Need.past`, `Need.resume`): a page starts strictly after a position (a key and an id),
  and the next page of a full one starts after the position of its last record.
- **Size**: at most `limit` records, fewer only when no more qualify.

`Meets` is the contract a store's own page is held to; `meets_eq_answer` shows it determines the answer.
The kernel relies on less: its `fetch` computes `index_page` or `pair_page` again over the records the store
loaded, so it needs only that the loaded records are records of the type and include the answer (`Covers`);
`answer_of_covers` shows the kernel's page is then the answer, whatever order or how many the store loaded.
`pages_eq_chunks` shows the pages the kernel's resume loop gets from such a store are the 200-candidate chunks
of the stream, and `Fed` with `indexLoop_fed` that every buffer the planner model's merge loop loads, at every
round, is the next of those chunks. The theorems about the rows of a query (pages concatenate to the scan,
exactly-once under writes) are stated on top of these, elsewhere.

These theorems establish the meaning of the boundary type `need` (variants `index-page` and `pair-page`,
`specifications/boundary.jsonc`) for the planner; no requirement states that meaning alone, so they carry no
`Verifies:` line. KRN-2525's clauses about how a store reads its index (one lookup per value, at most two
ranges, no key over 240 bytes and a scan for a longer probe) are not modelled here; the store tests check them.
-/

namespace Strata
namespace Planner

/-! ## Lawful comparisons -/

/-- A comparison that is antisymmetric and whose "at most" (`≠ .gt`) is transitive. -/
structure Lawful {α : Type} (c : α → α → Ordering) : Prop where
  swap : ∀ a b, (c a b).swap = c b a
  le_trans : ∀ a b d, c a b ≠ .gt → c b d ≠ .gt → c a d ≠ .gt

namespace Lawful

variable {α : Type} {c : α → α → Ordering}

theorem refl (h : Lawful c) (a : α) : c a a = .eq := by
  have := h.swap a a
  cases hc : c a a <;> simp_all [Ordering.swap]

theorem gt_iff (h : Lawful c) (a b : α) : c a b = .gt ↔ c b a = .lt := by
  rw [← h.swap a b]; cases c a b <;> simp [Ordering.swap]

theorem eq_symm (h : Lawful c) {a b : α} (e : c a b = .eq) : c b a = .eq := by
  have := h.swap a b; rw [e] at this; simpa [Ordering.swap] using this.symm

theorem lt_le_lt (h : Lawful c) {a b d : α} (h1 : c a b = .lt) (h2 : c b d ≠ .gt) : c a d = .lt := by
  have hle := h.le_trans a b d (by simp [h1]) h2
  cases had : c a d with
  | lt => rfl
  | gt => exact absurd had hle
  | eq =>
    have := h.le_trans b d a h2 (by simp [h.eq_symm had])
    exact absurd ((h.gt_iff b a).2 h1) this

theorem le_lt_lt (h : Lawful c) {a b d : α} (h1 : c a b ≠ .gt) (h2 : c b d = .lt) : c a d = .lt := by
  have hle := h.le_trans a b d h1 (by simp [h2])
  cases had : c a d with
  | lt => rfl
  | gt => exact absurd had hle
  | eq =>
    have := h.le_trans d a b (by simp [h.eq_symm had]) h1
    exact absurd ((h.gt_iff d b).2 h2) this

theorem eq_eq (h : Lawful c) {a b d : α} (h1 : c a b = .eq) (h2 : c b d = .eq) : c a d = .eq := by
  have hle := h.le_trans a b d (by simp [h1]) (by simp [h2])
  have hge := h.le_trans d b a (by simp [h.eq_symm h2]) (by simp [h.eq_symm h1])
  cases had : c a d with
  | eq => rfl
  | gt => exact absurd had hle
  | lt => exact absurd ((h.gt_iff d a).2 had) hge

theorem lt_trans (h : Lawful c) {a b d : α} (h1 : c a b = .lt) (h2 : c b d = .lt) : c a d = .lt :=
  h.lt_le_lt h1 (by simp [h2])

theorem lt_asymm (h : Lawful c) {a b : α} (h1 : c a b = .lt) : c b a ≠ .lt := by
  rw [(h.gt_iff b a).2 h1]; simp

theorem flip (h : Lawful c) : Lawful (fun a b => c b a) where
  swap a b := h.swap b a
  le_trans a b d hab hbd := h.le_trans d b a hbd hab

/-- Comparing by one key, then by another. -/
theorem then_ {β γ : Type} {c1 : β → β → Ordering} {c2 : γ → γ → Ordering} (h1 : Lawful c1)
    (h2 : Lawful c2) (k1 : α → β) (k2 : α → γ) :
    Lawful (fun a b => (c1 (k1 a) (k1 b)).then (c2 (k2 a) (k2 b))) where
  swap a b := by simp only [Ordering.swap_then, h1.swap, h2.swap]
  le_trans a b d hab hbd := by
    have t : ∀ o1 o2 : Ordering, o1.then o2 ≠ .gt ↔ o1 = .lt ∨ (o1 = .eq ∧ o2 ≠ .gt) := by
      intro o1 o2; cases o1 <;> cases o2 <;> decide
    rw [t] at hab hbd ⊢
    rcases hab with hab | ⟨hab, hab2⟩ <;> rcases hbd with hbd | ⟨hbd, hbd2⟩
    · exact Or.inl (h1.lt_le_lt hab (by simp [hbd]))
    · exact Or.inl (h1.lt_le_lt hab (by simp [hbd]))
    · exact Or.inl (h1.le_lt_lt (by simp [hab]) hbd)
    · exact Or.inr ⟨h1.eq_eq hab hbd, h2.le_trans _ _ _ hab2 hbd2⟩

end Lawful

theorem valCmp_lawful : Lawful Val.cmp where
  swap a b := by
    unfold Val.cmp
    have ht := Val.leb_total a b
    cases h1 : a.leb b <;> cases h2 : b.leb a <;> simp_all [Ordering.swap]
  le_trans a b d hab hbd := by
    have k : ∀ x y : Val, Val.cmp x y ≠ .gt ↔ x.leb y = true := by
      intro x y; unfold Val.cmp; cases x.leb y <;> cases y.leb x <;> simp
    rw [k] at hab hbd ⊢
    exact Val.leb_trans hab hbd

theorem natCmp_lawful : Lawful (fun a b : Nat => compare a b) where
  swap a b := Nat.compare_swap a b
  le_trans a b d hab hbd := by
    rw [Nat.compare_ne_gt] at hab hbd ⊢; omega

/-- The order of index positions (a key and a record id): `indexCmp`. -/
def keyCmp (desc : Bool) (a b : Val × Nat) : Ordering := indexCmp a.1 a.2 b.1 b.2 desc

theorem keyCmp_lawful (desc : Bool) : Lawful (keyCmp desc) := by
  have hv : Lawful (fun x y : Val => if desc then (Val.cmp x y).swap else Val.cmp x y) := by
    cases desc
    · simpa using valCmp_lawful
    · simpa [valCmp_lawful.swap] using valCmp_lawful.flip
  exact Lawful.then_ hv natCmp_lawful Prod.fst Prod.snd

/-- Two positions in the same place have the same record id. -/
theorem keyCmp_eq_id {desc : Bool} {a b : Val × Nat} (h : keyCmp desc a b = .eq) : a.2 = b.2 :=
  Nat.compare_eq_eq.mp ((Ordering.then_eq_eq
    (o₁ := if desc then (Val.cmp a.1 b.1).swap else Val.cmp a.1 b.1) (o₂ := compare a.2 b.2)).1 h).2

/-! ## The Need -/

/-- A page of candidates the kernel asks a store for (`Need::IndexPage`, `Need::PairPage`, without the
    object type, which the records given already are). -/
inductive Need where
  /-- The records whose value of `field` is a single value between `lo` and `hi`. -/
  | indexPage (field : FieldId) (lo hi : Bound) (desc : Bool) (after : Option Position) (limit : Nat)
  /-- The records whose value of `field` is `value`, in the order of `order`. -/
  | pairPage (field : FieldId) (value : Val) (order : FieldId) (desc : Bool) (after : Option Position)
      (limit : Nat)
  deriving Repr

namespace Need

/-- The key a record is placed at: the field's value, or for a pair page the order field's. -/
def key : Need → Record → Val
  | .indexPage f .., r => r.fields.get f
  | .pairPage _ _ o .., r => r.fields.get o

def desc : Need → Bool
  | .indexPage _ _ _ d _ _ => d
  | .pairPage _ _ _ d _ _ => d

def after : Need → Option Position
  | .indexPage _ _ _ _ a _ => a
  | .pairPage _ _ _ _ a _ => a

def limit : Need → Nat
  | .indexPage _ _ _ _ _ l => l
  | .pairPage _ _ _ _ _ l => l

/-- The record set: whether a record belongs to the page's stream, whatever the position. -/
def holds : Need → Record → Bool
  | .indexPage f lo hi .., r => (r.fields.get f).keyed && within (r.fields.get f) lo hi
  | .pairPage f v .., r => v.keyed && r.fields.get f == v

/-- A record's index position in the page's order. -/
def pos (n : Need) (r : Row) : Val × Nat := (n.key r.2, r.1)

/-- The page's order. -/
def cmp (n : Need) (a b : Row) : Ordering := keyCmp n.desc (n.pos a) (n.pos b)

/-- The resume rule: a row the page may hold lies strictly after `after`. -/
def past (n : Need) (r : Row) : Bool :=
  match n.after with
  | none => true
  | some p => isAfter (n.key r.2) r.1 p n.desc

/-- The position a page ends at, as the kernel's cursor and next Need carry it. -/
def position (n : Need) (r : Row) : Position := { v := n.key r.2, id := r.1 }

/-- The same Need, resumed after a position. -/
def resume : Need → Position → Need
  | .indexPage f lo hi d _ l, p => .indexPage f lo hi d (some p) l
  | .pairPage f v o d _ l, p => .pairPage f v o d (some p) l

/-- Every row the stream holds past `after`, in order, without the limit. -/
def all (n : Need) (rs : List Row) : List Row :=
  sortWith n.cmp (rs.filter fun r => n.holds r.2 && n.past r)

/-- The reference answer: the first `limit` rows of `all`. -/
def answer (n : Need) (rs : List Row) : List Row := (n.all rs).take n.limit

/-- The contract: what a store's answer `ans` to the Need over the records `rs` must be. -/
structure Meets (n : Need) (rs ans : List Row) : Prop where
  /-- Only records of the set, past the position. -/
  sound : ∀ r ∈ ans, r ∈ rs ∧ n.holds r.2 = true ∧ n.past r = true
  /-- In the page's order, each position once. -/
  sorted : ans.Pairwise (fun a b => n.cmp a b = .lt)
  /-- At most the limit. -/
  short : ans.length ≤ n.limit
  /-- No gap: a qualifying record left out comes after a full page. -/
  complete : ∀ r ∈ rs, n.holds r.2 = true → n.past r = true → r ∉ ans →
    ans.length = n.limit ∧ ∀ a ∈ ans, n.cmp a r = .lt

theorem cmp_lawful (n : Need) : Lawful n.cmp := by
  have := keyCmp_lawful n.desc
  exact ⟨fun a b => this.swap _ _, fun a b d => this.le_trans _ _ _⟩

theorem cmp_eq_id {n : Need} {a b : Row} (h : n.cmp a b = .eq) : a.1 = b.1 := keyCmp_eq_id h

theorem past_iff (n : Need) (r : Row) (p : Position) (h : n.after = some p) :
    n.past r = true ↔ keyCmp n.desc (n.pos r) (p.v, p.id) = .gt := by
  simp [past, h, isAfter, keyCmp, pos]

@[simp] theorem resume_key (n : Need) (p : Position) : (n.resume p).key = n.key := by cases n <;> rfl
@[simp] theorem resume_desc (n : Need) (p : Position) : (n.resume p).desc = n.desc := by cases n <;> rfl
@[simp] theorem resume_limit (n : Need) (p : Position) : (n.resume p).limit = n.limit := by cases n <;> rfl
@[simp] theorem resume_holds (n : Need) (p : Position) : (n.resume p).holds = n.holds := by cases n <;> rfl
@[simp] theorem resume_after (n : Need) (p : Position) : (n.resume p).after = some p := by cases n <;> rfl
theorem resume_cmp (n : Need) (p : Position) : (n.resume p).cmp = n.cmp := by
  funext a b; simp [cmp, pos]

end Need

/-! ## Sorting -/

theorem perm_ins {α : Type} (c : α → α → Ordering) (x : α) :
    ∀ l : List α, (sortWith.ins c x l).Perm (x :: l)
  | [] => by simp [sortWith.ins]
  | y :: ys => by
    unfold sortWith.ins
    split
    · exact ((perm_ins c x ys).cons y).trans (List.Perm.swap x y ys)
    · exact List.Perm.refl _

theorem perm_sortWith {α : Type} (c : α → α → Ordering) : ∀ l : List α, (sortWith c l).Perm l
  | [] => by simp [sortWith]
  | x :: xs => (perm_ins c x (sortWith c xs)).trans ((perm_sortWith c xs).cons x)

theorem pairwise_ins {α : Type} {c : α → α → Ordering} (h : Lawful c) (x : α) :
    ∀ l : List α, l.Pairwise (fun a b => c a b ≠ .gt) →
      (sortWith.ins c x l).Pairwise (fun a b => c a b ≠ .gt)
  | [], _ => by simp [sortWith.ins]
  | y :: ys, hl => by
    rw [List.pairwise_cons] at hl
    unfold sortWith.ins
    split
    · rename_i hgt
      have hgt' : c x y = .gt := by simpa using hgt
      refine List.pairwise_cons.2 ⟨fun z hz => ?_, pairwise_ins h x ys hl.2⟩
      rcases List.mem_cons.1 ((perm_ins c x ys).mem_iff.1 hz) with e | hz
      · subst e; rw [(h.gt_iff z y).1 hgt']; simp
      · exact hl.1 z hz
    · rename_i hng
      have hle : c x y ≠ .gt := by simpa using hng
      refine List.pairwise_cons.2 ⟨fun z hz => ?_, List.pairwise_cons.2 hl⟩
      rcases List.mem_cons.1 hz with e | hz
      · subst e; exact hle
      · exact h.le_trans _ _ _ hle (hl.1 z hz)

theorem pairwise_sortWith {α : Type} {c : α → α → Ordering} (h : Lawful c) :
    ∀ l : List α, (sortWith c l).Pairwise (fun a b => c a b ≠ .gt)
  | [] => by simp [sortWith]
  | x :: xs => pairwise_ins h x _ (pairwise_sortWith h xs)

/-- Two lists sorted by a strict order, with the same members, are equal. -/
theorem eq_of_sorted_mem {α : Type} {lt : α → α → Prop} (irr : ∀ a, ¬ lt a a)
    (asym : ∀ a b, lt a b → ¬ lt b a) :
    ∀ A B : List α, A.Pairwise lt → B.Pairwise lt → (∀ x, x ∈ A ↔ x ∈ B) → A = B
  | [], [], _, _, _ => rfl
  | [], b :: _, _, _, hm => absurd ((hm b).2 (by simp)) (by simp)
  | a :: _, [], _, _, hm => absurd ((hm a).1 (by simp)) (by simp)
  | a :: A', b :: B', hA, hB, hm => by
    rw [List.pairwise_cons] at hA hB
    have hab : a = b := by
      apply Classical.byContradiction
      intro hne
      have ha : a ∈ B' := by
        have := (hm a).1 (by simp); simpa [hne] using this
      have hb : b ∈ A' := by
        rcases List.mem_cons.1 ((hm b).2 (by simp)) with e | e
        · exact absurd e.symm hne
        · exact e
      exact asym _ _ (hA.1 b hb) (hB.1 a ha)
    subst hab
    have rest : ∀ x, x ∈ A' ↔ x ∈ B' := by
      intro x
      constructor
      · intro hx
        rcases List.mem_cons.1 ((hm x).1 (by simp [hx])) with e | e
        · subst e; exact absurd (hA.1 _ hx) (irr _)
        · exact e
      · intro hx
        rcases List.mem_cons.1 ((hm x).2 (by simp [hx])) with e | e
        · subst e; exact absurd (hB.1 _ hx) (irr _)
        · exact e
    rw [eq_of_sorted_mem irr asym A' B' hA.2 hB.2 rest]

/-- A sorted list's members that a sorted `a` closes downward under a size: `a` is its prefix. -/
theorem eq_take_of_closed {α : Type} {lt : α → α → Prop} (irr : ∀ a, ¬ lt a a)
    (asym : ∀ a b, lt a b → ¬ lt b a) :
    ∀ (A a : List α) (lim : Nat), A.Pairwise lt → a.Pairwise lt → (∀ x ∈ a, x ∈ A) →
      a.length ≤ lim → (∀ r ∈ A, r ∉ a → a.length = lim ∧ ∀ y ∈ a, lt y r) → a = A.take lim
  | [], a, _, _, _, hsub, _, _ => by
    cases a with
    | nil => simp
    | cons y _ => exact absurd (hsub y (by simp)) (by simp)
  | _ :: _, a, 0, _, _, _, hlen, _ => by
    have : a = [] := List.eq_nil_of_length_eq_zero (by omega)
    simp [this]
  | h :: T, [], k + 1, _, _, _, _, hcl => by
    have := (hcl h (by simp) (by simp)).1; simp at this
  | h :: T, y :: a', k + 1, hA, ha, hsub, hlen, hcl => by
    rw [List.pairwise_cons] at hA ha
    have hy : y = h := by
      apply Classical.byContradiction
      intro hne
      have hyT : y ∈ T := by
        have := hsub y (by simp); simpa [hne] using this
      have hhy : lt h y := hA.1 y hyT
      by_cases hh : h ∈ y :: a'
      · have hha : h ∈ a' := by
          rcases List.mem_cons.1 hh with e | e
          · exact absurd e.symm hne
          · exact e
        exact asym _ _ hhy (ha.1 h hha)
      · exact asym _ _ hhy ((hcl h (by simp) hh).2 y (by simp))
    subst hy
    have ih := eq_take_of_closed irr asym T a' k hA.2 ha.2
      (fun x hx => by
        rcases List.mem_cons.1 (hsub x (by simp [hx])) with e | e
        · subst e; exact absurd (ha.1 _ hx) (irr _)
        · exact e)
      (by simp at hlen; omega)
      (fun r hr hna => by
        have hrne : r ≠ y := fun e => by subst e; exact irr _ (hA.1 _ hr)
        have hnot : r ∉ y :: a' := by simp [hrne, hna]
        have := hcl r (by simp [hr]) hnot
        exact ⟨by simp at this; omega, fun z hz => this.2 z (by simp [hz])⟩)
    simp [ih]

/-! ## The reference answer meets the contract, and is the only answer that does -/

namespace Need

/-- The records' ids are distinct (a tenant's records of one type are). -/
abbrev Ids (rs : List Row) : Prop := (rs.map Prod.fst).Nodup

theorem mem_all (n : Need) (rs : List Row) (r : Row) :
    r ∈ n.all rs ↔ r ∈ rs ∧ n.holds r.2 = true ∧ n.past r = true := by
  simp [all, mem_sortWith]

theorem lt_irr (n : Need) (a : Row) : ¬ n.cmp a a = .lt := by
  simp [(cmp_lawful n).refl a]

theorem lt_asym (n : Need) (a b : Row) : n.cmp a b = .lt → ¬ n.cmp b a = .lt :=
  (cmp_lawful n).lt_asymm

theorem all_sorted (n : Need) (rs : List Row) (h : Ids rs) :
    (n.all rs).Pairwise (fun a b => n.cmp a b = .lt) := by
  have hl := cmp_lawful n
  let fl := rs.filter fun r => n.holds r.2 && n.past r
  have hle := pairwise_sortWith hl fl
  have hnd : ((n.all rs).map Prod.fst).Nodup :=
    (h.sublist ((List.filter_sublist).map _)).perm ((perm_sortWith n.cmp fl).symm.map _)
  have hid := List.pairwise_map.1 hnd
  refine (hle.and hid).imp ?_
  intro a b ⟨h1, h2⟩
  cases e : n.cmp a b with
  | lt => rfl
  | gt => exact absurd e h1
  | eq => exact absurd (cmp_eq_id e) h2

/-- The reference answer meets the contract. -/
theorem answer_meets (n : Need) (rs : List Row) (h : Ids rs) : Meets n rs (n.answer rs) where
  sound r hr := (mem_all n rs r).1 (List.mem_of_mem_take hr)
  sorted := (all_sorted n rs h).sublist (List.take_sublist _ _)
  short := List.length_take_le _ _
  complete r hr hh hp hna := by
    have hall : r ∈ n.all rs := (mem_all n rs r).2 ⟨hr, hh, hp⟩
    have hs := all_sorted n rs h
    rw [← List.take_append_drop n.limit (n.all rs)] at hall hs
    rcases List.mem_append.1 hall with ht | hd
    · exact absurd ht hna
    · refine ⟨?_, fun a ha => (List.pairwise_append.1 hs).2.2 a ha r hd⟩
      have hlen : n.limit ≤ (n.all rs).length := by
        apply Classical.byContradiction; intro hlt
        have : (n.all rs).drop n.limit = [] := List.drop_eq_nil_of_le (by omega)
        rw [this] at hd; simp at hd
      simp [answer]; omega

/-- The contract determines the answer: every answer that meets it is the reference answer, so every
    store that meets it answers each Need alike. -/
theorem meets_eq_answer (n : Need) (rs ans : List Row) (h : Ids rs) (hm : Meets n rs ans) :
    ans = n.answer rs :=
  eq_take_of_closed (lt_irr n) (lt_asym n) (n.all rs) ans n.limit (all_sorted n rs h) hm.sorted
    (fun x hx => (mem_all n rs x).2 (hm.sound x hx)) hm.short
    (fun r hr hna => by
      have ⟨a, b, c⟩ := (mem_all n rs r).1 hr
      exact hm.complete r a b c hna)

/-- The resume rule: resumed after a row of the stream, the Need holds exactly the rows after it. -/
theorem resume_all (n : Need) (rs : List Row) (h : Ids rs) {P T : List Row} {x : Row}
    (hx : n.all rs = P ++ x :: T) : (n.resume (n.position x)).all rs = T := by
  have hl := cmp_lawful n
  have hs := all_sorted n rs h
  rw [hx] at hs
  have hsT : T.Pairwise (fun a b => n.cmp a b = .lt) :=
    (List.pairwise_cons.1 (List.pairwise_append.1 hs).2.1).2
  have hxT : ∀ t ∈ T, n.cmp x t = .lt := (List.pairwise_cons.1 (List.pairwise_append.1 hs).2.1).1
  have hPx : ∀ p ∈ P, n.cmp p x = .lt := fun p hp =>
    (List.pairwise_append.1 hs).2.2 p hp x (by simp)
  have hxin : x ∈ n.all rs := by rw [hx]; simp
  have hxpast := ((mem_all n rs x).1 hxin).2.2
  have hs' : ((n.resume (n.position x)).all rs).Pairwise (fun a b => n.cmp a b = .lt) := by
    have := all_sorted (n.resume (n.position x)) rs h; rwa [resume_cmp] at this
  -- past the position of `x` is after `x` in the page's order
  have hpast' : ∀ r : Row, (n.resume (n.position x)).past r = true ↔ n.cmp x r = .lt := by
    intro r
    rw [past_iff _ r _ (resume_after _ _)]
    simp only [resume_desc, resume_key, position, cmp, pos]
    exact (keyCmp_lawful n.desc).gt_iff _ _
  refine eq_of_sorted_mem (lt_irr n) (lt_asym n) _ _ hs' hsT (fun r => ?_)
  rw [mem_all, resume_holds, hpast']
  constructor
  · rintro ⟨hr, hh, hlt⟩
    -- `r` is past the Need's own position, since `x` is
    have hp : n.past r = true := by
      cases ha : n.after with
      | none => simp [past, ha]
      | some p =>
        rw [past_iff n x p ha] at hxpast
        rw [past_iff n r p ha]
        rw [(keyCmp_lawful n.desc).gt_iff] at hxpast ⊢
        exact (keyCmp_lawful n.desc).lt_trans hxpast hlt
    have : r ∈ P ++ x :: T := by rw [← hx]; exact (mem_all n rs r).2 ⟨hr, hh, hp⟩
    rcases List.mem_append.1 this with hP | hxT'
    · exact absurd (hPx r hP) (lt_asym n x r hlt)
    · rcases List.mem_cons.1 hxT' with e | e
      · subst e; exact absurd hlt (lt_irr n _)
      · exact e
  · intro hr
    have : r ∈ n.all rs := by rw [hx]; simp [hr]
    have ⟨a, b, _⟩ := (mem_all n rs r).1 this
    exact ⟨a, b, hxT r hr⟩

/-- What the kernel needs of a store's answer to a Need: the records it loaded are records of the type
    and include the answer. The kernel's `fetch` computes the page again over what was loaded, so the
    order of the store's page and any records past the limit do not reach it. -/
structure Covers (n : Need) (rs loaded : List Row) : Prop where
  sub : ∀ r ∈ loaded, r ∈ rs
  has : ∀ r ∈ n.answer rs, r ∈ loaded

/-- An answer that meets the contract covers the Need. -/
theorem Meets.covers {n : Need} {rs ans : List Row} (hm : n.Meets rs ans) (h : Ids rs) :
    Covers n rs ans :=
  ⟨fun r hr => (hm.sound r hr).1, fun r hr => by rw [← meets_eq_answer n rs ans h hm] at hr; exact hr⟩

/-- The kernel's page over what a store loaded is the answer, when the loaded records cover the Need. -/
theorem answer_of_covers (n : Need) (rs loaded : List Row) (h : Ids rs) (hl : Ids loaded)
    (hc : Covers n rs loaded) : n.answer loaded = n.answer rs := by
  have hm := answer_meets n rs h
  symm
  exact eq_take_of_closed (lt_irr n) (lt_asym n) (n.all loaded) (n.answer rs) n.limit
    (all_sorted n loaded hl) hm.sorted
    (fun x hx => (mem_all n loaded x).2 ⟨hc.has x hx, (hm.sound x hx).2⟩) hm.short
    (fun r hr hna => by
      have ⟨a, b, c⟩ := (mem_all n loaded r).1 hr
      exact hm.complete r (hc.sub r a) b c hna)

end Need

/-! ## The planner's streams read only what the contract gives -/

/-- The Need of one stream of an index plan (`index_need`): a pair page of the stream's one value for a
    pair plan, else an index page of the plan's field. -/
def needOf (ip : IPlan) (lo hi : Bound) (after : Option Position) (limit : Nat) : Need :=
  match ip.order with
  | .by a d => .pairPage ip.field (lo.v.getD .null) a d after limit
  | o => .indexPage ip.field lo hi o.desc after limit

/-- The candidates of a stream are the rows its Need holds, in the Need's order. -/
theorem candidates_eq (ip : IPlan) (rs : List Row) (lo hi : Bound) (after : Option Position)
    (limit : Nat) : candidates ip rs lo hi after = (needOf ip lo hi after limit).all rs := by
  rcases ip with ⟨f, p, o⟩
  cases o <;> rfl

@[simp] theorem needOf_limit (ip : IPlan) (lo hi : Bound) (after : Option Position) (limit : Nat) :
    (needOf ip lo hi after limit).limit = limit := by
  unfold needOf; split <;> rfl

/-- The pages the kernel's resume loop gets from a store (`Reader::index` filling a stream): a page,
    and while it is full, the page after the position of its last row. -/
def pages (fetch : Need → List Row) (n : Need) : Nat → List (List Row)
  | 0 => []
  | k + 1 =>
    let p := fetch n
    if p.length < n.limit then [p]
    else match p.getLast? with
      | none => [p]
      | some x => p :: pages fetch (n.resume (n.position x)) k

/-- The successive fills of the planner model's stream over `L` (`Stream.fill`): `lim` at a time,
    the stream done after a short one. -/
def chunks {α : Type} (L : List α) (lim : Nat) : Nat → List (List α)
  | 0 => []
  | k + 1 =>
    if (L.take lim).length < lim then [L.take lim] else L.take lim :: chunks (L.drop lim) lim k

/-- A fresh stream's fill is the first chunk of its candidates, the rest left for the next. -/
theorem fill_fresh (L : List Row) :
    Stream.fill { remaining := L, buffer := [], done := false } =
      { remaining := L.drop maxPage, buffer := L.take maxPage,
        done := decide ((L.take maxPage).length < maxPage) } := rfl

/-- Any store that meets the contract gives the kernel's resume loop exactly the chunks of `all`. -/
theorem pages_eq_chunks (fetch : Need → List Row) (rs : List Row) (h : Need.Ids rs)
    (hf : ∀ n, Need.Meets n rs (fetch n)) :
    ∀ (k : Nat) (n : Need), 0 < n.limit → pages fetch n k = chunks (n.all rs) n.limit k
  | 0, _, _ => rfl
  | k + 1, n, hpos => by
    have hp : fetch n = (n.all rs).take n.limit := Need.meets_eq_answer n rs _ h (hf n)
    simp only [pages, chunks, hp]
    split
    · rfl
    · rename_i hfull
      have hlen : ((n.all rs).take n.limit).length = n.limit := by
        have := List.length_take_le n.limit (n.all rs); omega
      split
      · rename_i hnone
        rw [List.getLast?_eq_none_iff] at hnone
        rw [hnone] at hlen; simp at hlen; omega
      · rename_i x hsome
        obtain ⟨P, hP⟩ := List.getLast?_eq_some_iff.1 hsome
        have hsplit : n.all rs = P ++ x :: (n.all rs).drop n.limit := by
          conv => lhs; rw [← List.take_append_drop n.limit (n.all rs)]
          rw [hP]; simp
        have hres := Need.resume_all n rs h hsplit
        rw [pages_eq_chunks fetch rs h hf k _ (by simpa using hpos), hres, Need.resume_limit]

/-- The planner model's stream of an index plan takes, fill by fill, exactly the pages a store meeting
    the contract returns to the kernel's Needs. -/
theorem stream_reads_the_contract (ip : IPlan) (lo hi : Bound) (after : Option Position)
    (fetch : Need → List Row) (rs : List Row) (h : Need.Ids rs)
    (hf : ∀ n, Need.Meets n rs (fetch n)) (k : Nat) :
    pages fetch (needOf ip lo hi after maxPage) k = chunks (candidates ip rs lo hi after) maxPage k := by
  rw [candidates_eq ip rs lo hi after maxPage]
  have := pages_eq_chunks fetch rs h hf k (needOf ip lo hi after maxPage) (by simp [maxPage])
  simpa using this

/-- The same through the kernel's `fetch`: a store whose loaded records cover each Need, in any order and
    past the limit, gives the resume loop the chunks of the stream's candidates. -/
theorem stream_reads_what_covers (ip : IPlan) (lo hi : Bound) (after : Option Position)
    (load : Need → List Row) (rs : List Row) (h : Need.Ids rs) (hl : ∀ n, Need.Ids (load n))
    (hc : ∀ n, Need.Covers n rs (load n)) (k : Nat) :
    pages (fun n => n.answer (load n)) (needOf ip lo hi after maxPage) k =
      chunks (candidates ip rs lo hi after) maxPage k :=
  stream_reads_the_contract ip lo hi after _ rs h
    (fun n => by rw [Need.answer_of_covers n rs (load n) h (hl n) (hc n)]; exact Need.answer_meets n rs h) k

/-! ## Every refill of the merge loop is the next chunk -/

theorem chunks_len_le {α : Type} (lim : Nat) : ∀ (k : Nat) (L : List α), ∀ c ∈ chunks L lim k, c.length ≤ lim
  | 0, _, c, hc => by simp [chunks] at hc
  | k + 1, L, c, hc => by
    unfold chunks at hc
    split at hc
    · simp at hc; subst hc; exact List.length_take_le _ _
    · rcases List.mem_cons.1 hc with e | e
      · subst e; exact List.length_take_le _ _
      · exact chunks_len_le lim k _ c e

/-- After `k` full chunks, the next chunk is the next `lim` of the list. -/
theorem chunks_snoc {α : Type} (lim : Nat) : ∀ (k : Nat) (L : List α) (P : List (List α)),
    chunks L lim k = P → P.length = k → (∀ c ∈ P, c.length = lim) →
      chunks L lim (k + 1) = P ++ [(L.drop (k * lim)).take lim]
  | 0, L, P, _, hk, _ => by
    have : P = [] := List.eq_nil_of_length_eq_zero hk
    subst this; simp [chunks]
  | k + 1, L, P, hP, hk, hfull => by
    unfold chunks at hP
    split at hP
    · rename_i hshort
      subst hP
      have := hfull (List.take lim L) (by simp)
      omega
    · rename_i hlong
      subst hP
      have ih := chunks_snoc lim k (L.drop lim) _ rfl (by simpa using hk)
        (fun c hc => hfull c (by simp [hc]))
      rw [chunks]
      simp only [hlong, ↓reduceIte]
      rw [ih, List.drop_drop, Nat.succ_mul, Nat.add_comm (k * lim) lim]
      simp

/-- A stream of the merge loop over the candidates `L`, having loaded the buffers `P`: they are the first
    chunks of `L`, every one but the last full, what is left is the rest of `L`, and the buffer is what
    is left of the last. -/
structure Fed (L : List Row) (P : List (List Row)) (s : Stream) : Prop where
  chunks : chunks L maxPage P.length = P
  rest : s.remaining = L.drop (P.length * maxPage)
  full : ∀ c ∈ P.dropLast, c.length = maxPage
  fresh : P = [] → s.buffer = [] ∧ s.done = false
  last : ∀ c, P.getLast? = some c → s.buffer <:+ c ∧ s.done = decide (c.length < maxPage)

/-- A stream that has loaded nothing. -/
theorem fed_start (L : List Row) : Fed L [] { remaining := L, buffer := [], done := false } :=
  ⟨rfl, by simp, by simp, fun _ => ⟨rfl, rfl⟩, by simp⟩

/-- A fill that loads takes the next chunk of the candidates: the `P.length`-th. -/
theorem fill_loads {L : List Row} {P : List (List Row)} {s : Stream} (hs : Fed L P s)
    (hload : (s.buffer.isEmpty && !s.done) = true) :
    s.fill.buffer = (L.drop (P.length * maxPage)).take maxPage ∧ Fed L (P ++ [s.fill.buffer]) s.fill := by
  have hb : s.buffer = [] := by
    cases hbuf : s.buffer <;> simp_all
  have hd : s.done = false := by
    cases hdone : s.done <;> simp_all
  have hbuf : s.fill.buffer = (L.drop (P.length * maxPage)).take maxPage := by
    simp [Stream.fill, hb, hd, hs.rest]
  refine ⟨hbuf, ?_⟩
  have hallfull : ∀ c ∈ P, c.length = maxPage := by
    intro c hc
    have hne : P ≠ [] := List.ne_nil_of_mem hc
    have hsplit := List.dropLast_concat_getLast hne
    rw [← hsplit] at hc
    rcases List.mem_append.1 hc with hc | hc
    · exact hs.full c hc
    · rw [List.mem_singleton] at hc
      subst hc
      have hl := (hs.last _ (List.getLast?_eq_some_getLast hne)).2
      rw [hd] at hl
      have hle := chunks_len_le maxPage P.length L _ (by rw [hs.chunks]; exact List.getLast_mem hne)
      have : ¬ (P.getLast hne).length < maxPage := by simpa using hl.symm
      omega
  have hchunks := chunks_snoc maxPage P.length L P hs.chunks rfl hallfull
  refine ⟨?_, ?_, ?_, ?_, ?_⟩
  · rw [List.length_append, List.length_singleton, hchunks, hbuf]
  · simp only [Stream.fill, hb, hd, List.isEmpty_nil, Bool.not_false, Bool.and_self,
      ite_true, hs.rest, List.drop_drop, List.length_append, List.length_singleton, Nat.succ_mul]
  · simpa using hallfull
  · simp
  · intro c hc
    simp at hc
    subst hc
    refine ⟨List.suffix_refl _, ?_⟩
    simp [Stream.fill, hb, hd]

/-- A fill that does not load leaves the stream as it was. -/
theorem fill_keeps (s : Stream) (h : (s.buffer.isEmpty && !s.done) = false) : s.fill = s := by
  simp only [Stream.fill, h]; rfl

theorem fill_fed {L : List Row} {P : List (List Row)} {s : Stream} (hs : Fed L P s) :
    ∃ P', Fed L P' s.fill := by
  cases h : (s.buffer.isEmpty && !s.done)
  · rw [fill_keeps s h]; exact ⟨P, hs⟩
  · exact ⟨_, (fill_loads hs h).2⟩

theorem pop_fed {L : List Row} {P : List (List Row)} {s : Stream} (hs : Fed L P s) :
    Fed L P { s with buffer := s.buffer.drop 1 } := by
  refine ⟨hs.chunks, hs.rest, hs.full, fun h => ?_, fun c hc => ?_⟩
  · have := hs.fresh h; simp [this.1, this.2]
  · have := hs.last c hc
    exact ⟨(List.drop_suffix 1 _).trans this.1, this.2⟩

/-- The streams of a merge, each over its own candidates. -/
def FedAll : List (List Row) → List Stream → Prop
  | [], [] => True
  | L :: Ls, s :: ss => (∃ P, Fed L P s) ∧ FedAll Ls ss
  | _, _ => False

theorem fedAll_start : ∀ Ls : List (List Row),
    FedAll Ls (Ls.map fun L => ({ remaining := L, buffer := [], done := false } : Stream))
  | [] => trivial
  | L :: Ls => ⟨⟨[], fed_start L⟩, fedAll_start Ls⟩

theorem fedAll_fill : ∀ (Ls : List (List Row)) (ss : List Stream), FedAll Ls ss →
    FedAll Ls (ss.map Stream.fill)
  | [], [], _ => trivial
  | _ :: Ls, _ :: ss, ⟨⟨_, hs⟩, h⟩ => ⟨fill_fed hs, fedAll_fill Ls ss h⟩
  | [], _ :: _, h => h.elim
  | _ :: _, [], h => h.elim

theorem fedAll_popAt : ∀ (Ls : List (List Row)) (ss : List Stream) (i : Nat), FedAll Ls ss →
    FedAll Ls (popAt ss i)
  | [], [], _, _ => by simp [popAt, FedAll]
  | _ :: _, _ :: _, 0, ⟨⟨_, hs⟩, h⟩ => ⟨⟨_, pop_fed hs⟩, h⟩
  | _ :: Ls, _ :: ss, i + 1, ⟨hs, h⟩ => ⟨hs, fedAll_popAt Ls ss i h⟩
  | [], _ :: _, _, h => h.elim
  | _ :: _, [], _, h => h.elim

/-- At every round of the merge loop, each stream has loaded exactly the first chunks of its candidates
    (`Fed`), each refill the next one: by `fed_pages`, the pages a store gives the kernel's resume loop. -/
theorem indexLoop_fed (c : Ctx) (ip : IPlan) (size : Nat) (Ls : List (List Row)) :
    ∀ fuel run, FedAll Ls run.streams → FedAll Ls (indexLoop c ip size fuel run).2.streams := by
  intro fuel
  induction fuel with
  | zero => intro run h; exact h
  | succ n ih =>
    intro run h
    have hf := fedAll_fill Ls run.streams h
    unfold indexLoop
    dsimp only
    split
    · exact hf
    · rename_i i _
      split
      · exact hf
      · rename_i cand _
        have hs' : FedAll Ls
            (takeCand c ip size run (popAt (run.streams.map Stream.fill) i) cand).1.streams := by
          rw [takeCand_streams]; exact fedAll_popAt Ls _ i hf
        rcases hT : takeCand c ip size run (popAt (run.streams.map Stream.fill) i) cand with ⟨run', full⟩
        rw [hT] at hs'
        dsimp only
        split
        · exact hs'
        · split
          · exact hs'
          · exact ih run' hs'

/-- The buffers a stream of the model has loaded are the pages the kernel's resume loop gets from a store
    whose loaded records cover each Need. -/
theorem fed_pages (ip : IPlan) (lo hi : Bound) (after : Option Position) (load : Need → List Row)
    (rs : List Row) (h : Need.Ids rs) (hl : ∀ n, Need.Ids (load n)) (hc : ∀ n, Need.Covers n rs (load n))
    {P : List (List Row)} {s : Stream} (hs : Fed (candidates ip rs lo hi after) P s) :
    P = pages (fun n => n.answer (load n)) (needOf ip lo hi after maxPage) P.length := by
  rw [stream_reads_what_covers ip lo hi after load rs h hl hc, hs.chunks]

/-! ## Non-vacuity -/

/-- An item whose field 2 holds `v`. -/
def needRow (id : Nat) (v : Val) : Row := (id, { owner := none, version := 1, fields := [(2, v)] })

/-- Four items: id 1 holds 5, id 2 holds 3, id 3 holds 5, id 4 holds the string "x". -/
def needRows : List Row := [needRow 1 (.int 5), needRow 2 (.int 3), needRow 3 (.int 5), needRow 4 (.str "x")]

/-- Field 2 between the open integer ends, descending, two at a time. -/
def needExample : Need :=
  .indexPage 2 { v := some (.int i64Min), incl := true } { v := some (.int i64Max), incl := true }
    true none 2

-- The string is outside an integer range; ties on 5 go by id; the limit cuts the page.
example : (needExample.answer needRows).map (·.1) = [1, 3] := by decide
-- Resumed after the last row of the full page, the next page holds the rest.
example : ((needExample.resume { v := .int 5, id := 3 }).answer needRows).map (·.1) = [2] := by decide
-- The kernel's loop: a full page, then a short one, which ends the stream.
example : (pages (fun n => n.answer needRows) needExample 5).map (List.map (·.1)) = [[1, 3], [2]] := by
  decide
-- A pair page: the records whose field 2 is 5, in the order of field 2 again, ascending.
example : ((Need.pairPage 2 (.int 5) 2 false none 10).answer needRows).map (·.1) = [1, 3] := by decide
-- The contract has content: an answer out of order, or with a gap, does not meet it.
example : ¬ needExample.Meets needRows [needRow 3 (.int 5), needRow 1 (.int 5)] := fun hm => by
  have := hm.sorted; revert this; decide
example : ¬ needExample.Meets needRows [needRow 1 (.int 5)] := fun hm => by
  have := (hm.complete (needRow 3 (.int 5)) (by decide) (by decide) (by decide) (by decide)).1
  revert this; decide

-- The kernel's page over loaded records that cover the Need: out of order and past the limit, the same.
example : needExample.Covers needRows [needRow 2 (.int 3), needRow 3 (.int 5), needRow 1 (.int 5)] :=
  ⟨by decide, by decide⟩
example : needExample.answer [needRow 2 (.int 3), needRow 3 (.int 5), needRow 1 (.int 5)] =
    needExample.answer needRows := by decide
-- Loaded records that leave out a row of the answer do not cover it.
example : ¬ needExample.Covers needRows [needRow 1 (.int 5)] := fun hc => by
  have := hc.has (needRow 3 (.int 5)) (by decide); revert this; decide
-- A fresh stream over the four rows, after one fill: one chunk, short, so done.
example : Fed needRows [needRows] (Stream.fill { remaining := needRows, buffer := [], done := false }) :=
  (fill_loads (fed_start needRows) rfl).2
example : FedAll [needRows, []] [{ remaining := needRows, buffer := [], done := false },
    { remaining := [], buffer := [], done := false }] := fedAll_start [needRows, []]
-- A stream whose rest is not what its chunks leave is not `Fed`.
example : ¬ Fed needRows [] { remaining := needRows.drop 1, buffer := [], done := false } := fun h => by
  have := h.rest; revert this; decide

end Planner
end Strata
