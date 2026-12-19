module strata.kernel.editor_rules.

def $readable_fields :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.Record, [])), [], option(set(adt(strata.types.FieldId, [])))))))).
$readable_fields(Lookup, Principal, Now, Object, Stored) := hole(option(set(adt(strata.types.FieldId, []))), "crates/kernel/src/editor_rules.rs:90").
note $readable_fields :: doc("rust crates/kernel/src/editor_rules.rs:90-122 editor_rules::readable_fields -- The fields of `object` the reader may read, decided by the kernel's redaction. `None` when the decision needs a record the snapshot does not hold.").

def $reads :: arrow(adt(strata.types.Expr, []), [], arrow(set(str), [], tuple(bool, set(str)))).
$reads(Lit(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:47 Lit").
$reads(Var(Scope, Field), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:48 Var").
$reads(Through(Scope, Reference, Field), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:52 Through").
$reads(Param(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:47 Param").
$reads(Now(), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:47 Now").
$reads(Principal(), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:47 Principal").
$reads(HasRole(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:47 HasRole").
$reads(Not(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 Not").
$reads(And(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:62 And").
$reads(Or(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:62 Or").
$reads(Cmp(Op, Left, Right), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 Cmp").
$reads(In(Item, List), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 In").
$reads(IsNull(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 IsNull").
$reads(Len(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 Len").
$reads(Lower(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 Lower").
$reads(Contains(Haystack, Needle), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 Contains").
$reads(StartsWith(Text, Prefix), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 StartsWith").
$reads(IsSlug(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 IsSlug").
$reads(Graphemes(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 Graphemes").
$reads(IsEmoji(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 IsEmoji").
$reads(AncestorOf(X, Y, Object, Via), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:63 AncestorOf").
$reads(If(Condition, Then, Else), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:73 If").
$reads(Arith(Op, Left, Right), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 Arith").
$reads(MsBetween(From, To), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 MsBetween").
$reads(Duration(Unit, Amount), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 Duration").
$reads(Concat(Left, Right), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:72 Concat").
$reads(Text(Value), Out) := hole(tuple(bool, set(str)), "crates/kernel/src/editor_rules.rs:61 Text").
note $reads :: doc("rust crates/kernel/src/editor_rules.rs:45-75 editor_rules::reads [rules: mut-threading] -- The fields an expression reads on its record scopes, in `out`. False when it follows a reference (`through`), which the page cannot evaluate.").

def $record_rules :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.Record, [])), [], option(adt(strata.types.Json, []))))))).
$record_rules(Lookup, Principal, Now, Object, Stored) := hole(option(adt(strata.types.Json, [])), "crates/kernel/src/editor_rules.rs:127").
note $record_rules :: doc("rust crates/kernel/src/editor_rules.rs:127-226 editor_rules::record_rules -- The editor's metadata of one object type for one reader. `stored` is the record being edited, as the snapshot holds it (not as it was redacted), or `None` for a new record. `None` when the kernel cannot decide what the reader may read from this snapshot.").

def $sendable :: arrow(adt(strata.types.Expr, []), [], arrow(set(adt(strata.types.FieldId, [])), [], bool)).
$sendable(Expr, Readable) := hole(bool, "crates/kernel/src/editor_rules.rs:79").
note $sendable :: doc("rust crates/kernel/src/editor_rules.rs:79-86 editor_rules::sendable -- Whether an expression may be sent: it follows no reference and reads only fields the reader may read (a system attribute, written `$name`, is not a field).").

def $shape :: arrow(adt(strata.types.FieldType, []), [], str).
$shape(Str()) := hole(str, "crates/kernel/src/editor_rules.rs:34 Str").
$shape(Int()) := hole(str, "crates/kernel/src/editor_rules.rs:35 Int").
$shape(Bool()) := hole(str, "crates/kernel/src/editor_rules.rs:36 Bool").
$shape(Time()) := hole(str, "crates/kernel/src/editor_rules.rs:37 Time").
$shape(Ref(Target, OnDelete)) := hole(str, "crates/kernel/src/editor_rules.rs:38 Ref").
$shape(List(Value)) := hole(str, "crates/kernel/src/editor_rules.rs:39 List").
$shape(File(MediaTypes, MaxBytes, Renditions)) := hole(str, "crates/kernel/src/editor_rules.rs:34 File").
$shape(Language()) := hole(str, "crates/kernel/src/editor_rules.rs:34 Language").
note $shape :: doc("rust crates/kernel/src/editor_rules.rs:32-41 editor_rules::shape -- The shape of a field as the rule language's checker names it.").

