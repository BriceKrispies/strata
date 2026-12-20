module strata.kernel.summary.

def $keyed_time :: arrow(i64, [], i64).
$keyed_time(T) := prim(iOfInt(i64), [app(app(ref(std.int.min), lit(int(9223372036854775807))), prim(intAdd, [prim(iToInt(i64), [T]), prim(iToInt(i64), [app(ref(strata.kernel.summary.DAY_MS), lit(unit))])]))]).
note $keyed_time :: doc("planted switch crate::summary::key_bug_planted -- The planted key bug of crates/kernel/src/summary.rs keyed_time (feature planted-bugs, switched by summary::plant_key_bug): a time is keyed a day later (saturating), so a time on the last local day of a bucket lands in the next. The tests summaries::the_verify_recount_catches_a_planted_key_derivation_bug and the_verify_recount_does_not_share_group_keys must catch it.").
