module strata.kernel.object_meta.

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineObject").
$apply(Schema, DefineField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineField").
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineRelationship").
$apply(Schema, RemoveField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveField").
$apply(Schema, DefineConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineConstraint").
$apply(Schema, RemoveConstraint(Object, Constraint)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveConstraint").
$apply(Schema, DefineRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineRole").
$apply(Schema, DefineRolePermissions(Role, Permissions)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineRolePermissions").
$apply(Schema, DefinePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefinePolicy").
$apply(Schema, RemovePolicy(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemovePolicy").
$apply(Schema, DefineWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineWorkflow").
$apply(Schema, RemoveWorkflow(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveWorkflow").
$apply(Schema, DefineQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineQuery").
$apply(Schema, RemoveQuery(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveQuery").
$apply(Schema, DefineView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineView").
$apply(Schema, RemoveView(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveView").
$apply(Schema, DefineTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineTrigger").
$apply(Schema, RemoveTrigger(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveTrigger").
$apply(Schema, DefineAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineAutomation").
$apply(Schema, RemoveAutomation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveAutomation").
$apply(Schema, DefineOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineOperation").
$apply(Schema, RemoveOperation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveOperation").
$apply(Schema, DefineUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineUnique").
$apply(Schema, RemoveUnique(Object, Unique)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveUnique").
$apply(Schema, DefineSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineSetting").
$apply(Schema, RemoveSetting(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveSetting").
$apply(Schema, DefineCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineCapability").
$apply(Schema, RemoveCapability(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveCapability").
$apply(Schema, DeclareLedgerUnit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DeclareLedgerUnit").
$apply(Schema, DeclareLedgerPool(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DeclareLedgerPool").
$apply(Schema, SetLedgerLimit(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 SetLedgerLimit").
$apply(Schema, RemoveLedgerDefinition(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveLedgerDefinition").
$apply(Schema, SetRetention(Object, Retention)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:66 SetRetention").
$apply(Schema, ClearRetention(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:70 ClearRetention").
$apply(Schema, SetPublication(Object, Publication)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:80 SetPublication").
$apply(Schema, ClearPublication(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:84 ClearPublication").
$apply(Schema, SetLanguageField(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:91 SetLanguageField").
$apply(Schema, ClearLanguageField(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:95 ClearLanguageField").
$apply(Schema, SetTranslationGroup(Object, Field)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:102 SetTranslationGroup").
$apply(Schema, ClearTranslationGroup(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:106 ClearTranslationGroup").
$apply(Schema, RemoveObject(Id, DeleteRecords)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:117 RemoveObject").
$apply(Schema, RemoveRole(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:124 RemoveRole").
$apply(Schema, DefineMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineMailTemplate").
$apply(Schema, RemoveMailTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveMailTemplate").
$apply(Schema, DefineNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineNoticeTemplate").
$apply(Schema, RemoveNoticeTemplate(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveNoticeTemplate").
$apply(Schema, DefineToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineToken").
$apply(Schema, RemoveToken(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveToken").
$apply(Schema, RecordProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RecordProduct").
$apply(Schema, RemoveProduct(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveProduct").
$apply(Schema, SetSearchable(Object, Fields)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 SetSearchable").
$apply(Schema, ClearSearchable(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 ClearSearchable").
$apply(Schema, SetAppendOnly(Object)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:113 SetAppendOnly").
$apply(Schema, RenameField(Object, From, To)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RenameField").
$apply(Schema, MoveField(Object, Field, Via, ToField)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 MoveField").
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RetypeField").
$apply(Schema, DefineUiElement(Id, Element)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineUiElement").
$apply(Schema, RemoveUiElement(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveUiElement").
$apply(Schema, DefineHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineHoldRule").
$apply(Schema, RemoveHoldRule(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveHoldRule").
$apply(Schema, DefineSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 DefineSeparation").
$apply(Schema, RemoveSeparation(Value)) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/object_meta.rs:136 RemoveSeparation").
note $apply :: doc("rust crates/kernel/src/object_meta.rs:61-140 object_meta::apply [rules: mut-threading] -- Apply one change of this module to a working copy and describe it. Setting a declaration replaces the one there; clearing one that is not declared, and changing an object type that does not exist, is refused.").

def $deleted_records :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]))).
$deleted_records(Lookup, Changes) := hole(adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]), "crates/kernel/src/object_meta.rs:341").
note $deleted_records :: doc("rust crates/kernel/src/object_meta.rs:341-360 object_meta::deleted_records -- The records a list of changes deletes with the object types it removes. A type that has records and is removed without `delete_records` is refused with the count, which is the inner error; the outer error is the snapshot not covering the type.").

def $held_roles :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], option(str))).
$held_roles(Tenant, Changes) := hole(option(str), "crates/kernel/src/object_meta.rs:323").
note $held_roles :: doc("rust crates/kernel/src/object_meta.rs:323-336 object_meta::held_roles -- The reason a list of changes removes a role that principals still hold, or `None`. A role is not taken from the people who hold it: the assignments are revoked first (the schema cannot see them, so this is decided with the members of the tenant).").

def $is_object_meta :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_object_meta(DefineObject(Id, Label)) := lit(bool(false)).
$is_object_meta(DefineField(Object, Field)) := lit(bool(false)).
$is_object_meta(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_object_meta(RemoveField(Object, Field)) := lit(bool(false)).
$is_object_meta(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_object_meta(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_object_meta(DefineRole(Value)) := lit(bool(false)).
$is_object_meta(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_object_meta(DefinePolicy(Value)) := lit(bool(false)).
$is_object_meta(RemovePolicy(Value)) := lit(bool(false)).
$is_object_meta(DefineWorkflow(Value)) := lit(bool(false)).
$is_object_meta(RemoveWorkflow(Value)) := lit(bool(false)).
$is_object_meta(DefineQuery(Value)) := lit(bool(false)).
$is_object_meta(RemoveQuery(Value)) := lit(bool(false)).
$is_object_meta(DefineView(Value)) := lit(bool(false)).
$is_object_meta(RemoveView(Value)) := lit(bool(false)).
$is_object_meta(DefineTrigger(Value)) := lit(bool(false)).
$is_object_meta(RemoveTrigger(Value)) := lit(bool(false)).
$is_object_meta(DefineAutomation(Value)) := lit(bool(false)).
$is_object_meta(RemoveAutomation(Value)) := lit(bool(false)).
$is_object_meta(DefineOperation(Value)) := lit(bool(false)).
$is_object_meta(RemoveOperation(Value)) := lit(bool(false)).
$is_object_meta(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_object_meta(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_object_meta(DefineSetting(Value)) := lit(bool(false)).
$is_object_meta(RemoveSetting(Value)) := lit(bool(false)).
$is_object_meta(DefineCapability(Value)) := lit(bool(false)).
$is_object_meta(RemoveCapability(Value)) := lit(bool(false)).
$is_object_meta(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_object_meta(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_object_meta(SetLedgerLimit(Value)) := lit(bool(false)).
$is_object_meta(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_object_meta(SetRetention(Object, Retention)) := lit(bool(true)).
$is_object_meta(ClearRetention(Object)) := lit(bool(true)).
$is_object_meta(SetPublication(Object, Publication)) := lit(bool(true)).
$is_object_meta(ClearPublication(Object)) := lit(bool(true)).
$is_object_meta(SetLanguageField(Object, Field)) := lit(bool(true)).
$is_object_meta(ClearLanguageField(Object)) := lit(bool(true)).
$is_object_meta(SetTranslationGroup(Object, Field)) := lit(bool(true)).
$is_object_meta(ClearTranslationGroup(Object)) := lit(bool(true)).
$is_object_meta(RemoveObject(Id, DeleteRecords)) := lit(bool(true)).
$is_object_meta(RemoveRole(Value)) := lit(bool(true)).
$is_object_meta(DefineMailTemplate(Value)) := lit(bool(false)).
$is_object_meta(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_object_meta(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_object_meta(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_object_meta(DefineToken(Value)) := lit(bool(false)).
$is_object_meta(RemoveToken(Value)) := lit(bool(false)).
$is_object_meta(RecordProduct(Value)) := lit(bool(false)).
$is_object_meta(RemoveProduct(Value)) := lit(bool(false)).
$is_object_meta(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_object_meta(ClearSearchable(Object)) := lit(bool(false)).
$is_object_meta(SetAppendOnly(Object)) := lit(bool(true)).
$is_object_meta(RenameField(Object, From, To)) := lit(bool(false)).
$is_object_meta(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_object_meta(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_object_meta(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_object_meta(RemoveUiElement(Value)) := lit(bool(false)).
$is_object_meta(DefineHoldRule(Value)) := lit(bool(false)).
$is_object_meta(RemoveHoldRule(Value)) := lit(bool(false)).
$is_object_meta(DefineSeparation(Value)) := lit(bool(false)).
$is_object_meta(RemoveSeparation(Value)) := lit(bool(false)).
note $is_object_meta :: doc("rust crates/kernel/src/object_meta.rs:41-56 object_meta::is_object_meta -- Whether `change` is one this module applies.").

def $object :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str]))).
$object(Schema, Id) := hole(adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str]), "crates/kernel/src/object_meta.rs:30").
note $object :: doc("rust crates/kernel/src/object_meta.rs:30-38 object_meta::object [rules: mut-ref-as-value, mut-return-as-lens] -- The object type `id` of a schema, to change it.").

def $object.put :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], adt(strata.types.TenantSchema, [])))).
$object.put(Schema, Id, Part) := hole(adt(strata.types.TenantSchema, []), "crates/kernel/src/object_meta.rs:30").
note $object.put :: doc("rust crates/kernel/src/object_meta.rs:30-38 object_meta::object (write-back) [rules: mut-return-as-lens] -- Writes the part `object` reads back into parameter 1 (the whole); a caller's assignment through the returned `&mut` is this call.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/object_meta.rs:155").
note $problems :: doc("rust crates/kernel/src/object_meta.rs:155-217 object_meta::problems [rules: mut-threading] -- The problems of the declarations of the object types of a schema, pushed to `problems`. - Retention: at least one day; counted from a field, that field exists and is a timestamp. (That a type with a personal field declares retention is checked with the fields, D-6584.) - A personal field whose subject is another field names a field of the type, and that field holds text or a list of text (a principal id), not a reference. - Publication (D-6592): the state field is a field of the type and the type has a workflow on it, and every state the declaration names (draft, published, withdrawn, and, for a type marked for review, in-review and approved) is a state of that workflow; in-review and approved are given together; the time field is a timestamp field; the review workflow is a workflow or an automation of the schema; the review-run field is a field of the type. - Language (D-6593): the language field is a field of the type with the language type; a translation group is a field of the type and needs a language field.").

def $publication_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.PublicationDef, []), [], arrow(array(str), [], array(str))))).
$publication_problems(Schema, Object, Publication, Problems) := hole(array(str), "crates/kernel/src/object_meta.rs:228").
note $publication_problems :: doc("rust crates/kernel/src/object_meta.rs:228-298 object_meta::publication_problems [rules: mut-threading]").

def $removal_needs :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, [])))).
$removal_needs(Changes, Out) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/object_meta.rs:314").
note $removal_needs :: doc("rust crates/kernel/src/object_meta.rs:314-318 object_meta::removal_needs [rules: mut-threading] -- The state the decision of `changes` needs beyond the records of the types they touch: every record of each object type they remove.").

def $removals :: arrow(array(adt(strata.types.SchemaChange, [])), [], array(tuple(adt(strata.types.ObjectTypeId, []), bool))).
$removals(Changes) := hole(array(tuple(adt(strata.types.ObjectTypeId, []), bool)), "crates/kernel/src/object_meta.rs:302").
note $removals :: doc("rust crates/kernel/src/object_meta.rs:302-310 object_meta::removals -- The object types a list of changes removes, each with whether the change says its records are deleted, in the order of the changes.").

def $subject_holds_text :: arrow(adt(strata.types.FieldType, []), [], bool).
$subject_holds_text(Str()) := lit(bool(true)).
$subject_holds_text(Int()) := lit(bool(false)).
$subject_holds_text(Bool()) := lit(bool(false)).
$subject_holds_text(Time()) := lit(bool(false)).
$subject_holds_text(Ref(Target, OnDelete)) := lit(bool(false)).
$subject_holds_text(List(Value)) := case(Value, [[] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(false)), [] => lit(bool(false)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_, _, _] => lit(bool(false)), [] => lit(bool(false))]).
$subject_holds_text(File(MediaTypes, MaxBytes, Renditions)) := lit(bool(false)).
$subject_holds_text(Language()) := lit(bool(false)).
note $subject_holds_text :: doc("rust crates/kernel/src/object_meta.rs:220-226 object_meta::subject_holds_text -- A field that can hold the id of a principal: text, or a list of text.").

