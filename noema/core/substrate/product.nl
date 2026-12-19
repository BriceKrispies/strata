module strata.substrate.product.

type $BundleErrorKind :: InvalidBundle() | Invalid() | Conflict() | NotFound() | FinalStageTooLarge() | InProgress() | BaseMoved().
derive $BundleErrorKind :: [eq].
note $BundleErrorKind :: doc("rust crates/substrate/src/product.rs:86 product::BundleErrorKind -- Which contract error a bundle problem is.").
type $BundleError :: BundleError(kind: adt(strata.substrate.product.BundleErrorKind, []), message: str).
derive $BundleError :: [eq].
note $BundleError :: doc("rust crates/substrate/src/product.rs:112 product::BundleError -- A bundle that cannot be read or installed, and why.").
type $PlatformRange :: PlatformRange(min: str, below: option(str)).
derive $PlatformRange :: [eq].
note $PlatformRange :: doc("rust crates/substrate/src/product.rs:159 product::PlatformRange -- The platform releases a bundle is written for: from `min` up to, and excluding, `below` (`platform-compat`, D-6583).").
type $Unbuilt :: Unbuilt(section: str, entries: int).
derive $Unbuilt :: [eq].
note $Unbuilt :: doc("rust crates/substrate/src/product.rs:168 product::Unbuilt -- A section, or a declaration inside a section, that the bundle fills and the kernel cannot take yet. `section` is the section (`segments`).").
type $ProductBundle :: ProductBundle(name: str, version: str, product: option(str), platform: option(adt(strata.substrate.product.PlatformRange, [])), objects: map(adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])), roles: map(adt(strata.types.RoleId, []), adt(strata.types.RoleDef, [])), role_permissions: map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))), policies: map(adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])), queries: map(adt(strata.types.QueryId, []), adt(strata.types.QueryDef, [])), views: map(adt(strata.types.ViewId, []), adt(strata.types.ViewDef, [])), workflows: map(adt(strata.types.WorkflowId, []), adt(strata.types.WorkflowDef, [])), mail_templates: map(adt(strata.types.TemplateId, []), adt(strata.types.MailTemplateDecl, [])), notice_templates: map(adt(strata.types.TemplateId, []), adt(strata.types.NoticeTemplateDecl, [])), tokens: map(str, adt(strata.types.TokenDecl, [])), triggers: map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, [])), automations: map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, [])), operations: map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, [])), holds: map(adt(strata.types.HoldRuleId, []), adt(strata.types.HoldRule, [])), separations: map(adt(strata.types.SeparationId, []), adt(strata.types.SeparationDef, [])), capabilities: map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])), settings: map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), ledger_units: map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])), ledger_pools: map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])), ledger_limits: map(str, adt(strata.types.LedgerLimit, [])), segments: map(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, [])), event_kinds: set(str), ui: map(str, adt(strata.types.UiElement, [])), unbuilt: array(adt(strata.substrate.product.Unbuilt, []))).
note $ProductBundle :: doc("rust crates/substrate/src/product.rs:177 product::ProductBundle -- A tenant bundle of a product (`tenant-bundle`): the sections the kernel can install are typed kernel values; the others are only counted in [`ProductBundle::unbuilt`].").
type $OwnedEntity :: OwnedEntity(kind: str, id: str).
derive $OwnedEntity :: [eq, cmp].
note $OwnedEntity :: doc("rust crates/substrate/src/product.rs:227 product::OwnedEntity -- One entity a product owns, as the tenant catalogue records it (`entity-ref`). `kind` is a value of `entity-kind`.").
type $InstalledRecord :: InstalledRecord(product: str, version: str, platform: option(adt(strata.substrate.product.PlatformRange, [])), owns: array(adt(strata.substrate.product.OwnedEntity, [])), schema_version: option(u64)).
derive $InstalledRecord :: [eq].
note $InstalledRecord :: doc("rust crates/substrate/src/product.rs:269 product::InstalledRecord -- An installed product, as the tenant catalogue holds it (`installed-product`): its version, the platform range it declared and every entity it owns, which is what a removal finds (D-6582). `schema_version` is the schema version the install produced, which an install of the same version again returns (D-6583).").
type $ProductTarget :: ProductTarget(tenant: adt(strata.types.TenantId, []), principal: adt(strata.types.Principal, []), now: i64, release: str, schema: adt(strata.types.TenantSchema, []), installed: option(adt(strata.substrate.product.InstalledRecord, [])), expected_version: option(adt(strata.types.SchemaVersion, [])), idempotency_key: option(str)).
note $ProductTarget :: doc("rust crates/substrate/src/product.rs:1734 product::ProductTarget -- What a product change runs against.").
type $SegmentChanges :: SegmentChanges(define: array(tuple(adt(strata.types.SegmentKey, []), adt(strata.types.SegmentDecl, []))), remove: array(adt(strata.types.SegmentKey, []))).
derive $SegmentChanges :: [eq].
note $SegmentChanges :: doc("rust crates/substrate/src/product.rs:1757 product::SegmentChanges -- The segments a product change defines and removes (WG-5166). A segment is no schema change: the caller that holds the segment store carries these out, around the schema change.").
type $ProductChange :: ProductChange(step: str, version: str, changes: array(adt(strata.types.SchemaChange, [])), created: array(adt(strata.substrate.product.OwnedEntity, [])), changed: array(adt(strata.substrate.product.OwnedEntity, [])), removed: array(adt(strata.substrate.product.OwnedEntity, [])), segments: adt(strata.substrate.product.SegmentChanges, []), record: option(adt(strata.substrate.product.InstalledRecord, []))).
derive $ProductChange :: [eq].
note $ProductChange :: doc("rust crates/substrate/src/product.rs:1805 product::ProductChange -- What a product change does, before it runs: the edits it makes and the entities it creates, changes and removes (the projection a dry run returns, INT-154).").
type $Planned :: Unchanged(schema_version: u64) | Change(adt(strata.substrate.product.ProductChange, [])).
derive $Planned :: [eq].
note $Planned :: doc("rust crates/substrate/src/product.rs:1824 product::Planned -- A product change that has been planned.").
type $ProductInstall :: Unchanged(schema_version: u64) | Applied(schema_version: u64, record: option(adt(strata.substrate.product.InstalledRecord, []))).
derive $ProductInstall :: [eq].
note $ProductInstall :: doc("rust crates/substrate/src/product.rs:1836 product::ProductInstall -- What a product change did.").
type $ProductInstallError(TE) :: Refused(adt(strata.substrate.product.BundleError, [])) | Step(step: str, error: TE).
note $ProductInstallError :: doc("rust crates/substrate/src/product.rs:1850 product::ProductInstallError -- Why a product change stopped.").

def $BUILT_SECTIONS :: arrow(unit, [], array(str)).
$BUILT_SECTIONS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("objects"))]), lit(str("roles"))]), lit(str("role-permissions"))]), lit(str("policies"))]), lit(str("queries"))]), lit(str("views"))]), lit(str("workflows"))]), lit(str("mail-templates"))]), lit(str("notice-templates"))]), lit(str("tokens"))]), lit(str("triggers"))]), lit(str("automations"))]), lit(str("operations"))]), lit(str("holds"))]), lit(str("separations"))]), lit(str("capabilities"))]), lit(str("settings"))]), lit(str("ledger-units"))]), lit(str("ledger-pools"))]), lit(str("ledger-limits"))]), lit(str("segments"))]), lit(str("event-kinds"))]), lit(str("ui"))]).
note $BUILT_SECTIONS :: doc("rust crates/substrate/src/product.rs:52-76 product::BUILT_SECTIONS [rules: const-as-unit-arrow] -- The sections of `bundle-sections` that the kernel takes through schema changes.").

def $BUNDLE_MEMBERS :: arrow(unit, [], array(str)).
$BUNDLE_MEMBERS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("name"))]), lit(str("version"))]), lit(str("product"))]), lit(str("platform"))]), lit(str("content"))]).
note $BUNDLE_MEMBERS :: doc("rust crates/substrate/src/product.rs:49-49 product::BUNDLE_MEMBERS [rules: const-as-unit-arrow] -- The members of a `tenant-bundle` document.").

def $BundleError.conflict :: arrow(str, [], adt(strata.substrate.product.BundleError, [])).
$BundleError.conflict(Message) := hole(adt(strata.substrate.product.BundleError, []), "crates/substrate/src/product.rs:132").
note $BundleError.conflict :: doc("rust crates/substrate/src/product.rs:132-137 product::BundleError::conflict [rules: into-string-as-str]").

def $BundleError.display.fmt :: arrow(adt(strata.substrate.product.BundleError, []), [], str).
$BundleError.display.fmt(Self_) := hole(str, "crates/substrate/src/product.rs:148").
note $BundleError.display.fmt :: doc("rust crates/substrate/src/product.rs:148-150 product::BundleError::fmt [rules: display-as-str]").

def $BundleError.invalid :: arrow(str, [], adt(strata.substrate.product.BundleError, [])).
$BundleError.invalid(Message) := hole(adt(strata.substrate.product.BundleError, []), "crates/substrate/src/product.rs:125").
note $BundleError.invalid :: doc("rust crates/substrate/src/product.rs:125-130 product::BundleError::invalid [rules: into-string-as-str]").

def $BundleError.invalid_bundle :: arrow(str, [], adt(strata.substrate.product.BundleError, [])).
$BundleError.invalid_bundle(Message) := hole(adt(strata.substrate.product.BundleError, []), "crates/substrate/src/product.rs:118").
note $BundleError.invalid_bundle :: doc("rust crates/substrate/src/product.rs:118-123 product::BundleError::invalid_bundle [rules: into-string-as-str]").

def $BundleError.not_found :: arrow(str, [], adt(strata.substrate.product.BundleError, [])).
$BundleError.not_found(Message) := hole(adt(strata.substrate.product.BundleError, []), "crates/substrate/src/product.rs:139").
note $BundleError.not_found :: doc("rust crates/substrate/src/product.rs:139-144 product::BundleError::not_found [rules: into-string-as-str]").

def $CATALOGUE_KIND :: arrow(unit, [], str).
$CATALOGUE_KIND(Unit) := lit(str("product")).
note $CATALOGUE_KIND :: doc("rust crates/substrate/src/product.rs:82-82 product::CATALOGUE_KIND [rules: const-as-unit-arrow] -- The kind of document in the store's small-document table (`Store::doc_put`) that held the [`InstalledRecord`] of a product before the record moved into the tenant schema. Nothing writes it any more: the record of a product is [`SchemaChange::RecordProduct`], committed with the schema change that installs the product (D-6581).").

def $DECLARED_KIND_PREFIX :: arrow(unit, [], str).
$DECLARED_KIND_PREFIX(Unit) := lit(str("app.")).
note $DECLARED_KIND_PREFIX :: doc("rust crates/substrate/src/product.rs:853-853 product::DECLARED_KIND_PREFIX [rules: const-as-unit-arrow] -- The prefix of the kind of an event a tenant declares (SCH-1576).").

def $InstalledRecord.all :: arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.substrate.product.InstalledRecord, []))).
$InstalledRecord.all(Schema) := hole(array(adt(strata.substrate.product.InstalledRecord, [])), "crates/substrate/src/product.rs:321").
note $InstalledRecord.all :: doc("rust crates/substrate/src/product.rs:321-326 product::InstalledRecord::all -- Every product the tenant schema holds a record of, in product-id order.").

def $InstalledRecord.from_json :: arrow(str, [], adt(strata.types.Result, [adt(strata.substrate.product.InstalledRecord, []), str])).
$InstalledRecord.from_json(Text) := hole(adt(strata.types.Result, [adt(strata.substrate.product.InstalledRecord, []), str]), "crates/substrate/src/product.rs:290").
note $InstalledRecord.from_json :: doc("rust crates/substrate/src/product.rs:290-292 product::InstalledRecord::from_json -- Reads the text written by [`InstalledRecord::to_json`].").

def $InstalledRecord.of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(str, [], option(adt(strata.substrate.product.InstalledRecord, [])))).
$InstalledRecord.of(Schema, Product) := hole(option(adt(strata.substrate.product.InstalledRecord, [])), "crates/substrate/src/product.rs:295").
note $InstalledRecord.of :: doc("rust crates/substrate/src/product.rs:295-318 product::InstalledRecord::of -- The record the tenant schema holds for `product`, if it is installed.").

def $InstalledRecord.to_json :: arrow(adt(strata.substrate.product.InstalledRecord, []), [], adt(strata.types.Result, [str, str])).
$InstalledRecord.to_json(Self) := hole(adt(strata.types.Result, [str, str]), "crates/substrate/src/product.rs:285").
note $InstalledRecord.to_json :: doc("rust crates/substrate/src/product.rs:285-287 product::InstalledRecord::to_json -- The JSON text of the record.").

def $InstalledRecord.to_kernel :: arrow(adt(strata.substrate.product.InstalledRecord, []), [], adt(strata.types.Result, [adt(strata.types.InstalledProduct, []), str])).
$InstalledRecord.to_kernel(Self) := hole(adt(strata.types.Result, [adt(strata.types.InstalledProduct, []), str]), "crates/substrate/src/product.rs:329").
note $InstalledRecord.to_kernel :: doc("rust crates/substrate/src/product.rs:329-346 product::InstalledRecord::to_kernel -- The record as the kernel holds it.").

def $OwnedEntity.entity_ref :: arrow(adt(strata.substrate.product.OwnedEntity, []), [], adt(strata.types.Result, [adt(strata.types.EntityRef, []), str])).
$OwnedEntity.entity_ref(Self) := hole(adt(strata.types.Result, [adt(strata.types.EntityRef, []), str]), "crates/substrate/src/product.rs:241").
note $OwnedEntity.entity_ref :: doc("rust crates/substrate/src/product.rs:241-248 product::OwnedEntity::entity_ref -- The kernel's reference to the entity.").

def $OwnedEntity.exists_in :: arrow(adt(strata.substrate.product.OwnedEntity, []), [], arrow(adt(strata.types.TenantSchema, []), [], bool)).
$OwnedEntity.exists_in(Self, Schema) := hole(bool, "crates/substrate/src/product.rs:251").
note $OwnedEntity.exists_in :: doc("rust crates/substrate/src/product.rs:251-256 product::OwnedEntity::exists_in -- Whether the tenant schema holds the entity. A kind the kernel does not hold is not.").

def $OwnedEntity.key :: arrow(adt(strata.substrate.product.OwnedEntity, []), [], tuple(str, str)).
$OwnedEntity.key(Self) := hole(tuple(str, str), "crates/substrate/src/product.rs:258").
note $OwnedEntity.key :: doc("rust crates/substrate/src/product.rs:258-260 product::OwnedEntity::key").

def $OwnedEntity.of :: arrow(str, [], arrow(str, [], adt(strata.substrate.product.OwnedEntity, []))).
$OwnedEntity.of(Kind, Id) := hole(adt(strata.substrate.product.OwnedEntity, []), "crates/substrate/src/product.rs:233").
note $OwnedEntity.of :: doc("rust crates/substrate/src/product.rs:233-238 product::OwnedEntity::of [rules: into-string-as-str]").

def $PlatformRange.admits :: arrow(adt(strata.substrate.product.PlatformRange, []), [], arrow(str, [], bool)).
$PlatformRange.admits(Self, Release) := hole(bool, "crates/substrate/src/product.rs:1722").
note $PlatformRange.admits :: doc("rust crates/substrate/src/product.rs:1722-1728 product::PlatformRange::admits -- Whether `release` is from `min` up to, and excluding, `below`.").

def $ProductBundle.check_installable :: arrow(adt(strata.substrate.product.ProductBundle, []), [], adt(strata.types.Result, [unit, adt(strata.substrate.product.BundleError, [])])).
$ProductBundle.check_installable(Self) := hole(adt(strata.types.Result, [unit, adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:1532").
note $ProductBundle.check_installable :: doc("rust crates/substrate/src/product.rs:1532-1556 product::ProductBundle::check_installable [rules: loop-as-recursion] [loops: L1546 for carries nothing; exits exhausted, return] -- Refuses a bundle that fills a section the kernel cannot install yet, naming each, and a bundle with an id outside the namespace of its product.").

def $ProductBundle.check_templates :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [unit, adt(strata.substrate.product.BundleError, [])]))).
$ProductBundle.check_templates(Self, Schema) := hole(adt(strata.types.Result, [unit, adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:1562").
note $ProductBundle.check_templates :: doc("rust crates/substrate/src/product.rs:1562-1625 product::ProductBundle::check_templates [rules: loop-as-recursion] [loops: L1574 for carries nothing; exits exhausted, return | L1581 for (nested 1) carries nothing; exits exhausted, return | L1594 for carries nothing; exits exhausted, return | L1595 for (nested 1) carries nothing; exits exhausted, continue, return] -- Refuses a template whose body is not blocks of the schema or places a token that neither the bundle nor the tenant defines, and an automation step that sends a template that neither the bundle nor the tenant declares: a mail template for `SendMail`, a notice template for `CreateNotice`.").

def $ProductBundle.definition_changes :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.substrate.product.OwnedEntity, []), [], array(adt(strata.types.SchemaChange, [])))).
$ProductBundle.definition_changes(Self, Entity) := hole(array(adt(strata.types.SchemaChange, [])), "crates/substrate/src/product.rs:1153").
note $ProductBundle.definition_changes :: doc("rust crates/substrate/src/product.rs:1153-1345 product::ProductBundle::definition_changes [rules: loop-as-recursion] [loops: L1158 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L1170 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L1175 for (nested 1) carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L1181 for (nested 1) carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L1187 for (nested 1) carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted] -- The schema changes that define one entity of the bundle (define-or-replace).").

def $ProductBundle.entities :: arrow(adt(strata.substrate.product.ProductBundle, []), [], array(adt(strata.substrate.product.OwnedEntity, []))).
$ProductBundle.entities(Self) := hole(array(adt(strata.substrate.product.OwnedEntity, [])), "crates/substrate/src/product.rs:1069").
note $ProductBundle.entities :: doc("rust crates/substrate/src/product.rs:1069-1145 product::ProductBundle::entities -- Every entity the bundle installs, in install order: capabilities, settings, ledger units, pools and limits (which roles, triggers and steps name), roles, object types, policies, workflows, queries, views, mail templates, notice templates, tokens, triggers, automations, operations, hold rules (which name operations, roles and settings), segments and interface elements (which name views, operations and each other), each by id.").

def $ProductBundle.from_json :: arrow(str, [], adt(strata.types.Result, [adt(strata.substrate.product.ProductBundle, []), adt(strata.substrate.product.BundleError, [])])).
$ProductBundle.from_json(Text) := hole(adt(strata.types.Result, [adt(strata.substrate.product.ProductBundle, []), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:899").
note $ProductBundle.from_json :: doc("rust crates/substrate/src/product.rs:899-1054 product::ProductBundle::from_json [rules: loop-as-recursion] [loops: L906 for carries nothing; exits exhausted, return | L939 for carries nothing; exits exhausted, return | L994 for carries nothing; exits exhausted, return] -- Reads a `tenant-bundle` document: its members, and each section the kernel installs as kernel values (expressions written as text are read with the tenant rule language, and the names of the specification are read as the generated types write them). A section the kernel cannot install yet is recorded in [`ProductBundle::unbuilt`], not read. Refuses a malformed document, an unknown member or section, a definition whose key is not its id, an expression that does not parse, and permissions for a role the bundle does not declare.").

def $ProductBundle.namespace :: arrow(adt(strata.substrate.product.ProductBundle, []), [], option(str)).
$ProductBundle.namespace(Self) := hole(option(str), "crates/substrate/src/product.rs:1058").
note $ProductBundle.namespace :: doc("rust crates/substrate/src/product.rs:1058-1062 product::ProductBundle::namespace -- The namespace of the entities of the product: its id with each hyphen replaced by an underscore, followed by two underscores (D-6582).").

def $ProductBundle.permissions_of :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.types.RoleId, []), [], array(adt(strata.types.Permission, [])))).
$ProductBundle.permissions_of(Self, Role) := hole(array(adt(strata.types.Permission, [])), "crates/substrate/src/product.rs:1148").
note $ProductBundle.permissions_of :: doc("rust crates/substrate/src/product.rs:1148-1150 product::ProductBundle::permissions_of -- The permissions the bundle gives a role; none when it gives none.").

def $ProductBundle.same_in :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.substrate.product.OwnedEntity, []), [], arrow(adt(strata.types.TenantSchema, []), [], option(bool)))).
$ProductBundle.same_in(Self, Entity, Schema) := hole(option(bool), "crates/substrate/src/product.rs:1350").
note $ProductBundle.same_in :: doc("rust crates/substrate/src/product.rs:1350-1519 product::ProductBundle::same_in -- How the tenant schema holds one entity of the bundle: `None` when it has none by that id, `Some(true)` when it holds exactly what the bundle declares, `Some(false)` when it holds something else.").

def $ProductBundle.schema_changes :: arrow(adt(strata.substrate.product.ProductBundle, []), [], array(adt(strata.types.SchemaChange, []))).
$ProductBundle.schema_changes(Self) := hole(array(adt(strata.types.SchemaChange, [])), "crates/substrate/src/product.rs:1523").
note $ProductBundle.schema_changes :: doc("rust crates/substrate/src/product.rs:1523-1528 product::ProductBundle::schema_changes -- The schema changes that install the bundle, in dependency order: every entity of the bundle, defined (see [`ProductBundle::entities`] for the order).").

def $ProductChange.intent :: arrow(adt(strata.substrate.product.ProductChange, []), [], arrow(option(adt(strata.types.SchemaVersion, [])), [], adt(strata.types.Intent, []))).
$ProductChange.intent(Self, ExpectedVersion) := hole(adt(strata.types.Intent, []), "crates/substrate/src/product.rs:2300").
note $ProductChange.intent :: doc("rust crates/substrate/src/product.rs:2300-2306 product::ProductChange::intent -- The intent that runs the change: one `ChangeSchema`, so all of it or none (D-6581).").

def $ProductInstallError.display.fmt(TE) :: arrow(adt(strata.substrate.product.ProductInstallError, [TE]), [], str).
$ProductInstallError.display.fmt(Self_) := hole(str, "crates/substrate/src/product.rs:1864").
note $ProductInstallError.display.fmt :: doc("rust crates/substrate/src/product.rs:1864-1869 product::ProductInstallError::fmt [rules: display-as-str]").

def $ProductInstallError.from_bundle_error.from(TE) :: arrow(adt(strata.substrate.product.BundleError, []), [], adt(strata.substrate.product.ProductInstallError, [TE])).
$ProductInstallError.from_bundle_error.from(Error) := hole(adt(strata.substrate.product.ProductInstallError, [TE]), "crates/substrate/src/product.rs:1858").
note $ProductInstallError.from_bundle_error.from :: doc("rust crates/substrate/src/product.rs:1858-1860 product::ProductInstallError::from [rules: std-trait-as-functions]").

def $SegmentChanges.definitions :: arrow(adt(strata.substrate.product.SegmentChanges, []), [], arrow(adt(strata.types.TenantId, []), [], adt(strata.types.Result, [array(adt(strata.kernel.segments.Definition, [])), adt(strata.substrate.product.BundleError, [])]))).
$SegmentChanges.definitions(Self, Tenant) := hole(adt(strata.types.Result, [array(adt(strata.kernel.segments.Definition, [])), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:1774").
note $SegmentChanges.definitions :: doc("rust crates/substrate/src/product.rs:1774-1791 product::SegmentChanges::definitions -- The definitions of the segments to define, with the ids derived from the tenant and the key (D-6582), or the first declaration that cannot be one.").

def $SegmentChanges.is_empty :: arrow(adt(strata.substrate.product.SegmentChanges, []), [], bool).
$SegmentChanges.is_empty(Self) := hole(bool, "crates/substrate/src/product.rs:1768").
note $SegmentChanges.is_empty :: doc("rust crates/substrate/src/product.rs:1768-1770 product::SegmentChanges::is_empty -- Whether the change touches no segment.").

def $SegmentChanges.removals :: arrow(adt(strata.substrate.product.SegmentChanges, []), [], arrow(adt(strata.types.TenantId, []), [], array(adt(strata.types.SegmentId, [])))).
$SegmentChanges.removals(Self, Tenant) := hole(array(adt(strata.types.SegmentId, [])), "crates/substrate/src/product.rs:1794").
note $SegmentChanges.removals :: doc("rust crates/substrate/src/product.rs:1794-1799 product::SegmentChanges::removals -- The ids of the segments to remove.").

def $check_platform :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(str, [], adt(strata.types.Result, [unit, adt(strata.substrate.product.BundleError, [])]))).
$check_platform(Bundle, Release) := hole(adt(strata.types.Result, [unit, adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:1881").
note $check_platform :: doc("rust crates/substrate/src/product.rs:1881-1896 product::check_platform").

def $cmp_pre_identifier :: arrow(str, [], arrow(str, [], ordering)).
$cmp_pre_identifier(X, Y) := hole(ordering, "crates/substrate/src/product.rs:1708").
note $cmp_pre_identifier :: doc("rust crates/substrate/src/product.rs:1708-1718 product::cmp_pre_identifier").

def $cmp_pre_release :: arrow(str, [], arrow(str, [], ordering)).
$cmp_pre_release(A, B) := hole(ordering, "crates/substrate/src/product.rs:1692").
note $cmp_pre_release :: doc("rust crates/substrate/src/product.rs:1692-1706 product::cmp_pre_release [rules: loop-as-recursion] [loops: L1695 loop carries nothing; exits return] -- Compares two pre-release parts identifier by identifier (semver section 11.4): numeric identifiers by value, alphanumeric ones in ASCII order, a numeric one before an alphanumeric one, and a shorter list before a longer one that it prefixes.").

def $expr_at :: arrow(map(str, adt(strata.types.Json, [])), [], arrow(str, [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), map(str, adt(strata.types.Json, [])))))).
$expr_at(Map, Key, At) := hole(tuple(adt(strata.types.Result, [unit, str]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:406").
note $expr_at :: doc("rust crates/substrate/src/product.rs:406-411 product::expr_at [rules: mut-threading] -- The expression at `key` of an object, if it has one.").

def $expressions_of_action :: arrow(adt(strata.types.Json, []), [], arrow(str, [], arrow(bool, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, []))))).
$expressions_of_action(Action, At, Operation) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:496").
note $expressions_of_action :: doc("rust crates/substrate/src/product.rs:496-588 product::expressions_of_action [rules: loop-as-recursion, mut-threading] [loops: L500 for carries nothing; exits exhausted, ?, continue | L518 for (nested 1) carries nothing; exits exhausted, ?, continue | L544 for (nested 1) carries fields: ?; exits exhausted, ? | L546 for (nested 2) carries nothing; exits exhausted, ? | L571 for (nested 1) carries fields: ?; exits exhausted, ?, continue | L583 for (nested 1) carries nothing; exits exhausted, ?] -- The expressions of a step action of an automation or of a tenant operation: the members of the variant that are expressions (`scalars`) and those that are maps of expressions (`maps`). A variant without fields is its tag alone. The owner of the posting of an operation is a union (`Invoker`, `Pool`, `Principal`), that of an automation an expression.").

def $expressions_of_automation :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_automation(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:591").
note $expressions_of_automation :: doc("rust crates/substrate/src/product.rs:591-603 product::expressions_of_automation [rules: loop-as-recursion, mut-threading] [loops: L596 for carries nothing; exits exhausted, ?] -- The run key of an automation and the expressions of each of its steps.").

def $expressions_of_hold :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_hold(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:627").
note $expressions_of_hold :: doc("rust crates/substrate/src/product.rs:627-632 product::expressions_of_hold [rules: mut-threading] -- The condition of a hold rule, in the authoring syntax.").

def $expressions_of_object :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_object(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:425").
note $expressions_of_object :: doc("rust crates/substrate/src/product.rs:425-443 product::expressions_of_object [rules: loop-as-recursion, mut-threading] [loops: L427 for carries nothing; exits exhausted, ? | L428 for (nested 1) carries nothing; exits exhausted, ? | L436 for carries nothing; exits exhausted, ?] -- The expressions of one object type: the default and read rule of each field, the check of each constraint.").

def $expressions_of_operation :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_operation(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:606").
note $expressions_of_operation :: doc("rust crates/substrate/src/product.rs:606-624 product::expressions_of_operation [rules: loop-as-recursion, mut-threading] [loops: L608 for carries nothing; exits exhausted, ? | L619 for carries nothing; exits exhausted, ?] -- The expressions of the conditions and of the steps of a tenant operation.").

def $expressions_of_policy :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_policy(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:446").
note $expressions_of_policy :: doc("rust crates/substrate/src/product.rs:446-451 product::expressions_of_policy [rules: mut-threading] -- The condition of a policy.").

def $expressions_of_query :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_query(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:454").
note $expressions_of_query :: doc("rust crates/substrate/src/product.rs:454-459 product::expressions_of_query [rules: mut-threading] -- The filter of a query.").

def $expressions_of_trigger :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_trigger(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:485").
note $expressions_of_trigger :: doc("rust crates/substrate/src/product.rs:485-490 product::expressions_of_trigger [rules: mut-threading] -- The condition of a trigger.").

def $expressions_of_workflow :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$expressions_of_workflow(Def, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:462").
note $expressions_of_workflow :: doc("rust crates/substrate/src/product.rs:462-482 product::expressions_of_workflow [rules: loop-as-recursion, mut-threading] [loops: L466 for carries nothing; exits exhausted, ? | L476 for (nested 1) carries nothing; exits exhausted, ?] -- The guard and the assignments of each transition of a workflow.").

def $exprs_at :: arrow(map(str, adt(strata.types.Json, [])), [], arrow(str, [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), map(str, adt(strata.types.Json, [])))))).
$exprs_at(Map, Key, At) := hole(tuple(adt(strata.types.Result, [unit, str]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:414").
note $exprs_at :: doc("rust crates/substrate/src/product.rs:414-421 product::exprs_at [rules: loop-as-recursion, mut-threading] [loops: L416 for carries nothing; exits exhausted, ?] -- Each expression of the map at `key` of an object, if it has one.").

def $installed_of :: arrow(str, [], arrow(adt(strata.substrate.product.ProductTarget, []), [], option(adt(strata.substrate.product.InstalledRecord, [])))).
$installed_of(Product, Target) := hole(option(adt(strata.substrate.product.InstalledRecord, [])), "crates/substrate/src/product.rs:1873").
note $installed_of :: doc("rust crates/substrate/src/product.rs:1873-1879 product::installed_of -- The record of `product` the change starts from: the one the caller gave, else the schema's.").

def $is_product_id :: arrow(str, [], bool).
$is_product_id(Id) := hole(bool, "crates/substrate/src/product.rs:350").
note $is_product_id :: doc("rust crates/substrate/src/product.rs:350-356 product::is_product_id -- Whether `id` is a product id: lower-case words joined by hyphens, at most 64 bytes.").

def $parse_role_permissions :: arrow(map(str, adt(strata.types.Json, [])), [], tuple(adt(strata.types.Result, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, [])))).
$parse_role_permissions(Content) := hole(tuple(adt(strata.types.Result, [map(adt(strata.types.RoleId, []), array(adt(strata.types.Permission, []))), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:758").
note $parse_role_permissions :: doc("rust crates/substrate/src/product.rs:758-787 product::parse_role_permissions [rules: loop-as-recursion, mut-threading] [loops: L774 for carries out: ?; exits exhausted, ?, return]").

def $permission_from_json :: arrow(adt(strata.types.Json, []), [], adt(strata.types.Result, [adt(strata.types.Permission, []), str])).
$permission_from_json(Item) := hole(adt(strata.types.Result, [adt(strata.types.Permission, []), str]), "crates/substrate/src/product.rs:751").
note $permission_from_json :: doc("rust crates/substrate/src/product.rs:751-756 product::permission_from_json -- One permission of a role as a bundle writes it: a capability name or `{object, actions}` (untagged), or a `Permission` as the kernel writes it (`{\"Capability\": ...}`).").

def $plan_install :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.substrate.product.ProductTarget, []), [], adt(strata.types.Result, [adt(strata.substrate.product.Planned, []), adt(strata.substrate.product.BundleError, [])]))).
$plan_install(Bundle, Target) := hole(adt(strata.types.Result, [adt(strata.substrate.product.Planned, []), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:1914").
note $plan_install :: doc("rust crates/substrate/src/product.rs:1914-1976 product::plan_install [rules: loop-as-recursion] [loops: L1939 for carries nothing; exits exhausted, return] -- Plans the install of the bundle of a product. Refuses, in this order: a section the kernel cannot install yet, an id outside the namespace of the product, a platform release outside the bundle's range, another version of the product already installed, a template an automation names that nobody declares, and an entity with one of its ids that exists in the tenant and is not owned by the product. The same product and version again is [`Planned::Unchanged`].").

def $plan_remove :: arrow(str, [], arrow(bool, [], arrow(adt(strata.substrate.product.ProductTarget, []), [], adt(strata.types.Result, [adt(strata.substrate.product.Planned, []), adt(strata.substrate.product.BundleError, [])])))).
$plan_remove(Product, DeleteRecords, Target) := hole(adt(strata.types.Result, [adt(strata.substrate.product.Planned, []), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:2256").
note $plan_remove :: doc("rust crates/substrate/src/product.rs:2256-2296 product::plan_remove -- Plans the removal of an installed product: exactly the entities its record owns are removed, and the record with them. A record type of the product that has records is refused by the kernel unless `delete_records` says they are deleted with it. A product that is not installed is [`Planned::Unchanged`] at the current schema version.").

def $plan_upgrade :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.substrate.product.ProductTarget, []), [], adt(strata.types.Result, [adt(strata.substrate.product.Planned, []), adt(strata.substrate.product.BundleError, [])]))).
$plan_upgrade(Bundle, Target) := hole(adt(strata.types.Result, [adt(strata.substrate.product.Planned, []), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:2124").
note $plan_upgrade :: doc("rust crates/substrate/src/product.rs:2124-2250 product::plan_upgrade [rules: loop-as-recursion] [loops: L2156 for carries created: ?, changed: ?, changes: ?, residue: ?; exits exhausted, continue, return] -- Plans the upgrade of an installed product to the bundle of a later version. The difference is computed from the ownership record: an entity the bundle declares that the record does not own is created (and refused when the tenant has one by that id), one the record owns and the bundle declares is changed when the tenant holds something else, and one the record owns and the bundle no longer declares is removed (a record type with records is refused by the kernel). A bundle with a version that is not greater is refused; the same version is refused as well, as the contract says (INT-1583).").

def $product_version_cmp :: arrow(str, [], arrow(str, [], ordering)).
$product_version_cmp(A, B) := hole(ordering, "crates/substrate/src/product.rs:1664").
note $product_version_cmp :: doc("rust crates/substrate/src/product.rs:1664-1677 product::product_version_cmp -- Orders two versions of a product by semantic versioning (semver.org, section 11): the numeric core `MAJOR.MINOR.PATCH` first (a missing part counting as zero, as `release_cmp` does), then a version with a pre-release part before the same core without one, then the pre-release identifiers. Build metadata after `+` does not order. Platform releases keep `release_cmp` (`PlatformRange::admits`); this orders products only (D-DS-16, WG-5472).").

def $read_declarations :: arrow(map(str, adt(strata.types.Json, [])), [], tuple(adt(strata.types.Result, [tuple(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])), map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])), map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])), map(str, adt(strata.types.LedgerLimit, []))), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, [])))).
$read_declarations(Content) := hole(tuple(adt(strata.types.Result, [tuple(map(adt(strata.types.CapabilityName, []), adt(strata.types.CapabilityDef, [])), map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), map(adt(strata.types.LedgerUnit, []), adt(strata.types.LedgerUnitDecl, [])), map(adt(strata.types.LedgerPoolName, []), adt(strata.types.LedgerPoolDecl, [])), map(str, adt(strata.types.LedgerLimit, []))), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:812").
note $read_declarations :: doc("rust crates/substrate/src/product.rs:812-850 product::read_declarations [rules: alias-expanded, mut-threading]").

def $read_definitions :: arrow(map(str, adt(strata.types.Json, [])), [], tuple(adt(strata.types.Result, [tuple(map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, [])), map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, [])), map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, [])))).
$read_definitions(Content) := hole(tuple(adt(strata.types.Result, [tuple(map(adt(strata.types.TriggerId, []), adt(strata.types.TriggerDef, [])), map(adt(strata.types.WorkflowId, []), adt(strata.types.AutomationDef, [])), map(adt(strata.types.TenantOperationId, []), adt(strata.types.TenantOperationDef, []))), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:722").
note $read_definitions :: doc("rust crates/substrate/src/product.rs:722-747 product::read_definitions [rules: alias-expanded, mut-threading] -- Reads the sections `triggers`, `automations` and `operations` of `content` (lists of `trigger-def`, `automation-def` and `tenant-operation-def`, D-6580), with their expressions in the authoring syntax. The sections are taken out of `content`.").

def $read_event_kinds :: arrow(map(str, adt(strata.types.Json, [])), [], tuple(adt(strata.types.Result, [set(str), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, [])))).
$read_event_kinds(Content) := hole(tuple(adt(strata.types.Result, [set(str), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:858").
note $read_event_kinds :: doc("rust crates/substrate/src/product.rs:858-890 product::read_event_kinds [rules: loop-as-recursion, mut-threading] [loops: L868 for carries kinds: ?; exits exhausted, ?, return] -- Reads the section `event-kinds` of `content`: a list of `event-kind-decl` (`kind`, `fields`, `readers`, SCH-1576, INT-3203). Each kind begins with `app.`, has at most 16 fields and is declared once. The section is taken out of `content`.").

def $read_settings :: arrow(map(str, adt(strata.types.Json, [])), [], tuple(adt(strata.types.Result, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, [])))).
$read_settings(Content) := hole(tuple(adt(strata.types.Result, [map(adt(strata.types.SettingId, []), adt(strata.types.SettingDef, [])), adt(strata.substrate.product.BundleError, [])]), map(str, adt(strata.types.Json, []))), "crates/substrate/src/product.rs:792").
note $read_settings :: doc("rust crates/substrate/src/product.rs:792-799 product::read_settings [rules: mut-threading] -- The setting definitions of a bundle, the section `settings` (SET-001, WG-5601). A product and a tenant declare them in the same shape and go through the same checks; the section is taken out of `content`.").

def $record_of :: arrow(adt(strata.substrate.product.ProductBundle, []), [], arrow(adt(strata.types.TenantSchema, []), [], option(adt(strata.substrate.product.InstalledRecord, [])))).
$record_of(Bundle, Schema) := hole(option(adt(strata.substrate.product.InstalledRecord, [])), "crates/substrate/src/product.rs:1899").
note $record_of :: doc("rust crates/substrate/src/product.rs:1899-1907 product::record_of -- The record the change leaves for `bundle`, as the schema version after it will be.").

def $release_cmp :: arrow(str, [], arrow(str, [], ordering)).
$release_cmp(A, B) := hole(ordering, "crates/substrate/src/product.rs:1646").
note $release_cmp :: doc("rust crates/substrate/src/product.rs:1646-1657 product::release_cmp [rules: loop-as-recursion] [loops: L1648 for carries nothing; exits exhausted, return] -- Orders two platform releases, or two versions of a product, by their numbers, a missing part counting as zero.").

def $release_parts :: arrow(str, [], array(u64)).
$release_parts(Release) := hole(array(u64), "crates/substrate/src/product.rs:1631").
note $release_parts :: doc("rust crates/substrate/src/product.rs:1631-1642 product::release_parts -- The leading number of each dot-separated part of a platform release (`0.2-draft` is `[0, 2]`).").

def $removal_change :: arrow(adt(strata.substrate.product.OwnedEntity, []), [], arrow(bool, [], adt(strata.types.Result, [adt(strata.types.SchemaChange, []), str]))).
$removal_change(Entity, DeleteRecords) := hole(adt(strata.types.Result, [adt(strata.types.SchemaChange, []), str]), "crates/substrate/src/product.rs:2007").
note $removal_change :: doc("rust crates/substrate/src/product.rs:2007-2046 product::removal_change -- The schema change that removes one entity a product owns.").

def $removal_rank :: arrow(str, [], u8).
$removal_rank(Kind) := hole(u8, "crates/substrate/src/product.rs:1981").
note $removal_rank :: doc("rust crates/substrate/src/product.rs:1981-2004 product::removal_rank -- The order a removal takes entities in: what refers to others first (triggers name automations, automations name templates and object types, views name queries, queries and policies name object types and roles), then the types and roles themselves.").

def $removals :: arrow(array(adt(strata.substrate.product.OwnedEntity, [])), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(bool, [], adt(strata.types.Result, [array(adt(strata.types.SchemaChange, [])), adt(strata.substrate.product.BundleError, [])])))).
$removals(Owned, Schema, DeleteRecords) := hole(adt(strata.types.Result, [array(adt(strata.types.SchemaChange, [])), adt(strata.substrate.product.BundleError, [])]), "crates/substrate/src/product.rs:2050").
note $removals :: doc("rust crates/substrate/src/product.rs:2050-2060 product::removals -- The edits that take the entities `owned` out of the tenant, in the order of [`removal_rank`], for the entities the tenant still holds.").

def $residue_changes :: arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], array(adt(strata.types.SchemaChange, []))))).
$residue_changes(Id, Held, Now) := hole(array(adt(strata.types.SchemaChange, [])), "crates/substrate/src/product.rs:2064").
note $residue_changes :: doc("rust crates/substrate/src/product.rs:2064-2115 product::residue_changes [rules: loop-as-recursion] [loops: L2070 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L2076 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L2091 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted] -- The edits that take what an object type of the tenant holds and its new declaration lacks out of it: a field, a constraint, a composite unique constraint, a declaration.").

def $snake_keys :: arrow(adt(strata.types.Json, []), [], adt(strata.types.Json, [])).
$snake_keys(JNull()) := hole(adt(strata.types.Json, []), "crates/substrate/src/product.rs:366 JNull").
$snake_keys(JBool(V)) := hole(adt(strata.types.Json, []), "crates/substrate/src/product.rs:366 JBool").
$snake_keys(JNum(V)) := hole(adt(strata.types.Json, []), "crates/substrate/src/product.rs:366 JNum").
$snake_keys(JStr(V)) := hole(adt(strata.types.Json, []), "crates/substrate/src/product.rs:366 JStr").
$snake_keys(JList(V)) := hole(adt(strata.types.Json, []), "crates/substrate/src/product.rs:366 JList").
$snake_keys(JObject(V)) := hole(adt(strata.types.Json, []), "crates/substrate/src/product.rs:366 JObject").
note $snake_keys :: doc("rust crates/substrate/src/product.rs:364-387 product::snake_keys [rules: loop-as-recursion, mut-threading] [loops: L369 for carries renamed: ?; exits exhausted] -- The keys of every object in `value` as the generated types write them: a hyphen becomes an underscore (`run-as` is `run_as`). A product file writes the names of the specification; the kernel's types read them in snake case. The keys of a webhook body are the product's own strings and are left as they are.").

def $split_product_version :: arrow(str, [], tuple(str, option(str))).
$split_product_version(Version) := hole(tuple(str, option(str)), "crates/substrate/src/product.rs:1681").
note $split_product_version :: doc("rust crates/substrate/src/product.rs:1681-1687 product::split_product_version -- The numeric core and the pre-release part (without the leading `-`) of a product version; build metadata is dropped.").

def $text_to_ast :: arrow(adt(strata.types.Json, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])))).
$text_to_ast(Slot, At) := hole(tuple(adt(strata.types.Result, [unit, str]), adt(strata.types.Json, [])), "crates/substrate/src/product.rs:391").
note $text_to_ast :: doc("rust crates/substrate/src/product.rs:391-403 product::text_to_ast [rules: mut-threading] -- The text of an expression (the authoring syntax of the tenant rule language) as the AST a kernel value holds, in place; a value that is not text is the AST already and is left alone.").

