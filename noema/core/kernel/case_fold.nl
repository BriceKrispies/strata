module strata.kernel.case_fold.

def $SIMPLE_CASE_FOLD :: arrow(unit, [], array(tuple(u32, u32))).
$SIMPLE_CASE_FOLD(Unit) := hole(array(tuple(u32, u32)), "crates/kernel/src/case_fold.rs:6").
note $SIMPLE_CASE_FOLD :: doc("rust crates/kernel/src/case_fold.rs:6-1491 case_fold::SIMPLE_CASE_FOLD [rules: const-as-unit-arrow] -- (code point, its simple case fold), sorted by code point. A code point not listed folds to itself.").

