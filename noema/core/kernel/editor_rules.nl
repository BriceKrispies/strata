module strata.kernel.editor_rules.

def $readable_fields :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.Record, [])), [], option(set(adt(strata.types.FieldId, [])))))))).
$readable_fields(Lookup, Principal, Now, Object, Stored) := hole(option(set(adt(strata.types.FieldId, []))), "crates/kernel/src/editor_rules.rs:90").
note $readable_fields :: doc("rust crates/kernel/src/editor_rules.rs:90-122 editor_rules::readable_fields -- The fields of `object` the reader may read, decided by the kernel's redaction. `None` when the decision needs a record the snapshot does not hold.").

def $reads :: arrow(adt(strata.types.Expr, []), [], arrow(set(str), [], tuple(bool, set(str)))).
$reads(Expr, Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:45").
note $reads :: doc("rust crates/kernel/src/editor_rules.rs:45-75 editor_rules::reads [rules: mut-threading] -- The fields an expression reads on its record scopes, in `out`. False when it follows a reference (`through`), which the page cannot evaluate.").

def $record_rules :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.Record, [])), [], option(adt(strata.types.Json, []))))))).
$record_rules(Lookup, Principal, Now, Object, Stored) := hole(option(adt(strata.types.Json, [])), "crates/kernel/src/editor_rules.rs:127").
note $record_rules :: doc("rust crates/kernel/src/editor_rules.rs:127-226 editor_rules::record_rules -- The editor's metadata of one object type for one reader. `stored` is the record being edited, as the snapshot holds it (not as it was redacted), or `None` for a new record. `None` when the kernel cannot decide what the reader may read from this snapshot.").

def $sendable :: arrow(adt(strata.types.Expr, []), [], arrow(set(adt(strata.types.FieldId, [])), [], bool)).
$sendable(Expr, Readable) := hole(bool, "crates/kernel/src/editor_rules.rs:79").
note $sendable :: doc("rust crates/kernel/src/editor_rules.rs:79-86 editor_rules::sendable -- Whether an expression may be sent: it follows no reference and reads only fields the reader may read (a system attribute, written `$name`, is not a field).").

def $shape :: arrow(adt(strata.types.FieldType, []), [], str).
$shape(Ty) := hole(str, "crates/kernel/src/editor_rules.rs:32").
note $shape :: doc("rust crates/kernel/src/editor_rules.rs:32-41 editor_rules::shape -- The shape of a field as the rule language's checker names it.").

