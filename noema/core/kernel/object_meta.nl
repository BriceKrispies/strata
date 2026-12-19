module strata.kernel.object_meta.

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineObject', [Id, Label])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineField(Object, Field)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineField', [Object, Field])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineRelationship', [Object, Field, Label, Target, OnDelete, Required])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveField(Object, Field)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveField', [Object, Field])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineConstraint(Object, Constraint)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineConstraint', [Object, Constraint])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveConstraint(Object, Constraint)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveConstraint', [Object, Constraint])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineRole(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineRole', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineRolePermissions(Role, Permissions)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineRolePermissions', [Role, Permissions])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefinePolicy(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefinePolicy', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemovePolicy(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemovePolicy', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineWorkflow(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineWorkflow', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveWorkflow(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveWorkflow', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineQuery(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineQuery', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveQuery(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveQuery', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineView(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineView', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveView(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveView', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineTrigger(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineTrigger', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveTrigger(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveTrigger', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineAutomation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineAutomation', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveAutomation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveAutomation', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineOperation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineOperation', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveOperation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveOperation', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineUnique(Object, Unique)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineUnique', [Object, Unique])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveUnique(Object, Unique)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveUnique', [Object, Unique])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineSetting(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineSetting', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveSetting(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveSetting', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineCapability(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineCapability', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveCapability(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveCapability', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DeclareLedgerUnit(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DeclareLedgerUnit', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DeclareLedgerPool(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DeclareLedgerPool', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, SetLedgerLimit(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'SetLedgerLimit', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveLedgerDefinition(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveLedgerDefinition', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, SetRetention(Object, Retention)) := case(app(app(ref($object), Schema), Object), [[D35] => case(D35, [[O36, O37, O38, O39, O40, O41, O42, O43, O44, O45, O46] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("set retention of ")), case(Object, [[S34] => S34])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O36, O37, O38, O39, con(std.Option, [adt(strata.types.RetentionRule, [])], 'Some', [Retention]), O41, O42, O43, O44, O45, O46]))])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, ClearRetention(Object)) := case(app(app(ref($object), Schema), Object), [[D47] => case(D47, [[O48, O49, O50, O51, O52, O53, O54, O55, O56, O57, O58] => case(O52, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [case(Object, [[S34] => S34]), lit(str(" declares no retention"))])]), Schema]), [_] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("clear retention of ")), case(Object, [[S34] => S34])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O48, O49, O50, O51, con(std.Option, [adt(strata.types.RetentionRule, [])], 'None', []), O53, O54, O55, O56, O57, O58]))])])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, SetPublication(Object, Publication)) := case(app(app(ref($object), Schema), Object), [[D59] => case(D59, [[O60, O61, O62, O63, O64, O65, O66, O67, O68, O69, O70] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("set publication of ")), case(Object, [[S34] => S34])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O60, O61, O62, O63, O64, con(std.Option, [adt(strata.types.PublicationDef, [])], 'Some', [Publication]), O66, O67, O68, O69, O70]))])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, ClearPublication(Object)) := case(app(app(ref($object), Schema), Object), [[D71] => case(D71, [[O72, O73, O74, O75, O76, O77, O78, O79, O80, O81, O82] => case(O77, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [case(Object, [[S34] => S34]), lit(str(" declares no publication"))])]), Schema]), [_] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("clear publication of ")), case(Object, [[S34] => S34])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O72, O73, O74, O75, O76, con(std.Option, [adt(strata.types.PublicationDef, [])], 'None', []), O78, O79, O80, O81, O82]))])])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, SetLanguageField(Object, Field)) := case(app(app(ref($object), Schema), Object), [[D84] => case(D84, [[O85, O86, O87, O88, O89, O90, O91, O92, O93, O94, O95] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("set language field of ")), case(Object, [[S34] => S34])]), lit(str(" to "))]), case(Field, [[S83] => S83])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O85, O86, O87, O88, O89, O90, con(std.Option, [adt(strata.types.FieldId, [])], 'Some', [Field]), O92, O93, O94, O95]))])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, ClearLanguageField(Object)) := case(app(app(ref($object), Schema), Object), [[D96] => case(D96, [[O97, O98, O99, O100, O101, O102, O103, O104, O105, O106, O107] => case(O103, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [case(Object, [[S34] => S34]), lit(str(" declares no language field"))])]), Schema]), [_] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("clear language field of ")), case(Object, [[S34] => S34])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O97, O98, O99, O100, O101, O102, con(std.Option, [adt(strata.types.FieldId, [])], 'None', []), O104, O105, O106, O107]))])])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, SetTranslationGroup(Object, Field)) := case(app(app(ref($object), Schema), Object), [[D109] => case(D109, [[O110, O111, O112, O113, O114, O115, O116, O117, O118, O119, O120] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("set translation group of ")), case(Object, [[S34] => S34])]), lit(str(" to "))]), case(Field, [[S108] => S108])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O110, O111, O112, O113, O114, O115, O116, con(std.Option, [adt(strata.types.FieldId, [])], 'Some', [Field]), O118, O119, O120]))])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, ClearTranslationGroup(Object)) := case(app(app(ref($object), Schema), Object), [[D121] => case(D121, [[O122, O123, O124, O125, O126, O127, O128, O129, O130, O131, O132] => case(O129, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [case(Object, [[S34] => S34]), lit(str(" declares no translation group"))])]), Schema]), [_] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("clear translation group of ")), case(Object, [[S34] => S34])])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O122, O123, O124, O125, O126, O127, O128, con(std.Option, [adt(strata.types.FieldId, [])], 'None', []), O130, O131, O132]))])])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, RemoveObject(Id, DeleteRecords)) := case(Schema, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] =>
    ( app(app(app(ref(std.map.has, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Id)
      -> con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("remove object ")), case(Id, [[S145] => S145])])]), con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, app(app(app(ref(std.map.remove, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Id), Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps])])
      ; con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no object type ")), case(Id, [[S146] => S146])])]), Schema]) )]).
$apply(Schema, RemoveRole(Value)) := case(Schema, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] =>
    (Built is prim(boolOr, [app(app(eq(adt(strata.types.RoleId, [])), Value), app(ref(strata.kernel.types.public_role), lit(unit))),
        app(app(eq(adt(strata.types.RoleId, [])), Value), app(ref(strata.kernel.types.owner_role), lit(unit)))]),
     ( Built -> con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [case(Value, [[S147] => S147]), lit(str(" is built in"))])]), Schema])
       ; ( app(app(app(ref(std.map.has, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])]), cmp(adt(strata.types.RoleId, []))), Roles), Value)
           -> (NewRoles is app(app(app(ref(std.map.remove, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])]), cmp(adt(strata.types.RoleId, []))), Roles), Value),
               S1 is con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, NewRoles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps]),
               S2 is app(app(app(ref(strata.kernel.schema.TenantSchema.set_role_permissions), S1), Value), prim(arrEmpty(adt(strata.types.Permission, [])), [])),
               con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("remove role ")), case(Value, [[S148] => S148])])]), S2]))
           ; con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no role ")), case(Value, [[S149] => S149])])]), Schema]) ) ) ) ]).
$apply(Schema, DefineMailTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineMailTemplate', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveMailTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveMailTemplate', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineNoticeTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineNoticeTemplate', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveNoticeTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveNoticeTemplate', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineToken(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineToken', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveToken(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveToken', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RecordProduct(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RecordProduct', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveProduct(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveProduct', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, SetSearchable(Object, Fields)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'SetSearchable', [Object, Fields])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, ClearSearchable(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'ClearSearchable', [Object])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, SetAppendOnly(Object)) := case(app(app(ref($object), Schema), Object), [[D133] => case(D133, [[O134, O135, O136, O137, O138, O139, O140, O141, O142, O143, O144] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [prim(strAppend, [lit(str("declare ")), case(Object, [[S34] => S34])]), lit(str(" append-only"))])]), app(app(app(ref($object.put), Schema), Object), con(strata.types.ObjectTypeDef, [], 'ObjectTypeDef', [O134, O135, O136, O137, O138, O139, O140, O141, O142, O143, con(std.Option, [bool], 'Some', [lit(bool(true))])]))])]), [E] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [E]), Schema])]).
$apply(Schema, RenameField(Object, From, To)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RenameField', [Object, From, To])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, MoveField(Object, Field, Via, ToField)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'MoveField', [Object, Field, Via, ToField])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RetypeField', [Object, Field, Ty, Encode, Decode, DeprecationEnds])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineUiElement(Id, Element)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineUiElement', [Id, Element])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveUiElement(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveUiElement', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineHoldRule(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineHoldRule', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveHoldRule(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveHoldRule', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, DefineSeparation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'DefineSeparation', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
$apply(Schema, RemoveSeparation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [app(ref(strata.kernel.debug.types.SchemaChange), con(strata.types.SchemaChange, [], 'RemoveSeparation', [Value])), lit(str(" is not a change of an object type or a role"))])]), Schema]).
note $apply :: doc("rust crates/kernel/src/object_meta.rs:61-140 object_meta::apply [rules: mut-threading] -- Apply one change of this module to a working copy and describe it. Setting a declaration replaces the one there; clearing one that is not declared, and changing an object type that does not exist, is refused.").

def $deleted_records :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]))).
$deleted_records(Lookup, Changes) := prim(arrFold(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]), adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])])), [app(ref(strata.kernel.object_meta.removals), Changes), con(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Result, [array(adt(strata.types.Record, [])), str], 'Ok', [prim(arrEmpty(adt(strata.types.Record, [])), [])])]), fn(F_, A_, adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]), [], arrow(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]), [], adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])])), fn(G_, E_, adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]), [], adt(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])]), case(A_, [[Inn_] => case(Inn_, [[Accs_] => case(E_, [[OBJ_, DEL_] => (All_ is app(app(ref(strata.kernel.rules.Lookup.all_of), Lookup), OBJ_), case(All_, [[Recs_] => ( prim(intEq, [prim(arrLen(adt(strata.types.Record, [])), [Recs_]), lit(int(0))]) -> con(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Result, [array(adt(strata.types.Record, [])), str], 'Ok', [Accs_])]) ; ( prim(boolNot, [DEL_]) -> con(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Result, [array(adt(strata.types.Record, [])), str], 'Err', [prim(strAppend, [prim(strAppend, [prim(strAppend, [case(OBJ_, [[N26_] => N26_]), lit(str(" has "))]), prim(strOfInt, [prim(arrLen(adt(strata.types.Record, [])), [Recs_])])]), lit(str(" record(s); removing it deletes them, which the change does not say"))])])]) ; con(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Result, [array(adt(strata.types.Record, [])), str], 'Ok', [app(app(ref(std.array.concat, [adt(strata.types.Record, [])]), Accs_), Recs_)])]) ) ), [Er_] => con(strata.types.Result, [adt(strata.types.Result, [array(adt(strata.types.Record, [])), str]), adt(strata.types.DomainError, [])], 'Err', [Er_])]))]), [Mm_] => A_]), [Eo_] => A_]))) ]).
note $deleted_records :: doc("rust crates/kernel/src/object_meta.rs:341-360 object_meta::deleted_records [rules: loop-as-recursion] [loops: L346 for carries deleted: ?; exits exhausted, ?, continue, return] -- The records a list of changes deletes with the object types it removes. A type that has records and is removed without `delete_records` is refused with the count, which is the inner error; the outer error is the snapshot not covering the type.").

def $held_roles :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], option(str))).
$held_roles(Tenant, Changes) := case(Tenant, [[_, _, _, _, _, _, Members, _, _, _, _] =>
    prim(arrFold(adt(strata.types.SchemaChange, []), option(str)), [Changes, con(std.Option, [str], 'None', []),
      fn(_, Acc, option(str), [], arrow(adt(strata.types.SchemaChange, []), [], option(str)),
        fn(_, Ch, adt(strata.types.SchemaChange, []), [], option(str), case(Acc, [[] => case(Ch, [
          [_, _] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_, _, _, _, _, _] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [Value] => (HN is prim(arrFold(set(adt(strata.types.RoleId, [])), int), [app(ref(std.map.values, [adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))]), Members), lit(int(0)),
          fn(_, HA, int, [], arrow(set(adt(strata.types.RoleId, [])), [], int),
            fn(_, HRs, set(adt(strata.types.RoleId, [])), [], int,
              ( app(app(app(ref(std.set.has, [adt(strata.types.RoleId, [])]), cmp(adt(strata.types.RoleId, []))), HRs), Value) -> prim(intAdd, [HA, lit(int(1))]) ; HA )))]),
          ( prim(intLt, [lit(int(0)), HN]) -> con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("role ")), case(Value, [[S2] => S2])]), lit(str(" is held by "))]), prim(strOfInt, [HN])]), lit(str(" principal(s); revoke it first"))])]) ; con(std.Option, [str], 'None', []) )),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_, _, _] => con(std.Option, [str], 'None', []),
          [_, _, _, _] => con(std.Option, [str], 'None', []),
          [_, _, _, _, _, _] => con(std.Option, [str], 'None', []),
          [_, _] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', []),
          [_] => con(std.Option, [str], 'None', [])]), [S] => con(std.Option, [str], 'Some', [S])])))])]).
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
$object(Schema, Id) := case(Schema, [[_, Objs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Id), [[] => con(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str], 'Err', [prim(strAppend, [lit(str("no object type ")), case(Id, [[S1] => S1])])]),
    [D] => con(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), str], 'Ok', [D])])]).
note $object :: doc("rust crates/kernel/src/object_meta.rs:30-38 object_meta::object [rules: mut-ref-as-value, mut-return-as-lens] -- The object type `id` of a schema, to change it.").

def $object.put :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], adt(strata.types.TenantSchema, [])))).
$object.put(Schema, Id, Part) := case(Schema, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps] => con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, app(app(app(app(ref(std.map.insert, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Id), Part), Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, HoldR, Holds, Seps])]).
note $object.put :: doc("rust crates/kernel/src/object_meta.rs:30-38 object_meta::object (write-back) [rules: mut-return-as-lens] -- Writes the part `object` reads back into parameter 1 (the whole); a caller's assignment through the returned `&mut` is this call.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := case(Schema, [[_, Objs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] =>
  prim(arrFold(adt(strata.types.ObjectTypeDef, []), array(str)), [app(ref(std.map.values, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), Objs), Problems,
    fn(_, Acc0, array(str), [], arrow(adt(strata.types.ObjectTypeDef, []), [], array(str)),
      fn(_, Obj, adt(strata.types.ObjectTypeDef, []), [], array(str),
        case(Obj, [[Oid, _, Fields, _, Ret, Pub, LF, TG, _, _, _] =>
    (Pfx is prim(strAppend, [case(Oid, [[S33] => S33]), lit(str(": "))]),
     A1 is case(Ret, [[] => Acc0, [Rt] => case(Rt, [[Days3, From4] =>
      (B8 is ( prim(iCmp(eq, u32), [Days3, lit(u32(0))]) -> prim(arrPush(str), [Acc0, prim(strAppend, [Pfx, lit(str("retention is at least one day"))])]) ; Acc0 ),
       case(From4, [[] => B8, [] => B8, [RF5] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), RF5), [[] => prim(arrPush(str), [B8, prim(strAppend, [prim(strAppend, [Pfx, lit(str("retention counts from unknown field "))]), case(RF5, [[S9] => S9])])]),
            [RDef6] => case(RDef6, [[_, _, RTy7, _, _, _, _, _, _, _] =>
              ( prim(boolNot, [app(app(eq(adt(strata.types.FieldType, [])), RTy7), con(strata.types.FieldType, [], 'Time', []))]) -> prim(arrPush(str), [B8, prim(strAppend, [prim(strAppend, [prim(strAppend, [Pfx, lit(str("retention counts from "))]), case(RF5, [[S10] => S10])]), lit(str(", which is not a timestamp"))])]) ; B8 )])])]))])]),
     A2 is prim(arrFold(adt(strata.types.FieldDef, []), array(str)), [app(ref(std.map.values, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), Fields), A1,
      fn(_, AccF11, array(str), [], arrow(adt(strata.types.FieldDef, []), [], array(str)),
        fn(_, Fd12, adt(strata.types.FieldDef, []), [], array(str),
          case(Fd12, [[FdId13, _, _, _, _, _, _, FdPers14, _, _] =>
            case(FdPers14, [[] => AccF11,
              [PD15] => case(PD15, [[_, Subj16, _] =>
                case(Subj16, [[] => AccF11, [SF17] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), SF17), [[] => prim(arrPush(str), [AccF11, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [case(Oid, [[S20] => S20]), lit(str("."))]), case(FdId13, [[S21] => S21])]), lit(str(": the subject of its personal data is unknown field "))]), case(SF17, [[S22] => S22])])]),
                    [SDef18] => case(SDef18, [[_, _, SDTy19, _, _, _, _, _, _, _] =>
                      ( prim(boolNot, [app(ref($subject_holds_text), SDTy19)]) -> prim(arrPush(str), [AccF11, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [case(Oid, [[S20] => S20]), lit(str("."))]), case(FdId13, [[S23] => S23])]), lit(str(": the subject of its personal data is field "))]), case(SF17, [[S24] => S24])]), lit(str(", which is a "))]), app(ref(strata.kernel.types.FieldType.name), SDTy19)]), lit(str("; a subject field holds a principal id held as text (or a list of text)"))])]) ; AccF11 )])])])])])])))]),
     A3 is case(Pub, [[] => A2, [P] => app(app(app(app(ref($publication_problems), Schema), Obj), P), A2)]),
     A4 is case(LF, [[] => A3, [Lg25] => case(app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), Lg25), [[] => prim(arrPush(str), [A3, prim(strAppend, [prim(strAppend, [prim(strAppend, [Pfx, lit(str("language field "))]), case(Lg25, [[S28] => S28])]), lit(str(" is not a field"))])]),
          [LDef26] => case(LDef26, [[_, _, LTy27, _, _, _, _, _, _, _] =>
            ( prim(boolNot, [app(app(eq(adt(strata.types.FieldType, [])), LTy27), con(strata.types.FieldType, [], 'Language', []))]) -> prim(arrPush(str), [A3, prim(strAppend, [prim(strAppend, [prim(strAppend, [Pfx, lit(str("language field "))]), case(Lg25, [[S29] => S29])]), lit(str(" does not have the language type"))])]) ; A3 )])])]),
     case(TG, [[] => A4, [G30] => (T131 is ( prim(boolNot, [app(app(app(ref(std.map.has, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), G30)]) -> prim(arrPush(str), [A4, prim(strAppend, [prim(strAppend, [prim(strAppend, [Pfx, lit(str("translation group "))]), case(G30, [[S32] => S32])]), lit(str(" is not a field"))])]) ; A4 ),
          case(LF, [[] => prim(arrPush(str), [T131, prim(strAppend, [Pfx, lit(str("a translation group needs a language field"))])]), [_] => T131]))]))])))])]).
note $problems :: doc("rust crates/kernel/src/object_meta.rs:155-217 object_meta::problems [rules: loop-as-recursion, mut-threading] [loops: L156 for carries problems: array(str); exits exhausted | L174 for (nested 1) carries problems: array(str); exits exhausted] -- The problems of the declarations of the object types of a schema, pushed to `problems`. - Retention: at least one day; counted from a field, that field exists and is a timestamp. (That a type with a personal field declares retention is checked with the fields, D-6584.) - A personal field whose subject is another field names a field of the type, and that field holds text or a list of text (a principal id), not a reference. - Publication (D-6592): the state field is a field of the type and the type has a workflow on it, and every state the declaration names (draft, published, withdrawn, and, for a type marked for review, in-review and approved) is a state of that workflow; in-review and approved are given together; the time field is a timestamp field; the review workflow is a workflow or an automation of the schema; the review-run field is a field of the type. - Language (D-6593): the language field is a field of the type with the language type; a translation group is a field of the type and needs a language field.").

def $publication_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.PublicationDef, []), [], arrow(array(str), [], array(str))))).
$publication_problems(Schema, Object, Publication, Problems) := (OI_ is case(Object, [[V0_, _, _, _, _, _, _, _, _, _, _] => V0_]), At_ is prim(strAppend, [case(OI_, [[N13_] => N13_]), lit(str(": publication"))]), OF_ is case(Object, [[_, _, V1_, _, _, _, _, _, _, _, _] => V1_]), SF_ is case(Publication, [[V2_, _, _, _, _, _, _, _, _] => V2_]), DR_ is case(Publication, [[_, V3_, _, _, _, _, _, _, _] => V3_]), PB_ is case(Publication, [[_, _, V4_, _, _, _, _, _, _] => V4_]), WD_ is case(Publication, [[_, _, _, V5_, _, _, _, _, _] => V5_]), IR_ is case(Publication, [[_, _, _, _, V6_, _, _, _, _] => V6_]), AP_ is case(Publication, [[_, _, _, _, _, V7_, _, _, _] => V7_]), TF_ is case(Publication, [[_, _, _, _, _, _, V8_, _, _] => V8_]), RW_ is case(Publication, [[_, _, _, _, _, _, _, V9_, _] => V9_]), RF_ is case(Publication, [[_, _, _, _, _, _, _, _, V10_] => V10_]), WFS_ is case(Schema, [[_, _, _, _, _, _, _, V11_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => V11_]), AUT_ is case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, V12_, _, _, _, _, _, _, _, _, _, _, _, _, _] => V12_]), P1_ is ( app(app(app(ref(std.map.has, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), OF_), SF_) -> Problems ; prim(arrPush(str), [Problems, prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": state field "))]), case(SF_, [[N14_] => N14_])]), lit(str(" is not a field"))])]) ), Found_ is prim(arrFold(adt(strata.types.WorkflowDef, []), option(adt(strata.types.WorkflowDef, []))), [app(ref(std.map.values, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]), WFS_), con(std.Option, [adt(strata.types.WorkflowDef, [])], 'None', []), fn(F1_, Ac1_, option(adt(strata.types.WorkflowDef, [])), [], arrow(adt(strata.types.WorkflowDef, []), [], option(adt(strata.types.WorkflowDef, []))), fn(G1_, W1_, adt(strata.types.WorkflowDef, []), [], option(adt(strata.types.WorkflowDef, [])), case(Ac1_, [[] => ( prim(boolAnd, [app(app(eq(adt(strata.types.ObjectTypeId, [])), case(W1_, [[_, V22_, _, _, _] => V22_])), OI_), app(app(eq(adt(strata.types.FieldId, [])), case(W1_, [[_, _, V23_, _, _] => V23_])), SF_)]) -> con(std.Option, [adt(strata.types.WorkflowDef, [])], 'Some', [W1_]) ; con(std.Option, [adt(strata.types.WorkflowDef, [])], 'None', []) ), [F0_] => Ac1_])))]), P2_ is case(Found_, [[] => prim(arrPush(str), [P1_, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": no workflow of "))]), case(OI_, [[N15_] => N15_])]), lit(str(" runs on the state field "))]), case(SF_, [[N16_] => N16_])])]), [Wf_] => (States_ is app(ref(strata.kernel.schema.WorkflowDef.states), Wf_), WI_ is case(Wf_, [[V24_, _, _, _, _] => V24_]), Nk0_ is case(con(std.Option, [str], 'Some', [DR_]), [[] => P1_, [S3_] => ( app(app(app(ref(std.set.has, [str]), cmp(str)), States_), S3_) -> P1_ ; prim(arrPush(str), [P1_, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": "))]), S3_]), lit(str(" is not a state of the workflow "))]), case(WI_, [[N17_] => N17_])])]) )]), Nk1_ is case(con(std.Option, [str], 'Some', [PB_]), [[] => Nk0_, [S3_] => ( app(app(app(ref(std.set.has, [str]), cmp(str)), States_), S3_) -> Nk0_ ; prim(arrPush(str), [Nk0_, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": "))]), S3_]), lit(str(" is not a state of the workflow "))]), case(WI_, [[N17_] => N17_])])]) )]), Nk2_ is case(con(std.Option, [str], 'Some', [WD_]), [[] => Nk1_, [S3_] => ( app(app(app(ref(std.set.has, [str]), cmp(str)), States_), S3_) -> Nk1_ ; prim(arrPush(str), [Nk1_, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": "))]), S3_]), lit(str(" is not a state of the workflow "))]), case(WI_, [[N17_] => N17_])])]) )]), Nk3_ is case(IR_, [[] => Nk2_, [S3_] => ( app(app(app(ref(std.set.has, [str]), cmp(str)), States_), S3_) -> Nk2_ ; prim(arrPush(str), [Nk2_, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": "))]), S3_]), lit(str(" is not a state of the workflow "))]), case(WI_, [[N17_] => N17_])])]) )]), Nk4_ is case(AP_, [[] => Nk3_, [S3_] => ( app(app(app(ref(std.set.has, [str]), cmp(str)), States_), S3_) -> Nk3_ ; prim(arrPush(str), [Nk3_, prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": "))]), S3_]), lit(str(" is not a state of the workflow "))]), case(WI_, [[N17_] => N17_])])]) )]), Nk4_)]), P3_ is ( prim(boolNot, [prim(boolEq, [case(IR_, [[] => lit(bool(false)), [_] => lit(bool(true))]), case(AP_, [[] => lit(bool(false)), [_] => lit(bool(true))])])]) -> prim(arrPush(str), [P2_, prim(strAppend, [At_, lit(str(": in-review and approved are declared together, or not at all"))])]) ; P2_ ), P4_ is case(TF_, [[] => P3_, [T_] => (Tfd_ is app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), OF_), T_), case(Tfd_, [[] => prim(arrPush(str), [P3_, prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": time field "))]), case(T_, [[N18_] => N18_])]), lit(str(" is not a field"))])]), [Fd_] => ( prim(boolNot, [app(app(eq(adt(strata.types.FieldType, [])), case(Fd_, [[_, _, V25_, _, _, _, _, _, _, _] => V25_])), con(strata.types.FieldType, [], 'Time', []))]) -> prim(arrPush(str), [P3_, prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": time field "))]), case(T_, [[N19_] => N19_])]), lit(str(" is not a timestamp"))])]) ; P3_ )]) )]), P5_ is case(RW_, [[] => P4_, [RV_] => ( prim(boolOr, [app(app(app(ref(std.map.has, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]), cmp(adt(strata.types.WorkflowId, []))), WFS_), RV_), case(AUT_, [[] => lit(bool(false)), [Am_] => app(app(app(ref(std.map.has, [adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, [])]), cmp(adt(strata.types.WorkflowId, []))), Am_), RV_)])]) -> P4_ ; prim(arrPush(str), [P4_, prim(strAppend, [prim(strAppend, [At_, lit(str(": unknown review workflow "))]), case(RV_, [[N20_] => N20_])])]) )]), P6_ is case(RF_, [[] => P5_, [Rf_] => ( app(app(app(ref(std.map.has, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), OF_), Rf_) -> P5_ ; prim(arrPush(str), [P5_, prim(strAppend, [prim(strAppend, [prim(strAppend, [At_, lit(str(": review run field "))]), case(Rf_, [[N21_] => N21_])]), lit(str(" is not a field"))])]) )]), P6_).
note $publication_problems :: doc("rust crates/kernel/src/object_meta.rs:228-298 object_meta::publication_problems [rules: loop-as-recursion, mut-threading] [loops: L259 for carries problems: array(str); exits exhausted]").

def $removal_needs :: arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(set(adt(strata.types.StateNeed, [])), [], set(adt(strata.types.StateNeed, [])))).
$removal_needs(Changes, Out) := prim(arrFold(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]), set(adt(strata.types.StateNeed, []))), [app(ref($removals), Changes), Out,
    fn(_, Acc, set(adt(strata.types.StateNeed, [])), [], arrow(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]), [], set(adt(strata.types.StateNeed, []))),
      fn(_, P, adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]), [], set(adt(strata.types.StateNeed, [])), case(P, [[Obj, _] => app(app(app(ref(std.set.insert, [adt(strata.types.StateNeed, [])]), cmp(adt(strata.types.StateNeed, []))), Acc), con(strata.types.StateNeed, [], 'AllOf', [Obj]))])))]).
note $removal_needs :: doc("rust crates/kernel/src/object_meta.rs:314-318 object_meta::removal_needs [rules: loop-as-recursion, mut-threading] [loops: L315 for carries out: set(adt(strata.types.StateNeed, [])); exits exhausted] -- The state the decision of `changes` needs beyond the records of the types they touch: every record of each object type they remove.").

def $removals :: arrow(array(adt(strata.types.SchemaChange, [])), [], array(tuple(adt(strata.types.ObjectTypeId, []), bool))).
$removals(Changes) := prim(arrFold(adt(strata.types.SchemaChange, []), array(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]))), [Changes, prim(arrEmpty(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool])), []),
    fn(_, Acc, array(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool])), [], arrow(adt(strata.types.SchemaChange, []), [], array(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool]))),
      fn(_, Ch, adt(strata.types.SchemaChange, []), [], array(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool])), case(Ch, [
        [_, _] => Acc,
        [_, _] => Acc,
        [_, _, _, _, _, _] => Acc,
        [_, _] => Acc,
        [_, _] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [RmId, RmDel] => prim(arrPush(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool])), [Acc, con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), bool], 'Mk', [RmId, RmDel])]),
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_, _, _] => Acc,
        [_, _, _, _] => Acc,
        [_, _, _, _, _, _] => Acc,
        [_, _] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc,
        [_] => Acc])))]).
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

