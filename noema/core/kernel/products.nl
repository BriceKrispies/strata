module strata.kernel.products.

def $BUNDLE_INSTALL :: arrow(unit, [], str).
$BUNDLE_INSTALL(Unit) := hole(str, "crates/kernel/src/products.rs:248").
note $BUNDLE_INSTALL :: doc("rust crates/kernel/src/products.rs:248-248 products::BUNDLE_INSTALL [rules: const-as-unit-arrow] -- The capability a change needs when it carries a product record (CT-236, CT-836). The owner holds it; a principal that only manages the schema does not, so such a principal cannot make a change look like the install, upgrade or removal of a product.").

def $STAGING_ROLE_SUFFIX :: arrow(unit, [], str).
$STAGING_ROLE_SUFFIX(Unit) := hole(str, "crates/kernel/src/products.rs:348").
note $STAGING_ROLE_SUFFIX :: doc("rust crates/kernel/src/products.rs:348-348 products::STAGING_ROLE_SUFFIX [rules: const-as-unit-arrow] -- The suffix of the reserved role a product's staged upgrade defines, `<product>__staging` (D-DS-16, WG-5472). It holds no permission and nobody holds it; `assign-role` refuses it.").

def $apply :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/products.rs:28").
note $apply :: doc("rust crates/kernel/src/products.rs:28-50 products::apply [rules: mut-threading] -- Apply [`SchemaChange::RecordProduct`] or [`SchemaChange::RemoveProduct`] to a working copy and describe it. Recording a product that is installed replaces its record; removing the record of a product that is not installed is refused.").

def $entity :: arrow(adt(strata.types.EntityKind, []), [], arrow(str, [], array(adt(strata.types.EntityRef, [])))).
$entity(Kind, Id) := hole(array(adt(strata.types.EntityRef, [])), "crates/kernel/src/products.rs:258").
note $entity :: doc("rust crates/kernel/src/products.rs:258-263 products::entity [rules: into-string-as-str]").

def $exists :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.EntityRef, []), [], option(bool))).
$exists(Schema, Entity) := hole(option(bool), "crates/kernel/src/products.rs:80").
note $exists :: doc("rust crates/kernel/src/products.rs:80-165 products::exists -- Whether the entity exists in the schema; `None` for a segment, which the schema does not hold and which is not checked.").

def $foreign_change :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], option(str))).
$foreign_change(Schema, Changes) := hole(option(str), "crates/kernel/src/products.rs:362").
note $foreign_change :: doc("rust crates/kernel/src/products.rs:362-398 products::foreign_change -- The first reason `changes` alter an entity of an installed product from outside it, or `None` (D-6582, INT-1582). A change comes through a product when it carries, in the same change, the record of that product at a version other than the installed one (the recorded upgrade path: the record names the product's id and its new version) or the removal of that product. A record that repeats the installed version is no upgrade, so it replaces nothing. The change is judged against the schema before it, so an entity that the change itself creates is not owned yet.").

def $get :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ProductId, []), [], option(adt(strata.types.InstalledProduct, [])))).
$get(Schema, Id) := hole(option(adt(strata.types.InstalledProduct, [])), "crates/kernel/src/products.rs:63").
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
$is_staging_role(Role) := hole(bool, "crates/kernel/src/products.rs:351").
note $is_staging_role :: doc("rust crates/kernel/src/products.rs:351-353 products::is_staging_role -- Whether a role name is the reserved staging role of some product.").

def $ledger_limit_id :: arrow(adt(strata.types.LedgerUnit, []), [], arrow(option(adt(strata.types.LedgerOwner, [])), [], arrow(option(adt(strata.types.LedgerScope, [])), [], str))).
$ledger_limit_id(Unit, Owner, Scope) := (OwnerText is case(Owner, [[] => lit(str("")), [O] => case(O, [[P] => prim(strAppend, [lit(str("principal:")), case(P, [[S] => S])]), [Pl] => prim(strAppend, [lit(str("pool:")), case(Pl, [[S] => S])])])]), (ScopeText is case(Scope, [[] => lit(str("")), [S] => case(S, [[V] => V])]), prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [case(Unit, [[V] => V]), lit(str("#"))]), OwnerText]), lit(str("#"))]), ScopeText]))).
note $ledger_limit_id :: doc("rust crates/kernel/src/products.rs:171-183 products::ledger_limit_id -- The id an ownership record gives a ledger limit, which has none of its own: its unit, then `#` and its owner (`principal:<id>`, `pool:<name>`, or nothing for the limit of every account), then `#` and its scope. It begins with the unit, so it is in the namespace of the product that declares the unit (D-6582).").

def $ledger_limit_ref :: arrow(str, [], option(adt(strata.types.LedgerDefinitionRef, []))).
$ledger_limit_ref(Id) := hole(option(adt(strata.types.LedgerDefinitionRef, [])), "crates/kernel/src/products.rs:186").
note $ledger_limit_ref :: doc("rust crates/kernel/src/products.rs:186-206 products::ledger_limit_ref -- The limit a [`ledger_limit_id`] names, or `None` for a text it did not write.").

def $list :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.types.InstalledProduct, []))).
$list(Schema) := hole(array(adt(strata.types.InstalledProduct, [])), "crates/kernel/src/products.rs:53").
note $list :: doc("rust crates/kernel/src/products.rs:53-60 products::list -- The installed products of a schema, in product-id order.").

def $owner_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.EntityKind, []), [], arrow(str, [], option(adt(strata.types.ProductId, []))))).
$owner_of(Schema, Kind, Id) := hole(option(adt(strata.types.ProductId, [])), "crates/kernel/src/products.rs:71").
note $owner_of :: doc("rust crates/kernel/src/products.rs:71-76 products::owner_of -- The product that owns an entity, if one does.").

def $problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(str), [], array(str))).
$problems(Schema, Problems) := hole(array(str), "crates/kernel/src/products.rs:210").
note $problems :: doc("rust crates/kernel/src/products.rs:210-243 products::problems [rules: mut-threading] -- The problems of the product records of a schema (D-6582): each is stored under its own product id, every entity it owns that the kernel holds exists, and no entity has two owners.").

def $touched :: arrow(adt(strata.types.SchemaChange, []), [], array(adt(strata.types.EntityRef, []))).
$touched(Change) := hole(array(adt(strata.types.EntityRef, [])), "crates/kernel/src/products.rs:269").
note $touched :: doc("rust crates/kernel/src/products.rs:269-344 products::touched -- The entity a schema change alters or removes, as an ownership record names it; none for a change of a product record. A change of a field, a constraint, a unique constraint or a declaration of an object type alters that object type (INT-1582, D-6582): a product owns its record type whole, so a tenant does not add a field to it either.").

