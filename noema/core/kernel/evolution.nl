module strata.kernel.evolution.

type $Projection :: Projection(encode: adt(strata.types.Expr, []), decode: adt(strata.types.Expr, []), window_ends: option(adt(strata.types.Timestamp, []))).
derive $Projection :: [eq].
note $Projection :: doc("rust crates/kernel/src/evolution.rs:52 evolution::Projection -- The way back from one structural version of a cell to the one before it: what a pinned dependent reads through (D-8214).").
type $PinBook :: PinBook(versions: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64), pins: map(adt(strata.kernel.dependencies.DependentId, []), map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64)), projections: map(tuple(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64), adt(strata.kernel.evolution.Projection, []))).
derive $PinBook :: [eq].
note $PinBook :: doc("rust crates/kernel/src/evolution.rs:65 evolution::PinBook -- The structural versions of the cells of a schema, the pins of its dependents, and the projections between versions.").
type $Verdict :: Pinned() | Refused(str).
derive $Verdict :: [eq].
note $Verdict :: doc("rust crates/kernel/src/evolution.rs:312 evolution::Verdict -- The verdict on a breaking change that reaches dependents.").
type $Touch :: Touch(cells: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), objects: set(adt(strata.types.ObjectTypeId, [])), dependents: set(adt(strata.kernel.dependencies.DependentId, [])), reads: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))).
derive $Touch :: [eq].
note $Touch :: doc("rust crates/kernel/src/evolution.rs:416 evolution::Touch -- What a change list touches: the cells it redefines, removes or creates, the object types it removes, the dependents it defines or removes, and the dependents it reaches.").
type $Rebase :: Commutes(assessments: array(adt(strata.kernel.dependencies.Assessment, []))) | Reclassified(at_base: array(adt(strata.kernel.dependencies.Assessment, [])), now: array(adt(strata.kernel.dependencies.Assessment, [])), refused: option(str)).
derive $Rebase :: [eq].
note $Rebase :: doc("rust crates/kernel/src/evolution.rs:467 evolution::Rebase -- The outcome of rebasing a change made from an older revision onto the schema now in force.").

def $PinBook.behind :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.kernel.dependencies.DependentId, []), [], map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), tuple(u64, u64)))).
$PinBook.behind(Self, Dependent) := hole(map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), tuple(u64, u64)), "crates/kernel/src/evolution.rs:110").
note $PinBook.behind :: doc("rust crates/kernel/src/evolution.rs:110-123 evolution::PinBook::behind [rules: alias-expanded] -- The cells a pinned dependent reads at an earlier version than the one in force.").

def $PinBook.is_pinned :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.kernel.dependencies.DependentId, []), [], bool)).
$PinBook.is_pinned(Self, Dependent) :=
    case(Self, [[_, Pins, _] => app(app(app(ref(std.map.has, [adt(strata.kernel.dependencies.DependentId, []), map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64)]), cmp(adt(strata.kernel.dependencies.DependentId, []))), Pins), Dependent)]).
note $PinBook.is_pinned :: doc("rust crates/kernel/src/evolution.rs:105-107 evolution::PinBook::is_pinned -- Whether the dependent is pinned.").

def $PinBook.pin :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.kernel.dependencies.DependentId, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.evolution.PinBook, [])))).
$PinBook.pin(Self, Dependent, Schema) := hole(adt(strata.kernel.evolution.PinBook, []), "crates/kernel/src/evolution.rs:83").
note $PinBook.pin :: doc("rust crates/kernel/src/evolution.rs:83-97 evolution::PinBook::pin [rules: mut-threading] -- Pin a dependent to the versions in force of the cells it reads in `schema`. Pinning a dependent the schema does not hold pins it to nothing.").

def $PinBook.pin_at :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.kernel.dependencies.DependentId, []), [], arrow(map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64), [], adt(strata.kernel.evolution.PinBook, [])))).
$PinBook.pin_at(Self, Dependent, Versions) := hole(adt(strata.kernel.evolution.PinBook, []), "crates/kernel/src/evolution.rs:100").
note $PinBook.pin_at :: doc("rust crates/kernel/src/evolution.rs:100-102 evolution::PinBook::pin_at [rules: alias-expanded, mut-threading] -- Pin a dependent to given versions of given cells.").

def $PinBook.version :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), [], u64)).
$PinBook.version(Self, Cell) :=
    case(Self, [[Versions, _, _] => app(app(app(app(ref(std.map.get_or, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), u64]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), Versions), Cell), prim(u64OfInt, [lit(int(1))]))]).
note $PinBook.version :: doc("rust crates/kernel/src/evolution.rs:77-79 evolution::PinBook::version [rules: alias-expanded] -- The structural version of a cell.").

def $Touch.of :: arrow(array(adt(strata.kernel.dependencies.Assessment, [])), [], arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], adt(strata.kernel.evolution.Touch, []))).
$Touch.of(Assessments, After) := hole(adt(strata.kernel.evolution.Touch, []), "crates/kernel/src/evolution.rs:429").
note $Touch.of :: doc("rust crates/kernel/src/evolution.rs:429-444 evolution::Touch::of").

def $Touch.overlaps :: arrow(adt(strata.kernel.evolution.Touch, []), [], arrow(adt(strata.kernel.evolution.Touch, []), [], bool)).
$Touch.overlaps(Self, Other) :=
    case(Self, [[SC, SO, SD, SR] => case(Other, [[OC, OO, OD, OR] => ( prim(intLt, [lit(int(0)), app(ref(std.set.size, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(app(ref(std.set.inter, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), SC), OC)) ]) -> lit(bool(true)) ; ( prim(intLt, [lit(int(0)), app(ref(std.set.size, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(app(ref(std.set.inter, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), SC), OR)) ]) -> lit(bool(true)) ; ( prim(intLt, [lit(int(0)), app(ref(std.set.size, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), app(app(app(ref(std.set.inter, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), SR), OC)) ]) -> lit(bool(true)) ; ( prim(intLt, [lit(int(0)), app(ref(std.set.size, [adt(strata.types.ObjectTypeId, [])]), app(app(app(ref(std.set.inter, [adt(strata.types.ObjectTypeId, [])]), cmp(adt(strata.types.ObjectTypeId, []))), SO), OO)) ]) -> lit(bool(true)) ; ( prim(intLt, [lit(int(0)), app(ref(std.set.size, [adt(strata.kernel.dependencies.DependentId, [])]), app(app(app(ref(std.set.inter, [adt(strata.kernel.dependencies.DependentId, [])]), cmp(adt(strata.kernel.dependencies.DependentId, []))), SD), OD)) ]) -> lit(bool(true)) ; ( app(app(ref(std.array.any, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), fn(_, Cl, tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), [], bool, case(Cl, [[Ca, _] => app(app(app(ref(std.set.has, [adt(strata.types.ObjectTypeId, [])]), cmp(adt(strata.types.ObjectTypeId, []))), SO), Ca)]))), app(ref(std.set.elements, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), OC)) -> lit(bool(true)) ; ( app(app(ref(std.array.any, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), fn(_, Cl, tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), [], bool, case(Cl, [[Ca, _] => app(app(app(ref(std.set.has, [adt(strata.types.ObjectTypeId, [])]), cmp(adt(strata.types.ObjectTypeId, []))), OO), Ca)]))), app(ref(std.set.elements, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), SC)) -> lit(bool(true)) ; lit(bool(false)) ) ) ) ) ) ) )])]).
note $Touch.overlaps :: doc("rust crates/kernel/src/evolution.rs:447-462 evolution::Touch::overlaps -- Whether the two have anything in common (Lean `¬ Disjoint`).").

def $advance :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(array(adt(strata.kernel.dependencies.Assessment, [])), [], adt(strata.kernel.evolution.PinBook, [])))).
$advance(Book, Changes, Assessments) := hole(adt(strata.kernel.evolution.PinBook, []), "crates/kernel/src/evolution.rs:381").
note $advance :: doc("rust crates/kernel/src/evolution.rs:381-411 evolution::advance -- The book after a change list is accepted, given its assessments and the schema after it: the structural version of each cell a breaking change touched rises by one (MIG-594) and, for a retype, the projection back is kept; a pin on a dependent the changes define again ends (it is migrated, MIG-595).").

def $apply_all :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [adt(strata.types.TenantSchema, []), str]))).
$apply_all(Schema, Changes) := hole(adt(strata.types.Result, [adt(strata.types.TenantSchema, []), str]), "crates/kernel/src/evolution.rs:490").
note $apply_all :: doc("rust crates/kernel/src/evolution.rs:490-496 evolution::apply_all -- Apply a list of changes in order to a copy of a schema.").

def $assess_on :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [tuple(array(adt(strata.kernel.dependencies.Assessment, [])), adt(strata.kernel.dependencies.DependencyGraph, [])), str]))).
$assess_on(Schema, Changes) := hole(adt(strata.types.Result, [tuple(array(adt(strata.kernel.dependencies.Assessment, [])), adt(strata.kernel.dependencies.DependencyGraph, [])), str]), "crates/kernel/src/evolution.rs:501").
note $assess_on :: doc("rust crates/kernel/src/evolution.rs:501-514 evolution::assess_on -- The assessments of a change list on a schema, and the dependency graph after it. Fails where a change does not apply, or where the schema after the list is not consistent (the first problem is the reason, as the kernel would refuse it).").

def $check_left_inverse :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(array(adt(strata.types.Value, [])), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [unit, str]))))).
$check_left_inverse(Encode, Decode, Values, Now) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/evolution.rs:171").
note $check_left_inverse :: doc("rust crates/kernel/src/evolution.rs:171-192 evolution::check_left_inverse [rules: iterator-as-array] -- Whether `decode` undoes `encode` on every value given: `decode (encode v) = v` (Lean `hasLeftInverse` of a retype, decided on the data that exists). Null is not re-encoded. The refusal names the first value it fails on.").

def $decide_breaking :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.kernel.dependencies.Assessment, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.kernel.evolution.Verdict, []))))).
$decide_breaking(Change, Assessment, Book, Now) := hole(adt(strata.kernel.evolution.Verdict, []), "crates/kernel/src/evolution.rs:324").
note $decide_breaking :: doc("rust crates/kernel/src/evolution.rs:324-375 evolution::decide_breaking -- Decide a breaking change that reaches `assessment.impact`, against the book (Lean `accepted`): every dependent reached is pinned at the versions in force for the cells the change touches, its window has not closed, and the change has a left inverse. A removal is never accepted here; it waits for its pins (MIG-599).").

def $expired_pins :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.types.Timestamp, []), [], array(tuple(adt(strata.kernel.dependencies.DependentId, []), tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))))).
$expired_pins(Book, Now) := hole(array(tuple(adt(strata.kernel.dependencies.DependentId, []), tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), "crates/kernel/src/evolution.rs:238").
note $expired_pins :: doc("rust crates/kernel/src/evolution.rs:238-254 evolution::expired_pins [rules: alias-expanded] -- The pins that are held when the deprecation window of the projection they read through has closed: reported, and refused when read (MIG-598).").

def $footprints :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], array(adt(strata.kernel.dependencies.Footprint, [])))).
$footprints(Schema, Changes) := hole(array(adt(strata.kernel.dependencies.Footprint, [])), "crates/kernel/src/evolution.rs:547").
note $footprints :: doc("rust crates/kernel/src/evolution.rs:547-557 evolution::footprints -- The footprint of every change of a list as it is applied to `schema`, for a caller that wants the footprints without the impact.").

def $has_left_inverse :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$has_left_inverse(DefineObject(Id, Label)) := lit(bool(false)).
$has_left_inverse(DefineField(Object, Field)) := lit(bool(false)).
$has_left_inverse(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$has_left_inverse(RemoveField(Object, Field)) := lit(bool(false)).
$has_left_inverse(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$has_left_inverse(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$has_left_inverse(DefineRole(Value)) := lit(bool(false)).
$has_left_inverse(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$has_left_inverse(DefinePolicy(Value)) := lit(bool(false)).
$has_left_inverse(RemovePolicy(Value)) := lit(bool(false)).
$has_left_inverse(DefineWorkflow(Value)) := lit(bool(false)).
$has_left_inverse(RemoveWorkflow(Value)) := lit(bool(false)).
$has_left_inverse(DefineQuery(Value)) := lit(bool(false)).
$has_left_inverse(RemoveQuery(Value)) := lit(bool(false)).
$has_left_inverse(DefineView(Value)) := lit(bool(false)).
$has_left_inverse(RemoveView(Value)) := lit(bool(false)).
$has_left_inverse(DefineTrigger(Value)) := lit(bool(false)).
$has_left_inverse(RemoveTrigger(Value)) := lit(bool(false)).
$has_left_inverse(DefineAutomation(Value)) := lit(bool(false)).
$has_left_inverse(RemoveAutomation(Value)) := lit(bool(false)).
$has_left_inverse(DefineOperation(Value)) := lit(bool(false)).
$has_left_inverse(RemoveOperation(Value)) := lit(bool(false)).
$has_left_inverse(DefineUnique(Object, Unique)) := lit(bool(false)).
$has_left_inverse(RemoveUnique(Object, Unique)) := lit(bool(false)).
$has_left_inverse(DefineSetting(Value)) := lit(bool(false)).
$has_left_inverse(RemoveSetting(Value)) := lit(bool(false)).
$has_left_inverse(DefineCapability(Value)) := lit(bool(false)).
$has_left_inverse(RemoveCapability(Value)) := lit(bool(false)).
$has_left_inverse(DeclareLedgerUnit(Value)) := lit(bool(false)).
$has_left_inverse(DeclareLedgerPool(Value)) := lit(bool(false)).
$has_left_inverse(SetLedgerLimit(Value)) := lit(bool(false)).
$has_left_inverse(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$has_left_inverse(SetRetention(Object, Retention)) := lit(bool(false)).
$has_left_inverse(ClearRetention(Object)) := lit(bool(false)).
$has_left_inverse(SetPublication(Object, Publication)) := lit(bool(false)).
$has_left_inverse(ClearPublication(Object)) := lit(bool(false)).
$has_left_inverse(SetLanguageField(Object, Field)) := lit(bool(false)).
$has_left_inverse(ClearLanguageField(Object)) := lit(bool(false)).
$has_left_inverse(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$has_left_inverse(ClearTranslationGroup(Object)) := lit(bool(false)).
$has_left_inverse(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$has_left_inverse(RemoveRole(Value)) := lit(bool(false)).
$has_left_inverse(DefineMailTemplate(Value)) := lit(bool(false)).
$has_left_inverse(RemoveMailTemplate(Value)) := lit(bool(false)).
$has_left_inverse(DefineNoticeTemplate(Value)) := lit(bool(false)).
$has_left_inverse(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$has_left_inverse(DefineToken(Value)) := lit(bool(false)).
$has_left_inverse(RemoveToken(Value)) := lit(bool(false)).
$has_left_inverse(RecordProduct(Value)) := lit(bool(false)).
$has_left_inverse(RemoveProduct(Value)) := lit(bool(false)).
$has_left_inverse(SetSearchable(Object, Fields)) := lit(bool(false)).
$has_left_inverse(ClearSearchable(Object)) := lit(bool(false)).
$has_left_inverse(SetAppendOnly(Object)) := lit(bool(false)).
$has_left_inverse(RenameField(Object, From, To)) := lit(bool(true)).
$has_left_inverse(MoveField(Object, Field, Via, ToField)) := lit(bool(true)).
$has_left_inverse(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(true)).
$has_left_inverse(DefineUiElement(Id, Element)) := lit(bool(false)).
$has_left_inverse(RemoveUiElement(Value)) := lit(bool(false)).
$has_left_inverse(DefineHoldRule(Value)) := lit(bool(false)).
$has_left_inverse(RemoveHoldRule(Value)) := lit(bool(false)).
$has_left_inverse(DefineSeparation(Value)) := lit(bool(false)).
$has_left_inverse(RemoveSeparation(Value)) := lit(bool(false)).
note $has_left_inverse :: doc("rust crates/kernel/src/evolution.rs:130-137 evolution::has_left_inverse -- Whether a change has a left inverse on the data its dependents read (Lean `hasLeftInverse`): the old shape can be rebuilt from the new data. A removal, a narrowing and clearing a reference have none (MIG-557). A rename and a move have one by construction (their dependents are rewritten, not projected); a retype has one only where [`check_left_inverse`] holds on the data.").

def $project_record :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.kernel.dependencies.DependentId, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.types.Record, []), str]))))).
$project_record(Book, Dependent, Record, Now) := hole(adt(strata.types.Result, [adt(strata.types.Record, []), str]), "crates/kernel/src/evolution.rs:198").
note $project_record :: doc("rust crates/kernel/src/evolution.rs:198-234 evolution::project_record -- The record a pinned dependent is evaluated on: every cell of the record that is at a later version than the one the dependent was validated against is projected back, one version at a time (Lean `project`). A dependent that is not pinned reads the record as it is. After the deprecation window of a projection it needs has closed, the dependent is refused (MIG-598).").

def $rebase :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.kernel.evolution.Rebase, []))))).
$rebase(Base, Committed, Current, Changes) := hole(adt(strata.kernel.evolution.Rebase, []), "crates/kernel/src/evolution.rs:520").
note $rebase :: doc("rust crates/kernel/src/evolution.rs:520-543 evolution::rebase -- Rebase `changes`, made from `base`, onto `current`, the schema after the `committed` changes that came in since (D-8216, MIG-602, MIG-603). Pure: the shell that retries a change refused as stale (`SchemaConflict`) gives the kernel the schema it was based on and the changes committed since, and submits the change again at the current revision with what this says.").

def $recode :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Value, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.types.Value, []), str])))).
$recode(Expr, Value, Now) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), str]), "crates/kernel/src/evolution.rs:141").
note $recode :: doc("rust crates/kernel/src/evolution.rs:141-166 evolution::recode -- Evaluate an expression of a retype on one value: the value is the field `value` of the record the expression is read on.").

def $switch_back :: arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.kernel.dependencies.DependentId, []), [], arrow(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), [], arrow(u64, [], arrow(array(adt(strata.types.Value, [])), [], arrow(adt(strata.types.Timestamp, []), [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.kernel.evolution.PinBook, [])))))))).
$switch_back(Book, Dependent, Cell, ToVersion, Stored, Now) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.kernel.evolution.PinBook, [])), "crates/kernel/src/evolution.rs:259").
note $switch_back :: doc("rust crates/kernel/src/evolution.rs:259-308 evolution::switch_back [rules: alias-expanded, iterator-as-array, mut-threading] -- A switch of a pinned dependent back to an earlier version of a cell (MIG-607): refused when a value stored now cannot be read through that version without loss, that is when projecting it back and encoding it forward again does not return it.").

