module strata.kernel.erasure.

type $Erasure :: Erasure(ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), output: adt(strata.types.Output, [])).
note $Erasure :: doc("rust crates/kernel/src/erasure.rs:65 erasure::Erasure -- The result of one decision, to be merged into the transition.").
type $Declared :: Declared(object: adt(strata.types.ObjectTypeDef, []), links: set(adt(strata.types.FieldId, [])), unresolved: set(adt(strata.types.FieldId, [])), creator: bool).
note $Declared :: doc("rust crates/kernel/src/erasure.rs:77 erasure::Declared -- Object types with a field declared personal, in id order, each with the text fields that name the subject of some personal field and whether some personal field has the creator for its subject. The export of a subject (`subject_export`) enumerates through the same declarations, so the two never disagree about what belongs to a subject.").
type $Erased :: Erased(after: adt(strata.types.Record, []), before: adt(strata.types.Record, []), fields: array(adt(strata.types.FieldId, []))).
note $Erased :: doc("rust crates/kernel/src/erasure.rs:217 erasure::Erased -- The images of a record whose subject's data was erased: the stored record after, and the event image before (the erased fields and `created-by` removed).").

def $BATCH :: arrow(unit, [], int).
$BATCH(Unit) := lit(int(100)).
note $BATCH :: doc("rust crates/kernel/src/erasure.rs:62-62 erasure::BATCH [rules: const-as-unit-arrow, usize-as-int] -- The most records one decision changes, and the most one page of a creator scan holds.").

def $decide :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(option(adt(strata.types.RecordId, [])), [], arrow(array(adt(strata.types.ObjectTypeId, [])), [], arrow(array(adt(strata.types.InvitationId, [])), [], adt(strata.types.Result, [adt(strata.kernel.erasure.Erasure, []), adt(strata.types.DomainError, [])])))))))).
$decide(Lookup, Ctx, Subject, ResumeObject, ResumeAfter, HeldObjects, AddressedInvitations) := hole(adt(strata.types.Result, [adt(strata.kernel.erasure.Erasure, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/erasure.rs:327").
note $decide :: doc("rust crates/kernel/src/erasure.rs:327-626 erasure::decide [rules: loop-as-recursion] [loops: L368 for carries changed_teams: ?; exits exhausted | L386 for carries touched_invitations: ?; exits exhausted | L415 for carries nothing; exits exhausted | L465 for carries events: ?; exits exhausted | L477 for carries not_erased: array(str); exits exhausted | L478 for (nested 1) carries not_erased: array(str); exits exhausted | L520 for carries nothing; exits exhausted, ? | L521 for (nested 1) carries nothing; exits exhausted, ? | L522 for (nested 2) carries nothing; exits exhausted | L551 while carries more: bool, next_object: ?, next_after: ?, cursor: ?; exits condition, ?, break | L558 for (nested 1) carries nothing; exits exhausted | L587 for carries changed: ?, ops: ?, events: ?; exits exhausted] -- Decide one batch of the erasure of `subject`.").

def $declared :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.kernel.erasure.Declared, []))).
$declared(Schema) := hole(array(adt(strata.kernel.erasure.Declared, [])), "crates/kernel/src/erasure.rs:84").
note $declared :: doc("rust crates/kernel/src/erasure.rs:84-114 erasure::declared [rules: loop-as-recursion] [loops: L86 for carries out: array(adt(strata.kernel.erasure.Declared, [])); exits exhausted | L93 for (nested 1) carries found: ?; exits exhausted, continue]").

def $empty_of :: arrow(adt(strata.types.FieldType, []), [], option(adt(strata.types.Value, []))).
$empty_of(Str()) :=
    con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Str', [lit(str(""))])]).
$empty_of(Int()) :=
    con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Int', [lit(i64(0))])]).
$empty_of(Bool()) :=
    con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Bool', [lit(bool(false))])]).
$empty_of(Time()) :=
    con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Time', [lit(i64(0))])]).
$empty_of(Ref(Target, OnDelete)) :=
    con(std.Option, [adt(strata.types.Value, [])], 'None', []).
$empty_of(List(Value)) :=
    con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'List', [prim(arrEmpty(adt(strata.types.Value, [])), [])])]).
$empty_of(File(MediaTypes, MaxBytes, Renditions)) :=
    con(std.Option, [adt(strata.types.Value, [])], 'Some', [con(strata.types.Value, [], 'Str', [lit(str(""))])]).
$empty_of(Language()) :=
    con(std.Option, [adt(strata.types.Value, [])], 'None', []).
note $empty_of :: doc("rust crates/kernel/src/erasure.rs:195-204 erasure::empty_of -- The value a required personal field takes when it is erased, or `None` when its type has none.").

def $erase_archived :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Timestamp, []), [], option(adt(strata.types.Record, [])))))).
$erase_archived(Object, Record, Subject, Now) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/erasure.rs:294").
note $erase_archived :: doc("rust crates/kernel/src/erasure.rs:294-303 erasure::erase_archived -- The record after the subject is erased from it, exactly as a decision erases a stored record, or `None` when it holds nothing of the subject that can be erased. For the archive tier of a store (D-8713, SCL-044), whose records no decision loads.").

def $erase_record :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Timestamp, []), [], tuple(option(adt(strata.kernel.erasure.Erased, [])), array(str)))))).
$erase_record(Object, Record, Subject, Now) := hole(tuple(option(adt(strata.kernel.erasure.Erased, [])), array(str)), "crates/kernel/src/erasure.rs:226").
note $erase_record :: doc("rust crates/kernel/src/erasure.rs:226-289 erasure::erase_record [rules: loop-as-recursion] [loops: L237 for carries creator_link: bool, after: adt(strata.types.Record, []), before: adt(strata.types.Record, []), fields: ?, notes: ?; exits exhausted, continue] -- Erase the subject from one record. Returns the change, if the record holds anything of the subject that can be erased, and a note for each personal field that cannot be (a required reference or language has no empty value to put in its place).").

def $holds :: arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.PrincipalId, []), [], bool)).
$holds(Null(), Subject) := lit(bool(false)).
$holds(Bool(Value2), Subject) := lit(bool(false)).
$holds(Int(Value2), Subject) := lit(bool(false)).
$holds(Str(Value2), Subject) := case(Subject, [[Text] => prim(strEq, [Value2, Text])]).
$holds(Time(Value2), Subject) := lit(bool(false)).
$holds(Ref(Value2), Subject) := lit(bool(false)).
$holds(List(Value2), Subject) := app(app(ref(std.array.any, [adt(strata.types.Value, [])]), fn(F, Item, adt(strata.types.Value, []), [], bool, app(app(ref($holds), Item), Subject))), Value2).
note $holds :: doc("rust crates/kernel/src/erasure.rs:186-192 erasure::holds").

def $holds_text :: arrow(adt(strata.types.FieldType, []), [], bool).
$holds_text(Str()) :=
    lit(bool(true)).
$holds_text(Int()) :=
    lit(bool(false)).
$holds_text(Bool()) :=
    lit(bool(false)).
$holds_text(Time()) :=
    lit(bool(false)).
$holds_text(Ref(Target, OnDelete)) :=
    lit(bool(false)).
$holds_text(List(Value)) :=
    case(Value, [[] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(false))]).
$holds_text(File(MediaTypes, MaxBytes, Renditions)) :=
    lit(bool(false)).
$holds_text(Language()) :=
    lit(bool(false)).
note $holds_text :: doc("rust crates/kernel/src/erasure.rs:117-123 erasure::holds_text -- A field that holds a principal id: text, or a list of text.").

def $is_subject_of :: arrow(adt(strata.types.FieldDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.PrincipalId, []), [], bool))).
$is_subject_of(Field, Record, Subject) := hole(bool, "crates/kernel/src/erasure.rs:207").
note $is_subject_of :: doc("rust crates/kernel/src/erasure.rs:207-213 erasure::is_subject_of -- Whether `field` of `record` belongs to the subject.").

def $needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Intent, []), [], array(adt(strata.types.StateNeed, [])))).
$needs(Schema, Intent) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/erasure.rs:145").
note $needs :: doc("rust crates/kernel/src/erasure.rs:145-184 erasure::needs [rules: loop-as-recursion] [loops: L157 for carries out: ?; exits exhausted | L158 for (nested 1) carries out: ?; exits exhausted | L176 for carries out: ?; exits exhausted] -- The state one decision of `intent` is expected to need.").

def $owners :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.types.PrincipalId, [])))).
$owners(Members, Schema) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/erasure.rs:306").
note $owners :: doc("rust crates/kernel/src/erasure.rs:306-319 erasure::owners [rules: loop-as-recursion] [loops: L311 for carries candidates: set(adt(strata.types.PrincipalId, [])); exits exhausted] -- The principals who hold `owner` in effect, directly or through a team.").

def $page_need :: arrow(adt(strata.types.ObjectTypeId, []), [], arrow(option(adt(strata.types.RecordId, [])), [], adt(strata.types.StateNeed, []))).
$page_need(Object, After) := hole(adt(strata.types.StateNeed, []), "crates/kernel/src/erasure.rs:136").
note $page_need :: doc("rust crates/kernel/src/erasure.rs:136-142 erasure::page_need").

def $refuse :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refuse(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/erasure.rs:321").
note $refuse :: doc("rust crates/kernel/src/erasure.rs:321-324 erasure::refuse [rules: into-string-as-str]").

def $scan_from :: arrow(array(adt(strata.kernel.erasure.Declared, [])), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], option(adt(strata.kernel.erasure.Declared, [])))).
$scan_from(Declared, ResumeObject) := hole(option(adt(strata.kernel.erasure.Declared, [])), "crates/kernel/src/erasure.rs:127").
note $scan_from :: doc("rust crates/kernel/src/erasure.rs:127-134 erasure::scan_from -- The first object type, in id order, whose records are scanned for a creator, from the one the cursor names on.").

