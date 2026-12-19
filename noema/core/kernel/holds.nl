module strata.kernel.holds.

def $DECIDED_RETENTION_MS :: arrow(unit, [], i64).
$DECIDED_RETENTION_MS(Unit) := lit(i64(7776000000)).
note $DECIDED_RETENTION_MS :: doc("rust crates/kernel/src/holds.rs:64-64 holds::DECIDED_RETENTION_MS [rules: const-as-unit-arrow] -- How long a decided hold is kept, in milliseconds: ninety days. The audit log keeps what it said; the tenant keeps the record to show an approver what was decided.").

def $HOLDS_DEFINE :: arrow(unit, [], str).
$HOLDS_DEFINE(Unit) := lit(str("holds-define")).
note $HOLDS_DEFINE :: doc("rust crates/kernel/src/holds.rs:57-57 holds::HOLDS_DEFINE [rules: const-as-unit-arrow] -- The capability that defines and removes hold rules (D-8400).").

def $HOLD_LIFETIME_MS :: arrow(unit, [], i64).
$HOLD_LIFETIME_MS(Unit) := lit(i64(604800000)).
note $HOLD_LIFETIME_MS :: doc("rust crates/kernel/src/holds.rs:60-60 holds::HOLD_LIFETIME_MS [rules: const-as-unit-arrow] -- How long a hold waits for its decision, in milliseconds: seven days (ADM-1603).").

def $MAX_PENDING_HOLDS :: arrow(unit, [], int).
$MAX_PENDING_HOLDS(Unit) := lit(int(1000)).
note $MAX_PENDING_HOLDS :: doc("rust crates/kernel/src/holds.rs:67-67 holds::MAX_PENDING_HOLDS [rules: const-as-unit-arrow, usize-as-int] -- The most holds a tenant keeps waiting for a decision.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, DefineObject(Id, Label)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineField(Object, Field)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveField(Object, Field)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineConstraint(Object, Constraint)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveConstraint(Object, Constraint)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineRole(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineRolePermissions(Role, Permissions)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefinePolicy(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemovePolicy(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineWorkflow(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveWorkflow(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineQuery(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveQuery(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineView(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveView(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineTrigger(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveTrigger(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineAutomation(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveAutomation(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineOperation(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveOperation(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineUnique(Object, Unique)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveUnique(Object, Unique)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineSetting(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveSetting(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineCapability(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveCapability(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DeclareLedgerUnit(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DeclareLedgerPool(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetLedgerLimit(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveLedgerDefinition(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetRetention(Object, Retention)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, ClearRetention(Object)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetPublication(Object, Publication)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, ClearPublication(Object)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetLanguageField(Object, Field)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, ClearLanguageField(Object)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetTranslationGroup(Object, Field)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, ClearTranslationGroup(Object)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveObject(Id, DeleteRecords)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveRole(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineMailTemplate(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveMailTemplate(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineNoticeTemplate(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveNoticeTemplate(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineToken(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveToken(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RecordProduct(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveProduct(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetSearchable(Object, Fields)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, ClearSearchable(Object)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, SetAppendOnly(Object)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RenameField(Object, From, To)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, MoveField(Object, Field, Via, ToField)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineUiElement(Id, Element)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveUiElement(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, DefineHoldRule(Value)) :=
    Rules is case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, HoldR, _, _] => case(HoldR, [[] => ref(std.map.empty, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), [M] => M])]),
    Put is case(Value, [[RId, _, _, _, _] => app(app(app(app(ref(std.map.insert, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), cmp(adt(strata.types.HoldRuleId, []))), Rules), RId), Value)]),
    Text is case(Value, [[RId, _, _, _, _] => case(RId, [[S] => prim(strAppend, [lit(str("define hold rule ")), S])])]),
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [Text]), case(Schema, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, _, Holds, Seps] => con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, con(std.Option, [map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))], 'Some', [Put]), Holds, Seps])])]).
$apply(Schema, RemoveHoldRule(Value)) :=
    S is case(Value, [[X] => X]),
    Msg is prim(strAppend, [lit(str("no hold rule ")), S]),
    Hr is case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, HoldR, _, _] => HoldR]),
    Known is case(Hr, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), cmp(adt(strata.types.HoldRuleId, []))), M), Value)]),
    Gone is case(Hr, [[] => ref(std.map.empty, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), [M] => app(app(app(ref(std.map.remove, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), cmp(adt(strata.types.HoldRuleId, []))), M), Value)]),
    Kept is ( prim(intLt, [lit(int(0)), app(ref(std.map.size, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), Gone)]) -> con(std.Option, [map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))], 'Some', [Gone]) ; con(std.Option, [map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, []))], 'None', []) ),
    ( Known -> con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Ok', [prim(strAppend, [lit(str("remove hold rule ")), S])]), case(Schema, [[Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, _, Holds, Seps] => con(strata.types.TenantSchema, [], 'TenantSchema', [Ver, Objs, Roles, RolePerms, Teams, Invs, Pols, Wfs, Qs, Views, Trigs, Autos, Ops, Sets, Caps, Ledg, MailT, NoticeT, Toks, Prods, Ui, ScopedR, Kept, Holds, Seps])])]) ; con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [Msg]), Schema]) ).
$apply(Schema, DefineSeparation(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
$apply(Schema, RemoveSeparation(Value)) :=
    con(std.Tuple2, [adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])], 'Mk', [con(strata.types.Result, [str, str], 'Err', [lit(str("not a change of a hold rule"))]), Schema]).
note $apply :: doc("rust crates/kernel/src/holds.rs:836-860 holds::apply [rules: mut-threading] -- Define (or replace) or remove a hold rule on a working copy of the schema, and describe it.").

def $approver_problem :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(str))).
$approver_problem(Schema, Approver) := ( prim(intEq, [prim(strByteLen, [app(ref(std.str.trim), Approver)]), lit(int(0))]) -> con(std.Option, [str], 'Some', [lit(str("a hold names the capability its approver needs"))]) ; ( prim(boolAnd, [app(ref(strata.kernel.capabilities.is_product_form), Approver), prim(boolNot, [app(ref(strata.kernel.capabilities.is_declared), Schema, Approver)])]) -> con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [lit(str("capability ")), Approver]), lit(str(" is neither a platform capability nor declared in the tenant"))])]) ; con(std.Option, [str], 'None', []) ) ).
note $approver_problem :: doc("rust crates/kernel/src/holds.rs:864-876 holds::approver_problem -- The reason a capability cannot be the approver of a hold: a capability of the product form that nobody declared. A capability of the platform form is the platform's.").

def $change_of :: arrow(adt(strata.types.Intent, []), [], option(adt(strata.types.HeldChange, []))).
$change_of(Intent) := case(Intent, [[_, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [Principal, Role] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'AssignRole', [Principal, Role])]), [_, _, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [Principal, Role] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'RevokeRole', [Principal, Role])]), [_, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [Team, Role] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'AssignTeamRole', [Team, Role])]), [Team, Role] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'RevokeTeamRole', [Team, Role])]), [Team, Principal] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'AddTeamMember', [Team, Principal])]), [Team, Principal] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'RemoveTeamMember', [Team, Principal])]), [Invitation, Address, Roles] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'CreateInvitation', [Invitation, Address, Roles])]), [_] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [Setting, Level, Team, Value, ExpectedRevision] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'WriteSetting', [Setting, Level, Team, Value, ExpectedRevision])]), [Operation, Inputs, IdempotencyKey] => con(std.Option, [adt(strata.types.HeldChange, [])], 'Some', [con(strata.types.HeldChange, [], 'InvokeOperation', [Operation, Inputs, IdempotencyKey])]), [_] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', []), [_, _, _] => con(std.Option, [adt(strata.types.HeldChange, [])], 'None', [])]).
note $change_of :: doc("rust crates/kernel/src/holds.rs:88-147 holds::change_of -- The frozen form of an intent a hold can hold, or `None` for an intent no rule holds.").

def $condition_params :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.HoldTarget, []), [], set(str))).
$condition_params(Schema, Target) := case(Target, [[Operation] => case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, Ops, _, _, _, _, _, _, _, _, _, _, _, _] => case(Ops, [[] => ref(std.set.empty, [str]), [M] => case(app(ref(std.map.get, [adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])]), cmp(adt(strata.types.TenantOperationId, [])), M, Operation), [[] => ref(std.set.empty, [str]), [Def] => case(Def, [[_, _, Inp, _, _, _, _, _] => app(ref(std.set.of_array, [str]), cmp(str), prim(arrMap(adt(strata.types.TenantOperationInput, []), str), [Inp, fn(_, Ti, adt(strata.types.TenantOperationInput, []), [], str, case(Ti, [[N, _, _, _] => N]))]))])])])]), [_] => app(ref(std.set.of_array, [str]), cmp(str), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("principal"))]), lit(str("team"))]), lit(str("role"))]), lit(str("action"))]), lit(str("invitation"))]), lit(str("address"))])), [_] => app(ref(std.set.of_array, [str]), cmp(str), prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("setting"))]), lit(str("level"))]), lit(str("team"))]), lit(str("value"))]))]).
note $condition_params :: doc("rust crates/kernel/src/holds.rs:879-902 holds::condition_params -- The parameters a rule's condition may name, by the kind of its target.").

def $decide :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.types.HeldOperationId, []), [], arrow(adt(strata.types.HoldDecision, []), [], arrow(u64, [], arrow(option(str), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]))))))))).
$decide(State, Tenant, Ctx, Pins, Hold, Decision, ReadRevision, Reason) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/holds.rs:588").
note $decide :: doc("rust crates/kernel/src/holds.rs:588-811 holds::decide -- Decide `hold` (D-8400, D-8406, ADM-1602 to ADM-1604, ADM-1614).").

def $file :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(adt(strata.types.HeldChange, []), [], arrow(adt(strata.types.CapabilityName, []), [], arrow(option(adt(strata.types.HoldRuleId, [])), [], arrow(option(adt(strata.types.PrincipalId, [])), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]))))))))).
$file(State, Tenant, Ctx, Pins, Change, Approver, Rule, OnBehalfOf) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/holds.rs:440").
note $file :: doc("rust crates/kernel/src/holds.rs:440-553 holds::file -- File `change` as a held operation (D-8400, ADM-1601). The change must be one the requester would be allowed to make now: it is decided as it would be directly, and refused as it would be if it fails, so that nothing that could never apply is ever waiting. Nothing the change does is kept from that decision.").

def $holds_ledger_transaction :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.HeldChange, []), [], bool)).
$holds_ledger_transaction(Tenant, Change) := case(Change, [[Op, _, _] => case(Tenant, [[_, _, _, _, _, Sch, _, _, _, _, _] => case(Sch, [[_, _, _, _, _, _, _, _, _, _, _, _, Ops, _, _, _, _, _, _, _, _, _, _, _, _] => case(Ops, [[] => lit(bool(false)), [M] => case(app(ref(std.map.get, [adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])]), cmp(adt(strata.types.TenantOperationId, [])), M, Op), [[] => lit(bool(false)), [Def] => app(ref(strata.kernel.definitions.posts_ledger_transaction), Def)])])])]), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _, _] => lit(bool(false)), [_, _, _, _, _] => lit(bool(false))]).
note $holds_ledger_transaction :: doc("rust crates/kernel/src/holds.rs:556-566 holds::holds_ledger_transaction -- Whether the held change is an invocation of a tenant operation that posts a ledger transaction.").

def $input_hash :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.Result, [str, adt(strata.types.DomainError, [])]))).
$input_hash(Lookup, Change) := case(app(app(ref(strata.kernel.holds.witness), Lookup), Change), [[Wv] => con(strata.types.Result, [str, adt(strata.types.DomainError, [])], 'Ok', [app(ref(strata.kernel.canon.hash_of), con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("change"))), app(ref(strata.kernel.json.types.HeldChange), Change))), lit(str("read"))), Wv)]))]), [Ee] => con(strata.types.Result, [str, adt(strata.types.DomainError, [])], 'Err', [Ee])]).
note $input_hash :: doc("rust crates/kernel/src/holds.rs:394-399 holds::input_hash -- The hash a hold records for `change`, with the state it reads.").

def $intent_name :: arrow(adt(strata.types.HeldChange, []), [], str).
$intent_name(InvokeOperation(Operation, Inputs, IdempotencyKey)) := lit(str("invoke-operation")).
$intent_name(AssignRole(Principal, Role)) := lit(str("assign-role")).
$intent_name(RevokeRole(Principal, Role)) := lit(str("revoke-role")).
$intent_name(AssignTeamRole(Team, Role)) := lit(str("assign-team-role")).
$intent_name(RevokeTeamRole(Team, Role)) := lit(str("revoke-team-role")).
$intent_name(AddTeamMember(Team, Principal)) := lit(str("add-team-member")).
$intent_name(RemoveTeamMember(Team, Principal)) := lit(str("remove-team-member")).
$intent_name(CreateInvitation(Invitation, Address, Roles)) := lit(str("create-invitation")).
$intent_name(WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := lit(str("write-setting")).
note $intent_name :: doc("rust crates/kernel/src/holds.rs:568-580 holds::intent_name").

def $intent_of :: arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.Intent, [])).
$intent_of(InvokeOperation(Operation, Inputs, IdempotencyKey)) := con(strata.types.Intent, [], 'InvokeOperation', [Operation, Inputs, IdempotencyKey]).
$intent_of(AssignRole(Principal, Role)) := con(strata.types.Intent, [], 'AssignRole', [Principal, Role]).
$intent_of(RevokeRole(Principal, Role)) := con(strata.types.Intent, [], 'RevokeRole', [Principal, Role]).
$intent_of(AssignTeamRole(Team, Role)) := con(strata.types.Intent, [], 'AssignTeamRole', [Team, Role]).
$intent_of(RevokeTeamRole(Team, Role)) := con(strata.types.Intent, [], 'RevokeTeamRole', [Team, Role]).
$intent_of(AddTeamMember(Team, Principal)) := con(strata.types.Intent, [], 'AddTeamMember', [Team, Principal]).
$intent_of(RemoveTeamMember(Team, Principal)) := con(strata.types.Intent, [], 'RemoveTeamMember', [Team, Principal]).
$intent_of(CreateInvitation(Invitation, Address, Roles)) := con(strata.types.Intent, [], 'CreateInvitation', [Invitation, Address, Roles]).
$intent_of(WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) := con(strata.types.Intent, [], 'WriteSetting', [Setting, Level, Team, Value, ExpectedRevision]).
note $intent_of :: doc("rust crates/kernel/src/holds.rs:150-208 holds::intent_of -- The intent a frozen change stands for.").

def $is_hold_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_hold_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_hold_change(DefineField(Object, Field)) := lit(bool(false)).
$is_hold_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_hold_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_hold_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_hold_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_hold_change(DefineRole(Value)) := lit(bool(false)).
$is_hold_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_hold_change(DefinePolicy(Value)) := lit(bool(false)).
$is_hold_change(RemovePolicy(Value)) := lit(bool(false)).
$is_hold_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_hold_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_hold_change(DefineQuery(Value)) := lit(bool(false)).
$is_hold_change(RemoveQuery(Value)) := lit(bool(false)).
$is_hold_change(DefineView(Value)) := lit(bool(false)).
$is_hold_change(RemoveView(Value)) := lit(bool(false)).
$is_hold_change(DefineTrigger(Value)) := lit(bool(false)).
$is_hold_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_hold_change(DefineAutomation(Value)) := lit(bool(false)).
$is_hold_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_hold_change(DefineOperation(Value)) := lit(bool(false)).
$is_hold_change(RemoveOperation(Value)) := lit(bool(false)).
$is_hold_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_hold_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_hold_change(DefineSetting(Value)) := lit(bool(false)).
$is_hold_change(RemoveSetting(Value)) := lit(bool(false)).
$is_hold_change(DefineCapability(Value)) := lit(bool(false)).
$is_hold_change(RemoveCapability(Value)) := lit(bool(false)).
$is_hold_change(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_hold_change(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_hold_change(SetLedgerLimit(Value)) := lit(bool(false)).
$is_hold_change(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_hold_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_hold_change(ClearRetention(Object)) := lit(bool(false)).
$is_hold_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_hold_change(ClearPublication(Object)) := lit(bool(false)).
$is_hold_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_hold_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_hold_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_hold_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_hold_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_hold_change(RemoveRole(Value)) := lit(bool(false)).
$is_hold_change(DefineMailTemplate(Value)) := lit(bool(false)).
$is_hold_change(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_hold_change(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_hold_change(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_hold_change(DefineToken(Value)) := lit(bool(false)).
$is_hold_change(RemoveToken(Value)) := lit(bool(false)).
$is_hold_change(RecordProduct(Value)) := lit(bool(false)).
$is_hold_change(RemoveProduct(Value)) := lit(bool(false)).
$is_hold_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_hold_change(ClearSearchable(Object)) := lit(bool(false)).
$is_hold_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_hold_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_hold_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_hold_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_hold_change(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_hold_change(RemoveUiElement(Value)) := lit(bool(false)).
$is_hold_change(DefineHoldRule(Value)) := lit(bool(true)).
$is_hold_change(RemoveHoldRule(Value)) := lit(bool(true)).
$is_hold_change(DefineSeparation(Value)) := lit(bool(false)).
$is_hold_change(RemoveSeparation(Value)) := lit(bool(false)).
note $is_hold_change :: doc("rust crates/kernel/src/holds.rs:828-833 holds::is_hold_change -- Whether a schema change defines or removes a hold rule.").

def $names :: arrow(adt(strata.types.HoldTarget, []), [], arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.HeldChange, []), [], bool))).
$names(Target, Tenant, Change) := case(Target, [[Op] => case(Change, [[Of, _, _] => app(app(eq(adt(strata.types.TenantOperationId, [])), Op), Of), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _, _] => lit(bool(false)), [_, _, _, _, _] => lit(bool(false))]), [Rl] => app(ref(std.set.has, [adt(strata.types.RoleId, [])]), cmp(adt(strata.types.RoleId, [])), app(ref(strata.kernel.holds.roles_touched), Tenant, Change), Rl), [Setg] => case(Change, [[_, _, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_, _, _] => lit(bool(false)), [Of, _, _, _, _] => app(app(eq(adt(strata.types.SettingId, [])), Setg), Of)])]).
note $names :: doc("rust crates/kernel/src/holds.rs:297-309 holds::names -- Whether the target of a rule names the change.").

def $needs_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.HeldOperationId, []), [], option(adt(strata.types.Intent, [])))).
$needs_of(Schema, Hold) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Holds, _] => case(Holds, [[] => con(std.Option, [adt(strata.types.Intent, [])], 'None', []), [M] => case(app(ref(std.map.get, [adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, [])]), cmp(adt(strata.types.HeldOperationId, [])), M, Hold), [[] => con(std.Option, [adt(strata.types.Intent, [])], 'None', []), [H] => case(H, [[_, _, _, Chg, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [adt(strata.types.Intent, [])], 'Some', [app(ref(strata.kernel.holds.intent_of), Chg)])])])])]).
note $needs_of :: doc("rust crates/kernel/src/holds.rs:815-821 holds::needs_of -- What an intent that `decide` or `file` runs needs loaded, besides what the hold's own change names: the records of the change it applies.").

def $number_of :: arrow(adt(strata.types.HeldOperationId, []), [], u64).
$number_of(Id) :=
    S is case(Id, [[X] => X]),
    Rest is ( app(app(ref(std.str.starts_with), S), lit(str("h-"))) -> prim(strSlice, [S, lit(int(2)), prim(intSub, [prim(strByteLen, [S]), lit(int(2))])]) ; lit(str("")) ),
    Digits is ( app(app(ref(std.str.starts_with), Rest), lit(str("+"))) -> prim(strSlice, [Rest, lit(int(1)), prim(intSub, [prim(strByteLen, [Rest]), lit(int(1))])]) ; Rest ),
    Valid is ( prim(intLt, [lit(int(0)), app(ref(std.str.char_len), Digits)]) -> app(app(ref(std.str.all_chars), Digits), fn(_, Ch, char, [], bool, app(ref(std.char.is_ascii_digit), Ch))) ; lit(bool(false)) ),
    Num is prim(arrFold(char, int), [app(ref(std.str.chars), Digits), lit(int(0)), fn(_, Acc, int, [], arrow(char, [], int), fn(_, Ch2, char, [], int, prim(intAdd, [prim(intMul, [Acc, lit(int(10))]), prim(intSub, [app(ref(std.char.code), Ch2), lit(int(48))])])))]),
    ( Valid -> ( prim(intLe, [Num, lit(int(18446744073709551615))]) -> prim(u64OfInt, [Num]) ; prim(u64OfInt, [lit(int(0))]) ) ; prim(u64OfInt, [lit(int(0))]) ).
note $number_of :: doc("rust crates/kernel/src/holds.rs:406-411 holds::number_of -- The number a hold id `h-<n>` carries.").

def $params_of :: arrow(adt(strata.types.HeldChange, []), [], map(str, adt(strata.types.Value, []))).
$params_of(Change) := case(Change, [[Operation, Inputs, IdempotencyKey] => Inputs, [Principal, Role] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("principal")), con(strata.types.Value, [], 'Str', [case(Principal, [[Iv] => Iv])])), lit(str("role")), con(strata.types.Value, [], 'Str', [case(Role, [[Iv] => Iv])])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("assign"))])), [Principal, Role] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("principal")), con(strata.types.Value, [], 'Str', [case(Principal, [[Iv] => Iv])])), lit(str("role")), con(strata.types.Value, [], 'Str', [case(Role, [[Iv] => Iv])])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("revoke"))])), [Team, Role] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("team")), con(strata.types.Value, [], 'Str', [case(Team, [[Iv] => Iv])])), lit(str("role")), con(strata.types.Value, [], 'Str', [case(Role, [[Iv] => Iv])])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("assign"))])), [Team, Role] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("team")), con(strata.types.Value, [], 'Str', [case(Team, [[Iv] => Iv])])), lit(str("role")), con(strata.types.Value, [], 'Str', [case(Role, [[Iv] => Iv])])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("revoke"))])), [Team, Principal] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("team")), con(strata.types.Value, [], 'Str', [case(Team, [[Iv] => Iv])])), lit(str("principal")), con(strata.types.Value, [], 'Str', [case(Principal, [[Iv] => Iv])])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("add"))])), [Team, Principal] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("team")), con(strata.types.Value, [], 'Str', [case(Team, [[Iv] => Iv])])), lit(str("principal")), con(strata.types.Value, [], 'Str', [case(Principal, [[Iv] => Iv])])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("remove"))])), [Invitation, Address, Roles] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("invitation")), con(strata.types.Value, [], 'Str', [case(Invitation, [[Iv] => Iv])])), lit(str("address")), con(strata.types.Value, [], 'Str', [Address])), lit(str("action")), con(strata.types.Value, [], 'Str', [lit(str("invite"))])), [Setting, Level, Team, Value, ExpectedRevision] => app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), app(ref(std.map.insert, [str, adt(strata.types.Value, [])]), cmp(str), ref(std.map.empty, [str, adt(strata.types.Value, [])]), lit(str("setting")), con(strata.types.Value, [], 'Str', [case(Setting, [[Iv] => Iv])])), lit(str("level")), con(strata.types.Value, [], 'Str', [case(Level, [[] => lit(str("platform")), [] => lit(str("tenant")), [] => lit(str("team")), [] => lit(str("person"))])])), lit(str("team")), case(Team, [[] => con(strata.types.Value, [], 'Null', []), [Tm] => con(strata.types.Value, [], 'Str', [case(Tm, [[Iv] => Iv])])])), lit(str("value")), case(Value, [[] => con(strata.types.Value, [], 'Null', []), [Vl] => Vl]))]).
note $params_of :: doc("rust crates/kernel/src/holds.rs:216-271 holds::params_of -- The roles a change grants or takes away, and what it reads as parameters of a rule's condition. A change of a team's membership counts as a change of every role the team holds.").

def $pending_for :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Timestamp, []), [], array(adt(strata.types.HeldOperation, []))))).
$pending_for(Tenant, Principal, Now) := case(Tenant, [[_, _, _, _, _, Sch, _, _, _, _, _] => case(Sch, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Holds, _] => case(Holds, [[] => prim(arrEmpty(adt(strata.types.HeldOperation, [])), []), [M] => app(ref(std.array.filter, [adt(strata.types.HeldOperation, [])]), fn(_, H, adt(strata.types.HeldOperation, []), [], bool, case(H, [[_, _, Appr, _, Req, Obo, _, Exp, _, _, St, _, _, _, _] => prim(boolAnd, [prim(boolAnd, [prim(boolAnd, [app(app(eq(adt(strata.types.HoldState, [])), St), con(strata.types.HoldState, [], 'Pending', [])), case(app(app(cmp(adt(strata.types.Timestamp, [])), Now), Exp), [[] => lit(bool(true)), [] => lit(bool(true)), [] => lit(bool(false))])]), app(ref(strata.kernel.rules.holds_any), Tenant, con(strata.types.Principal, [], 'User', [Principal]), app(ref(std.set.singleton, [adt(strata.types.Grant, [])]), con(strata.types.Grant, [], 'Capability', [case(Appr, [[V] => V])])))]), prim(boolAnd, [prim(boolNot, [app(app(eq(adt(strata.types.PrincipalId, [])), Req), Principal)]), case(Obo, [[] => lit(bool(true)), [X] => prim(boolNot, [app(app(eq(adt(strata.types.PrincipalId, [])), X), Principal)])])])])])), app(ref(std.map.values, [adt(strata.types.HeldOperationId, []), adt(strata.types.HeldOperation, [])]), M))])])]).
note $pending_for :: doc("rust crates/kernel/src/holds.rs:967-989 holds::pending_for -- The holds a principal may decide now: pending, not expired, whose approver capability the principal holds, and that the principal neither filed nor is the person acted for. The list an approvals screen reads.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/holds.rs:907").
note $problems :: doc("rust crates/kernel/src/holds.rs:907-962 holds::problems [rules: loop-as-recursion, mut-threading] [loops: L920 for carries problems: array(str); exits exhausted] -- The problems of the hold rules a schema declares (D-8400): the key is the id, the label is there, the target exists, the condition checks as a truth value over the parameters of its target, and the approver is a capability that exists.").

def $refuse :: arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, []))))).
$refuse(Evidence, Kind, Rule, Message) := (Chk is app(ref(strata.kernel.intent.Check.fail), Rule, Message), app(ref(strata.kernel.intent.DomainError.with), app(ref(strata.kernel.intent.DomainError.new), Kind, Message), prim(arrPush(adt(strata.types.Check, [])), [Evidence, Chk]))).
note $refuse :: doc("rust crates/kernel/src/holds.rs:71-81 holds::refuse [rules: into-string-as-str] -- The error kind for each way a decision on a hold is refused is the one the requirement names; the rule of the failed check says which check.").

def $roles_touched :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.HeldChange, []), [], set(adt(strata.types.RoleId, [])))).
$roles_touched(Tenant, InvokeOperation(Operation, Inputs, IdempotencyKey)) :=
    ref(std.set.empty, [adt(strata.types.RoleId, [])]).
$roles_touched(Tenant, AssignRole(Principal, Role)) :=
    app(ref(std.set.singleton, [adt(strata.types.RoleId, [])]), Role).
$roles_touched(Tenant, RevokeRole(Principal, Role)) :=
    app(ref(std.set.singleton, [adt(strata.types.RoleId, [])]), Role).
$roles_touched(Tenant, AssignTeamRole(Team, Role)) :=
    app(ref(std.set.singleton, [adt(strata.types.RoleId, [])]), Role).
$roles_touched(Tenant, RevokeTeamRole(Team, Role)) :=
    app(ref(std.set.singleton, [adt(strata.types.RoleId, [])]), Role).
$roles_touched(Tenant, AddTeamMember(Team, Principal)) :=
    Sch is case(Tenant, [[_, _, _, _, _, S, _, _, _, _, _] => S]),
    Teams is case(Sch, [[_, _, _, _, T, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => T]),
    Found is case(Teams, [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Team)]),
    case(Found, [[] => ref(std.set.empty, [adt(strata.types.RoleId, [])]), [D] => case(D, [[_, _, _, Rs] => Rs])]).
$roles_touched(Tenant, RemoveTeamMember(Team, Principal)) :=
    Sch is case(Tenant, [[_, _, _, _, _, S, _, _, _, _, _] => S]),
    Teams is case(Sch, [[_, _, _, _, T, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => T]),
    Found is case(Teams, [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Team)]),
    case(Found, [[] => ref(std.set.empty, [adt(strata.types.RoleId, [])]), [D] => case(D, [[_, _, _, Rs] => Rs])]).
$roles_touched(Tenant, CreateInvitation(Invitation, Address, Roles)) :=
    Roles.
$roles_touched(Tenant, WriteSetting(Setting, Level, Team, Value, ExpectedRevision)) :=
    ref(std.set.empty, [adt(strata.types.RoleId, [])]).
note $roles_touched :: doc("rust crates/kernel/src/holds.rs:276-294 holds::roles_touched -- The roles of the tenant a change confers or takes away: the one it names, the ones an invitation offers, and the ones of the team a person joins or leaves. A rule whose target is one of these roles holds the change.").

def $rule_holding :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.types.HeldChange, []), [], option(adt(strata.types.HoldRule, []))))).
$rule_holding(Tenant, Ctx, Change) := case(Ctx, [[_, Pri, _, Now, _, _, _, _, _, _] => ( case(Pri, [[] => lit(bool(true)), [] => lit(bool(false)), [_] => lit(bool(false))]) -> con(std.Option, [adt(strata.types.HoldRule, [])], 'None', []) ; case(Tenant, [[_, _, _, _, _, Sch, _, _, _, _, _] => case(Sch, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Hr, _, _] => case(Hr, [[] => con(std.Option, [adt(strata.types.HoldRule, [])], 'None', []), [Rules] => prim(arrFold(adt(strata.types.HoldRule, []), option(adt(strata.types.HoldRule, []))), [app(ref(std.map.values, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), Rules), con(std.Option, [adt(strata.types.HoldRule, [])], 'None', []), fn(_, Acc, option(adt(strata.types.HoldRule, [])), [], arrow(adt(strata.types.HoldRule, []), [], option(adt(strata.types.HoldRule, []))), fn(_, R, adt(strata.types.HoldRule, []), [], option(adt(strata.types.HoldRule, [])), case(Acc, [[] => ( case(R, [[_, _, Tgt, When, _] => prim(boolAnd, [app(ref(strata.kernel.holds.names), Tgt, Tenant, Change), case(When, [[] => lit(bool(true)), [W] => prim(boolNot, [case(app(ref(strata.kernel.expr.eval), W, con(strata.kernel.expr.Env, [], 'Env', [con(std.Option, [adt(strata.types.Record, [])], 'None', []), con(std.Option, [adt(strata.types.Record, [])], 'None', []), con(std.Option, [adt(strata.types.Record, [])], 'None', []), app(ref(strata.kernel.holds.params_of), Change), Now, Pri, app(ref(strata.kernel.rules.roles_of), Tenant, Pri), con(std.Option, [adt(strata.kernel.rules.Lookup, [])], 'None', [])])), [[V] => case(V, [[] => lit(bool(false)), [B] => prim(boolNot, [B]), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]), [_] => lit(bool(false))])])])])]) -> con(std.Option, [adt(strata.types.HoldRule, [])], 'Some', [R]) ; con(std.Option, [adt(strata.types.HoldRule, [])], 'None', []) ), [_] => Acc])))])])])]) )]).
note $rule_holding :: doc("rust crates/kernel/src/holds.rs:314-345 holds::rule_holding -- The rule that holds `change` for the principal of `ctx`, if one does: the first by rule id whose target names the change and whose condition is not false. A condition that is null or cannot be evaluated holds the change: a hold fails closed.").

def $schema_transition :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.Check, [])), [], arrow(adt(strata.types.Output, []), [], adt(strata.types.TransitionResult, []))))).
$schema_transition(Tenant, Schema, Evidence, Output) := case(Tenant, [[TId, _, TRev, TNext, TEv, _, _, _, _, _, _] => con(strata.types.TransitionResult, [], 'TransitionResult', [con(strata.types.StateDelta, [], 'StateDelta', [TId, con(std.Option, [adt(strata.types.StateRevision, [])], 'Some', [TRev]), con(strata.types.StateRevision, [], 'StateRevision', [prim(u64AddChecked, [case(TRev, [[RV] => RV]), lit(u64(1))])]), TNext, TEv, prim(arrPush(adt(strata.types.DeltaOp, [])), [prim(arrEmpty(adt(strata.types.DeltaOp, [])), []), con(strata.types.DeltaOp, [], 'PutSchema', [Schema])])]), prim(arrEmpty(adt(strata.types.DomainEvent, [])), []), prim(arrEmpty(adt(strata.types.Effect, [])), []), Evidence, Output])]).
note $schema_transition :: doc("rust crates/kernel/src/holds.rs:414-434 holds::schema_transition -- A transition of the schema alone: one revision on, the schema replaced.").

def $text :: arrow(str, [], adt(strata.types.Value, [])).
$text(Value) :=
    con(strata.types.Value, [], 'Str', [Value]).
note $text :: doc("rust crates/kernel/src/holds.rs:210-212 holds::text").

def $witness :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.HeldChange, []), [], adt(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])]))).
$witness(Lookup, InvokeOperation(Operation, Inputs, Dx1)) := case(case(case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, _, _, _, _, _, _, _, _, Op0, _, _, _, _, _, _, _, _, _, _, _, _] => Op0]), [[] => con(std.Option, [adt(strata.types.TenantOperationDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])]), cmp(adt(strata.types.TenantOperationId, []))), M), Operation)]), [[] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [Od] => case(Od, [[_, _, _, _, Sb0, _, _, _] => case(Sb0, [[] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [Sj] => case(Sj, [[Ob3, Ip3, _] => case(app(app(app(ref(std.map.get, [str, adt(strata.types.Value, [])]), cmp(str)), Inputs), Ip3), [[] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [Vv] => case(Vv, [[] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [_] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [_] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [_] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [_] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])]), [Rid] => case(app(app(app(ref(strata.kernel.rules.Lookup.record), Lookup), Ob3), Rid), [[Rc3] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [case(Rc3, [[] => con(std.Option, [u64], 'None', []), [Rr] => con(std.Option, [u64], 'Some', [case(Rr, [[_, _, Vr, _, _, _, _] => Vr])])])]), [Ee3] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Err', [Ee3])]), [_] => con(strata.types.Result, [option(u64), adt(strata.types.DomainError, [])], 'Ok', [con(std.Option, [u64], 'None', [])])])])])])])]), [[Sv] => con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("operation"))), app(app(ref(strata.kernel.json.option, [adt(strata.types.TenantOperationDef, [])]), ref(strata.kernel.json.types.TenantOperationDef)), case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, _, _, _, _, _, _, _, _, Op0, _, _, _, _, _, _, _, _, _, _, _, _] => Op0]), [[] => con(std.Option, [adt(strata.types.TenantOperationDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])]), cmp(adt(strata.types.TenantOperationId, []))), M), Operation)])))), lit(str("subject"))), app(app(ref(strata.kernel.json.option, [u64]), ref(strata.kernel.json.u64)), Sv))])]), [Ee] => con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Err', [Ee])]).
$witness(Lookup, AssignRole(Pr1, Rl1)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("roles"))), app(app(ref(strata.kernel.json.option, [set(adt(strata.types.RoleId, []))]), app(ref(strata.kernel.json.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.json.types.RoleId))), app(app(app(ref(std.map.get, [adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))]), cmp(adt(strata.types.PrincipalId, []))), case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, _, M0, _, _, _, _] => M0])])), Pr1)))])]).
$witness(Lookup, RevokeRole(Pr2, Rl2)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("roles"))), app(app(ref(strata.kernel.json.option, [set(adt(strata.types.RoleId, []))]), app(ref(strata.kernel.json.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.json.types.RoleId))), app(app(app(ref(std.map.get, [adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))]), cmp(adt(strata.types.PrincipalId, []))), case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, _, M0, _, _, _, _] => M0])])), Pr2)))])]).
$witness(Lookup, AssignTeamRole(Tm1, Rl3)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("team"))), app(app(ref(strata.kernel.json.option, [adt(strata.types.TeamDef, [])]), ref(strata.kernel.json.types.TeamDef)), case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, Te0, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => Te0]), [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Tm1)])))])]).
$witness(Lookup, RevokeTeamRole(Tm2, Rl4)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("team"))), app(app(ref(strata.kernel.json.option, [adt(strata.types.TeamDef, [])]), ref(strata.kernel.json.types.TeamDef)), case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, Te0, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => Te0]), [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Tm2)])))])]).
$witness(Lookup, AddTeamMember(Tm3, Pr3)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("team"))), app(app(ref(strata.kernel.json.option, [adt(strata.types.TeamDef, [])]), ref(strata.kernel.json.types.TeamDef)), case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, Te0, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => Te0]), [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Tm3)])))])]).
$witness(Lookup, RemoveTeamMember(Tm4, Pr4)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("team"))), app(app(ref(strata.kernel.json.option, [adt(strata.types.TeamDef, [])]), ref(strata.kernel.json.types.TeamDef)), case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, Te0, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => Te0]), [[] => con(std.Option, [adt(strata.types.TeamDef, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.TeamId, []), adt(strata.types.TeamDef, [])]), cmp(adt(strata.types.TeamId, []))), M), Tm4)])))])]).
$witness(Lookup, CreateInvitation(Iv1, Ad1, Ro1)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [app(app(app(app(ref(std.map.insert, [str, adt(strata.types.Json, [])]), cmp(str)), ref(std.map.empty, [str, adt(strata.types.Json, [])])), lit(str("taken"))), app(ref(strata.kernel.json.bool), case(case(case(Lookup, [[Tn, _] => case(Tn, [[_, _, _, _, _, Sc0, _, _, _, _, _] => Sc0])]), [[_, _, _, _, _, Iv0, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => Iv0]), [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.InvitationId, []), adt(strata.types.InvitationDef, [])]), cmp(adt(strata.types.InvitationId, []))), M), Iv1)])))])]).
$witness(Lookup, WriteSetting(St1, Lv1, Tm5, Vl1, Ex1)) := con(strata.types.Result, [adt(strata.types.Json, []), adt(strata.types.DomainError, [])], 'Ok', [con(strata.types.Json, [], 'JObject', [ref(std.map.empty, [str, adt(strata.types.Json, [])])])]).
note $witness :: doc("rust crates/kernel/src/holds.rs:355-391 holds::witness -- The state `change` reads, as the hash of the hold records it: what the roles of a person or a team are, what the operation is and the version of the record it acts on, and nothing the change itself checks (a setting write carries the revision it read in its own fields, and the store refuses it when that has moved, which is a stale hold when it is applied).").

