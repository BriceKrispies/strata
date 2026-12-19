module strata.verification.evidence.

type $Class :: Proven() | Reproduced() | SoundApproximation() | Empirical() | Unknown().
derive $Class :: [eq, cmp].
note $Class :: doc("rust crates/verification/src/evidence.rs:10 evidence::Class").

def $Class.label :: arrow(adt(strata.verification.evidence.Class, []), [], str).
$Class.label(Proven()) := hole(str, "crates/verification/src/evidence.rs:29 Proven").
$Class.label(Reproduced()) := hole(str, "crates/verification/src/evidence.rs:30 Reproduced").
$Class.label(SoundApproximation()) := hole(str, "crates/verification/src/evidence.rs:31 SoundApproximation").
$Class.label(Empirical()) := hole(str, "crates/verification/src/evidence.rs:32 Empirical").
$Class.label(Unknown()) := hole(str, "crates/verification/src/evidence.rs:33 Unknown").
note $Class.label :: doc("rust crates/verification/src/evidence.rs:27-35 evidence::Class::label").

def $Class.meaning :: arrow(adt(strata.verification.evidence.Class, []), [], str).
$Class.meaning(Proven()) := hole(str, "crates/verification/src/evidence.rs:39 Proven").
$Class.meaning(Reproduced()) := hole(str, "crates/verification/src/evidence.rs:42 Reproduced").
$Class.meaning(SoundApproximation()) := hole(str, "crates/verification/src/evidence.rs:45 SoundApproximation").
$Class.meaning(Empirical()) := hole(str, "crates/verification/src/evidence.rs:48 Empirical").
$Class.meaning(Unknown()) := hole(str, "crates/verification/src/evidence.rs:51 Unknown").
note $Class.meaning :: doc("rust crates/verification/src/evidence.rs:37-53 evidence::Class::meaning").

def $unmodelled :: arrow(unit, [], array(str)).
$unmodelled(Unit) := hole(array(str), "crates/verification/src/evidence.rs:57").
note $unmodelled :: doc("rust crates/verification/src/evidence.rs:57-66 evidence::unmodelled -- What the logical simulator does not model, said once and attached to every projection.").

