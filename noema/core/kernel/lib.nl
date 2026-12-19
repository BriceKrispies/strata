module strata.kernel.

def $KERNEL_VERSION :: arrow(unit, [], str).
$KERNEL_VERSION(Unit) := hole(str, "crates/kernel/src/lib.rs:107").
note $KERNEL_VERSION :: doc("rust crates/kernel/src/lib.rs:107-107 ::KERNEL_VERSION [rules: const-as-unit-arrow] -- Identifies the transition semantics. Recorded in every trace and journal entry, so a replay knows which kernel produced what it is replaying. 0.2.0: a `record-updated` event names the workflow transitions the update fired (`transitions`, D-7203), and the triggers of a decision add their effects at commit (D-7200).").

