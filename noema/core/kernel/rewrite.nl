module strata.kernel.rewrite.

type $Read :: Cell(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))) | Through(reference: tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), target: tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))).
derive $Read :: [eq].
note $Read :: doc("rust crates/kernel/src/rewrite.rs:39 rewrite::Read -- What a read of one cell becomes under a change (Lean `Read`).").
type $Sub :: Sub(change: adt(strata.types.SchemaChange, []), before: adt(strata.types.TenantSchema, [])).
note $Sub :: doc("rust crates/kernel/src/rewrite.rs:200 rewrite::Sub -- A substitution of the cell of one change over the sites of a schema.").

def $Sub.cell :: arrow(adt(strata.kernel.rewrite.Sub, []), [], tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))).
$Sub.cell(Self) := hole(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, [])), "crates/kernel/src/rewrite.rs:207").
note $Sub.cell :: doc("rust crates/kernel/src/rewrite.rs:207-213 rewrite::Sub::cell -- The object type and field the change moves or renames.").

def $Sub.expr :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [adt(strata.types.Expr, []), str])))).
$Sub.expr(Self, Base, Expr) := hole(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), "crates/kernel/src/rewrite.rs:241").
note $Sub.expr :: doc("rust crates/kernel/src/rewrite.rs:241-328 rewrite::Sub::expr -- The substitution over an expression evaluated on a record of `base` (none where the site has no record, in which case a read is left as it is).").

def $Sub.exprs :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(array(adt(strata.types.Expr, [])), [], adt(strata.types.Result, [array(adt(strata.types.Expr, [])), str])))).
$Sub.exprs(Self, Base, Items) := hole(adt(strata.types.Result, [array(adt(strata.types.Expr, [])), str]), "crates/kernel/src/rewrite.rs:330").
note $Sub.exprs :: doc("rust crates/kernel/src/rewrite.rs:330-332 rewrite::Sub::exprs").

def $Sub.keys :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), [], adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), str]))))).
$Sub.keys(Self, Object, Base, Map) := hole(adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Expr, [])), str]), "crates/kernel/src/rewrite.rs:372").
note $Sub.keys :: doc("rust crates/kernel/src/rewrite.rs:372-381 rewrite::Sub::keys").

def $Sub.name :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.types.Result, [adt(strata.types.FieldId, []), str])))).
$Sub.name(Self, Object, Field) := hole(adt(strata.types.Result, [adt(strata.types.FieldId, []), str]), "crates/kernel/src/rewrite.rs:218").
note $Sub.name :: doc("rust crates/kernel/src/rewrite.rs:218-229 rewrite::Sub::name -- A site that names a field of `object` as a name and nothing else: a list of fields, an order key, a map key. A rename substitutes it; a move cannot follow the field out of the object type the site names it on, so it refuses.").

def $Sub.names :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(array(adt(strata.types.FieldId, [])), [], adt(strata.types.Result, [array(adt(strata.types.FieldId, [])), str])))).
$Sub.names(Self, Object, Fields) := hole(adt(strata.types.Result, [array(adt(strata.types.FieldId, [])), str]), "crates/kernel/src/rewrite.rs:368").
note $Sub.names :: doc("rust crates/kernel/src/rewrite.rs:368-370 rewrite::Sub::names").

def $Sub.optional :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(option(adt(strata.types.Expr, [])), [], adt(strata.types.Result, [option(adt(strata.types.Expr, [])), str])))).
$Sub.optional(Self, Base, Expr) := hole(adt(strata.types.Result, [option(adt(strata.types.Expr, [])), str]), "crates/kernel/src/rewrite.rs:360").
note $Sub.optional :: doc("rust crates/kernel/src/rewrite.rs:360-366 rewrite::Sub::optional").

def $Sub.text :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(str, [], adt(strata.types.Result, [str, str])))).
$Sub.text(Self, Object, Field) := hole(adt(strata.types.Result, [str, str]), "crates/kernel/src/rewrite.rs:232").
note $Sub.text :: doc("rust crates/kernel/src/rewrite.rs:232-237 rewrite::Sub::text -- The same for a field name held as text.").

def $Sub.var :: arrow(adt(strata.kernel.rewrite.Sub, []), [], arrow(adt(strata.types.Scope, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Expr, []), str])))).
$Sub.var(Self, Scope, Name) := hole(adt(strata.types.Result, [adt(strata.types.Expr, []), str]), "crates/kernel/src/rewrite.rs:335").
note $Sub.var :: doc("rust crates/kernel/src/rewrite.rs:335-358 rewrite::Sub::var -- The read of the cell the change moves or renames, as an expression.").

def $automation_base :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.WorkflowId, []), [], option(adt(strata.types.ObjectTypeId, [])))).
$automation_base(Schema, Automation) := hole(option(adt(strata.types.ObjectTypeId, [])), "crates/kernel/src/rewrite.rs:386").
note $automation_base :: doc("rust crates/kernel/src/rewrite.rs:386-407 rewrite::automation_base -- The base an unbased expression of an automation is read on: the object type of the triggers that start it, when they agree.").

def $carry_fields :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), str]))))).
$carry_fields(Changes, Object, Fields, Now) := hole(adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), str]), "crates/kernel/src/rewrite.rs:776").
note $carry_fields :: doc("rust crates/kernel/src/rewrite.rs:776-810 rewrite::carry_fields [rules: loop-as-recursion] [loops: L783 for carries out: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])); exits exhausted, ?] -- The records after a rename or a move, for the object type `object`, as far as one record can say: a renamed field is carried under its new name. The records of the object type a move takes the field to are filled by the migration, which reads the records that point at them.").

def $cell_sub :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.kernel.rewrite.Read, []))))).
$cell_sub(Change, Schema, Object, Field) := hole(adt(strata.kernel.rewrite.Read, []), "crates/kernel/src/rewrite.rs:79").
note $cell_sub :: doc("rust crates/kernel/src/rewrite.rs:79-105 rewrite::cell_sub -- Where a read of a cell goes under the change (Lean `cellSub`): a renamed field is read under its new name, a moved field through the reference it moved along, every other cell as before.").

def $check :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [unit, str]))).
$check(DefineObject(Id, Label), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineObject").
$check(DefineField(Object, Field), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineField").
$check(DefineRelationship(Object, Field, Label, Target, OnDelete, Required), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineRelationship").
$check(RemoveField(Object, Field), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveField").
$check(DefineConstraint(Object, Constraint), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineConstraint").
$check(RemoveConstraint(Object, Constraint), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveConstraint").
$check(DefineRole(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineRole").
$check(DefineRolePermissions(Role, Permissions), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineRolePermissions").
$check(DefinePolicy(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefinePolicy").
$check(RemovePolicy(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemovePolicy").
$check(DefineWorkflow(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineWorkflow").
$check(RemoveWorkflow(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveWorkflow").
$check(DefineQuery(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineQuery").
$check(RemoveQuery(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveQuery").
$check(DefineView(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineView").
$check(RemoveView(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveView").
$check(DefineTrigger(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineTrigger").
$check(RemoveTrigger(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveTrigger").
$check(DefineAutomation(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineAutomation").
$check(RemoveAutomation(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveAutomation").
$check(DefineOperation(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineOperation").
$check(RemoveOperation(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveOperation").
$check(DefineUnique(Object, Unique), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineUnique").
$check(RemoveUnique(Object, Unique), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveUnique").
$check(DefineSetting(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineSetting").
$check(RemoveSetting(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveSetting").
$check(DefineCapability(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineCapability").
$check(RemoveCapability(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveCapability").
$check(DeclareLedgerUnit(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DeclareLedgerUnit").
$check(DeclareLedgerPool(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DeclareLedgerPool").
$check(SetLedgerLimit(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetLedgerLimit").
$check(RemoveLedgerDefinition(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveLedgerDefinition").
$check(SetRetention(Object, Retention), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetRetention").
$check(ClearRetention(Object), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 ClearRetention").
$check(SetPublication(Object, Publication), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetPublication").
$check(ClearPublication(Object), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 ClearPublication").
$check(SetLanguageField(Object, Field), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetLanguageField").
$check(ClearLanguageField(Object), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 ClearLanguageField").
$check(SetTranslationGroup(Object, Field), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetTranslationGroup").
$check(ClearTranslationGroup(Object), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 ClearTranslationGroup").
$check(RemoveObject(Id, DeleteRecords), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveObject").
$check(RemoveRole(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveRole").
$check(DefineMailTemplate(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineMailTemplate").
$check(RemoveMailTemplate(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveMailTemplate").
$check(DefineNoticeTemplate(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineNoticeTemplate").
$check(RemoveNoticeTemplate(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveNoticeTemplate").
$check(DefineToken(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineToken").
$check(RemoveToken(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveToken").
$check(RecordProduct(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RecordProduct").
$check(RemoveProduct(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveProduct").
$check(SetSearchable(Object, Fields), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetSearchable").
$check(ClearSearchable(Object), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 ClearSearchable").
$check(SetAppendOnly(Object), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 SetAppendOnly").
$check(RenameField(Object, From, To), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:124 RenameField").
$check(MoveField(Object, Field, Via, ToField), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:142 MoveField").
$check(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RetypeField").
$check(DefineUiElement(Id, Element), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineUiElement").
$check(RemoveUiElement(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveUiElement").
$check(DefineHoldRule(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineHoldRule").
$check(RemoveHoldRule(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveHoldRule").
$check(DefineSeparation(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 DefineSeparation").
$check(RemoveSeparation(Value), Schema) := hole(adt(strata.types.Result, [unit, str]), "crates/kernel/src/rewrite.rs:186 RemoveSeparation").
note $check :: doc("rust crates/kernel/src/rewrite.rs:122-188 rewrite::check -- The checks that make a rewriting change meaningful on a schema (Lean `pre`), with the reason it is refused when they fail.").

def $in_dependency_order :: arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.kernel.dependencies.DependentId, [])), [], array(adt(strata.kernel.dependencies.DependentId, [])))).
$in_dependency_order(Before, Set) := hole(array(adt(strata.kernel.dependencies.DependentId, [])), "crates/kernel/src/rewrite.rs:743").
note $in_dependency_order :: doc("rust crates/kernel/src/rewrite.rs:743-771 rewrite::in_dependency_order [rules: loop-as-recursion] [loops: L747 while carries remaining: set(adt(strata.kernel.dependencies.DependentId, [])), ordered: array(adt(strata.kernel.dependencies.DependentId, [])); exits condition | L765 for (nested 1) carries remaining: set(adt(strata.kernel.dependencies.DependentId, [])), ordered: array(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted] -- The rewritten dependents, each once, a dependent after those it uses (MIG-608): the order of the dependency graph, ties broken by the identity of the dependent.").

def $is_rewriting :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_rewriting(DefineObject(Id, Label)) := lit(bool(false)).
$is_rewriting(DefineField(Object, Field)) := lit(bool(false)).
$is_rewriting(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_rewriting(RemoveField(Object, Field)) := lit(bool(false)).
$is_rewriting(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_rewriting(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_rewriting(DefineRole(Value)) := lit(bool(false)).
$is_rewriting(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_rewriting(DefinePolicy(Value)) := lit(bool(false)).
$is_rewriting(RemovePolicy(Value)) := lit(bool(false)).
$is_rewriting(DefineWorkflow(Value)) := lit(bool(false)).
$is_rewriting(RemoveWorkflow(Value)) := lit(bool(false)).
$is_rewriting(DefineQuery(Value)) := lit(bool(false)).
$is_rewriting(RemoveQuery(Value)) := lit(bool(false)).
$is_rewriting(DefineView(Value)) := lit(bool(false)).
$is_rewriting(RemoveView(Value)) := lit(bool(false)).
$is_rewriting(DefineTrigger(Value)) := lit(bool(false)).
$is_rewriting(RemoveTrigger(Value)) := lit(bool(false)).
$is_rewriting(DefineAutomation(Value)) := lit(bool(false)).
$is_rewriting(RemoveAutomation(Value)) := lit(bool(false)).
$is_rewriting(DefineOperation(Value)) := lit(bool(false)).
$is_rewriting(RemoveOperation(Value)) := lit(bool(false)).
$is_rewriting(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_rewriting(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_rewriting(DefineSetting(Value)) := lit(bool(false)).
$is_rewriting(RemoveSetting(Value)) := lit(bool(false)).
$is_rewriting(DefineCapability(Value)) := lit(bool(false)).
$is_rewriting(RemoveCapability(Value)) := lit(bool(false)).
$is_rewriting(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_rewriting(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_rewriting(SetLedgerLimit(Value)) := lit(bool(false)).
$is_rewriting(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_rewriting(SetRetention(Object, Retention)) := lit(bool(false)).
$is_rewriting(ClearRetention(Object)) := lit(bool(false)).
$is_rewriting(SetPublication(Object, Publication)) := lit(bool(false)).
$is_rewriting(ClearPublication(Object)) := lit(bool(false)).
$is_rewriting(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_rewriting(ClearLanguageField(Object)) := lit(bool(false)).
$is_rewriting(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_rewriting(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_rewriting(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_rewriting(RemoveRole(Value)) := lit(bool(false)).
$is_rewriting(DefineMailTemplate(Value)) := lit(bool(false)).
$is_rewriting(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_rewriting(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_rewriting(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_rewriting(DefineToken(Value)) := lit(bool(false)).
$is_rewriting(RemoveToken(Value)) := lit(bool(false)).
$is_rewriting(RecordProduct(Value)) := lit(bool(false)).
$is_rewriting(RemoveProduct(Value)) := lit(bool(false)).
$is_rewriting(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_rewriting(ClearSearchable(Object)) := lit(bool(false)).
$is_rewriting(SetAppendOnly(Object)) := lit(bool(false)).
$is_rewriting(RenameField(Object, From, To)) := lit(bool(true)).
$is_rewriting(MoveField(Object, Field, Via, ToField)) := lit(bool(true)).
$is_rewriting(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_rewriting(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_rewriting(RemoveUiElement(Value)) := lit(bool(false)).
$is_rewriting(DefineHoldRule(Value)) := lit(bool(false)).
$is_rewriting(RemoveHoldRule(Value)) := lit(bool(false)).
$is_rewriting(DefineSeparation(Value)) := lit(bool(false)).
$is_rewriting(RemoveSeparation(Value)) := lit(bool(false)).
note $is_rewriting :: doc("rust crates/kernel/src/rewrite.rs:53-58 rewrite::is_rewriting -- Whether the change is applied together with a rewrite of its dependents (Lean `isRewriting`).").

def $moved_def :: arrow(adt(strata.types.FieldDef, []), [], arrow(adt(strata.types.FieldId, []), [], adt(strata.types.FieldDef, []))).
$moved_def(Def, Name) := case(Def, [[_, Label, Ty, Required, Unique, Default, Read, Personal, Normalise, Computed] => con(strata.types.FieldDef, [], 'FieldDef', [Name, Label, Ty, Required, Unique, Default, Read, Personal, Normalise, Computed])]).
note $moved_def :: doc("rust crates/kernel/src/rewrite.rs:192-197 rewrite::moved_def -- The field definition after the change, in its new place: renamed, or moved to the object type the reference points at.").

def $new_cells :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))))).
$new_cells(DefineObject(Id, Label), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineObject").
$new_cells(DefineField(Object, Field), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineField").
$new_cells(DefineRelationship(Object, Field, Label, Target, OnDelete, Required), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineRelationship").
$new_cells(RemoveField(Object, Field), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveField").
$new_cells(DefineConstraint(Object, Constraint), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineConstraint").
$new_cells(RemoveConstraint(Object, Constraint), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveConstraint").
$new_cells(DefineRole(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineRole").
$new_cells(DefineRolePermissions(Role, Permissions), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineRolePermissions").
$new_cells(DefinePolicy(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefinePolicy").
$new_cells(RemovePolicy(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemovePolicy").
$new_cells(DefineWorkflow(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineWorkflow").
$new_cells(RemoveWorkflow(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveWorkflow").
$new_cells(DefineQuery(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineQuery").
$new_cells(RemoveQuery(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveQuery").
$new_cells(DefineView(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineView").
$new_cells(RemoveView(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveView").
$new_cells(DefineTrigger(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineTrigger").
$new_cells(RemoveTrigger(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveTrigger").
$new_cells(DefineAutomation(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineAutomation").
$new_cells(RemoveAutomation(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveAutomation").
$new_cells(DefineOperation(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineOperation").
$new_cells(RemoveOperation(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveOperation").
$new_cells(DefineUnique(Object, Unique), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineUnique").
$new_cells(RemoveUnique(Object, Unique), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveUnique").
$new_cells(DefineSetting(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineSetting").
$new_cells(RemoveSetting(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveSetting").
$new_cells(DefineCapability(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineCapability").
$new_cells(RemoveCapability(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveCapability").
$new_cells(DeclareLedgerUnit(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DeclareLedgerUnit").
$new_cells(DeclareLedgerPool(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DeclareLedgerPool").
$new_cells(SetLedgerLimit(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetLedgerLimit").
$new_cells(RemoveLedgerDefinition(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveLedgerDefinition").
$new_cells(SetRetention(Object, Retention), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetRetention").
$new_cells(ClearRetention(Object), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 ClearRetention").
$new_cells(SetPublication(Object, Publication), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetPublication").
$new_cells(ClearPublication(Object), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 ClearPublication").
$new_cells(SetLanguageField(Object, Field), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetLanguageField").
$new_cells(ClearLanguageField(Object), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 ClearLanguageField").
$new_cells(SetTranslationGroup(Object, Field), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetTranslationGroup").
$new_cells(ClearTranslationGroup(Object), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 ClearTranslationGroup").
$new_cells(RemoveObject(Id, DeleteRecords), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveObject").
$new_cells(RemoveRole(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveRole").
$new_cells(DefineMailTemplate(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineMailTemplate").
$new_cells(RemoveMailTemplate(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveMailTemplate").
$new_cells(DefineNoticeTemplate(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineNoticeTemplate").
$new_cells(RemoveNoticeTemplate(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveNoticeTemplate").
$new_cells(DefineToken(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineToken").
$new_cells(RemoveToken(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveToken").
$new_cells(RecordProduct(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RecordProduct").
$new_cells(RemoveProduct(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveProduct").
$new_cells(SetSearchable(Object, Fields), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetSearchable").
$new_cells(ClearSearchable(Object), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 ClearSearchable").
$new_cells(SetAppendOnly(Object), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 SetAppendOnly").
$new_cells(RenameField(Object, From, To), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:64 RenameField").
$new_cells(MoveField(Object, Field, Via, ToField), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:70 MoveField").
$new_cells(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RetypeField").
$new_cells(DefineUiElement(Id, Element), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineUiElement").
$new_cells(RemoveUiElement(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveUiElement").
$new_cells(DefineHoldRule(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineHoldRule").
$new_cells(RemoveHoldRule(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveHoldRule").
$new_cells(DefineSeparation(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 DefineSeparation").
$new_cells(RemoveSeparation(Value), Schema) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))), "crates/kernel/src/rewrite.rs:73 RemoveSeparation").
note $new_cells :: doc("rust crates/kernel/src/rewrite.rs:62-75 rewrite::new_cells [rules: alias-expanded] -- The cells a rewriting change creates, which no dependent read before (Lean `newCells`). The target object type of a move is looked up in `schema`.").

def $plan_moves :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), adt(strata.types.DomainError, [])])))).
$plan_moves(Lookup, Changes, Base) := hole(adt(strata.types.Result, [map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))), adt(strata.types.DomainError, [])]), "crates/kernel/src/rewrite.rs:818").
note $plan_moves :: doc("rust crates/kernel/src/rewrite.rs:818-897 rewrite::plan_moves [rules: loop-as-recursion] [loops: L824 for carries out: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))); exits exhausted, ?, continue, return | L863 for (nested 1) carries seen: map(adt(strata.types.RecordId, []), tuple(adt(strata.types.RecordId, []), adt(strata.types.Value, []))); exits exhausted, return | L888 for (nested 1) carries out: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))); exits exhausted] -- The values a move brings to the records of the object type it moves a field to, by record: the value each record holds in the field, put on the record its reference points at. Refused where that loses a value (MIG-560 keeps values): a record that holds a value but points at no record, or two records that point at the same record with different values. A move is decided on the records as they stand before the change list, so a field that an earlier change of the same list renames or moves belongs in a change of its own.").

def $reached :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.ObjectTypeId, []))))).
$reached(Schema, Object, Reference) :=
    case(Schema, [[_, Objs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Object), [[] => con(std.Option, [adt(strata.types.ObjectTypeId, [])], 'None', []), [Def] => case(Def, [[_, _, Fields, _, _, _, _, _, _, _, _] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), Reference), [[] => con(std.Option, [adt(strata.types.ObjectTypeId, [])], 'None', []), [Fd] => case(Fd, [[_, _, FTy, _, _, _, _, _, _, _] => case(app(ref(strata.kernel.types.FieldType.ref_target), FTy), [[] => con(std.Option, [adt(strata.types.ObjectTypeId, [])], 'None', []), [T] => case(T, [[To, _, Flag] => ( Flag -> con(std.Option, [adt(strata.types.ObjectTypeId, [])], 'None', []) ; con(std.Option, [adt(strata.types.ObjectTypeId, [])], 'Some', [To]) )])])])])])])]).
note $reached :: doc("rust crates/kernel/src/rewrite.rs:108-118 rewrite::reached -- The object type a single reference field of `object` points at.").

def $rewrite_schema :: arrow(adt(strata.types.SchemaChange, []), [], arrow(adt(strata.types.TenantSchema, []), [], tuple(adt(strata.types.Result, [array(adt(strata.kernel.dependencies.DependentId, [])), str]), adt(strata.types.TenantSchema, [])))).
$rewrite_schema(Change, Schema) := hole(tuple(adt(strata.types.Result, [array(adt(strata.kernel.dependencies.DependentId, [])), str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/rewrite.rs:415").
note $rewrite_schema :: doc("rust crates/kernel/src/rewrite.rs:415-739 rewrite::rewrite_schema [rules: loop-as-recursion, mut-threading] [loops: L432 for carries out: adt(strata.types.TenantSchema, []), changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L435 for (nested 1) carries target: ?, changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L445 for (nested 1) carries target: ?, changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L455 for (nested 1) carries target: ?, changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L470 for (nested 1) carries changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L538 for carries out: adt(strata.types.TenantSchema, []), changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L551 for carries out: adt(strata.types.TenantSchema, []), changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L557 for (nested 1) carries nothing; exits exhausted, ? | L570 for carries out: adt(strata.types.TenantSchema, []), changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L576 for (nested 1) carries nothing; exits exhausted, ? | L581 for (nested 1) carries rewritten: ?; exits exhausted, ? | L610 for carries out: adt(strata.types.TenantSchema, []), changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L614 for (nested 1) carries new: ?; exits exhausted, ? | L621 for (nested 2) carries slot: ?; exits exhausted, ? | L653 for carries slot: ?, changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L672 for carries slot: ?, changed: set(adt(strata.kernel.dependencies.DependentId, [])); exits exhausted, ? | L678 for (nested 1) carries new: ?; exits exhausted, ?] -- Rewrite every dependent of `schema` that reads the cell the change renames or moves, so that it reads the new cell (Lean `rewrite` over `deps`). `schema` is the schema before the change; the caller then applies the change to the object types. Returns the dependents it rewrote, each once, in the order of the dependency graph: a dependent after the dependents it uses (MIG-608). Fails, leaving `schema` as it was, naming the dependent that has a site the change cannot be followed through.").

