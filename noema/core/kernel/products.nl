module strata.kernel.products.

def $BUNDLE_INSTALL :: arrow(unit, [], str).
$BUNDLE_INSTALL(Unit) := lit(str("bundle-install")).
note $BUNDLE_INSTALL :: doc("rust crates/kernel/src/products.rs:248-248 products::BUNDLE_INSTALL [rules: const-as-unit-arrow] -- The capability a change needs when it carries a product record (CT-236, CT-836). The owner holds it; a principal that only manages the schema does not, so such a principal cannot make a change look like the install, upgrade or removal of a product.").

def $STAGING_ROLE_SUFFIX :: arrow(unit, [], str).
$STAGING_ROLE_SUFFIX(Unit) := lit(str("__staging")).
note $STAGING_ROLE_SUFFIX :: doc("rust crates/kernel/src/products.rs:348-348 products::STAGING_ROLE_SUFFIX [rules: const-as-unit-arrow] -- The suffix of the reserved role a product's staged upgrade defines, `<product>__staging` (D-DS-16, WG-5472). It holds no permission and nobody holds it; `assign-role` refuses it.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/products.rs:28").
note $apply :: doc("rust crates/kernel/src/products.rs:28-50 products::apply [rules: mut-threading] -- Apply [`SchemaChange::RecordProduct`] or [`SchemaChange::RemoveProduct`] to a working copy and describe it. Recording a product that is installed replaces its record; removing the record of a product that is not installed is refused.").

def $entity :: arrow(adt(strata.types.EntityKind, []), [], arrow(str, [], array(adt(strata.types.EntityRef, [])))).
$entity(Kind, Id) := prim(arrPush(adt(strata.types.EntityRef, [])), [prim(arrEmpty(adt(strata.types.EntityRef, [])), []), con(strata.types.EntityRef, [], 'EntityRef', [Kind, Id])]).
note $entity :: doc("rust crates/kernel/src/products.rs:258-263 products::entity [rules: into-string-as-str]").

def $exists :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.EntityRef, []), [], option(bool))).
$exists(Schema, EntityRef(Object(), Id)) := case(Schema, [[_, Objs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [app(app(app(ref(std.map.has, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), con(strata.types.ObjectTypeId, [], 'ObjectTypeId', [Id]))])]).
$exists(Schema, EntityRef(Role(), Id)) := case(Schema, [[_, _, Roles, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [app(app(app(ref(std.map.has, [adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])]), cmp(adt(strata.types.RoleId, []))), Roles), con(strata.types.RoleId, [], 'RoleId', [Id]))])]).
$exists(Schema, EntityRef(Capability(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, Caps, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Caps, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])]), cmp(adt(strata.types.CapabilityName, []))), M), con(strata.types.CapabilityName, [], 'CapabilityName', [Id]))])])]).
$exists(Schema, EntityRef(Policy(), Id)) := case(Schema, [[_, _, _, _, _, _, Pols, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [app(app(app(ref(std.map.has, [adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])]), cmp(adt(strata.types.PolicyId, []))), Pols), con(strata.types.PolicyId, [], 'PolicyId', [Id]))])]).
$exists(Schema, EntityRef(Workflow(), Id)) := case(Schema, [[_, _, _, _, _, _, _, Wfs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [app(app(app(ref(std.map.has, [adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])]), cmp(adt(strata.types.WorkflowId, []))), Wfs), con(strata.types.WorkflowId, [], 'WorkflowId', [Id]))])]).
$exists(Schema, EntityRef(Query(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, Qs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [app(app(app(ref(std.map.has, [adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])]), cmp(adt(strata.types.QueryId, []))), Qs), con(strata.types.QueryId, [], 'QueryId', [Id]))])]).
$exists(Schema, EntityRef(View(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, Vws, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [app(app(app(ref(std.map.has, [adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])]), cmp(adt(strata.types.ViewId, []))), Vws), con(strata.types.ViewId, [], 'ViewId', [Id]))])]).
$exists(Schema, EntityRef(Segment(), _)) := con(std.Option, [bool], 'None', []).
$exists(Schema, EntityRef(Setting(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, Sets, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Sets, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])]), cmp(adt(strata.types.SettingId, []))), M), con(strata.types.SettingId, [], 'SettingId', [Id]))])])]).
$exists(Schema, EntityRef(LedgerUnit(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Ledg, [[] => lit(bool(false)), [D] => case(D, [[Us, _, _] => app(app(app(ref(std.map.has, [adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])]), cmp(adt(strata.types.LedgerUnit, []))), Us), con(strata.types.LedgerUnit, [], 'LedgerUnit', [Id]))])])])]).
$exists(Schema, EntityRef(LedgerPool(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Ledg, [[] => lit(bool(false)), [D] => case(D, [[_, Ps, _] => app(app(app(ref(std.map.has, [adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])]), cmp(adt(strata.types.LedgerPoolName, []))), Ps), con(strata.types.LedgerPoolName, [], 'LedgerPoolName', [Id]))])])])]).
$exists(Schema, EntityRef(LedgerLimit(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Ledg, _, _, _, _, _, _, _, _, _] => case(app(ref(strata.kernel.products.ledger_limit_ref), Id), [[] => con(std.Option, [bool], 'Some', [lit(bool(false))]), [R] => case(R, [[_] => con(std.Option, [bool], 'Some', [lit(bool(false))]), [_] => con(std.Option, [bool], 'Some', [lit(bool(false))]), [LU, LO, LS] => case(LO, [[] => (SC is case(LS, [[] => lit(str("")), [V] => case(V, [[X] => X])]), Pred is fn(_, L, adt(strata.types.LedgerLimit, []), [], bool, case(L, [[LLU, LLO, _, _, _, _, LLS, _] => prim(boolAnd, [app(app(eq(adt(strata.types.LedgerUnit, [])), LLU), LU), prim(boolAnd, [case(LLO, [[] => lit(bool(true)), [_] => lit(bool(false))]), prim(strEq, [case(LLS, [[] => lit(str("")), [V2] => case(V2, [[X2] => X2])]), SC])])])])), con(std.Option, [bool], 'Some', [case(Ledg, [[] => lit(bool(false)), [D] => case(D, [[_, _, Ls] => app(app(ref(std.array.any, [adt(strata.types.LedgerLimit, [])]), Pred), Ls)])])])), [_] => con(std.Option, [bool], 'None', [])])])])]).
$exists(Schema, EntityRef(MailTemplate(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Mails, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Mails, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])]), cmp(adt(strata.types.TemplateId, []))), M), con(strata.types.TemplateId, [], 'TemplateId', [Id]))])])]).
$exists(Schema, EntityRef(NoticeTemplate(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Notes, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Notes, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])]), cmp(adt(strata.types.TemplateId, []))), M), con(strata.types.TemplateId, [], 'TemplateId', [Id]))])])]).
$exists(Schema, EntityRef(Token(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Toks, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Toks, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [str, adt(strata.types.TokenDecl, [])]), cmp(str)), M), Id)])])]).
$exists(Schema, EntityRef(Trigger(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, Trigs, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Trigs, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, [])]), cmp(adt(strata.types.TriggerId, []))), M), con(strata.types.TriggerId, [], 'TriggerId', [Id]))])])]).
$exists(Schema, EntityRef(Automation(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, Autos, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Autos, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, [])]), cmp(adt(strata.types.WorkflowId, []))), M), con(strata.types.WorkflowId, [], 'WorkflowId', [Id]))])])]).
$exists(Schema, EntityRef(Operation(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, Ops, _, _, _, _, _, _, _, _, _, _, _, _] => con(std.Option, [bool], 'Some', [case(Ops, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])]), cmp(adt(strata.types.TenantOperationId, []))), M), con(strata.types.TenantOperationId, [], 'TenantOperationId', [Id]))])])]).
$exists(Schema, EntityRef(UiElement(), Id)) := con(std.Option, [bool], 'Some', [case(app(app(ref(strata.kernel.ui.element), Schema), Id), [[] => lit(bool(false)), [_] => lit(bool(true))])]).
$exists(Schema, EntityRef(HoldRule(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, HoldRs, _, _] => con(std.Option, [bool], 'Some', [case(HoldRs, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])]), cmp(adt(strata.types.HoldRuleId, []))), M), con(strata.types.HoldRuleId, [], 'HoldRuleId', [Id]))])])]).
$exists(Schema, EntityRef(Separation(), Id)) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Seps] => con(std.Option, [bool], 'Some', [case(Seps, [[] => lit(bool(false)), [M] => app(app(app(ref(std.map.has, [adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])]), cmp(adt(strata.types.SeparationId, []))), M), con(strata.types.SeparationId, [], 'SeparationId', [Id]))])])]).
note $exists :: doc("rust crates/kernel/src/products.rs:80-165 products::exists -- Whether the entity exists in the schema; `None` for a segment, which the schema does not hold and which is not checked.").

def $foreign_change :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], option(str))).
$foreign_change(Schema, Changes) := hole(option(str), "crates/kernel/src/products.rs:362").
note $foreign_change :: doc("rust crates/kernel/src/products.rs:362-398 products::foreign_change [rules: loop-as-recursion] [loops: L364 for carries passing: set(adt(strata.types.ProductId, [])); exits exhausted, return | L384 for carries nothing; exits exhausted, return | L385 for (nested 1) carries nothing; exits exhausted, return] -- The first reason `changes` alter an entity of an installed product from outside it, or `None` (D-6582, INT-1582). A change comes through a product when it carries, in the same change, the record of that product at a version other than the installed one (the recorded upgrade path: the record names the product's id and its new version) or the removal of that product. A record that repeats the installed version is no upgrade, so it replaces nothing. The change is judged against the schema before it, so an entity that the change itself creates is not owned yet.").

def $get :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ProductId, []), [], option(adt(strata.types.InstalledProduct, [])))).
$get(Schema, Id) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Prods, _, _, _, _, _] => case(Prods, [[] => con(std.Option, [adt(strata.types.InstalledProduct, [])], 'None', []), [M] => app(app(app(ref(std.map.get, [adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, [])]), cmp(adt(strata.types.ProductId, []))), M), Id)])]).
note $get :: doc("rust crates/kernel/src/products.rs:63-68 products::get -- One installed product, by id.").

def $is_product_change :: arrow(adt(strata.types.SchemaChange, []), [], bool).
$is_product_change(DefineObject(Id, Label)) := lit(bool(false)).
$is_product_change(DefineField(Object, Field)) := lit(bool(false)).
$is_product_change(DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := lit(bool(false)).
$is_product_change(RemoveField(Object, Field)) := lit(bool(false)).
$is_product_change(DefineConstraint(Object, Constraint)) := lit(bool(false)).
$is_product_change(RemoveConstraint(Object, Constraint)) := lit(bool(false)).
$is_product_change(DefineRole(Value)) := lit(bool(false)).
$is_product_change(DefineRolePermissions(Role, Permissions)) := lit(bool(false)).
$is_product_change(DefinePolicy(Value)) := lit(bool(false)).
$is_product_change(RemovePolicy(Value)) := lit(bool(false)).
$is_product_change(DefineWorkflow(Value)) := lit(bool(false)).
$is_product_change(RemoveWorkflow(Value)) := lit(bool(false)).
$is_product_change(DefineQuery(Value)) := lit(bool(false)).
$is_product_change(RemoveQuery(Value)) := lit(bool(false)).
$is_product_change(DefineView(Value)) := lit(bool(false)).
$is_product_change(RemoveView(Value)) := lit(bool(false)).
$is_product_change(DefineTrigger(Value)) := lit(bool(false)).
$is_product_change(RemoveTrigger(Value)) := lit(bool(false)).
$is_product_change(DefineAutomation(Value)) := lit(bool(false)).
$is_product_change(RemoveAutomation(Value)) := lit(bool(false)).
$is_product_change(DefineOperation(Value)) := lit(bool(false)).
$is_product_change(RemoveOperation(Value)) := lit(bool(false)).
$is_product_change(DefineUnique(Object, Unique)) := lit(bool(false)).
$is_product_change(RemoveUnique(Object, Unique)) := lit(bool(false)).
$is_product_change(DefineSetting(Value)) := lit(bool(false)).
$is_product_change(RemoveSetting(Value)) := lit(bool(false)).
$is_product_change(DefineCapability(Value)) := lit(bool(false)).
$is_product_change(RemoveCapability(Value)) := lit(bool(false)).
$is_product_change(DeclareLedgerUnit(Value)) := lit(bool(false)).
$is_product_change(DeclareLedgerPool(Value)) := lit(bool(false)).
$is_product_change(SetLedgerLimit(Value)) := lit(bool(false)).
$is_product_change(RemoveLedgerDefinition(Value)) := lit(bool(false)).
$is_product_change(SetRetention(Object, Retention)) := lit(bool(false)).
$is_product_change(ClearRetention(Object)) := lit(bool(false)).
$is_product_change(SetPublication(Object, Publication)) := lit(bool(false)).
$is_product_change(ClearPublication(Object)) := lit(bool(false)).
$is_product_change(SetLanguageField(Object, Field)) := lit(bool(false)).
$is_product_change(ClearLanguageField(Object)) := lit(bool(false)).
$is_product_change(SetTranslationGroup(Object, Field)) := lit(bool(false)).
$is_product_change(ClearTranslationGroup(Object)) := lit(bool(false)).
$is_product_change(RemoveObject(Id, DeleteRecords)) := lit(bool(false)).
$is_product_change(RemoveRole(Value)) := lit(bool(false)).
$is_product_change(DefineMailTemplate(Value)) := lit(bool(false)).
$is_product_change(RemoveMailTemplate(Value)) := lit(bool(false)).
$is_product_change(DefineNoticeTemplate(Value)) := lit(bool(false)).
$is_product_change(RemoveNoticeTemplate(Value)) := lit(bool(false)).
$is_product_change(DefineToken(Value)) := lit(bool(false)).
$is_product_change(RemoveToken(Value)) := lit(bool(false)).
$is_product_change(RecordProduct(Value)) := lit(bool(true)).
$is_product_change(RemoveProduct(Value)) := lit(bool(true)).
$is_product_change(SetSearchable(Object, Fields)) := lit(bool(false)).
$is_product_change(ClearSearchable(Object)) := lit(bool(false)).
$is_product_change(SetAppendOnly(Object)) := lit(bool(false)).
$is_product_change(RenameField(Object, From, To)) := lit(bool(false)).
$is_product_change(MoveField(Object, Field, Via, ToField)) := lit(bool(false)).
$is_product_change(RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := lit(bool(false)).
$is_product_change(DefineUiElement(Id, Element)) := lit(bool(false)).
$is_product_change(RemoveUiElement(Value)) := lit(bool(false)).
$is_product_change(DefineHoldRule(Value)) := lit(bool(false)).
$is_product_change(RemoveHoldRule(Value)) := lit(bool(false)).
$is_product_change(DefineSeparation(Value)) := lit(bool(false)).
$is_product_change(RemoveSeparation(Value)) := lit(bool(false)).
note $is_product_change :: doc("rust crates/kernel/src/products.rs:251-256 products::is_product_change -- Whether `change` writes or removes the record of a product.").

def $is_staging_role :: arrow(str, [], bool).
$is_staging_role(Role) := app(app(ref(std.str.ends_with), Role), app(ref(strata.kernel.products.STAGING_ROLE_SUFFIX), lit(unit))).
note $is_staging_role :: doc("rust crates/kernel/src/products.rs:351-353 products::is_staging_role -- Whether a role name is the reserved staging role of some product.").

def $ledger_limit_id :: arrow(adt(strata.types.LedgerUnit, []), [], arrow(option(adt(strata.types.LedgerOwner, [])), [], arrow(option(adt(strata.types.LedgerScope, [])), [], str))).
$ledger_limit_id(Unit, Owner, Scope) := (OwnerText is case(Owner, [[] => lit(str("")), [O] => case(O, [[P] => prim(strAppend, [lit(str("principal:")), case(P, [[S] => S])]), [Pl] => prim(strAppend, [lit(str("pool:")), case(Pl, [[S] => S])])])]), (ScopeText is case(Scope, [[] => lit(str("")), [S] => case(S, [[V] => V])]), prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [case(Unit, [[V] => V]), lit(str("#"))]), OwnerText]), lit(str("#"))]), ScopeText]))).
note $ledger_limit_id :: doc("rust crates/kernel/src/products.rs:171-183 products::ledger_limit_id -- The id an ownership record gives a ledger limit, which has none of its own: its unit, then `#` and its owner (`principal:<id>`, `pool:<name>`, or nothing for the limit of every account), then `#` and its scope. It begins with the unit, so it is in the namespace of the product that declares the unit (D-6582).").

def $ledger_limit_ref :: arrow(str, [], option(adt(strata.types.LedgerDefinitionRef, []))).
$ledger_limit_ref(Id) := hole(option(adt(strata.types.LedgerDefinitionRef, [])), "crates/kernel/src/products.rs:186").
note $ledger_limit_ref :: doc("rust crates/kernel/src/products.rs:186-206 products::ledger_limit_ref -- The limit a [`ledger_limit_id`] names, or `None` for a text it did not write.").

def $list :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.InstalledProduct, []))).
$list(Schema) := case(Schema, [[_, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, Prods, _, _, _, _, _] => case(Prods, [[] => prim(arrEmpty(adt(strata.types.InstalledProduct, [])), []), [M] => app(ref(std.map.values, [adt(strata.types.ProductId, []), adt(strata.types.InstalledProduct, [])]), M)])]).
note $list :: doc("rust crates/kernel/src/products.rs:53-60 products::list -- The installed products of a schema, in product-id order.").

def $owner_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.EntityKind, []), [], arrow(str, [], option(adt(strata.types.ProductId, []))))).
$owner_of(Schema, Kind, Id) := prim(arrFold(adt(strata.types.InstalledProduct, []), option(adt(strata.types.ProductId, []))), [app(ref(strata.kernel.products.list), Schema), con(std.Option, [adt(strata.types.ProductId, [])], 'None', []), fn(_, Acc, option(adt(strata.types.ProductId, [])), [], arrow(adt(strata.types.InstalledProduct, []), [], option(adt(strata.types.ProductId, []))), fn(_, Pr, adt(strata.types.InstalledProduct, []), [], option(adt(strata.types.ProductId, [])), case(Pr, [[PId, _, _, OwnsV, _] => case(Acc, [[] => ( app(app(ref(std.array.any, [adt(strata.types.EntityRef, [])]), fn(_, E, adt(strata.types.EntityRef, []), [], bool, case(E, [[EK2, EI] => prim(boolAnd, [app(app(eq(adt(strata.types.EntityKind, [])), EK2), Kind), prim(strEq, [EI, Id])])]))), OwnsV) -> con(std.Option, [adt(strata.types.ProductId, [])], 'Some', [PId]) ; con(std.Option, [adt(strata.types.ProductId, [])], 'None', []) ), [X] => Acc])])))]).
note $owner_of :: doc("rust crates/kernel/src/products.rs:71-76 products::owner_of -- The product that owns an entity, if one does.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/products.rs:210").
note $problems :: doc("rust crates/kernel/src/products.rs:210-243 products::problems [rules: loop-as-recursion, mut-threading] [loops: L216 for carries problems: array(str), owners: map(tuple(str, str), adt(strata.types.ProductId, [])), reported: set(tuple(str, str)); exits exhausted | L224 for (nested 1) carries problems: array(str), owners: map(tuple(str, str), adt(strata.types.ProductId, [])), reported: set(tuple(str, str)); exits exhausted] -- The problems of the product records of a schema (D-6582): each is stored under its own product id, every entity it owns that the kernel holds exists, and no entity has two owners.").

def $touched :: arrow(adt(strata.types.SchemaChange, []), [], array(adt(strata.types.EntityRef, []))).
$touched(DefineObject(Id, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Id, [[V] => V])).
$touched(DefineField(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(DefineRelationship(Obj, _, _, _, _, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(RemoveField(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(DefineConstraint(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(RemoveConstraint(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(DefineRole(Value)) := case(Value, [[I, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Role', [])), case(I, [[V] => V]))]).
$touched(DefineRolePermissions(Rid, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Role', [])), case(Rid, [[V] => V])).
$touched(DefinePolicy(Value)) := case(Value, [[I, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Policy', [])), case(I, [[V] => V]))]).
$touched(RemovePolicy(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Policy', [])), case(Id, [[V] => V])).
$touched(DefineWorkflow(Value)) := case(Value, [[I, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Workflow', [])), case(I, [[V] => V]))]).
$touched(RemoveWorkflow(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Workflow', [])), case(Id, [[V] => V])).
$touched(DefineQuery(Value)) := case(Value, [[I, _, _, _, _, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Query', [])), case(I, [[V] => V]))]).
$touched(RemoveQuery(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Query', [])), case(Id, [[V] => V])).
$touched(DefineView(Value)) := case(Value, [[I, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'View', [])), case(I, [[V] => V]))]).
$touched(RemoveView(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'View', [])), case(Id, [[V] => V])).
$touched(DefineTrigger(Value)) := case(Value, [[I, _, _, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Trigger', [])), case(I, [[V] => V]))]).
$touched(RemoveTrigger(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Trigger', [])), case(Id, [[V] => V])).
$touched(DefineAutomation(Value)) := case(Value, [[I, _, _, _, _, _, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Automation', [])), case(I, [[V] => V]))]).
$touched(RemoveAutomation(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Automation', [])), case(Id, [[V] => V])).
$touched(DefineOperation(Value)) := case(Value, [[I, _, _, _, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Operation', [])), case(I, [[V] => V]))]).
$touched(RemoveOperation(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Operation', [])), case(Id, [[V] => V])).
$touched(DefineUnique(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(RemoveUnique(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(DefineSetting(Value)) := case(Value, [[I, _, _, _, _, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Setting', [])), case(I, [[V] => V]))]).
$touched(RemoveSetting(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Setting', [])), case(Id, [[V] => V])).
$touched(DefineCapability(Value)) := case(Value, [[I, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Capability', [])), case(I, [[V] => V]))]).
$touched(RemoveCapability(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Capability', [])), case(Id, [[V] => V])).
$touched(DeclareLedgerUnit(Value)) := case(Value, [[I, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'LedgerUnit', [])), case(I, [[V] => V]))]).
$touched(DeclareLedgerPool(Value)) := case(Value, [[I, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'LedgerPool', [])), case(I, [[V] => V]))]).
$touched(SetLedgerLimit(Value)) := case(Value, [[U, O, _, _, _, _, S, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'LedgerLimit', [])), app(app(app(ref(strata.kernel.products.ledger_limit_id), U), O), S))]).
$touched(RemoveLedgerDefinition(Value)) := case(Value, [[U] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'LedgerUnit', [])), case(U, [[V] => V])), [P] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'LedgerPool', [])), case(P, [[V] => V])), [U2, O2, S2] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'LedgerLimit', [])), app(app(app(ref(strata.kernel.products.ledger_limit_id), U2), O2), S2))]).
$touched(SetRetention(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(ClearRetention(Obj)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(SetPublication(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(ClearPublication(Obj)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(SetLanguageField(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(ClearLanguageField(Obj)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(SetTranslationGroup(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(ClearTranslationGroup(Obj)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(RemoveObject(Id, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Id, [[V] => V])).
$touched(RemoveRole(Rid)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Role', [])), case(Rid, [[V] => V])).
$touched(DefineMailTemplate(Value)) := case(Value, [[I, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'MailTemplate', [])), case(I, [[V] => V]))]).
$touched(RemoveMailTemplate(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'MailTemplate', [])), case(Id, [[V] => V])).
$touched(DefineNoticeTemplate(Value)) := case(Value, [[I, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'NoticeTemplate', [])), case(I, [[V] => V]))]).
$touched(RemoveNoticeTemplate(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'NoticeTemplate', [])), case(Id, [[V] => V])).
$touched(DefineToken(Value)) := case(Value, [[N, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Token', [])), N)]).
$touched(RemoveToken(Name)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Token', [])), Name).
$touched(RecordProduct(_)) := prim(arrEmpty(adt(strata.types.EntityRef, [])), []).
$touched(RemoveProduct(_)) := prim(arrEmpty(adt(strata.types.EntityRef, [])), []).
$touched(SetSearchable(Obj, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(ClearSearchable(Obj)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(SetAppendOnly(Obj)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(RenameField(Obj, _, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(MoveField(Obj, _, _, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(RetypeField(Obj, _, _, _, _, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Object', [])), case(Obj, [[V] => V])).
$touched(DefineUiElement(Id, _)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'UiElement', [])), Id).
$touched(RemoveUiElement(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'UiElement', [])), Id).
$touched(DefineHoldRule(Value)) := case(Value, [[I, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'HoldRule', [])), case(I, [[V] => V]))]).
$touched(RemoveHoldRule(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'HoldRule', [])), case(Id, [[V] => V])).
$touched(DefineSeparation(Value)) := case(Value, [[I, _, _, _, _] => app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Separation', [])), case(I, [[V] => V]))]).
$touched(RemoveSeparation(Id)) := app(app(ref(strata.kernel.products.entity), con(strata.types.EntityKind, [], 'Separation', [])), case(Id, [[V] => V])).
note $touched :: doc("rust crates/kernel/src/products.rs:269-344 products::touched -- The entity a schema change alters or removes, as an ownership record names it; none for a change of a product record. A change of a field, a constraint, a unique constraint or a declaration of an object type alters that object type (INT-1582, D-6582): a product owns its record type whole, so a tenant does not add a field to it either.").

