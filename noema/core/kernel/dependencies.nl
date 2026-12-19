module strata.kernel.dependencies.

type $DependentId :: Query(adt(strata.types.QueryId, [])) | Policy(adt(strata.types.PolicyId, [])) | Workflow(adt(strata.types.WorkflowId, [])) | Trigger(adt(strata.types.TriggerId, [])) | Automation(adt(strata.types.WorkflowId, [])) | View(adt(strata.types.ViewId, [])) | Constraint(adt(strata.types.ObjectTypeId, []), adt(strata.types.ConstraintId, [])) | Unique(adt(strata.types.ObjectTypeId, []), adt(strata.types.ConstraintId, [])) | FieldRule(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])) | Computed(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])) | Reference(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])) | ObjectSetting(adt(strata.types.ObjectTypeId, [])).
derive $DependentId :: [eq, cmp].
note $DependentId :: doc("rust crates/kernel/src/dependencies.rs:42 dependencies::DependentId -- An entity of the schema that reads other entities: a node of the dependency graph.").
type $Reads :: Reads(objects: set(adt(strata.types.ObjectTypeId, [])), cells: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), uses: set(adt(strata.kernel.dependencies.DependentId, []))).
derive $Reads :: [eq].
note $Reads :: doc("rust crates/kernel/src/dependencies.rs:92 dependencies::Reads -- What a dependent reads.").
type $DependencyGraph :: DependencyGraph(reads: map(adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, []))).
derive $DependencyGraph :: [eq].
note $DependencyGraph :: doc("rust crates/kernel/src/dependencies.rs:180 dependencies::DependencyGraph -- The read set of every dependent of a schema, computed from the definitions (D-8210).").
type $ChangeClass :: Compatible() | Adaptable() | Breaking().
derive $ChangeClass :: [eq, cmp].
note $ChangeClass :: doc("rust crates/kernel/src/dependencies.rs:400 dependencies::ChangeClass -- The class of a schema change, computed from what it does to the entities it changes and never stated by its author (D-8212, MIG-589).").
type $Footprint :: Footprint(cells: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), objects: set(adt(strata.types.ObjectTypeId, [])), entities: set(adt(strata.kernel.dependencies.DependentId, [])), created: set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))).
derive $Footprint :: [eq].
note $Footprint :: doc("rust crates/kernel/src/dependencies.rs:544 dependencies::Footprint -- What a change touches (D-8216): the cells, the object types and the dependents it changes or removes. The impact set is what reads these.").
type $Assessment :: Assessment(footprint: adt(strata.kernel.dependencies.Footprint, []), rewritten: array(adt(strata.kernel.dependencies.DependentId, [])), description: str, class: adt(strata.kernel.dependencies.ChangeClass, []), impact: set(adt(strata.kernel.dependencies.DependentId, []))).
derive $Assessment :: [eq].
note $Assessment :: doc("rust crates/kernel/src/dependencies.rs:708 dependencies::Assessment -- The class and impact of one change of a list, as it is applied.").

def $ChangeClass.name :: arrow(adt(strata.kernel.dependencies.ChangeClass, []), [], str).
$ChangeClass.name(Compatible()) := hole(str, "crates/kernel/src/dependencies.rs:417 Compatible").
$ChangeClass.name(Adaptable()) := hole(str, "crates/kernel/src/dependencies.rs:418 Adaptable").
$ChangeClass.name(Breaking()) := hole(str, "crates/kernel/src/dependencies.rs:419 Breaking").
note $ChangeClass.name :: doc("rust crates/kernel/src/dependencies.rs:415-421 dependencies::ChangeClass::name -- The word the evidence and the preview use.").

def $DependencyGraph.of :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.dependencies.DependencyGraph, [])).
$DependencyGraph.of(Schema) := hole(adt(strata.kernel.dependencies.DependencyGraph, []), "crates/kernel/src/dependencies.rs:187").
note $DependencyGraph.of :: doc("rust crates/kernel/src/dependencies.rs:187-385 dependencies::DependencyGraph::of [rules: loop-as-recursion] [loops: L189 for carries reads: ?; exits exhausted | L190 for (nested 1) carries reads: ?; exits exhausted | L218 for (nested 1) carries reads: ?; exits exhausted | L227 for (nested 1) carries reads: ?; exits exhausted | L230 for (nested 2) carries nothing; exits exhausted | L236 for (nested 1) carries nothing; exits exhausted | L250 for carries reads: ?; exits exhausted | L260 for carries reads: ?; exits exhausted | L265 for (nested 1) carries nothing; exits exhausted | L269 for (nested 2) carries nothing; exits exhausted | L276 for carries reads: ?; exits exhausted | L282 for (nested 1) carries nothing; exits exhausted | L285 for (nested 1) carries nothing; exits exhausted | L286 for (nested 2) carries nothing; exits exhausted | L295 for (nested 1) carries nothing; exits exhausted | L300 for carries reads: ?; exits exhausted | L302 for (nested 1) carries r: ?; exits exhausted | L305 for (nested 2) carries nothing; exits exhausted | L312 for carries reads: ?; exits exhausted | L329 for (nested 1) carries r: ?; exits exhausted | L341 for carries reads: ?; exits exhausted | L343 for (nested 1) carries r: ?; exits exhausted | L347 for (nested 2) carries nothing; exits exhausted | L359 for (nested 2) carries nothing; exits exhausted] -- The graph of a schema.").

def $DependencyGraph.readers_of :: arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], arrow(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), [], set(adt(strata.kernel.dependencies.DependentId, [])))).
$DependencyGraph.readers_of(DependencyGraph(R), Cell) := prim(arrFold(tuple(adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, [])), set(adt(strata.kernel.dependencies.DependentId, []))), [app(ref(std.map.entries, [adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, [])]), R), ref(std.set.empty, [adt(strata.kernel.dependencies.DependentId, [])]), fn(_, Acc, set(adt(strata.kernel.dependencies.DependentId, [])), [], arrow(tuple(adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, [])), [], set(adt(strata.kernel.dependencies.DependentId, []))), fn(_, E, tuple(adt(strata.kernel.dependencies.DependentId, []), adt(strata.kernel.dependencies.Reads, [])), [], set(adt(strata.kernel.dependencies.DependentId, [])), case(E, [[Id, Rd] => case(Rd, [[_, Cs, _] => ( app(app(app(ref(std.set.has, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), Cs), Cell) -> app(app(app(ref(std.set.insert, [adt(strata.kernel.dependencies.DependentId, [])]), cmp(adt(strata.kernel.dependencies.DependentId, []))), Acc), Id) ; Acc )]) ]))) ]).
note $DependencyGraph.readers_of :: doc("rust crates/kernel/src/dependencies.rs:388-394 dependencies::DependencyGraph::readers_of [rules: alias-expanded] -- The dependents that read the cell directly.").

def $DependentId.display.fmt :: arrow(adt(strata.kernel.dependencies.DependentId, []), [], str).
$DependentId.display.fmt(Self_) := hole(str, "crates/kernel/src/dependencies.rs:72").
note $DependentId.display.fmt :: doc("rust crates/kernel/src/dependencies.rs:72-87 dependencies::DependentId::fmt [rules: display-as-str]").

def $Reads.cell :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(str, [], adt(strata.kernel.dependencies.Reads, [])))).
$Reads.cell(Reads(O, Cs, U), Object, Field) := ( prim(intLt, [app(ref(std.str.char_len), Field), lit(int(1))]) -> con(strata.kernel.dependencies.Reads, [], 'Reads', [O, Cs, U]) ; ( prim(intLt, [lit(int(64)), app(ref(std.str.char_len), Field)]) -> con(strata.kernel.dependencies.Reads, [], 'Reads', [O, Cs, U]) ; ( app(ref(std.char.is_ascii_lower), app(app(ref(std.str.char_at), Field), lit(int(0)))) -> ( app(app(ref(std.str.all_chars), Field), fn(_, Ch, char, [], bool, ( app(ref(std.char.is_ascii_lower), Ch) -> lit(bool(true)) ; ( app(ref(std.char.is_ascii_digit), Ch) -> lit(bool(true)) ; prim(intEq, [app(ref(std.char.code), Ch), lit(int(95))]) ) ))) -> con(strata.kernel.dependencies.Reads, [], 'Reads', [O, app(app(app(ref(std.set.insert, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), Cs), con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])], 'Mk', [Object, con(strata.types.FieldId, [], 'FieldId', [Field])])), U]) ; con(strata.kernel.dependencies.Reads, [], 'Reads', [O, Cs, U]) ) ; con(strata.kernel.dependencies.Reads, [], 'Reads', [O, Cs, U]) ) ) ).
note $Reads.cell :: doc("rust crates/kernel/src/dependencies.rs:106-110 dependencies::Reads::cell [rules: mut-threading]").

def $Reads.expr :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(adt(strata.types.Expr, []), [], adt(strata.kernel.dependencies.Reads, []))))).
$Reads.expr(Self, Schema, Base, Lit(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:138 Lit").
$Reads.expr(Self, Schema, Base, Var(Scope, Field)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:120 Var").
$Reads.expr(Self, Schema, Base, Through(Scope, Reference, Field)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:125 Through").
$Reads.expr(Self, Schema, Base, Param(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:138 Param").
$Reads.expr(Self, Schema, Base, Now()) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:138 Now").
$Reads.expr(Self, Schema, Base, Principal()) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:138 Principal").
$Reads.expr(Self, Schema, Base, HasRole(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:138 HasRole").
$Reads.expr(Self, Schema, Base, Not(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 Not").
$Reads.expr(Self, Schema, Base, And(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:148 And").
$Reads.expr(Self, Schema, Base, Or(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:148 Or").
$Reads.expr(Self, Schema, Base, Cmp(Op, Left, Right)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 Cmp").
$Reads.expr(Self, Schema, Base, In(Item, List)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 In").
$Reads.expr(Self, Schema, Base, IsNull(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 IsNull").
$Reads.expr(Self, Schema, Base, Len(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 Len").
$Reads.expr(Self, Schema, Base, Lower(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 Lower").
$Reads.expr(Self, Schema, Base, Contains(Haystack, Needle)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 Contains").
$Reads.expr(Self, Schema, Base, StartsWith(Text, Prefix)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 StartsWith").
$Reads.expr(Self, Schema, Base, IsSlug(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 IsSlug").
$Reads.expr(Self, Schema, Base, Graphemes(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 Graphemes").
$Reads.expr(Self, Schema, Base, IsEmoji(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 IsEmoji").
$Reads.expr(Self, Schema, Base, AncestorOf(X, Y, Object, Via)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:153 AncestorOf").
$Reads.expr(Self, Schema, Base, If(Condition, Then, Else)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:169 If").
$Reads.expr(Self, Schema, Base, Arith(Op, Left, Right)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 Arith").
$Reads.expr(Self, Schema, Base, MsBetween(From, To)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 MsBetween").
$Reads.expr(Self, Schema, Base, Duration(Unit, Amount)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 Duration").
$Reads.expr(Self, Schema, Base, Concat(Left, Right)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:165 Concat").
$Reads.expr(Self, Schema, Base, Text(Value)) := hole(adt(strata.kernel.dependencies.Reads, []), "crates/kernel/src/dependencies.rs:147 Text").
note $Reads.expr :: doc("rust crates/kernel/src/dependencies.rs:118-175 dependencies::Reads::expr [rules: loop-as-recursion, mut-threading] [loops: L149 for carries nothing; exits exhausted] -- The fields an expression reads, with `base` the object type of the record it is evaluated on (none where the site has no record: a default, an automation step outside a branch).").

def $Reads.field :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.kernel.dependencies.Reads, [])))).
$Reads.field(Reads(O, Cs, U), Object, Field) := con(strata.kernel.dependencies.Reads, [], 'Reads', [O, app(app(app(ref(std.set.insert, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])))), Cs), con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])], 'Mk', [Object, Field])), U]).
note $Reads.field :: doc("rust crates/kernel/src/dependencies.rs:112-114 dependencies::Reads::field [rules: mut-threading]").

def $Reads.object :: arrow(adt(strata.kernel.dependencies.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], adt(strata.kernel.dependencies.Reads, []))).
$Reads.object(Reads(O, Cs, U), Object) := con(strata.kernel.dependencies.Reads, [], 'Reads', [app(app(app(ref(std.set.insert, [adt(strata.types.ObjectTypeId, [])]), cmp(adt(strata.types.ObjectTypeId, []))), O), Object), Cs, U]).
note $Reads.object :: doc("rust crates/kernel/src/dependencies.rs:102-104 dependencies::Reads::object [rules: mut-threading]").

def $classify :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.dependencies.ChangeClass, []))).
$classify(Change, Schema) := hole(adt(strata.kernel.dependencies.ChangeClass, []), "crates/kernel/src/dependencies.rs:460").
note $classify :: doc("rust crates/kernel/src/dependencies.rs:460-539 dependencies::classify -- The class of a change against the schema it is applied to. A removal is breaking. Defining a field that exists is breaking when the type is not the same or wider (narrowing, another reference target, a single value into a list, any other type), and compatible otherwise; whether the field is required or unique, its label, default and read rule are not read by a dependent, and the records that no longer conform are the existing-data checks of the change, not a break of a dependent. Defining anything else, or a setting of an object type, is compatible: what the new definition reads is checked with the whole schema.").

def $entity_of :: arrow(adt(strata.types.SchemaChange, []), [], option(adt(strata.kernel.dependencies.DependentId, []))).
$entity_of(DefineConstraint(O, ConstraintDef(Id, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Constraint', [O, Id])]).
$entity_of(RemoveConstraint(O, Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Constraint', [O, Id])]).
$entity_of(DefineUnique(O, UniqueDef(Id, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Unique', [O, Id])]).
$entity_of(RemoveUnique(O, Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Unique', [O, Id])]).
$entity_of(DefinePolicy(PolicyDef(Id, _, _, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Policy', [Id])]).
$entity_of(RemovePolicy(Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Policy', [Id])]).
$entity_of(DefineWorkflow(WorkflowDef(Id, _, _, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Workflow', [Id])]).
$entity_of(RemoveWorkflow(Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Workflow', [Id])]).
$entity_of(DefineQuery(QueryDef(Id, _, _, _, _, _, _, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Query', [Id])]).
$entity_of(RemoveQuery(Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Query', [Id])]).
$entity_of(DefineView(ViewDef(Id, _, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'View', [Id])]).
$entity_of(RemoveView(Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'View', [Id])]).
$entity_of(DefineTrigger(TriggerDef(Id, _, _, _, _, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Trigger', [Id])]).
$entity_of(RemoveTrigger(Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Trigger', [Id])]).
$entity_of(DefineAutomation(AutomationDef(Id, _, _, _, _, _, _, _, _, _))) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Automation', [Id])]).
$entity_of(RemoveAutomation(Id)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'Some', [con(strata.kernel.dependencies.DependentId, [], 'Automation', [Id])]).
$entity_of(DefineObject(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineField(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineRelationship(_, _, _, _, _, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveField(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineRole(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineRolePermissions(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineOperation(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveOperation(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineSetting(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveSetting(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineCapability(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveCapability(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DeclareLedgerUnit(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DeclareLedgerPool(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetLedgerLimit(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveLedgerDefinition(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetRetention(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(ClearRetention(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetPublication(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(ClearPublication(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetLanguageField(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(ClearLanguageField(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetTranslationGroup(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(ClearTranslationGroup(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveObject(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveRole(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineMailTemplate(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveMailTemplate(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineNoticeTemplate(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveNoticeTemplate(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineToken(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveToken(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RecordProduct(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveProduct(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetSearchable(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(ClearSearchable(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(SetAppendOnly(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RenameField(_, _, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(MoveField(_, _, _, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RetypeField(_, _, _, _, _, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineUiElement(_, _)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveUiElement(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineHoldRule(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveHoldRule(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(DefineSeparation(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
$entity_of(RemoveSeparation(_)) := con(std.Option, [adt(strata.kernel.dependencies.DependentId, [])], 'None', []).
note $entity_of :: doc("rust crates/kernel/src/dependencies.rs:558-583 dependencies::entity_of -- The dependent a change defines, replaces or removes, if it is one of the graph.").

def $existing_field :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.FieldDef, []))))).
$existing_field(Schema, Object, Field) := hole(option(adt(strata.types.FieldDef, [])), "crates/kernel/src/dependencies.rs:444").
note $existing_field :: doc("rust crates/kernel/src/dependencies.rs:444-450 dependencies::existing_field").

def $field_class :: arrow(option(adt(strata.types.FieldDef, [])), [], arrow(adt(strata.types.FieldType, []), [], adt(strata.kernel.dependencies.ChangeClass, []))).
$field_class(Existing, Ty) := case(Existing, [[] => con(strata.kernel.dependencies.ChangeClass, [], 'Compatible', []), [Old] => case(Old, [[_, _, OldTy, _, _, _, _, _, _, _] => ( app(app(ref(strata.kernel.dependencies.same_or_wider), OldTy), Ty) -> con(strata.kernel.dependencies.ChangeClass, [], 'Compatible', []) ; con(strata.kernel.dependencies.ChangeClass, [], 'Breaking', []) )])]).
note $field_class :: doc("rust crates/kernel/src/dependencies.rs:437-442 dependencies::field_class -- The class of defining a field with type `ty` where `existing` is the field it replaces.").

def $footprint :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.kernel.dependencies.Footprint, []))).
$footprint(Change, Schema) := hole(adt(strata.kernel.dependencies.Footprint, []), "crates/kernel/src/dependencies.rs:590").
note $footprint :: doc("rust crates/kernel/src/dependencies.rs:590-641 dependencies::footprint [rules: loop-as-recursion] [loops: L631 for carries out: adt(strata.kernel.dependencies.Footprint, []); exits exhausted] -- The footprint of a change against the schema it is applied to. Redefining or removing a field touches its cell, adding one touches none (a dependent cannot read a field that does not exist). Removing an object type touches the type and every cell of it. Defining again or removing a dependent touches that dependent.").

def $impact :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.kernel.dependencies.DependentId, [])))).
$impact(Change, Schema) := hole(set(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/dependencies.rs:701").
note $impact :: doc("rust crates/kernel/src/dependencies.rs:701-704 dependencies::impact -- The impact set of a change on a schema: the dependents of the schema that the change reaches.").

def $impact_between :: arrow(adt(strata.kernel.dependencies.Footprint, []), [], arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], arrow(adt(strata.kernel.dependencies.DependencyGraph, []), [], set(adt(strata.kernel.dependencies.DependentId, []))))).
$impact_between(Footprint, Before, After) := hole(set(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/dependencies.rs:654").
note $impact_between :: doc("rust crates/kernel/src/dependencies.rs:654-698 dependencies::impact_between [rules: loop-as-recursion] [loops: L666 for carries reached: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted | L679 loop carries reached: set(adt(strata.kernel.dependencies.DependentId, [])); exits return | L681 for (nested 1) carries reached: set(adt(strata.kernel.dependencies.DependentId, [])), grew: bool; exits exhausted, continue] -- The dependents a footprint reaches, directly or through other dependents, as the change leaves them (D-8212, D-8217). A dependent is reached only if it is in both graphs and its binding survives the change: it reads a touched cell, or is evaluated over a removed object type, in the schema before and in the schema after. A dependent that reads a name in both is bound to it in both, so a field that is removed and defined again by one change reaches every dependent that reads its name: the new field is another entity, and the dependent was not validated against it. A dependent the change itself removes or rewrites away, or defines for the first time, is not reached; it is not bound to anything the change takes from it. Dependents that use a reached dependent, or a dependent the change touches, are reached in turn.").

def $same_or_wider :: arrow(adt(strata.types.FieldType, []), [], arrow(adt(strata.types.FieldType, []), [], bool)).
$same_or_wider(Str(), New) := app(app(eq(adt(strata.types.FieldType, [])), con(strata.types.FieldType, [], 'Str', [])), New).
$same_or_wider(Int(), New) := app(app(eq(adt(strata.types.FieldType, [])), con(strata.types.FieldType, [], 'Int', [])), New).
$same_or_wider(Bool(), New) := app(app(eq(adt(strata.types.FieldType, [])), con(strata.types.FieldType, [], 'Bool', [])), New).
$same_or_wider(Time(), New) := app(app(eq(adt(strata.types.FieldType, [])), con(strata.types.FieldType, [], 'Time', [])), New).
$same_or_wider(Ref(A, _), New) := case(New, [[] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [B, _] => app(app(eq(adt(strata.types.ObjectTypeId, [])), A), B), [C] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(false))]).
$same_or_wider(List(A), New) := case(New, [[] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [B, _] => lit(bool(false)), [C] => app(app(ref(strata.kernel.dependencies.same_or_wider), A), C), [_, _, _] => lit(bool(false)), [] => lit(bool(false))]).
$same_or_wider(File(M, X, R), New) := app(app(eq(adt(strata.types.FieldType, [])), con(strata.types.FieldType, [], 'File', [M, X, R])), New).
$same_or_wider(Language(), New) := case(New, [[] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [B, _] => lit(bool(false)), [C] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(true))]).
note $same_or_wider :: doc("rust crates/kernel/src/dependencies.rs:427-434 dependencies::same_or_wider -- Whether a field type may become another with every stored value still meaning the same and every dependent still reading it as before: the same type (a reference keeps its target; its deletion rule is not read by a dependent), or a language tag read as text.").

