module strata.kernel.duties.

type $Separation :: Separation(id: str, left_duty: str, left: str, right_duty: str, right: str).
note $Separation :: doc("rust crates/kernel/src/duties.rs:31 duties::Separation -- One separation of duties of the platform: two capabilities no principal holds together.").

def $MAX_SEPARATIONS :: arrow(unit, [], int).
$MAX_SEPARATIONS(Unit) := hole(int, "crates/kernel/src/duties.rs:55").
note $MAX_SEPARATIONS :: doc("rust crates/kernel/src/duties.rs:55-55 duties::MAX_SEPARATIONS [rules: const-as-unit-arrow, usize-as-int] -- The most separations a tenant declares.").

def $SEPARATIONS :: arrow(unit, [], array(adt(strata.kernel.duties.Separation, []))).
$SEPARATIONS(Unit) := hole(array(adt(strata.kernel.duties.Separation, [])), "crates/kernel/src/duties.rs:46").
note $SEPARATIONS :: doc("rust crates/kernel/src/duties.rs:46-52 duties::SEPARATIONS [rules: const-as-unit-arrow] -- The platform's separations (D-8426): the capability that posts to the ledger is never held with the capability that reads every account of it. This is the default of every tenant.").

def $SEPARATIONS_DEFINE :: arrow(unit, [], str).
$SEPARATIONS_DEFINE(Unit) := hole(str, "crates/kernel/src/duties.rs:28").
note $SEPARATIONS_DEFINE :: doc("rust crates/kernel/src/duties.rs:28-28 duties::SEPARATIONS_DEFINE [rules: const-as-unit-arrow] -- The capability that defines and removes the separations of a tenant (ADM-1642).").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineObject").
$apply(Schema, DefineField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineField").
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineRelationship").
$apply(Schema, RemoveField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveField").
$apply(Schema, DefineConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineConstraint").
$apply(Schema, RemoveConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveConstraint").
$apply(Schema, DefineRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineRole").
$apply(Schema, DefineRolePermissions(Role, Permissions)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineRolePermissions").
$apply(Schema, DefinePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefinePolicy").
$apply(Schema, RemovePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemovePolicy").
$apply(Schema, DefineWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineWorkflow").
$apply(Schema, RemoveWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveWorkflow").
$apply(Schema, DefineQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineQuery").
$apply(Schema, RemoveQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveQuery").
$apply(Schema, DefineView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineView").
$apply(Schema, RemoveView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveView").
$apply(Schema, DefineTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineTrigger").
$apply(Schema, RemoveTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveTrigger").
$apply(Schema, DefineAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineAutomation").
$apply(Schema, RemoveAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveAutomation").
$apply(Schema, DefineOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineOperation").
$apply(Schema, RemoveOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveOperation").
$apply(Schema, DefineUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineUnique").
$apply(Schema, RemoveUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveUnique").
$apply(Schema, DefineSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineSetting").
$apply(Schema, RemoveSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveSetting").
$apply(Schema, DefineCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineCapability").
$apply(Schema, RemoveCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveCapability").
$apply(Schema, DeclareLedgerUnit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DeclareLedgerUnit").
$apply(Schema, DeclareLedgerPool(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DeclareLedgerPool").
$apply(Schema, SetLedgerLimit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetLedgerLimit").
$apply(Schema, RemoveLedgerDefinition(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveLedgerDefinition").
$apply(Schema, SetRetention(Object, Retention)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetRetention").
$apply(Schema, ClearRetention(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 ClearRetention").
$apply(Schema, SetPublication(Object, Publication)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetPublication").
$apply(Schema, ClearPublication(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 ClearPublication").
$apply(Schema, SetLanguageField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetLanguageField").
$apply(Schema, ClearLanguageField(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 ClearLanguageField").
$apply(Schema, SetTranslationGroup(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetTranslationGroup").
$apply(Schema, ClearTranslationGroup(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 ClearTranslationGroup").
$apply(Schema, RemoveObject(Id, DeleteRecords)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveObject").
$apply(Schema, RemoveRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveRole").
$apply(Schema, DefineMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineMailTemplate").
$apply(Schema, RemoveMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveMailTemplate").
$apply(Schema, DefineNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineNoticeTemplate").
$apply(Schema, RemoveNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveNoticeTemplate").
$apply(Schema, DefineToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineToken").
$apply(Schema, RemoveToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveToken").
$apply(Schema, RecordProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RecordProduct").
$apply(Schema, RemoveProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveProduct").
$apply(Schema, SetSearchable(Object, Fields)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetSearchable").
$apply(Schema, ClearSearchable(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 ClearSearchable").
$apply(Schema, SetAppendOnly(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 SetAppendOnly").
$apply(Schema, RenameField(Object, From, To)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RenameField").
$apply(Schema, MoveField(Object, Field, Via, ToField)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 MoveField").
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RetypeField").
$apply(Schema, DefineUiElement(Id, Element)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineUiElement").
$apply(Schema, RemoveUiElement(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveUiElement").
$apply(Schema, DefineHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 DefineHoldRule").
$apply(Schema, RemoveHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:124 RemoveHoldRule").
$apply(Schema, DefineSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:94 DefineSeparation").
$apply(Schema, RemoveSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/duties.rs:107 RemoveSeparation").
note $apply :: doc("rust crates/kernel/src/duties.rs:92-126 duties::apply [rules: mut-threading] -- Define (or replace) or remove a declared separation on a working copy of the schema, and describe it. A platform separation is not declared again and is never removed.").

def $conflicts :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], set(tuple(adt(strata.types.PrincipalId, []), str, str, str)))).
$conflicts(Members, Schema) := hole(set(tuple(adt(strata.types.PrincipalId, []), str, str, str)), "crates/kernel/src/duties.rs:190").
note $conflicts :: doc("rust crates/kernel/src/duties.rs:190-224 duties::conflicts [rules: alias-expanded] -- Every pair of duties a principal holds together.").

def $effective :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.SeparationDef, []))).
$effective(Schema) := hole(array(adt(strata.types.SeparationDef, [])), "crates/kernel/src/duties.rs:59").
note $effective :: doc("rust crates/kernel/src/duties.rs:59-80 duties::effective -- The separations in force in a schema: the platform's, then those the schema declares in id order.").

def $is_separation_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_separation_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_separation_change(DefineField(Object, Field)) := lit(bool(false)).
$is_separation_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_separation_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_separation_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_separation_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_separation_change(DefineRole(Value)) := lit(bool(false)).
$is_separation_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_separation_change(DefinePolicy(Value)) := lit(bool(false)).
$is_separation_change(RemovePolicy(Value)) := lit(bool(false)).
$is_separation_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_separation_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_separation_change(DefineQuery(Value)) := lit(bool(false)).
$is_separation_change(RemoveQuery(Value)) := lit(bool(false)).
$is_separation_change(DefineView(Value)) := lit(bool(false)).
$is_separation_change(RemoveView(Value)) := lit(bool(false)).
$is_separation_change(DefineTrigger(Value)) := lit(bool(false)).
$is_separation_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_separation_change(DefineAutomation(Value)) := lit(bool(false)).
$is_separation_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_separation_change(DefineOperation(Value)) := lit(bool(false)).
$is_separation_change(RemoveOperation(Value)) := lit(bool(false)).
$is_separation_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_separation_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_separation_change(DefineSetting(Value)) := lit(bool(false)).
$is_separation_change(RemoveSetting(Value)) := lit(bool(false)).
$is_separation_change(DefineCapability(Value)) := lit(bool(false)).
$is_separation_change(RemoveCapability(Value)) := lit(bool(false)).
$is_separation_change(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_separation_change(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_separation_change(SetLedgerLimit(Value)) := lit(bool(false)).
$is_separation_change(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_separation_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_separation_change(ClearRetention(Object)) := lit(bool(false)).
$is_separation_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_separation_change(ClearPublication(Object)) := lit(bool(false)).
$is_separation_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_separation_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_separation_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_separation_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_separation_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_separation_change(RemoveRole(Value)) := lit(bool(false)).
$is_separation_change(DefineMailTemplate(Value)) := lit(bool(false)).
$is_separation_change(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_separation_change(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_separation_change(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_separation_change(DefineToken(Value)) := lit(bool(false)).
$is_separation_change(RemoveToken(Value)) := lit(bool(false)).
$is_separation_change(RecordProduct(Value)) := lit(bool(false)).
$is_separation_change(RemoveProduct(Value)) := lit(bool(false)).
$is_separation_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_separation_change(ClearSearchable(Object)) := lit(bool(false)).
$is_separation_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_separation_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_separation_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_separation_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_separation_change(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_separation_change(RemoveUiElement(Value)) := lit(bool(false)).
$is_separation_change(DefineHoldRule(Value)) := lit(bool(false)).
$is_separation_change(RemoveHoldRule(Value)) := lit(bool(false)).
$is_separation_change(DefineSeparation(Value)) := lit(bool(true)).
$is_separation_change(RemoveSeparation(Value)) := lit(bool(true)).
note $is_separation_change :: doc("rust crates/kernel/src/duties.rs:83-88 duties::is_separation_change -- Whether a schema change defines or removes a separation of duties.").

def $made_by :: arrow(tuple(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), adt(strata.types.TenantSchema, [])), [], arrow(tuple(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), adt(strata.types.TenantSchema, [])), [], option(str))).
$made_by(Before, After) := hole(option(str), "crates/kernel/src/duties.rs:228").
note $made_by :: doc("rust crates/kernel/src/duties.rs:228-243 duties::made_by -- The first pair of duties the state after a change holds that the state before it did not, as a sentence, or `None`.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/duties.rs:131").
note $problems :: doc("rust crates/kernel/src/duties.rs:131-170 duties::problems [rules: mut-threading] -- The problems of the separations a schema declares: the key is the id and not one of the platform's, the two capabilities differ and are named, each duty is said, and a capability of the product form is declared in the tenant.").

def $roles_held :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], set(adt(strata.types.RoleId, []))))).
$roles_held(Members, Schema, Principal) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/duties.rs:175").
note $roles_held :: doc("rust crates/kernel/src/duties.rs:175-183 duties::roles_held -- The roles a principal holds for this rule: those it is assigned directly or through a team, and those it holds narrowed by a scope (a narrower scope still lets the person do the duty on the records it reaches).").

