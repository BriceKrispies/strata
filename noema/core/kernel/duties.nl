module strata.kernel.duties.

type $Separation :: Separation(id: str, left_duty: str, left: str, right_duty: str, right: str).
note $Separation :: doc("rust crates/kernel/src/duties.rs:31 duties::Separation -- One separation of duties of the platform: two capabilities no principal holds together.").

def $MAX_SEPARATIONS :: arrow(unit, [], int).
$MAX_SEPARATIONS(Unit) := lit(int(200)).
note $MAX_SEPARATIONS :: doc("rust crates/kernel/src/duties.rs:55-55 duties::MAX_SEPARATIONS [rules: const-as-unit-arrow, usize-as-int] -- The most separations a tenant declares.").

def $SEPARATIONS :: arrow(unit, [], array(adt(strata.kernel.duties.Separation, []))).
$SEPARATIONS(Unit) := prim(arrPush(adt(strata.kernel.duties.Separation, [])), [prim(arrEmpty(adt(strata.kernel.duties.Separation, [])), []), con(strata.kernel.duties.Separation, [], 'Separation', [lit(str("ledger-adjust-and-review")), lit(str("posts ledger adjustments")), app(ref(strata.kernel.ledger.LEDGER_POST), lit(unit)), lit(str("reviews the ledger")), app(ref(strata.kernel.ledger.LEDGER_READ), lit(unit))])]).
note $SEPARATIONS :: doc("rust crates/kernel/src/duties.rs:46-52 duties::SEPARATIONS [rules: const-as-unit-arrow] -- The platform's separations (D-8426): the capability that posts to the ledger is never held with the capability that reads every account of it. This is the default of every tenant.").

def $SEPARATIONS_DEFINE :: arrow(unit, [], str).
$SEPARATIONS_DEFINE(Unit) := lit(str("separations-define")).
note $SEPARATIONS_DEFINE :: doc("rust crates/kernel/src/duties.rs:28-28 duties::SEPARATIONS_DEFINE [rules: const-as-unit-arrow] -- The capability that defines and removes the separations of a tenant (ADM-1642).").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineField(Object, Field)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveField(Object, Field)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineConstraint(Object, Constraint)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveConstraint(Object, Constraint)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineRole(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineRolePermissions(Role, Permissions)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefinePolicy(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemovePolicy(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineWorkflow(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveWorkflow(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineQuery(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveQuery(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineView(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveView(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineTrigger(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveTrigger(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineAutomation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveAutomation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineOperation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveOperation(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineUnique(Object, Unique)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveUnique(Object, Unique)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineSetting(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveSetting(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineCapability(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveCapability(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DeclareLedgerUnit(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DeclareLedgerPool(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetLedgerLimit(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveLedgerDefinition(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetRetention(Object, Retention)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, ClearRetention(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetPublication(Object, Publication)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, ClearPublication(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetLanguageField(Object, Field)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, ClearLanguageField(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetTranslationGroup(Object, Field)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, ClearTranslationGroup(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveObject(Id, DeleteRecords)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveRole(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineMailTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveMailTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineNoticeTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveNoticeTemplate(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineToken(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveToken(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RecordProduct(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveProduct(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetSearchable(Object, Fields)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, ClearSearchable(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, SetAppendOnly(Object)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RenameField(Object, From, To)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, MoveField(Object, Field, Via, ToField)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineUiElement(Id, Element)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveUiElement(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineHoldRule(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, RemoveHoldRule(Value)) := con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a separation"))]), Schema]).
$apply(Schema, DefineSeparation(Value)) := case(Value, [[Id29, _, _, _, _] => case(Id29, [[S30] => ( app(app(ref(std.array.any, [adt(strata.kernel.duties.Separation, [])]), fn(_, Sp, adt(strata.kernel.duties.Separation, []), [], bool, case(Sp, [[Ip, _, _, _, _] => prim(strEq, [Ip, S30])]))), app(ref(strata.kernel.duties.SEPARATIONS), lit(unit))) -> con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [S30, lit(str(" is a separation of the platform, which a tenant does not declare again"))])]), Schema]) ; case(Schema, [[F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, Seps] => (M32 is case(Seps, [[] => ref(std.map.empty, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), [M031] => M031]), con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("define separation ")), S30])]), con(strata.types.TenantSchema, [], 'TenantSchema', [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, con(std.Option, [map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, []))], 'Some', [app(app(app(app(ref(std.map.insert, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), cmp(adt(strata.types.SeparationId, []))), M32), Id29), Value)])])])) ]) )])]).
$apply(Schema, RemoveSeparation(Value)) := case(Value, [[S33] => ( app(app(ref(std.array.any, [adt(strata.kernel.duties.Separation, [])]), fn(_, Sp, adt(strata.kernel.duties.Separation, []), [], bool, case(Sp, [[Ip, _, _, _, _] => prim(strEq, [Ip, S33])]))), app(ref(strata.kernel.duties.SEPARATIONS), lit(unit))) -> con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [S33, lit(str(" is a separation of the platform, which is not removed"))])]), Schema]) ; case(Schema, [[F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, Seps] => case(Seps, [[] => con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no separation ")), S33])]), Schema]), [M34] => ( app(app(app(ref(std.map.has, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), cmp(adt(strata.types.SeparationId, []))), M34), Value) -> (M235 is app(app(app(ref(std.map.remove, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), cmp(adt(strata.types.SeparationId, []))), M34), Value), con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("remove separation ")), S33])]), con(strata.types.TenantSchema, [], 'TenantSchema', [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, ( prim(intEq, [app(ref(std.map.size, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), M235), lit(int(0))]) -> con(std.Option, [map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, []))], 'None', []) ; con(std.Option, [map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, []))], 'Some', [M235]) )])])) ; con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [prim(strAppend, [lit(str("no separation ")), S33])]), Schema]) )])]) )]).
note $apply :: doc("rust crates/kernel/src/duties.rs:92-126 duties::apply [rules: mut-threading] -- Define (or replace) or remove a declared separation on a working copy of the schema, and describe it. A platform separation is not declared again and is never removed.").

def $conflicts :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], set(tuple(adt(strata.types.PrincipalId, []), str, str, str)))).
$conflicts(Members, Schema) := hole(set(tuple(adt(strata.types.PrincipalId, []), str, str, str)), "crates/kernel/src/duties.rs:190").
note $conflicts :: doc("rust crates/kernel/src/duties.rs:190-224 duties::conflicts [rules: alias-expanded, loop-as-recursion] [loops: L196 for carries people: set(adt(strata.types.PrincipalId, [])); exits exhausted | L201 for carries found: set(tuple(adt(strata.types.PrincipalId, []), str, str, str)); exits exhausted, continue | L210 for (nested 1) carries found: set(tuple(adt(strata.types.PrincipalId, []), str, str, str)); exits exhausted] -- Every pair of duties a principal holds together.").

def $effective :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.SeparationDef, []))).
$effective(Schema) := app(app(ref(std.array.concat, [adt(strata.types.SeparationDef, [])]), prim(arrMap(adt(strata.kernel.duties.Separation, []), adt(strata.types.SeparationDef, [])), [app(ref(strata.kernel.duties.SEPARATIONS), lit(unit)), fn(_, Sx22, adt(strata.kernel.duties.Separation, []), [], adt(strata.types.SeparationDef, []), case(Sx22, [[Ix23, LDx24, Lx25, RDx26, Rx27] => con(strata.types.SeparationDef, [], 'SeparationDef', [con(strata.types.SeparationId, [], 'SeparationId', [Ix23]), con(strata.types.CapabilityName, [], 'CapabilityName', [Lx25]), LDx24, con(strata.types.CapabilityName, [], 'CapabilityName', [Rx27]), RDx26])]))])), case(Schema, [[F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, Seps] => case(Seps, [[] => prim(arrEmpty(adt(strata.types.SeparationDef, [])), []), [M28] => app(ref(std.map.values, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), M28)])])).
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
note $problems :: doc("rust crates/kernel/src/duties.rs:131-170 duties::problems [rules: loop-as-recursion, mut-threading] [loops: L141 for carries problems: array(str); exits exhausted | L152 for (nested 1) carries problems: array(str); exits exhausted] -- The problems of the separations a schema declares: the key is the id and not one of the platform's, the two capabilities differ and are named, each duty is said, and a capability of the product form is declared in the tenant.").

def $roles_held :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], set(adt(strata.types.RoleId, []))))).
$roles_held(Members, Schema, Principal) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/duties.rs:175").
note $roles_held :: doc("rust crates/kernel/src/duties.rs:175-183 duties::roles_held -- The roles a principal holds for this rule: those it is assigned directly or through a team, and those it holds narrowed by a scope (a narrower scope still lets the person do the duty on the records it reaches).").

