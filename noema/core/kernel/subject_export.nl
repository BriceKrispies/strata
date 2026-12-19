module strata.kernel.subject_export.

type $ExportCursor :: ExportCursor(phase: u8, object: option(adt(strata.types.ObjectTypeId, [])), after: option(adt(strata.types.RecordId, []))).
derive $ExportCursor :: [eq].
note $ExportCursor :: doc("rust crates/kernel/src/subject_export.rs:29 subject_export::ExportCursor -- Where an export continues.").
type $ExportedRecord :: ExportedRecord(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), version: u64, created_at: adt(strata.types.Timestamp, []), updated_at: adt(strata.types.Timestamp, []), created_by: option(adt(strata.types.PrincipalId, [])), fields: map(adt(strata.types.FieldId, []), adt(strata.types.Value, []))).
derive $ExportedRecord :: [eq].
note $ExportedRecord :: doc("rust crates/kernel/src/subject_export.rs:43 subject_export::ExportedRecord -- One record of the subject, with the personal fields that belong to the subject and no other.").
type $ExportPage :: ExportPage(records: array(adt(strata.kernel.subject_export.ExportedRecord, [])), next: option(adt(strata.kernel.subject_export.ExportCursor, []))).
derive $ExportPage :: [eq].
note $ExportPage :: doc("rust crates/kernel/src/subject_export.rs:59 subject_export::ExportPage -- One step of an export.").

def $collect :: arrow(adt(strata.types.Value, []), [], arrow(set(adt(strata.types.PrincipalId, [])), [], set(adt(strata.types.PrincipalId, [])))).
$collect(Null(), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:272 Null").
$collect(Bool(Value2), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:272 Bool").
$collect(Int(Value2), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:272 Int").
$collect(Str(Value2), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:262 Str").
$collect(Time(Value2), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:272 Time").
$collect(Ref(Value2), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:272 Ref").
$collect(List(Value2), Into) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:267 List").
note $collect :: doc("rust crates/kernel/src/subject_export.rs:260-274 subject_export::collect [rules: loop-as-recursion, mut-threading] [loops: L268 for carries nothing; exits exhausted]").

def $export_archived :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.PrincipalId, []), [], option(adt(strata.kernel.subject_export.ExportedRecord, []))))).
$export_archived(Object, Record, Subject) := hole(option(adt(strata.kernel.subject_export.ExportedRecord, [])), "crates/kernel/src/subject_export.rs:230").
note $export_archived :: doc("rust crates/kernel/src/subject_export.rs:230-236 subject_export::export_archived -- One archived record as the export holds it, or `None` when it holds nothing of the subject. For the archive tier (D-8713), whose records no load returns, so [`export_page`] never sees them.").

def $export_needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.kernel.subject_export.ExportCursor, []), [], array(adt(strata.types.StateNeed, []))))).
$export_needs(Schema, Subject, Cursor) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/subject_export.rs:66").
note $export_needs :: doc("rust crates/kernel/src/subject_export.rs:66-92 subject_export::export_needs [rules: loop-as-recursion] [loops: L74 for carries out: ?; exits exhausted | L75 for (nested 1) carries out: ?; exits exhausted] -- The state one call of [`export_page`] needs: the same needs the erasure has.").

def $export_page :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.kernel.subject_export.ExportCursor, []), [], adt(strata.types.Result, [adt(strata.kernel.subject_export.ExportPage, []), adt(strata.types.DomainError, [])])))).
$export_page(Lookup, Subject, Cursor) := hole(adt(strata.types.Result, [adt(strata.kernel.subject_export.ExportPage, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/subject_export.rs:139").
note $export_page :: doc("rust crates/kernel/src/subject_export.rs:139-226 subject_export::export_page [rules: loop-as-recursion] [loops: L150 for carries found: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), adt(strata.kernel.subject_export.ExportedRecord, [])); exits exhausted, ? | L151 for (nested 1) carries found: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), adt(strata.kernel.subject_export.ExportedRecord, [])); exits exhausted, ? | L152 for (nested 2) carries found: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), adt(strata.kernel.subject_export.ExportedRecord, [])); exits exhausted, continue | L202 for carries records: ?; exits exhausted] -- Read one step of the export of `subject`, from `cursor`. The snapshot must cover [`export_needs`] of the same cursor.").

def $exported :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.PrincipalId, []), [], option(adt(strata.kernel.subject_export.ExportedRecord, []))))).
$exported(Object, Record, Subject) := hole(option(adt(strata.kernel.subject_export.ExportedRecord, [])), "crates/kernel/src/subject_export.rs:96").
note $exported :: doc("rust crates/kernel/src/subject_export.rs:96-135 subject_export::exported [rules: loop-as-recursion] [loops: L103 for carries creator_link: bool, fields: ?; exits exhausted, continue] -- The personal fields of `record` that belong to `subject`, as the export holds them. `None` when the record holds nothing of the subject.").

def $subjects_of :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], set(adt(strata.types.PrincipalId, [])))).
$subjects_of(Object, Record) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/subject_export.rs:242").
note $subjects_of :: doc("rust crates/kernel/src/subject_export.rs:242-258 subject_export::subjects_of [rules: loop-as-recursion] [loops: L244 for carries found: set(adt(strata.types.PrincipalId, [])); exits exhausted, continue] -- Every principal some personal field of `record` names as its subject: the creator when a field is declared personal to the creator, and each principal id held in a field that names the subject of another. Retention and the restriction of processing use it to ask whether a record concerns a restricted or held person.").

