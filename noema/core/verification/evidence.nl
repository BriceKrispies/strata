module strata.verification.evidence.

type $Class :: Proven() | Reproduced() | SoundApproximation() | Empirical() | Unknown().
derive $Class :: [eq, cmp].
note $Class :: doc("rust crates/verification/src/evidence.rs:10 evidence::Class").

def $Class.label :: arrow(adt(strata.verification.evidence.Class, []), [], str).
$Class.label(Proven()) := lit(str("Proven for the abstract model")).
$Class.label(Reproduced()) := lit(str("Reproduced by execution")).
$Class.label(SoundApproximation()) := lit(str("Sound approximation")).
$Class.label(Empirical()) := lit(str("Estimated from a sample")).
$Class.label(Unknown()) := lit(str("Unknown or not modelled")).
note $Class.label :: doc("rust crates/verification/src/evidence.rs:27-35 evidence::Class::label").

def $Class.meaning :: arrow(adt(strata.verification.evidence.Class, []), [], str).
$Class.meaning(Proven()) := lit(str("Machine-checked in Lean 4 for the abstract model in lean/Strata. It holds for the Rust kernel only as far as the correspondence tests and review support.")).
$Class.meaning(Reproduced()) := lit(str("The production kernel was run on exactly these inputs and this is what it did. Running it again gives the same trace hash.")).
$Class.meaning(SoundApproximation()) := lit(str("Computed without running the future: it lists everything that could be affected, and may list things that never will be.")).
$Class.meaning(Empirical()) := lit(str("Counted over operations generated from a seed. Real traffic will differ; no confidence is attached.")).
$Class.meaning(Unknown()) := lit(str("Outside what the simulator models. No claim is made either way.")).
note $Class.meaning :: doc("rust crates/verification/src/evidence.rs:37-53 evidence::Class::meaning").

def $unmodelled :: arrow(unit, [], array(str)).
$unmodelled(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("Wall-clock time: CPU use, database latency, lock contention and network delay are not simulated."))]), lit(str("Concurrency: operations run one at a time in schedule order. Interleavings the schedule does not contain are not explored."))]), lit(str("The shell around the kernel: sessions, cookies, CSRF checks, the WebSocket relay and the browser are not part of a simulation."))]), lit(str("External effects: with faults on, publication runs through the backend's own publisher over an in-memory store; what a subscriber does with an event is not modelled."))]), lit(str("Future operations: only the operations in the schedule are executed. Operations nobody generated or recorded are not predicted."))]), lit(str("Parameterised queries are compared only for the argument values listed in the report."))]).
note $unmodelled :: doc("rust crates/verification/src/evidence.rs:57-66 evidence::unmodelled -- What the logical simulator does not model, said once and attached to every projection.").

