import Strata.Aggregates
import Strata.Need

/-!
# The read slice of the model: what the Query theorems rest on

Most of the slice was already in the executable model (`Strata/Reads.lean`, `Strata/Aggregates.lean`,
`Strata/ModelBase.lean`); this module adds the facts not yet stated, with a concrete case each:

- the rule language's Bool fragment reduces by `decide` on a concrete record (conditions are total and
  computable), and a field's read rule with a condition hides the field from one reader and not another;
- a sum is decided on the whole multiset of values: accumulated without a bound and refused at the read
  when it leaves `i64`, so it does not depend on the order of the rows (no order-dependent overflow).
-/

namespace Strata

/-! ## The Bool fragment and conditional read rules -/

/-- A record whose field 2 holds `v`, created by user 7. -/
def sliceRecord (v : Val) : Record := { owner := some 7, version := 1, fields := [(2, v)] }

/-- The read rule of field 2 of type 1: shown when field 2 is at least 1, or to the record's creator. -/
def sliceRules : FieldRules :=
  [(1, 2, .or (.cmp .ge (.field .record 2) (.lit (.int 1))) (.cmp .eq (.createdBy .record) .principal))]

-- Conditions reduce by `decide`: `and`/`or` are Kleene, a comparison of two kinds is not `true`.
example : condHolds (readEnv .anonymous (sliceRecord (.int 3)))
    (some (.and (.cmp .ge (.field .record 2) (.lit (.int 1))) (.not (.isNull (.field .record 2))))) = true := by
  decide
example : condHolds (readEnv .anonymous (sliceRecord (.str "x")))
    (some (.cmp .ge (.field .record 2) (.lit (.int 1)))) = false := by decide
-- A conditional read rule: hidden from an anonymous reader, shown to the creator and to the system.
example : (redact sliceRules .anonymous 1 (sliceRecord (.int 0))).fields = [] := by decide
example : (redact sliceRules (.user 7) 1 (sliceRecord (.int 0))).fields = [(2, .int 0)] := by decide
example : (redact sliceRules .system 1 (sliceRecord (.int 0))).fields = [(2, .int 0)] := by decide
example : (redact sliceRules .anonymous 1 (sliceRecord (.int 4))).fields = [(2, .int 4)] := by decide

/-! ## Sums are decided on the multiset -/

/-- A sum's result, a refusal for overflow included, does not depend on the order of its rows. -/
theorem finish_sum_perm {a : AggDef} (hk : a.kind = .sum) {rows rows' : List (RecordId × Option Val)}
    (p : rows.Perm rows') : finish a rows = finish a rows' := by
  unfold finish
  rw [hk]
  simp only
  rw [p.foldl_eq' (fun x _ y _ z => by split <;> split <;> first | rfl | exact Int.add_right_comm _ _ _) 0]

/-- A sum of field 2 over every record. -/
def sliceSum : AggDef := { kind := .sum, field := some 2, scanBound := 10 }

-- A partial sum past `i64` whose total fits is answered (so no order of the rows refuses it); a total
-- past `i64` is refused.
example : finish sliceSum [(1, some (.int Planner.i64Max)), (2, some (.int 1)), (3, some (.int (-1)))] =
    .ok (some (.int Planner.i64Max), []) := rfl
example : finish sliceSum [(2, some (.int 1)), (1, some (.int Planner.i64Max)), (4, some (.int 1))] =
    .error (.limitExceeded .sumOverflow) := rfl

end Strata
