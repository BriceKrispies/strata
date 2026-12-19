module strata.kernel.editor_rules.

def $readable_fields :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(option(adt(strata.types.Record, [])), [], option(set(adt(strata.types.FieldId, [])))))))).
$readable_fields(Lookup, Principal, Now, Object, Stored) := hole(option(set(adt(strata.types.FieldId, []))), "crates/kernel/src/editor_rules.rs:90").
note $readable_fields :: doc("rust crates/kernel/src/editor_rules.rs:90-122 editor_rules::readable_fields [rules: loop-as-recursion] [loops: L109 for carries probe: ?; exits exhausted] -- The fields of `object` the reader may read, decided by the kernel's redaction. `None` when the decision needs a record the snapshot does not hold.").

def $reads :: arrow(adt(strata.types.Expr, []), [], arrow(set(str), [], tuple(bool, set(str)))).
$reads(Lit(Value), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]).
$reads(Var(Scope, Field), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), app(app(app(ref(std.set.insert, [str]), cmp(str)), Out), Field)]).
$reads(Through(Scope, Reference, Field), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out]).
$reads(Param(Value), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]).
$reads(Now(), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]).
$reads(Principal(), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]).
$reads(HasRole(Value), Out) := con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]).
$reads(Not(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(And(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), tuple(bool, set(str))), [Value, con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]), fn(_, Acc, tuple(bool, set(str)), [], arrow(adt(strata.types.Expr, []), [], tuple(bool, set(str))), fn(_, Item, adt(strata.types.Expr, []), [], tuple(bool, set(str)), case(Acc, [[Alive, Seen] => ( Alive -> app(app(ref(strata.kernel.editor_rules.reads), Item), Seen) ; Acc )])))]).
$reads(Or(Value), Out) := prim(arrFold(adt(strata.types.Expr, []), tuple(bool, set(str))), [Value, con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(true)), Out]), fn(_, Acc, tuple(bool, set(str)), [], arrow(adt(strata.types.Expr, []), [], tuple(bool, set(str))), fn(_, Item, adt(strata.types.Expr, []), [], tuple(bool, set(str)), case(Acc, [[Alive, Seen] => ( Alive -> app(app(ref(strata.kernel.editor_rules.reads), Item), Seen) ; Acc )])))]).
$reads(Cmp(Op, Left, Right), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Left), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), Right), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(In(Item, List), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Item), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), List), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(IsNull(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(Len(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(Lower(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(Contains(Haystack, Needle), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Haystack), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), Needle), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(StartsWith(Text, Prefix), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Text), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), Prefix), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(IsSlug(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(Graphemes(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(IsEmoji(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
$reads(AncestorOf(X, Y, Object, Via), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), X), Out), [[Ok1, Out1] => ( Ok1 -> case(app(app(ref(strata.kernel.editor_rules.reads), Y), Out1), [[Ok2, Out2] => ( Ok2 -> case(app(app(ref(strata.kernel.editor_rules.reads), Object), Out2), [[Ok3, Out3] => ( Ok3 -> app(app(ref(strata.kernel.editor_rules.reads), Via), Out3) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out3]) )]) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out2]) )]) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(If(Condition, Then, Else), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Condition), Out), [[Ok1, Out1] => ( Ok1 -> case(app(app(ref(strata.kernel.editor_rules.reads), Then), Out1), [[Ok2, Out2] => ( Ok2 -> app(app(ref(strata.kernel.editor_rules.reads), Else), Out2) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out2]) )]) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(Arith(Op, Left, Right), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Left), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), Right), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(MsBetween(From, To), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), From), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), To), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(Duration(Unit, Amount), Out) := app(app(ref(strata.kernel.editor_rules.reads), Amount), Out).
$reads(Concat(Left, Right), Out) := case(app(app(ref(strata.kernel.editor_rules.reads), Left), Out), [[Ok1, Out1] => ( Ok1 -> app(app(ref(strata.kernel.editor_rules.reads), Right), Out1) ; con(std.Tuple2, [bool, set(str)], 'Mk', [lit(bool(false)), Out1]) )]).
$reads(Text(Value), Out) := app(app(ref(strata.kernel.editor_rules.reads), Value), Out).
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

