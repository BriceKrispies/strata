module strata.storage_api.archive.

type $Archived :: Archived(moved: array(adt(strata.types.RecordId, []))).
derive $Archived :: [eq].
note $Archived :: doc("rust crates/storage-api/src/archive.rs:224 archive::Archived -- What one [`run`] did for one type.").
type $ReportPage :: ReportPage(records: array(adt(strata.types.Record, [])), next: option(adt(strata.types.RecordId, []))).
derive $ReportPage :: [eq].
note $ReportPage :: doc("rust crates/storage-api/src/archive.rs:312 archive::ReportPage -- One page of archived records for an asynchronous report, and where the next page starts.").

def $ARCHIVE_BATCH :: arrow(unit, [], int).
$ARCHIVE_BATCH(Unit) := lit(int(100)).
note $ARCHIVE_BATCH :: doc("rust crates/storage-api/src/archive.rs:45-45 archive::ARCHIVE_BATCH [rules: const-as-unit-arrow, usize-as-int] -- The most records one archive step moves, and one page of a report holds.").

def $RULE_KIND :: arrow(unit, [], str).
$RULE_KIND(Unit) := lit(str("archive-rule")).
note $RULE_KIND :: doc("rust crates/storage-api/src/archive.rs:42-42 archive::RULE_KIND [rules: const-as-unit-arrow] -- The document kind of the archive rules of a tenant, keyed by object type.").

def $as_rule :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.RetentionRule, []), [], adt(strata.types.ObjectTypeDef, []))).
$as_rule(Def, Rule) := hole(adt(strata.types.ObjectTypeDef, []), "crates/storage-api/src/archive.rs:230").
note $as_rule :: doc("rust crates/storage-api/src/archive.rs:230-235 archive::as_rule [rules: alias-expanded] -- The type as its archive rule sees it: the rule in place of its retention, so that the retention job's own candidate search finds the records past the rule.").

def $holds_files :: arrow(adt(strata.types.FieldType, []), [], bool).
$holds_files(Str()) := hole(bool, "crates/storage-api/src/archive.rs:110 Str").
$holds_files(Int()) := hole(bool, "crates/storage-api/src/archive.rs:110 Int").
$holds_files(Bool()) := hole(bool, "crates/storage-api/src/archive.rs:110 Bool").
$holds_files(Time()) := hole(bool, "crates/storage-api/src/archive.rs:110 Time").
$holds_files(Ref(Target, OnDelete)) := hole(bool, "crates/storage-api/src/archive.rs:110 Ref").
$holds_files(List(Value)) := hole(bool, "crates/storage-api/src/archive.rs:109 List").
$holds_files(File(MediaTypes, MaxBytes, Renditions)) := hole(bool, "crates/storage-api/src/archive.rs:108 File").
$holds_files(Language()) := hole(bool, "crates/storage-api/src/archive.rs:110 Language").
note $holds_files :: doc("rust crates/storage-api/src/archive.rs:106-112 archive::holds_files").

def $refusal :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RetentionRule, []), [], option(str)))).
$refusal(Schema, Object, Rule) := hole(option(str), "crates/storage-api/src/archive.rs:51").
note $refusal :: doc("rust crates/storage-api/src/archive.rs:51-104 archive::refusal [rules: alias-expanded] -- Why a type may not have an archive rule, or `None` when it may.").

def $schema_refusal :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(tuple(adt(strata.types.ObjectTypeId, []), u64)), [], arrow(array(adt(strata.types.SchemaChange, [])), [], option(str)))).
$schema_refusal(Schema, Archived, Changes) := hole(option(str), "crates/storage-api/src/archive.rs:117").
note $schema_refusal :: doc("rust crates/storage-api/src/archive.rs:117-160 archive::schema_refusal -- Why `changes` may not be made to a schema whose types in `archived` hold archived records, or `None`. Archived records are not migrated, so a type that has them keeps the shape of its fields; a new field, or removing the type with its records, is allowed.").

