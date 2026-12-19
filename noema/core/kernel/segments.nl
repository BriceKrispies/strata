module strata.kernel.segments.

type $Segment :: Segment(id: adt(strata.types.SegmentId, []), name: str, subject: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expr, []), version: u64, time_dependent: bool, indexable: bool, refresh_seconds: option(u32), defined_by: option(adt(strata.types.PrincipalId, [])), principal_field: adt(strata.types.FieldId, []), visible_to_members: bool, schema_version: adt(strata.types.SchemaVersion, []), member_count: u64, refresh_skipped_at: option(adt(strata.types.Timestamp, []))).
derive $Segment :: [eq].
note $Segment :: doc("rust crates/kernel/src/segments.rs:103 segments::Segment -- A segment as the tenant holds it (record `rec-segment`).").
type $Membership :: Membership(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), version: u64, since: adt(strata.types.Timestamp, [])).
derive $Membership :: [eq, cmp].
note $Membership :: doc("rust crates/kernel/src/segments.rs:139 segments::Membership -- One membership (record `rec-segment-membership`): the segment, the person, the version that decided it and the time of entry, and no field of the person (SEG-034).").
type $Wake :: Wake(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), at: adt(strata.types.Timestamp, [])).
derive $Wake :: [eq, cmp].
note $Wake :: doc("rust crates/kernel/src/segments.rs:149 segments::Wake -- When a person must next be evaluated for an indexable time-dependent segment (record `rec-segment-wake`, SEG-1545).").
type $BatchScope :: All() | Referencing(field: adt(strata.types.FieldId, []), record: adt(strata.types.RecordId, [])) | Due().
derive $BatchScope :: [eq, cmp].
note $BatchScope :: doc("rust crates/kernel/src/segments.rs:157 segments::BatchScope -- Which persons a continuation evaluates.").
type $Batch :: Batch(segment: adt(strata.types.SegmentId, []), scope: adt(strata.kernel.segments.BatchScope, []), version: u64, after: option(adt(strata.types.RecordId, [])), reason: adt(strata.types.SegmentReason, []), hop: u64, at: adt(strata.types.Timestamp, [])).
derive $Batch :: [eq, cmp].
note $Batch :: doc("rust crates/kernel/src/segments.rs:184 segments::Batch -- A continuation of a segment (record `rec-segment-batch`): the version it evaluates under and the position it reached. It is the hand-off to the job worker, which runs it with [`batch_load`] and [`batch_targets`] in a transaction of its own (CT-297).").
type $MembershipChange :: MembershipChange(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), before: option(adt(strata.kernel.segments.Membership, [])), after: option(adt(strata.kernel.segments.Membership, []))).
derive $MembershipChange :: [eq].
note $MembershipChange :: doc("rust crates/kernel/src/segments.rs:202 segments::MembershipChange -- One membership row a decision changes, with the row it saw. The store refuses the write as a conflict when the stored row is not `before`.").
type $WakeChange :: Put(adt(strata.kernel.segments.Wake, [])) | Remove(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, [])).
derive $WakeChange :: [eq].
note $WakeChange :: doc("rust crates/kernel/src/segments.rs:210 segments::WakeChange").
type $BatchChange :: Put(adt(strata.kernel.segments.Batch, [])) | Remove(segment: adt(strata.types.SegmentId, []), key: str).
derive $BatchChange :: [eq].
note $BatchChange :: doc("rust crates/kernel/src/segments.rs:219 segments::BatchChange").
type $Seen :: Seen(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), membership: option(adt(strata.kernel.segments.Membership, [])), wake: option(adt(strata.types.Timestamp, []))).
derive $Seen :: [eq].
note $Seen :: doc("rust crates/kernel/src/segments.rs:228 segments::Seen -- The rows of one person in one segment that a decision rested on, changed or not. The store refuses the write as a conflict when either is no longer what the decision saw, so a decision never writes over, or keeps, a membership decided by a commit it did not see.").
type $SegmentEvent :: SegmentEvent(tenant: adt(strata.types.TenantId, []), at: adt(strata.types.Timestamp, []), principal: adt(strata.types.Principal, []), correlation: str, event: adt(strata.types.SegmentMembershipEvent, [])).
derive $SegmentEvent :: [eq].
note $SegmentEvent :: doc("rust crates/kernel/src/segments.rs:243 segments::SegmentEvent -- An entry or exit event as the segment block keeps it: the body of D-5023 with who and when. The events are kept in the segment block's own ordered log, written in the transaction of the change, and not in the kernel's event sequence: segment definitions and batches are not transitions of the journal, so an event in the kernel's sequence would make a replay of the journal disagree with the live state (K-11). The log has the order and the published flag of an outbox, and the job worker reads it as the outbox of entry and exit events.").
type $SegmentWrite :: SegmentWrite(expect: map(adt(strata.types.SegmentId, []), option(u64)), seen: array(adt(strata.kernel.segments.Seen, [])), events: array(adt(strata.kernel.segments.SegmentEvent, [])), put_segments: array(adt(strata.kernel.segments.Segment, [])), remove_segments: array(adt(strata.types.SegmentId, [])), memberships: array(adt(strata.kernel.segments.MembershipChange, [])), wakes: array(adt(strata.kernel.segments.WakeChange, [])), clear_batches: array(adt(strata.types.SegmentId, [])), batches: array(adt(strata.kernel.segments.BatchChange, [])), erased: array(adt(strata.types.PrincipalId, [])), refresh_skipped: array(tuple(adt(strata.types.SegmentId, []), adt(strata.types.Timestamp, []))), published: option(tuple(u64, u64))).
derive $SegmentWrite :: [eq].
note $SegmentWrite :: doc("rust crates/kernel/src/segments.rs:254 segments::SegmentWrite -- Everything a segment decision writes to the storage block, applied by the store in one transaction with the commit it belongs to, or alone.").
type $Rows :: Rows(covered: set(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, []))), memberships: map(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.kernel.segments.Membership, [])), wakes: map(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.types.Timestamp, [])), erased: set(adt(strata.types.PrincipalId, []))).
derive $Rows :: [eq].
note $Rows :: doc("rust crates/kernel/src/segments.rs:332 segments::Rows -- The rows a decision was given for the persons it decides: their memberships and wake rows in the segments concerned, and which of them are erased. Only the pairs in `covered` were loaded.").
type $SegmentTables :: SegmentTables(segments: map(adt(strata.types.SegmentId, []), adt(strata.kernel.segments.Segment, [])), memberships: map(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.kernel.segments.Membership, [])), wakes: map(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])), adt(strata.types.Timestamp, [])), batches: map(tuple(adt(strata.types.SegmentId, []), str), adt(strata.kernel.segments.Batch, [])), erased: set(adt(strata.types.PrincipalId, [])), events: array(adt(strata.kernel.segments.SegmentEvent, [])), published: u64).
derive $SegmentTables :: [eq].
note $SegmentTables :: doc("rust crates/kernel/src/segments.rs:341 segments::SegmentTables -- The whole storage block of one tenant, as the in-memory store and tests hold it.").
type $WriteConflict :: WriteConflict(str).
derive $WriteConflict :: [eq].
note $WriteConflict :: doc("rust crates/kernel/src/segments.rs:355 segments::WriteConflict -- Why a store refused a write: what it expected and what it found.").
type $Reads :: Reads(subject_fields: set(adt(strata.types.FieldId, [])), system_attributes: bool, hops: map(adt(strata.types.FieldId, []), tuple(adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, [])))), time: bool, roles: bool, nodes: int).
derive $Reads :: [eq].
note $Reads :: doc("rust crates/kernel/src/segments.rs:595 segments::Reads -- What a predicate reads, derived when the segment is defined (D-5021, D-5025).").
type $Analysis :: Analysis(reads: adt(strata.kernel.segments.Reads, []), indexable: bool).
derive $Analysis :: [eq].
note $Analysis :: doc("rust crates/kernel/src/segments.rs:640 segments::Analysis -- What [`analyze`] found.").
type $Raw :: Raw(subject: set(str), system: bool, hops: map(str, set(str)), time: bool, roles: bool).
note $Raw :: doc("rust crates/kernel/src/segments.rs:731 segments::Raw -- The names a predicate reads, before they are resolved against the schema, and what it reads that a segment may not (SEG-002, SEG-004).").
type $Definition :: Definition(id: adt(strata.types.SegmentId, []), name: str, subject: adt(strata.types.ObjectTypeId, []), predicate: adt(strata.types.Expr, []), refresh_seconds: option(u32), principal_field: adt(strata.types.FieldId, []), visible_to_members: bool).
derive $Definition :: [eq].
note $Definition :: doc("rust crates/kernel/src/segments.rs:1029 segments::Definition -- What `define-segment` asks for (CT-290).").
type $Defined :: Defined(segment: adt(strata.kernel.segments.Segment, []), write: adt(strata.kernel.segments.SegmentWrite, []), rebuild: bool, evidence: array(adt(strata.types.Check, []))).
derive $Defined :: [eq].
note $Defined :: doc("rust crates/kernel/src/segments.rs:1069 segments::Defined -- What [`define`] decided.").
type $Evaluation :: Evaluation(member: bool, wake: option(adt(strata.types.Timestamp, [])), reads: array(adt(strata.types.RecordId, []))).
derive $Evaluation :: [eq].
note $Evaluation :: doc("rust crates/kernel/src/segments.rs:1412 segments::Evaluation -- The outcome of one evaluation (CT-294).").
type $Locate :: Id(adt(strata.types.RecordId, [])) | Principal() | Gone().
derive $Locate :: [eq, cmp].
note $Locate :: doc("rust crates/kernel/src/segments.rs:1586 segments::Locate -- Where the subject record of a person to evaluate is found.").
type $Target :: Target(segment: adt(strata.types.SegmentId, []), person: adt(strata.types.PrincipalId, []), locate: adt(strata.kernel.segments.Locate, [])).
derive $Target :: [eq, cmp].
note $Target :: doc("rust crates/kernel/src/segments.rs:1597 segments::Target -- One person to evaluate for one segment.").
type $Referencing :: Referencing(segment: adt(strata.types.SegmentId, []), object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), record: adt(strata.types.RecordId, [])).
derive $Referencing :: [eq, cmp].
note $Referencing :: doc("rust crates/kernel/src/segments.rs:1607 segments::Referencing -- The referrers of a changed record that a segment must evaluate: the subject records whose reference field holds it. They are found through the record index, at most [`BATCH`] + 1 at a time in record id order (`StateNeed::ByField` of `object`, `field`, `Value::Ref(record)`).").
type $ChangePlan :: ChangePlan(direct: array(adt(strata.kernel.segments.Target, [])), referencing: array(adt(strata.kernel.segments.Referencing, []))).
derive $ChangePlan :: [eq].
note $ChangePlan :: doc("rust crates/kernel/src/segments.rs:1629 segments::ChangePlan -- What a change asks of the segments (CT-295): the persons whose subject record changed, and the referenced records whose referrers are found through the index.").
type $Occasion :: Occasion(reason: adt(strata.types.SegmentReason, []), hop: u64, revision: adt(strata.types.StateRevision, []), now: adt(strata.types.Timestamp, [])).
derive $Occasion :: [eq].
note $Occasion :: doc("rust crates/kernel/src/segments.rs:2000 segments::Occasion -- What a decision about memberships is made for.").
type $Decided :: Decided(write: adt(strata.kernel.segments.SegmentWrite, []), events: array(adt(strata.types.SegmentMembershipEvent, [])), failures: array(adt(strata.types.Check, []))).
derive $Decided :: [eq].
note $Decided :: doc("rust crates/kernel/src/segments.rs:2011 segments::Decided -- What [`decide_targets`] decided.").
type $BatchLoad :: Page(object: adt(strata.types.ObjectTypeId, []), after: option(adt(strata.types.RecordId, [])), limit: u32) | Referencing(object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), record: adt(strata.types.RecordId, []), after: option(adt(strata.types.RecordId, [])), limit: u32) | Due(segment: adt(strata.types.SegmentId, []), at: adt(strata.types.Timestamp, []), limit: u32).
derive $BatchLoad :: [eq].
note $BatchLoad :: doc("rust crates/kernel/src/segments.rs:2196 segments::BatchLoad -- What one batch needs loaded before [`batch_targets`] can name its persons.").
type $CountPlan :: Kept() | Examine().
derive $CountPlan :: [eq].
note $CountPlan :: doc("rust crates/kernel/src/segments.rs:2535 segments::CountPlan -- How a count is answered (SEG-1541, D-6555).").

def $BATCH :: arrow(unit, [], int).
$BATCH(Unit) := lit(int(100)).
note $BATCH :: doc("rust crates/kernel/src/segments.rs:70-70 segments::BATCH [rules: const-as-unit-arrow, usize-as-int] -- The most persons one transaction evaluates for one segment (SEG-028, D-5026).").

def $BatchScope.key :: arrow(adt(strata.kernel.segments.BatchScope, []), [], str).
$BatchScope.key(All()) := lit(str("all")).
$BatchScope.key(Referencing(Field, Record)) := case(Field, [[FV] => case(Record, [[RV] => prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("ref:")), FV]), lit(str(":"))]), prim(strOfInt, [prim(u64ToInt, [RV])])])])]).
$BatchScope.key(Due()) := lit(str("due")).
note $BatchScope.key :: doc("rust crates/kernel/src/segments.rs:171-177 segments::BatchScope::key -- The key of the continuation within its segment: one continuation a scope.").

def $COUNT_SCAN_BOUND :: arrow(unit, [], int).
$COUNT_SCAN_BOUND(Unit) := lit(int(10000)).
note $COUNT_SCAN_BOUND :: doc("rust crates/kernel/src/segments.rs:87-87 segments::COUNT_SCAN_BOUND [rules: const-as-unit-arrow, usize-as-int] -- The most memberships a count examines when the kept count cannot answer (SEG-1541).").

def $DEFAULT_MEMBERS_PAGE :: arrow(unit, [], u32).
$DEFAULT_MEMBERS_PAGE(Unit) := lit(u32(50)).
note $DEFAULT_MEMBERS_PAGE :: doc("rust crates/kernel/src/segments.rs:93-93 segments::DEFAULT_MEMBERS_PAGE [rules: const-as-unit-arrow] -- The page of `list-segment-members` when the caller names none.").

def $MAX_FULL_REFRESH_SEGMENTS :: arrow(unit, [], int).
$MAX_FULL_REFRESH_SEGMENTS(Unit) := lit(int(5)).
note $MAX_FULL_REFRESH_SEGMENTS :: doc("rust crates/kernel/src/segments.rs:76-76 segments::MAX_FULL_REFRESH_SEGMENTS [rules: const-as-unit-arrow, usize-as-int] -- The most time-dependent segments that are not indexable (SEG-1547).").

def $MAX_HOPS :: arrow(unit, [], int).
$MAX_HOPS(Unit) := lit(int(2)).
note $MAX_HOPS :: doc("rust crates/kernel/src/segments.rs:80-80 segments::MAX_HOPS [rules: const-as-unit-arrow, usize-as-int] -- The most reference fields a predicate may follow from the subject record (SEG-004).").

def $MAX_MEMBERS_PAGE :: arrow(unit, [], u32).
$MAX_MEMBERS_PAGE(Unit) := lit(u32(100)).
note $MAX_MEMBERS_PAGE :: doc("rust crates/kernel/src/segments.rs:91-91 segments::MAX_MEMBERS_PAGE [rules: const-as-unit-arrow] -- The most members one page of `list-segment-members` names.").

def $MAX_NAME_CHARS :: arrow(unit, [], int).
$MAX_NAME_CHARS(Unit) := lit(int(120)).
note $MAX_NAME_CHARS :: doc("rust crates/kernel/src/segments.rs:95-95 segments::MAX_NAME_CHARS [rules: const-as-unit-arrow, usize-as-int] -- The longest segment name, in characters.").

def $MAX_PREDICATE_NODES :: arrow(unit, [], int).
$MAX_PREDICATE_NODES(Unit) := lit(int(200)).
note $MAX_PREDICATE_NODES :: doc("rust crates/kernel/src/segments.rs:78-78 segments::MAX_PREDICATE_NODES [rules: const-as-unit-arrow, usize-as-int] -- The most nodes of a predicate (SEG-004).").

def $MAX_PREVIEW :: arrow(unit, [], u32).
$MAX_PREVIEW(Unit) := lit(u32(1000)).
note $MAX_PREVIEW :: doc("rust crates/kernel/src/segments.rs:89-89 segments::MAX_PREVIEW [rules: const-as-unit-arrow] -- The most persons one preview evaluates (SEG-1542).").

def $MAX_REFRESH_SECONDS :: arrow(unit, [], u32).
$MAX_REFRESH_SECONDS(Unit) := lit(u32(86400)).
note $MAX_REFRESH_SECONDS :: doc("rust crates/kernel/src/segments.rs:83-83 segments::MAX_REFRESH_SECONDS [rules: const-as-unit-arrow]").

def $MAX_SEGMENTS :: arrow(unit, [], int).
$MAX_SEGMENTS(Unit) := lit(int(100)).
note $MAX_SEGMENTS :: doc("rust crates/kernel/src/segments.rs:72-72 segments::MAX_SEGMENTS [rules: const-as-unit-arrow, usize-as-int] -- The most segments a tenant holds (SEG-029).").

def $MAX_SEGMENTS_PER_OBJECT :: arrow(unit, [], int).
$MAX_SEGMENTS_PER_OBJECT(Unit) := lit(int(25)).
note $MAX_SEGMENTS_PER_OBJECT :: doc("rust crates/kernel/src/segments.rs:74-74 segments::MAX_SEGMENTS_PER_OBJECT [rules: const-as-unit-arrow, usize-as-int] -- The most segments whose predicates read any one object type (SEG-029).").

def $MIN_FULL_REFRESH_SECONDS :: arrow(unit, [], u32).
$MIN_FULL_REFRESH_SECONDS(Unit) := lit(u32(900)).
note $MIN_FULL_REFRESH_SECONDS :: doc("rust crates/kernel/src/segments.rs:85-85 segments::MIN_FULL_REFRESH_SECONDS [rules: const-as-unit-arrow] -- The shortest refresh interval of a time-dependent predicate that is not indexable (SEG-1546).").

def $MIN_REFRESH_SECONDS :: arrow(unit, [], u32).
$MIN_REFRESH_SECONDS(Unit) := lit(u32(60)).
note $MIN_REFRESH_SECONDS :: doc("rust crates/kernel/src/segments.rs:82-82 segments::MIN_REFRESH_SECONDS [rules: const-as-unit-arrow] -- The shortest and longest refresh interval of a time-dependent predicate (SEG-017).").

def $Reads.field_names :: arrow(adt(strata.kernel.segments.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], array(str))).
$Reads.field_names(Self, Subject) := case(Self, [[SF, _, Hops, _, _, _] => case(Subject, [[SN] => app(ref(std.set.elements, [str]), app(app(ref(std.set.of_array, [str]), cmp(str)), prim(arrFold(adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))])]), array(str)), [app(ref(std.map.entries, [adt(strata.types.FieldId, []), adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))])]), Hops), prim(arrMap(adt(strata.types.FieldId, []), str), [app(ref(std.set.elements, [adt(strata.types.FieldId, [])]), SF), fn(_, F, adt(strata.types.FieldId, []), [], str, case(F, [[FN] => prim(strAppend, [prim(strAppend, [SN, lit(str("."))]), FN])]))]), fn(_, Acc, array(str), [], arrow(adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))])]), [], array(str)), fn(_, E, adt(std.Tuple2, [adt(strata.types.FieldId, []), adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))])]), [], array(str), case(E, [[R, Pair] => case(R, [[RN] => case(Pair, [[Obj, Fs] => case(Obj, [[ON] => app(app(ref(std.array.concat, [str]), ( prim(boolNot, [app(app(app(ref(std.set.has, [adt(strata.types.FieldId, [])]), cmp(adt(strata.types.FieldId, []))), SF), R)]) -> prim(arrPush(str), [Acc, prim(strAppend, [prim(strAppend, [SN, lit(str("."))]), RN])]) ; Acc )), prim(arrMap(adt(strata.types.FieldId, []), str), [app(ref(std.set.elements, [adt(strata.types.FieldId, [])]), Fs), fn(_, F2, adt(strata.types.FieldId, []), [], str, case(F2, [[FN2] => prim(strAppend, [prim(strAppend, [ON, lit(str("."))]), FN2])]))]))])])])])))])))])]).
note $Reads.field_names :: doc("rust crates/kernel/src/segments.rs:620-635 segments::Reads::field_names [rules: loop-as-recursion] [loops: L626 for carries out: array(str); exits exhausted] -- Every (object type, field) it reads, as `object.field`.").

def $Reads.objects :: arrow(adt(strata.kernel.segments.Reads, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], set(adt(strata.types.ObjectTypeId, [])))).
$Reads.objects(Self, Subject) := case(Self, [[_, _, Hops, _, _, _] => app(app(ref(std.set.of_array, [adt(strata.types.ObjectTypeId, [])]), cmp(adt(strata.types.ObjectTypeId, []))), app(app(ref(std.array.concat, [adt(strata.types.ObjectTypeId, [])]), prim(arrPush(adt(strata.types.ObjectTypeId, [])), [prim(arrEmpty(adt(strata.types.ObjectTypeId, [])), []), Subject])), prim(arrMap(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))]), adt(strata.types.ObjectTypeId, [])), [app(ref(std.map.values, [adt(strata.types.FieldId, []), adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))])]), Hops), fn(_, P, adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), set(adt(strata.types.FieldId, []))]), [], adt(strata.types.ObjectTypeId, []), case(P, [[O, _] => O]))])))]).
note $Reads.objects :: doc("rust crates/kernel/src/segments.rs:613-617 segments::Reads::objects -- Every object type it reads: the subject type and the types its references reach.").

def $Referencing.need :: arrow(adt(strata.kernel.segments.Referencing, []), [], adt(strata.types.StateNeed, [])).
$Referencing.need(Self) := hole(adt(strata.types.StateNeed, []), "crates/kernel/src/segments.rs:1617").
note $Referencing.need :: doc("rust crates/kernel/src/segments.rs:1617-1623 segments::Referencing::need -- The need that names every referrer; a store answers it in record id order and may bound it to the first [`BATCH`] + 1.").

def $SEGMENTS_DEFINE :: arrow(unit, [], str).
$SEGMENTS_DEFINE(Unit) := lit(str("segments-define")).
note $SEGMENTS_DEFINE :: doc("rust crates/kernel/src/segments.rs:62-62 segments::SEGMENTS_DEFINE [rules: const-as-unit-arrow] -- The capability that defining, changing, removing, testing and previewing a segment needs (SEG-007).").

def $SEGMENTS_READ :: arrow(unit, [], str).
$SEGMENTS_READ(Unit) := lit(str("segments-read")).
note $SEGMENTS_READ :: doc("rust crates/kernel/src/segments.rs:64-64 segments::SEGMENTS_READ [rules: const-as-unit-arrow] -- The capability that listing and counting the members of a segment needs (SEG-033).").

def $SEGMENTS_READ_OWN :: arrow(unit, [], str).
$SEGMENTS_READ_OWN(Unit) := lit(str("segments-read-own")).
note $SEGMENTS_READ_OWN :: doc("rust crates/kernel/src/segments.rs:67-67 segments::SEGMENTS_READ_OWN [rules: const-as-unit-arrow] -- The capability that listing one's own visible segments needs; every signed-in person holds it (SEG-1540, D-6555).").

def $SegmentTables.apply :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.kernel.segments.SegmentWrite, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.kernel.segments.WriteConflict, [])]), adt(strata.kernel.segments.SegmentTables, [])))).
$SegmentTables.apply(Self, Write) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.kernel.segments.WriteConflict, [])]), adt(strata.kernel.segments.SegmentTables, [])), "crates/kernel/src/segments.rs:425").
note $SegmentTables.apply :: doc("rust crates/kernel/src/segments.rs:425-496 segments::SegmentTables::apply [rules: loop-as-recursion, mut-threading] [loops: L427 for carries nothing; exits exhausted | L433 for carries nothing; exits exhausted | L439 for carries nothing; exits exhausted | L458 for carries nothing; exits exhausted | L468 for carries nothing; exits exhausted | L471 for carries nothing; exits exhausted | L483 for carries nothing; exits exhausted | L486 for carries nothing; exits exhausted] -- Apply a write the way every store applies it: refuse it whole on a conflict, otherwise apply every row and keep each segment's member count.").

def $SegmentTables.catalog :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], array(adt(strata.kernel.segments.Segment, []))).
$SegmentTables.catalog(Self) := case(Self, [[Segs, _, _, _, _, _, _] => app(ref(std.map.values, [adt(strata.types.SegmentId, []), adt(strata.kernel.segments.Segment, [])]), Segs)]).
note $SegmentTables.catalog :: doc("rust crates/kernel/src/segments.rs:359-361 segments::SegmentTables::catalog -- The segments, in id order.").

def $SegmentTables.check :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.kernel.segments.SegmentWrite, []), [], adt(strata.types.Result, [unit, adt(strata.kernel.segments.WriteConflict, [])]))).
$SegmentTables.check(Self, Write) := hole(adt(strata.types.Result, [unit, adt(strata.kernel.segments.WriteConflict, [])]), "crates/kernel/src/segments.rs:382").
note $SegmentTables.check :: doc("rust crates/kernel/src/segments.rs:382-421 segments::SegmentTables::check [rules: loop-as-recursion] [loops: L383 for carries nothing; exits exhausted, return | L391 for carries nothing; exits exhausted, return | L409 for carries nothing; exits exhausted, return] -- Check that `write` rests on these tables, without changing them.").

def $SegmentTables.due :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.SegmentId, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(int, [], array(adt(strata.kernel.segments.Wake, [])))))).
$SegmentTables.due(Self, Segment, At, Limit) := hole(array(adt(strata.kernel.segments.Wake, [])), "crates/kernel/src/segments.rs:535").
note $SegmentTables.due :: doc("rust crates/kernel/src/segments.rs:535-549 segments::SegmentTables::due [rules: usize-as-int] -- The wake rows of one segment due at `at`, earliest first.").

def $SegmentTables.events_after :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(u64, [], arrow(int, [], array(tuple(u64, adt(strata.kernel.segments.SegmentEvent, [])))))).
$SegmentTables.events_after(Self, After, Limit) := hole(array(tuple(u64, adt(strata.kernel.segments.SegmentEvent, []))), "crates/kernel/src/segments.rs:499").
note $SegmentTables.events_after :: doc("rust crates/kernel/src/segments.rs:499-508 segments::SegmentTables::events_after [rules: usize-as-int] -- The events after position `after`, with their positions.").

def $SegmentTables.members_after :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.SegmentId, []), [], arrow(option(adt(strata.types.PrincipalId, [])), [], arrow(int, [], array(adt(strata.kernel.segments.Membership, [])))))).
$SegmentTables.members_after(Self, Segment, After, Limit) := hole(array(adt(strata.kernel.segments.Membership, [])), "crates/kernel/src/segments.rs:511").
note $SegmentTables.members_after :: doc("rust crates/kernel/src/segments.rs:511-523 segments::SegmentTables::members_after [rules: usize-as-int] -- The memberships of one segment after `after`, in principal order.").

def $SegmentTables.memberships_of :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(adt(strata.types.PrincipalId, []), [], array(adt(strata.kernel.segments.Membership, [])))).
$SegmentTables.memberships_of(Self, Person) := case(Self, [[_, Ms, _, _, _, _, _] => app(app(ref(std.array.filter, [adt(strata.kernel.segments.Membership, [])]), fn(_, M, adt(strata.kernel.segments.Membership, []), [], bool, case(M, [[_, P, _, _] => app(app(eq(adt(strata.types.PrincipalId, [])), P), Person)]))), app(ref(std.map.values, [adt(std.Tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])]), adt(strata.kernel.segments.Membership, [])]), Ms))]).
note $SegmentTables.memberships_of :: doc("rust crates/kernel/src/segments.rs:526-532 segments::SegmentTables::memberships_of -- Every membership of one person.").

def $SegmentTables.rows :: arrow(adt(strata.kernel.segments.SegmentTables, []), [], arrow(array(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, []))), [], adt(strata.kernel.segments.Rows, []))).
$SegmentTables.rows(Self, Pairs) := hole(adt(strata.kernel.segments.Rows, []), "crates/kernel/src/segments.rs:364").
note $SegmentTables.rows :: doc("rust crates/kernel/src/segments.rs:364-379 segments::SegmentTables::rows [rules: loop-as-recursion] [loops: L366 for carries rows: adt(strata.kernel.segments.Rows, []); exits exhausted] -- The rows of `pairs`.").

def $SegmentWrite.is_empty :: arrow(adt(strata.kernel.segments.SegmentWrite, []), [], bool).
$SegmentWrite.is_empty(Self) := hole(bool, "crates/kernel/src/segments.rs:295").
note $SegmentWrite.is_empty :: doc("rust crates/kernel/src/segments.rs:295-306 segments::SegmentWrite::is_empty").

def $SegmentWrite.merge :: arrow(adt(strata.kernel.segments.SegmentWrite, []), [], arrow(adt(strata.kernel.segments.SegmentWrite, []), [], adt(strata.kernel.segments.SegmentWrite, []))).
$SegmentWrite.merge(Self, Other) := hole(adt(strata.kernel.segments.SegmentWrite, []), "crates/kernel/src/segments.rs:309").
note $SegmentWrite.merge :: doc("rust crates/kernel/src/segments.rs:309-326 segments::SegmentWrite::merge [rules: loop-as-recursion, mut-threading] [loops: L310 for carries nothing; exits exhausted] -- Both writes, as one.").

def $affine :: arrow(adt(strata.types.Expr, []), [], bool).
$affine(Lit(Value)) := lit(bool(false)).
$affine(Var(Scope, Field)) := lit(bool(false)).
$affine(Through(Scope, Reference, Field)) := lit(bool(false)).
$affine(Param(Value)) := lit(bool(false)).
$affine(Now()) := lit(bool(true)).
$affine(Principal()) := lit(bool(false)).
$affine(HasRole(Value)) := lit(bool(false)).
$affine(Not(Value)) := lit(bool(false)).
$affine(And(Value)) := lit(bool(false)).
$affine(Or(Value)) := lit(bool(false)).
$affine(Cmp(Op, Left, Right)) := lit(bool(false)).
$affine(In(Item, List)) := lit(bool(false)).
$affine(IsNull(Value)) := lit(bool(false)).
$affine(Len(Value)) := lit(bool(false)).
$affine(Lower(Value)) := lit(bool(false)).
$affine(Contains(Haystack, Needle)) := lit(bool(false)).
$affine(StartsWith(Text, Prefix)) := lit(bool(false)).
$affine(IsSlug(Value)) := lit(bool(false)).
$affine(Graphemes(Value)) := lit(bool(false)).
$affine(IsEmoji(Value)) := lit(bool(false)).
$affine(AncestorOf(X, Y, Object, Via)) := lit(bool(false)).
$affine(If(Condition, Then, Else)) := lit(bool(false)).
$affine(Arith(Add(), Left, Right)) := prim(boolOr, [prim(boolAnd, [app(ref(strata.kernel.segments.affine), Left), prim(boolNot, [app(ref(strata.kernel.segments.reads_now), Right)])]), prim(boolAnd, [app(ref(strata.kernel.segments.affine), Right), prim(boolNot, [app(ref(strata.kernel.segments.reads_now), Left)])])]).
$affine(Arith(Sub(), Left, Right)) := prim(boolAnd, [app(ref(strata.kernel.segments.affine), Left), prim(boolNot, [app(ref(strata.kernel.segments.reads_now), Right)])]).
$affine(Arith(Mul(), Left, Right)) := lit(bool(false)).
$affine(MsBetween(From, To)) := lit(bool(false)).
$affine(Duration(Unit, Amount)) := lit(bool(false)).
$affine(Concat(Left, Right)) := lit(bool(false)).
$affine(Text(Value)) := lit(bool(false)).
note $affine :: doc("rust crates/kernel/src/segments.rs:680-689 segments::affine -- Whether an expression is `now` moved by an amount that does not read the time: `now`, `now + x`, `x + now` or `now - x`.").

def $after_map :: arrow(array(tuple(option(adt(strata.types.Record, [])), option(adt(strata.types.Record, [])))), [], map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), option(adt(strata.types.Record, [])))).
$after_map(Changed) := prim(arrFold(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))]), map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]), option(adt(strata.types.Record, [])))), [Changed, ref(std.map.empty, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]), option(adt(strata.types.Record, []))]), fn(_, Mi, map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]), option(adt(strata.types.Record, []))), [], arrow(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))]), [], map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]), option(adt(strata.types.Record, [])))), fn(_, Ci, adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))]), [], map(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]), option(adt(strata.types.Record, []))), case(Ci, [[Before, After] => (Tgt is case(After, [[] => Before, [_] => After]), case(Tgt, [[] => Mi, [R] => case(R, [[Id, Obj, _, _, _, _, _] => app(app(app(app(ref(std.map.insert, [adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]), option(adt(strata.types.Record, []))]), cmp(adt(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])]))), Mi), con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])], 'Mk', [Obj, Id])), After)])]))])))]).
note $after_map :: doc("rust crates/kernel/src/segments.rs:1982-1992 segments::after_map -- The records a transition changed, by object type and id, as they are after it (`None`: deleted).").

def $analyze :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.Analysis, []), array(str)])))).
$analyze(Schema, Subject, Predicate) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.Analysis, []), array(str)]), "crates/kernel/src/segments.rs:806").
note $analyze :: doc("rust crates/kernel/src/segments.rs:806-893 segments::analyze [rules: loop-as-recursion] [loops: L843 for carries reads: ?, problems: ?; exits exhausted | L851 for carries problems: ?, reads: ?; exits exhausted, continue | L867 for (nested 1) carries fields: ?, problems: ?; exits exhausted] -- Check a predicate against its subject type and derive what it reads (SEG-002 to SEG-004): it type-checks against the subject type and is a truth value; it reads only the person's record, the records its single reference fields reach, the principal, the roles and the time; it has at most [`MAX_PREDICATE_NODES`] nodes and follows at most [`MAX_HOPS`] references.").

def $batch_current :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.kernel.segments.Batch, []), [], bool)).
$batch_current(Catalog, Batch) := case(Batch, [[BSeg, _, BVer, _, _, _, _] => app(app(ref(std.array.any, [adt(strata.kernel.segments.Segment, [])]), fn(_, S, adt(strata.kernel.segments.Segment, []), [], bool, case(S, [[Id, _, _, _, Ver, _, _, _, _, _, _, _, _, _] => prim(boolAnd, [app(app(eq(adt(strata.types.SegmentId, [])), Id), BSeg), prim(u64Eq, [Ver, BVer])])]))), Catalog)]).
note $batch_current :: doc("rust crates/kernel/src/segments.rs:2222-2226 segments::batch_current -- Whether a batch is of the current version of its segment: a batch of a superseded version writes nothing (SEG-025).").

def $batch_load :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.kernel.segments.Batch, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.kernel.segments.BatchLoad, [])))).
$batch_load(Segment, Batch(_, All(), _, After, _, _, _), Now) := case(Segment, [[_, _, Subj, _, _, _, _, _, _, _, _, _, _, _] => con(strata.kernel.segments.BatchLoad, [], 'Page', [Subj, After, prim(iOfInt(u32), [prim(intAdd, [app(ref(strata.kernel.segments.BATCH), lit(unit)), lit(int(1))])])])]).
$batch_load(Segment, Batch(_, Referencing(Field, Record), _, After, _, _, _), Now) := case(Segment, [[_, _, Subj, _, _, _, _, _, _, _, _, _, _, _] => con(strata.kernel.segments.BatchLoad, [], 'Referencing', [Subj, Field, Record, After, prim(iOfInt(u32), [prim(intAdd, [app(ref(strata.kernel.segments.BATCH), lit(unit)), lit(int(1))])])])]).
$batch_load(Segment, Batch(_, Due(), _, _, _, _, _), Now) := case(Segment, [[SegId, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(strata.kernel.segments.BatchLoad, [], 'Due', [SegId, Now, prim(iOfInt(u32), [prim(intAdd, [app(ref(strata.kernel.segments.BATCH), lit(unit)), lit(int(1))])])])]) .
note $batch_load :: doc("rust crates/kernel/src/segments.rs:2229-2250 segments::batch_load -- What a batch loads: one more than a batch, so that it knows whether another follows.").

def $batch_targets :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.kernel.segments.Batch, []), [], arrow(array(adt(strata.types.Record, [])), [], arrow(array(adt(strata.kernel.segments.Wake, [])), [], arrow(adt(strata.types.Timestamp, []), [], tuple(array(adt(strata.kernel.segments.Target, [])), adt(strata.kernel.segments.BatchChange, []))))))).
$batch_targets(Catalog, Batch, Records, Due, Now) := hole(tuple(array(adt(strata.kernel.segments.Target, [])), adt(strata.kernel.segments.BatchChange, [])), "crates/kernel/src/segments.rs:2256").
note $batch_targets :: doc("rust crates/kernel/src/segments.rs:2256-2318 segments::batch_targets [rules: loop-as-recursion] [loops: L2276 for carries out: ?; exits exhausted | L2296 for carries last: ?, out: ?; exits exhausted] -- The persons of one batch (CT-297) from what [`batch_load`] loaded: at most [`BATCH`] subject records (or due wake rows), and the batch that follows it, or its removal when this is the last. A batch that is not current (see [`batch_current`]) evaluates nobody; its caller writes nothing for it (SEG-025), since the row of its scope belongs to the newer version.").

def $changed_fields :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Record, []), [], set(adt(strata.types.FieldId, [])))).
$changed_fields(Before, After) := case(Before, [[_, _, _, _, _, _, BF] => case(After, [[_, _, _, _, _, _, AF] => app(app(ref(std.set.of_array, [adt(strata.types.FieldId, [])]), cmp(adt(strata.types.FieldId, []))), app(app(ref(std.array.filter, [adt(strata.types.FieldId, [])]), fn(_, F, adt(strata.types.FieldId, []), [], bool, prim(boolNot, [app(app(eq(adt(strata.types.Value, [])), app(app(app(app(ref(std.map.get_or, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), BF), F), con(strata.types.Value, [], 'Null', []))), app(app(app(app(ref(std.map.get_or, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), cmp(adt(strata.types.FieldId, []))), AF), F), con(strata.types.Value, [], 'Null', [])))]))), app(app(ref(std.array.concat, [adt(strata.types.FieldId, [])]), app(ref(std.map.keys, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), BF)), app(ref(std.map.keys, [adt(strata.types.FieldId, []), adt(strata.types.Value, [])]), AF))))])]).
note $changed_fields :: doc("rust crates/kernel/src/segments.rs:1657-1665 segments::changed_fields").

def $changes :: arrow(array(adt(strata.types.DomainEvent, [])), [], array(tuple(option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))))).
$changes(Events) := prim(arrFold(adt(strata.types.DomainEvent, []), array(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))]))), [Events, prim(arrEmpty(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))])), []), fn(_, Acc, array(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))])), [], arrow(adt(strata.types.DomainEvent, []), [], array(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))]))), fn(_, Ev, adt(strata.types.DomainEvent, []), [], array(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))])), case(Ev, [[_, _, _, _, _, _, Body] => case(Body, [[_] => Acc, [_, _, _] => Acc, [_, _] => Acc, [R] => prim(arrPush(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))])), [Acc, con(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))], 'Mk', [con(std.Option, [adt(strata.types.Record, [])], 'None', []), con(std.Option, [adt(strata.types.Record, [])], 'Some', [R])])]), [B, A, _] => prim(arrPush(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))])), [Acc, con(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))], 'Mk', [con(std.Option, [adt(strata.types.Record, [])], 'Some', [B]), con(std.Option, [adt(strata.types.Record, [])], 'Some', [A])])]), [B] => prim(arrPush(adt(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))])), [Acc, con(std.Tuple2, [option(adt(strata.types.Record, [])), option(adt(strata.types.Record, []))], 'Mk', [con(std.Option, [adt(strata.types.Record, [])], 'Some', [B]), con(std.Option, [adt(strata.types.Record, [])], 'None', [])])]), [_, _, _] => Acc, [_, _, _] => Acc, [_, _, _, _, _, _, _, _, _] => Acc])])))]).
note $changes :: doc("rust crates/kernel/src/segments.rs:1635-1647 segments::changes -- The records an accepted transition changed, as (before, after), from its events.").

def $count :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(option(array(adt(strata.kernel.segments.Membership, []))), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.types.SegmentCount, []), adt(strata.types.DomainError, [])])))))).
$count(State, Reader, Segment, Rows, Now) := hole(adt(strata.types.Result, [adt(strata.types.SegmentCount, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2575").
note $count :: doc("rust crates/kernel/src/segments.rs:2575-2630 segments::count [rules: loop-as-recursion] [loops: L2613 for carries visible: u64; exits exhausted, ?] -- Count the members of a segment a reader may read (CT-814, SEG-1541): the kept count when the reader reads every subject record; otherwise the visible members among `rows` (every membership, which the store returns up to one more than the bound), refused with `LimitExceeded` (`scan-bound-exceeded`) when there are more than [`COUNT_SCAN_BOUND`].").

def $count_plan :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], adt(strata.kernel.segments.CountPlan, [])))).
$count_plan(Tenant, Reader, Segment) := hole(adt(strata.kernel.segments.CountPlan, []), "crates/kernel/src/segments.rs:2543").
note $count_plan :: doc("rust crates/kernel/src/segments.rs:2543-2569 segments::count_plan -- How the members of a segment are counted for a reader, after [`may_read_members`].").

def $cross :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(array(i64), [], array(i64)))))).
$cross(Moving, Fixed, Env, AtZero, Out) := hole(array(i64), "crates/kernel/src/segments.rs:1429").
note $cross :: doc("rust crates/kernel/src/segments.rs:1429-1440 segments::cross [rules: mut-threading] -- The comparisons of `now` with a value that does not read it, and the instants at which each can change its value, collected into `out`.").

def $decide_targets :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.kernel.segments.Target, [])), [], arrow(adt(strata.kernel.segments.Rows, []), [], arrow(adt(strata.kernel.segments.Occasion, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.Decided, []), adt(strata.types.DomainError, [])])))))).
$decide_targets(Catalog, State, Targets, Rows, Occasion) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2027").
note $decide_targets :: doc("rust crates/kernel/src/segments.rs:2027-2158 segments::decide_targets [rules: loop-as-recursion] [loops: L2044 for carries seen: set(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, []))), decided: adt(strata.kernel.segments.Decided, []); exits exhausted, ?, continue, return] -- Decide the memberships of `targets` on the state after a change (CT-296): one entry event for each person who starts to satisfy the predicate of a segment and one exit event for each who stops (SEG-008, SEG-009), nothing for a person whose membership is as it was (SEG-010), a membership row raised to the current version for a person who stays a member under a changed predicate, the wake row of an indexable predicate, and no entry for an erased person (SEG-037). An evaluation that fails leaves the person as they were and is reported (SEG-030). `rows` must cover every pair of the targets; a record the snapshot does not cover is `InsufficientState`.").

def $decide_write :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.kernel.segments.Target, [])), [], arrow(adt(strata.kernel.segments.Rows, []), [], arrow(adt(strata.kernel.segments.Occasion, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.Decided, []), adt(strata.types.DomainError, [])]))))))).
$decide_write(Catalog, State, Targets, Rows, Occasion, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.Decided, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2177").
note $decide_write :: doc("rust crates/kernel/src/segments.rs:2177-2188 segments::decide_write -- [`decide_targets`] with its events stamped into the write, which is then the whole of what the store applies.").

def $define :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.kernel.segments.Definition, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.Defined, []), adt(strata.types.DomainError, [])]))))).
$define(Tenant, Catalog, Def, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.Defined, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:1129").
note $define :: doc("rust crates/kernel/src/segments.rs:1129-1329 segments::define [rules: loop-as-recursion] [loops: L1174 for carries evidence: ?; exits exhausted | L1240 for carries evidence: ?; exits exhausted, return] -- Decide a definition or a change of one (CT-290). The caller holds `segments-define` (SEG-007); the name is not empty and is not another segment's; the principal field is a required unique string field (SEG-1548); the predicate checks and reads only what SEG-002 allows (SEG-003, SEG-004) and only what the caller may read (SEG-005); a time-dependent predicate declares a refresh interval of one minute to one day, fifteen minutes at least when it is not indexable, and any other predicate declares none (SEG-017, SEG-020, SEG-1546); the tenant stays within one hundred segments, twenty-five reading any one object type and five full refreshes (SEG-029, SEG-1547). The subject type and the principal field of an existing segment do not change: a segment over other people is another segment. A new or changed predicate raises the version and starts the batches that evaluate every person under it (SEG-022, D-5027); a change of name or of visibility keeps the version.").

def $definer_problems :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.kernel.segments.Reads, []), [], array(str)))))).
$definer_problems(Tenant, Definer, Subject, PrincipalField, Reads) := hole(array(str), "crates/kernel/src/segments.rs:927").
note $definer_problems :: doc("rust crates/kernel/src/segments.rs:927-970 segments::definer_problems [rules: loop-as-recursion] [loops: L935 for carries problems: array(str); exits exhausted | L953 for carries named: array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))); exits exhausted | L956 for carries problems: array(str); exits exhausted] -- What the definer of a predicate may not read (SEG-005, D-5028), taking the strict reading: every object type the predicate reads must be readable by the definer without a condition, since a conditional read would let the members show records the definer cannot see; and no field the predicate names, nor the principal field the members are listed by, may carry a per-field read rule (D-6586), since whether it is visible depends on the reader and the record, which a definition cannot know.").

def $derive_segment_id :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.SegmentKey, []), [], adt(strata.types.SegmentId, []))).
$derive_segment_id(Tenant, Key) := hole(adt(strata.types.SegmentId, []), "crates/kernel/src/segments.rs:559").
note $derive_segment_id :: doc("rust crates/kernel/src/segments.rs:559-571 segments::derive_segment_id -- The segment-id of a segment a bundle declares: derived from the tenant and the key, so an install gives the same id every time (D-6582). A name-based identifier of the SHA-256 of both, with the version bits of version 8 and the variant bits of RFC 9562.").

def $draft :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.Expr, []), [], adt(strata.types.Result, [tuple(adt(strata.kernel.segments.Segment, []), adt(strata.kernel.segments.Reads, [])), adt(strata.types.DomainError, [])])))))).
$draft(Tenant, Caller, Subject, PrincipalField, Predicate) := hole(adt(strata.types.Result, [tuple(adt(strata.kernel.segments.Segment, []), adt(strata.kernel.segments.Reads, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2664").
note $draft :: doc("rust crates/kernel/src/segments.rs:2664-2702 segments::draft -- A draft predicate as test and preview take it (CT-293, CT-815), checked as a definition is (SEG-003 to SEG-005).").

def $erase :: arrow(array(adt(strata.kernel.segments.Membership, [])), [], arrow(array(adt(strata.kernel.segments.Wake, [])), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.kernel.segments.Occasion, []), [], tuple(adt(strata.kernel.segments.SegmentWrite, []), array(adt(strata.types.SegmentMembershipEvent, [])))))))).
$erase(Memberships, Wakes, Person, Sealed, Occasion) := hole(tuple(adt(strata.kernel.segments.SegmentWrite, []), array(adt(strata.types.SegmentMembershipEvent, []))), "crates/kernel/src/segments.rs:2363").
note $erase :: doc("rust crates/kernel/src/segments.rs:2363-2397 segments::erase [rules: loop-as-recursion] [loops: L2372 for carries write: ?, events: ?; exits exhausted | L2389 for carries write: ?; exits exhausted] -- The erasure of a person (SEG-036 to SEG-038, D-5031): every membership of the person removed, with one exit event for each, reason erasure, naming the person in the sealed form the caller gives; the wake rows removed; and the person marked erased, so that no later decision enters them.").

def $evaluate :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.Evaluation, []), adt(strata.types.DomainError, [])])))))).
$evaluate(Segment, State, Record, Person, Now) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.Evaluation, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:1514").
note $evaluate :: doc("rust crates/kernel/src/segments.rs:1514-1578 segments::evaluate [rules: loop-as-recursion] [loops: L1568 for carries reads: ?; exits exhausted] -- Evaluate the predicate of a segment for one person on their subject record, at the time given (CT-294, SEG-015, SEG-016): the principal is the person and the roles are theirs; a reference is followed only into a record the snapshot covers. A record it needs and the snapshot does not cover is `InsufficientState` naming it; any other failure, the step budget included, is an `Evaluation` error naming the person and the segment (SEG-030).").

def $evaluate_all :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(set(adt(strata.types.PrincipalId, [])), [], set(adt(strata.types.PrincipalId, [])))))).
$evaluate_all(Segment, State, Now, Erased) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/segments.rs:2809").
note $evaluate_all :: doc("rust crates/kernel/src/segments.rs:2809-2835 segments::evaluate_all [rules: loop-as-recursion] [loops: L2820 for carries out: set(adt(strata.types.PrincipalId, [])); exits exhausted, continue] -- Every person of a subject type that satisfies a predicate, evaluated from scratch on a complete state: what membership must equal (SEG-011). For tests and replay.").

def $from_decl :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.SegmentKey, []), [], arrow(adt(strata.types.SegmentDecl, []), [], arrow(option(adt(strata.types.FieldId, [])), [], arrow(bool, [], adt(strata.types.Result, [adt(strata.kernel.segments.Definition, []), str])))))).
$from_decl(Tenant, Key, Decl, PrincipalField, VisibleToMembers) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.Definition, []), str]), "crates/kernel/src/segments.rs:1044").
note $from_decl :: doc("rust crates/kernel/src/segments.rs:1044-1065 segments::from_decl -- A definition from the declaration of a bundle (D-6580 to D-6582): the id derived from the tenant and the key, the predicate parsed from its text. The principal field is the one the declaration names, else the field `principal` of the subject type.").

def $holds_capability :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], bool))).
$holds_capability(Tenant, Principal, Name) := hole(bool, "crates/kernel/src/segments.rs:973").
note $holds_capability :: doc("rust crates/kernel/src/segments.rs:973-979 segments::holds_capability -- Whether a principal holds a capability; the owner holds every one.").

def $indexable :: arrow(adt(strata.types.Expr, []), [], bool).
$indexable(Lit(Value)) := lit(bool(true)).
$indexable(Var(Scope, Field)) := lit(bool(true)).
$indexable(Through(Scope, Reference, Field)) := lit(bool(true)).
$indexable(Param(Value)) := lit(bool(true)).
$indexable(Now()) := lit(bool(false)).
$indexable(Principal()) := lit(bool(true)).
$indexable(HasRole(Value)) := lit(bool(true)).
$indexable(Not(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(And(Value)) := app(app(ref(std.array.all, [adt(strata.types.Expr, [])]), ref(strata.kernel.segments.indexable)), Value).
$indexable(Or(Value)) := app(app(ref(std.array.all, [adt(strata.types.Expr, [])]), ref(strata.kernel.segments.indexable)), Value).
$indexable(Cmp(Op, Left, Right)) := prim(boolOr, [prim(boolOr, [prim(boolAnd, [app(ref(strata.kernel.segments.affine), Left), prim(boolNot, [app(ref(strata.kernel.segments.reads_now), Right)])]), prim(boolAnd, [app(ref(strata.kernel.segments.affine), Right), prim(boolNot, [app(ref(strata.kernel.segments.reads_now), Left)])])]), prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Left), app(ref(strata.kernel.segments.indexable), Right)])]).
$indexable(In(Item, List)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Item), app(ref(strata.kernel.segments.indexable), List)]).
$indexable(IsNull(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(Len(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(Lower(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(Contains(Haystack, Needle)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Haystack), app(ref(strata.kernel.segments.indexable), Needle)]).
$indexable(StartsWith(Text, Prefix)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Text), app(ref(strata.kernel.segments.indexable), Prefix)]).
$indexable(IsSlug(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(Graphemes(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(IsEmoji(Value)) := app(ref(strata.kernel.segments.indexable), Value).
$indexable(AncestorOf(X, Y, Object, Via)) := lit(bool(false)).
$indexable(If(Condition, Then, Else)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Condition), prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Then), app(ref(strata.kernel.segments.indexable), Else)])]).
$indexable(Arith(Op, Left, Right)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Left), app(ref(strata.kernel.segments.indexable), Right)]).
$indexable(MsBetween(From, To)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), From), app(ref(strata.kernel.segments.indexable), To)]).
$indexable(Duration(Unit, Amount)) := app(ref(strata.kernel.segments.indexable), Amount).
$indexable(Concat(Left, Right)) := prim(boolAnd, [app(ref(strata.kernel.segments.indexable), Left), app(ref(strata.kernel.segments.indexable), Right)]).
$indexable(Text(Value)) := app(ref(strata.kernel.segments.indexable), Value).
note $indexable :: doc("rust crates/kernel/src/segments.rs:693-726 segments::indexable -- Whether every read of the time is one side of a comparison whose other side does not read the time (D-6555), so that each evaluation also gives the next instant the value can change.").

def $invalid :: arrow(str, [], arrow(array(adt(strata.types.Check, [])), [], adt(strata.types.DomainError, []))).
$invalid(Message, Evidence) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/segments.rs:1077").
note $invalid :: doc("rust crates/kernel/src/segments.rs:1077-1079 segments::invalid [rules: into-string-as-str]").

def $locate :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.kernel.segments.Target, []), [], adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])])))).
$locate(Segment, Lookup, Target) := hole(adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:1917").
note $locate :: doc("rust crates/kernel/src/segments.rs:1917-1935 segments::locate -- The subject record of a target, when the snapshot holds it and it still stands for the person.").

def $may_read_members :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], adt(strata.types.Result, [array(adt(strata.types.Check, [])), adt(strata.types.DomainError, [])])))).
$may_read_members(Tenant, Reader, Segment) := hole(adt(strata.types.Result, [array(adt(strata.types.Check, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2408").
note $may_read_members :: doc("rust crates/kernel/src/segments.rs:2408-2453 segments::may_read_members [rules: loop-as-recursion] [loops: L2430 for carries evidence: array(adt(strata.types.Check, [])); exits exhausted, return] -- Whether a reader may see the members of a segment at all (SEG-033, D-5029): the reader holds `segments-read`; the segment is not suspended; and the reader may read, without a condition, every object type the predicate reaches beyond the subject type, since the membership of a person shows what the predicate computes from those records. Readability of each subject record is decided per member by [`member_visible`].").

def $member_visible :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])])))))).
$member_visible(Lookup, Reader, Segment, Record, Now) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2459").
note $member_visible :: doc("rust crates/kernel/src/segments.rs:2459-2483 segments::member_visible -- Whether a reader may be shown one member: the reader may read the person's subject record (KRN-004), and nothing the predicate names or the principal field carries a read rule, which [`definer_problems`] refused at definition and a schema change cannot add without changing the field's definition. A field rule added since is still honoured here: such a member is hidden.").

def $members_page :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(array(adt(strata.kernel.segments.Membership, [])), [], arrow(int, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [tuple(array(adt(strata.types.SegmentMember, [])), option(adt(strata.types.PrincipalId, []))), adt(strata.types.DomainError, [])]))))))).
$members_page(State, Reader, Segment, Rows, Limit, Now) := hole(adt(strata.types.Result, [tuple(array(adt(strata.types.SegmentMember, [])), option(adt(strata.types.PrincipalId, []))), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2489").
note $members_page :: doc("rust crates/kernel/src/segments.rs:2489-2531 segments::members_page [rules: loop-as-recursion, usize-as-int] [loops: L2508 for carries shown: ?; exits exhausted, ?, continue] -- One page of the members of a segment as a reader is shown it (CT-292): of `rows` (a page of memberships in principal order from the store), those whose subject records the reader may read; `state` covers the subject record of each (`StateNeed::ByField` of the principal field). The next cursor is the last person examined when the page was full.").

def $my_segments :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.Principal, []), [], arrow(array(adt(strata.kernel.segments.Membership, [])), [], adt(strata.types.Result, [array(adt(strata.types.SegmentSummary, [])), adt(strata.types.DomainError, [])])))).
$my_segments(Catalog, System(), Memberships) := con(strata.types.Result, [array(adt(strata.types.SegmentSummary, [])), adt(strata.types.DomainError, [])], 'Err', [app(app(ref(strata.kernel.intent.DomainError.new), con(strata.types.ErrorKind, [], 'Unauthorized', [])), prim(strAppend, [app(ref(strata.kernel.segments.SEGMENTS_READ_OWN), lit(unit)), lit(str(" is held by signed-in persons"))]))]).
$my_segments(Catalog, Anonymous(), Memberships) := con(strata.types.Result, [array(adt(strata.types.SegmentSummary, [])), adt(strata.types.DomainError, [])], 'Err', [app(app(ref(strata.kernel.intent.DomainError.new), con(strata.types.ErrorKind, [], 'Unauthorized', [])), prim(strAppend, [app(ref(strata.kernel.segments.SEGMENTS_READ_OWN), lit(unit)), lit(str(" is held by signed-in persons"))]))]).
$my_segments(Catalog, User(Person), Memberships) := con(strata.types.Result, [array(adt(strata.types.SegmentSummary, [])), adt(strata.types.DomainError, [])], 'Ok', [prim(arrFold(adt(strata.kernel.segments.Membership, []), array(adt(strata.types.SegmentSummary, []))), [app(app(ref(std.array.filter, [adt(strata.kernel.segments.Membership, [])]), fn(_, M0, adt(strata.kernel.segments.Membership, []), [], bool, case(M0, [[_, P, _, _] => app(app(eq(adt(strata.types.PrincipalId, [])), P), Person)]))), Memberships), prim(arrEmpty(adt(strata.types.SegmentSummary, [])), []), fn(_, Acc, array(adt(strata.types.SegmentSummary, [])), [], arrow(adt(strata.kernel.segments.Membership, []), [], array(adt(strata.types.SegmentSummary, []))), fn(_, M, adt(strata.kernel.segments.Membership, []), [], array(adt(strata.types.SegmentSummary, [])), case(M, [[MSeg, _, _, Since] => (Found is app(app(ref(std.array.filter, [adt(strata.kernel.segments.Segment, [])]), fn(_, S, adt(strata.kernel.segments.Segment, []), [], bool, case(S, [[Id, _, _, _, _, _, _, _, _, _, Vis, _, _, _] => prim(boolAnd, [app(app(eq(adt(strata.types.SegmentId, [])), Id), MSeg), Vis])]))), Catalog), ( prim(intLt, [lit(int(0)), prim(arrLen(adt(strata.kernel.segments.Segment, [])), [Found])]) -> (First is prim(arrGet(adt(strata.kernel.segments.Segment, [])), [Found, lit(int(0))]), case(First, [[Id2, Name, _, _, _, _, _, _, _, _, _, _, _, _] => prim(arrPush(adt(strata.types.SegmentSummary, [])), [Acc, con(strata.types.SegmentSummary, [], 'SegmentSummary', [Id2, Name, Since])])])) ; Acc ))])))])]).
note $my_segments :: doc("rust crates/kernel/src/segments.rs:2635-2660 segments::my_segments [rules: loop-as-recursion] [loops: L2647 for carries out: array(adt(strata.types.SegmentSummary, [])); exits exhausted] -- The segments marked visible to members that a signed-in person belongs to (CT-813, SEG-1540), from the person's memberships. Every signed-in person holds `segments-read-own` (D-6555); an anonymous caller is refused.").

def $needs_for :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.kernel.segments.Target, [])), [], array(adt(strata.types.StateNeed, []))))).
$needs_for(Catalog, State, Targets) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/segments.rs:1865").
note $needs_for :: doc("rust crates/kernel/src/segments.rs:1865-1914 segments::needs_for [rules: loop-as-recursion] [loops: L1875 for carries wanted: set(adt(strata.types.StateNeed, [])), hops_of: map(adt(strata.types.SegmentId, []), adt(strata.kernel.segments.Reads, [])); exits exhausted, continue | L1901 for (nested 1) carries wanted: set(adt(strata.types.StateNeed, [])); exits exhausted] -- The records a decision over `targets` still needs that `state` does not cover (CT-295, SEG-027): the subject record of each person, then the records its predicate reaches from it. Empty when the decision can be made. A predicate follows one reference, so a shell that loads what this names and asks again is done after two rounds.").

def $next_wake :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], option(adt(strata.types.Timestamp, [])))).
$next_wake(Predicate, Env) := hole(option(adt(strata.types.Timestamp, [])), "crates/kernel/src/segments.rs:1489").
note $next_wake :: doc("rust crates/kernel/src/segments.rs:1489-1507 segments::next_wake -- The next instant after `env.now` at which an indexable predicate can change its value for the person: the earliest instant at which one of its comparisons with the time can change. Each comparison `now + k <op> v` changes at `v - k` or one millisecond later; waking at either is never late, and an early wake evaluates, finds nothing changed and computes the next.").

def $number :: arrow(adt(strata.types.Value, []), [], option(i64)).
$number(Null()) := hole(option(i64), "crates/kernel/src/segments.rs:1423 Null").
$number(Bool(Value2)) := hole(option(i64), "crates/kernel/src/segments.rs:1423 Bool").
$number(Int(Value2)) := hole(option(i64), "crates/kernel/src/segments.rs:1422 Int").
$number(Str(Value2)) := hole(option(i64), "crates/kernel/src/segments.rs:1423 Str").
$number(Time(Value2)) := hole(option(i64), "crates/kernel/src/segments.rs:1422 Time").
$number(Ref(Value2)) := hole(option(i64), "crates/kernel/src/segments.rs:1423 Ref").
$number(List(Value2)) := hole(option(i64), "crates/kernel/src/segments.rs:1423 List").
note $number :: doc("rust crates/kernel/src/segments.rs:1420-1425 segments::number").

def $overlay :: arrow(adt(strata.types.State, []), [], arrow(array(tuple(option(adt(strata.types.Record, [])), option(adt(strata.types.Record, [])))), [], adt(strata.types.State, []))).
$overlay(State, Changed) := hole(adt(strata.types.State, []), "crates/kernel/src/segments.rs:1939").
note $overlay :: doc("rust crates/kernel/src/segments.rs:1939-1978 segments::overlay [rules: loop-as-recursion] [loops: L1948 for carries covered: set(adt(strata.types.StateNeed, [])), next: ?; exits exhausted, continue] -- A snapshot with the changes of a transition laid over it: the state after the commit, as far as the snapshot reaches. Every changed record is covered, so a predicate reads its new value.").

def $pairs :: arrow(array(adt(strata.kernel.segments.Target, [])), [], array(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, [])))).
$pairs(Targets) := hole(array(tuple(adt(strata.types.SegmentId, []), adt(strata.types.PrincipalId, []))), "crates/kernel/src/segments.rs:1853").
note $pairs :: doc("rust crates/kernel/src/segments.rs:1853-1859 segments::pairs -- The pairs whose rows a decision over `targets` needs.").

def $person_of :: arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.PrincipalId, [])))).
$person_of(Record, PrincipalField) := hole(option(adt(strata.types.PrincipalId, [])), "crates/kernel/src/segments.rs:1650").
note $person_of :: doc("rust crates/kernel/src/segments.rs:1650-1655 segments::person_of -- The person a subject record stands for: the principal its principal field holds.").

def $plan_change :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.DomainEvent, [])), [], adt(strata.kernel.segments.ChangePlan, [])))).
$plan_change(Catalog, Schema, Events) := hole(adt(strata.kernel.segments.ChangePlan, []), "crates/kernel/src/segments.rs:1675").
note $plan_change :: doc("rust crates/kernel/src/segments.rs:1675-1766 segments::plan_change [rules: loop-as-recursion] [loops: L1689 for carries plan: adt(strata.kernel.segments.ChangePlan, []); exits exhausted | L1693 for (nested 1) carries direct: set(adt(strata.kernel.segments.Target, [])), plan: adt(strata.kernel.segments.ChangePlan, []); exits exhausted, continue | L1738 for (nested 2) carries plan: adt(strata.kernel.segments.ChangePlan, []); exits exhausted | L1751 for (nested 1) carries direct: set(adt(strata.kernel.segments.Target, [])); exits exhausted] -- Name, from the events of an accepted transition, what the segments must evaluate (CT-295, D-5025): for a segment over object type S, each person whose S record was created, deleted or changed in a field the predicate reads (its principal field, a field it names, a reference it follows, or any field when it reads a system attribute), under the principal before and after; for a record of a type the predicate reaches through reference field r, changed in a field the predicate reads there, the referrers of that record through r; and for a change of a person's roles, the person in every segment whose predicate reads roles. No subject type is scanned.").

def $predicate_check :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.Expr, []), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [adt(strata.kernel.segments.Analysis, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))))))).
$predicate_check(Tenant, Caller, Subject, PrincipalField, Predicate, Evidence) := hole(tuple(adt(strata.types.Result, [adt(strata.kernel.segments.Analysis, []), adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/segments.rs:1083").
note $predicate_check :: doc("rust crates/kernel/src/segments.rs:1083-1115 segments::predicate_check [rules: loop-as-recursion, mut-threading] [loops: L1092 for carries evidence: array(adt(strata.types.Check, [])); exits exhausted | L1107 for carries evidence: array(adt(strata.types.Check, [])); exits exhausted] -- The problems of a predicate that a definition, a test and a preview all refuse (SEG-003, SEG-004, SEG-005): what [`analyze`] finds, then what the caller may not read.").

def $preview :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(array(adt(strata.types.Record, [])), [], arrow(u32, [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [tuple(adt(strata.types.SegmentPreview, []), option(adt(strata.types.RecordId, []))), adt(strata.types.DomainError, [])]))))))).
$preview(State, Caller, DraftSegment, Records, Limit, Now) := hole(adt(strata.types.Result, [tuple(adt(strata.types.SegmentPreview, []), option(adt(strata.types.RecordId, []))), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2751").
note $preview :: doc("rust crates/kernel/src/segments.rs:2751-2789 segments::preview [rules: loop-as-recursion] [loops: L2771 for carries last: ?, examined: u32, matched: u32; exits exhausted, ?, continue, return] -- Preview a draft predicate over at most [`MAX_PREVIEW`] persons after a cursor (CT-815, SEG-1542): no state changes; only subject records the caller may read are evaluated and counted; `records` is the page the store loaded (`StateNeed::PageOf` of `limit` + 1) and `state` covers the records its references reach. The next cursor is the last record examined when more follow.").

def $principal_field_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], array(str)))).
$principal_field_problems(Schema, Subject, Field) := case(Subject, [[SV] => case(Field, [[FV] => case(Schema, [[_, Objects, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => (Look is app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objects), Subject), case(Look, [[] => prim(arrPush(str), [prim(arrEmpty(str), []), prim(strAppend, [lit(str("unknown subject object type ")), SV])]), [Obj] => case(Obj, [[_, _, Fields, _, _, _, _, _, _, _, _] => (FLook is app(app(app(ref(std.map.get, [adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])]), cmp(adt(strata.types.FieldId, []))), Fields), Field), case(FLook, [[] => prim(arrPush(str), [prim(arrEmpty(str), []), prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str("unknown field ")), SV]), lit(str("."))]), FV])]), [Def] => case(Def, [[_, _, Ty, Req, Uniq, _, _, _, _, _] => ( prim(boolAnd, [app(app(eq(adt(strata.types.FieldType, [])), Ty), con(strata.types.FieldType, [], 'Str', [])), prim(boolAnd, [Req, Uniq])]) -> prim(arrEmpty(str), []) ; prim(arrPush(str), [prim(arrEmpty(str), []), prim(strAppend, [prim(strAppend, [prim(strAppend, [SV, lit(str("."))]), FV]), lit(str(" holds the principal of the person, so it must be a required unique string field (SEG-1548)"))])]) )])]))])]))])])]).
note $principal_field_problems :: doc("rust crates/kernel/src/segments.rs:904-919 segments::principal_field_problems -- The problems of the principal field of a subject type (SEG-1548): a required unique string.").

def $reads_now :: arrow(adt(strata.types.Expr, []), [], bool).
$reads_now(Lit(Value)) := lit(bool(false)).
$reads_now(Var(Scope, Field)) := lit(bool(false)).
$reads_now(Through(Scope, Reference, Field)) := lit(bool(false)).
$reads_now(Param(Value)) := lit(bool(false)).
$reads_now(Now()) := lit(bool(true)).
$reads_now(Principal()) := lit(bool(false)).
$reads_now(HasRole(Value)) := lit(bool(false)).
$reads_now(Not(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(And(Value)) := app(app(ref(std.array.any, [adt(strata.types.Expr, [])]), ref(strata.kernel.segments.reads_now)), Value).
$reads_now(Or(Value)) := app(app(ref(std.array.any, [adt(strata.types.Expr, [])]), ref(strata.kernel.segments.reads_now)), Value).
$reads_now(Cmp(Op, Left, Right)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Left), app(ref(strata.kernel.segments.reads_now), Right)]).
$reads_now(In(Item, List)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Item), app(ref(strata.kernel.segments.reads_now), List)]).
$reads_now(IsNull(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(Len(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(Lower(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(Contains(Haystack, Needle)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Haystack), app(ref(strata.kernel.segments.reads_now), Needle)]).
$reads_now(StartsWith(Text, Prefix)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Text), app(ref(strata.kernel.segments.reads_now), Prefix)]).
$reads_now(IsSlug(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(Graphemes(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(IsEmoji(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
$reads_now(AncestorOf(X, Y, Object, Via)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), X), prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Y), prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Object), app(ref(strata.kernel.segments.reads_now), Via)])])]).
$reads_now(If(Condition, Then, Else)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Condition), prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Then), app(ref(strata.kernel.segments.reads_now), Else)])]).
$reads_now(Arith(Op, Left, Right)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Left), app(ref(strata.kernel.segments.reads_now), Right)]).
$reads_now(MsBetween(From, To)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), From), app(ref(strata.kernel.segments.reads_now), To)]).
$reads_now(Duration(Unit, Amount)) := app(ref(strata.kernel.segments.reads_now), Amount).
$reads_now(Concat(Left, Right)) := prim(boolOr, [app(ref(strata.kernel.segments.reads_now), Left), app(ref(strata.kernel.segments.reads_now), Right)]).
$reads_now(Text(Value)) := app(ref(strata.kernel.segments.reads_now), Value).
note $reads_now :: doc("rust crates/kernel/src/segments.rs:645-676 segments::reads_now").

def $reads_of :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], adt(strata.kernel.segments.Reads, []))).
$reads_of(Schema, Segment) := hole(adt(strata.kernel.segments.Reads, []), "crates/kernel/src/segments.rs:897").
note $reads_of :: doc("rust crates/kernel/src/segments.rs:897-901 segments::reads_of -- The reads of a stored segment against a schema. A segment whose predicate no longer checks reads nothing; [`schema_change_problems`] keeps a schema change from bringing that about.").

def $record_needs :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.State, []), [], arrow(array(adt(strata.types.Record, [])), [], array(adt(strata.types.StateNeed, []))))).
$record_needs(Segment, State, Records) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/segments.rs:2793").
note $record_needs :: doc("rust crates/kernel/src/segments.rs:2793-2805 segments::record_needs -- The hop targets every record of `records` needs for a draft or a batch: what [`needs_for`] names for targets located by id.").

def $remove :: arrow(adt(strata.types.TenantState, []), [], arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.SegmentId, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.segments.SegmentWrite, []), adt(strata.types.DomainError, [])]))))).
$remove(Tenant, Catalog, Id, Ctx) := hole(adt(strata.types.Result, [adt(strata.kernel.segments.SegmentWrite, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:1334").
note $remove :: doc("rust crates/kernel/src/segments.rs:1334-1352 segments::remove -- Decide the removal of a segment (CT-291): its memberships, wake rows and batches go with it and no exit event is written (SEG-026, D-5033). The schedule of a time-dependent segment is the refresh job's, which finds no segment and creates nothing.").

def $require_capability :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))))).
$require_capability(Tenant, Principal, Name, Evidence) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))), "crates/kernel/src/segments.rs:981").
note $require_capability :: doc("rust crates/kernel/src/segments.rs:981-999 segments::require_capability [rules: mut-threading]").

def $schema_change_problems :: arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TenantSchema, []), [], array(str)))).
$schema_change_problems(Catalog, Old, New) := hole(array(str), "crates/kernel/src/segments.rs:1356").
note $schema_change_problems :: doc("rust crates/kernel/src/segments.rs:1356-1404 segments::schema_change_problems [rules: loop-as-recursion] [loops: L1362 for carries all: array(str); exits exhausted | L1371 for (nested 1) carries named: array(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.FieldId, []))); exits exhausted | L1374 for (nested 1) carries problems: ?; exits exhausted | L1391 for (nested 1) carries problems: ?; exits exhausted] -- The problems a schema change would give the segments of a tenant (SEG-006): a field a segment names, or the principal field it is listed by, that the new schema removes or retypes.").

def $segment_id_of :: arrow(array(u8), [], adt(strata.types.SegmentId, [])).
$segment_id_of(Bytes) := (Hex is prim(arrFold(u8, str), [Bytes, lit(str("")), fn(_, Acc, str, [], arrow(u8, [], str), fn(_, B, u8, [], str, (Bi is prim(iToInt(u8), [B]), prim(strAppend, [prim(strAppend, [Acc, prim(strSlice, [lit(str("0123456789abcdef")), prim(intDiv, [Bi, lit(int(16))]), lit(int(1))])]), prim(strSlice, [lit(str("0123456789abcdef")), prim(intMod, [Bi, lit(int(16))]), lit(int(1))])]))))]), con(strata.types.SegmentId, [], 'SegmentId', [con(strata.types.Uuid, [], 'Uuid', [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strAppend, [prim(strSlice, [Hex, lit(int(0)), lit(int(8))]), lit(str("-"))]), prim(strSlice, [Hex, lit(int(8)), lit(int(4))])]), lit(str("-"))]), prim(strSlice, [Hex, lit(int(12)), lit(int(4))])]), lit(str("-"))]), prim(strSlice, [Hex, lit(int(16)), lit(int(4))])]), lit(str("-"))]), prim(strSlice, [Hex, lit(int(20)), lit(int(12))])])])])).
note $segment_id_of :: doc("rust crates/kernel/src/segments.rs:575-587 segments::segment_id_of -- A segment-id from its sixteen bytes. The kernel has no uuid dependency of its own, so the id is written in its text form and decoded as the generated type decodes it.").

def $skip_refresh :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.kernel.segments.SegmentWrite, []))).
$skip_refresh(Segment, Now) := case(Segment, [[Id, _, _, _, _, _, _, _, _, _, _, _, _, _] => con(strata.kernel.segments.SegmentWrite, [], 'SegmentWrite', [ref(std.map.empty, [adt(strata.types.SegmentId, []), option(u64)]), prim(arrEmpty(adt(strata.kernel.segments.Seen, [])), []), prim(arrEmpty(adt(strata.kernel.segments.SegmentEvent, [])), []), prim(arrEmpty(adt(strata.kernel.segments.Segment, [])), []), prim(arrEmpty(adt(strata.types.SegmentId, [])), []), prim(arrEmpty(adt(strata.kernel.segments.MembershipChange, [])), []), prim(arrEmpty(adt(strata.kernel.segments.WakeChange, [])), []), prim(arrEmpty(adt(strata.types.SegmentId, [])), []), prim(arrEmpty(adt(strata.kernel.segments.BatchChange, [])), []), prim(arrEmpty(adt(strata.types.PrincipalId, [])), []), prim(arrPush(adt(std.Tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.Timestamp, [])])), [prim(arrEmpty(adt(std.Tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.Timestamp, [])])), []), con(std.Tuple2, [adt(strata.types.SegmentId, []), adt(strata.types.Timestamp, [])], 'Mk', [Id, Now])]), con(std.Option, [adt(std.Tuple2, [u64, u64])], 'None', [])])]).
note $skip_refresh :: doc("rust crates/kernel/src/segments.rs:2352-2357 segments::skip_refresh -- What a refresh for which the daily job quota has no room writes: the time it was skipped, on the segment, and nothing else; no commit is refused for it (SEG-1544).").

def $stamp :: arrow(array(adt(strata.types.SegmentMembershipEvent, [])), [], arrow(adt(strata.types.Context, []), [], array(adt(strata.kernel.segments.SegmentEvent, [])))).
$stamp(Events, Ctx) := case(Ctx, [[Tenant, Pr, _, Now, Corr, _, _, _, _, _] => prim(arrMap(adt(strata.types.SegmentMembershipEvent, []), adt(strata.kernel.segments.SegmentEvent, [])), [Events, fn(_, E, adt(strata.types.SegmentMembershipEvent, []), [], adt(strata.kernel.segments.SegmentEvent, []), con(strata.kernel.segments.SegmentEvent, [], 'SegmentEvent', [Tenant, Now, Pr, Corr, E]))])]).
note $stamp :: doc("rust crates/kernel/src/segments.rs:2162-2173 segments::stamp -- The membership events as the log keeps them, stamped with the context of the decision (D-5023).").

def $start_refresh :: arrow(adt(strata.kernel.segments.Segment, []), [], arrow(array(adt(strata.kernel.segments.Batch, [])), [], arrow(adt(strata.types.Timestamp, []), [], option(adt(strata.kernel.segments.Batch, []))))).
$start_refresh(Segment, Pending, Now) := case(Segment, [[Id, _, _, _, Ver, TimeDep, Indexable, _, _, _, _, _, _, _] => ( prim(boolNot, [TimeDep]) -> con(std.Option, [adt(strata.kernel.segments.Batch, [])], 'None', []) ; (Running is app(app(ref(std.array.any, [adt(strata.kernel.segments.Batch, [])]), fn(_, B, adt(strata.kernel.segments.Batch, []), [], bool, case(B, [[BSeg, BScope, BVer, _, _, _, _] => prim(boolAnd, [prim(boolAnd, [app(app(eq(adt(strata.types.SegmentId, [])), BSeg), Id), prim(u64Eq, [BVer, Ver])]), app(app(eq(adt(strata.kernel.segments.BatchScope, [])), BScope), con(strata.kernel.segments.BatchScope, [], 'All', []))])]))), Pending), ( Running -> con(std.Option, [adt(strata.kernel.segments.Batch, [])], 'None', []) ; con(std.Option, [adt(strata.kernel.segments.Batch, [])], 'Some', [con(strata.kernel.segments.Batch, [], 'Batch', [Id, ( Indexable -> con(strata.kernel.segments.BatchScope, [], 'Due', []) ; con(strata.kernel.segments.BatchScope, [], 'All', []) ), Ver, con(std.Option, [adt(strata.types.RecordId, [])], 'None', []), con(strata.types.SegmentReason, [], 'Refresh', []), lit(u64(0)), Now])]) ) ) ) ]).
note $start_refresh :: doc("rust crates/kernel/src/segments.rs:2324-2348 segments::start_refresh -- The continuation a refresh job starts at `now` (SEG-018, SEG-019, SEG-1545): every person for a time-dependent predicate that is not indexable, the persons whose wake time has passed for one that is, and nothing for a predicate that does not read the time (SEG-020). A full refresh does not restart a continuation that already evaluates every person.").

def $suspended :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], bool)).
$suspended(Tenant, Segment) := hole(bool, "crates/kernel/src/segments.rs:1006").
note $suspended :: doc("rust crates/kernel/src/segments.rs:1006-1021 segments::suspended -- Whether the definer of a segment still passes the checks of its definition. The question D-5028 leaves open, whether a later withdrawal of the definer's permission suspends the segment, is answered the strict way: while the definer would no longer be allowed to define it, nobody may read its members or count them. Its membership is still kept, so it equals the evaluation again the moment the permission returns.").

def $targets :: arrow(adt(strata.kernel.segments.ChangePlan, []), [], arrow(array(adt(strata.kernel.segments.Segment, [])), [], arrow(array(tuple(adt(strata.kernel.segments.Referencing, []), array(adt(strata.types.Record, [])))), [], arrow(map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), option(adt(strata.types.Record, []))), [], arrow(u64, [], arrow(adt(strata.types.Timestamp, []), [], tuple(array(adt(strata.kernel.segments.Target, [])), array(adt(strata.kernel.segments.Batch, []))))))))).
$targets(Plan, Catalog, Referenced, After, Hop, Now) := hole(tuple(array(adt(strata.kernel.segments.Target, [])), array(adt(strata.kernel.segments.Batch, []))), "crates/kernel/src/segments.rs:1774").
note $targets :: doc("rust crates/kernel/src/segments.rs:1774-1850 segments::targets [rules: loop-as-recursion] [loops: L1784 for carries batches: ?, out: ?; exits exhausted | L1804 for (nested 1) carries taken: set(adt(strata.types.PrincipalId, [])); exits exhausted | L1808 for (nested 1) carries taken: set(adt(strata.types.PrincipalId, [])), out: ?, batches: ?; exits exhausted | L1811 for (nested 2) carries cut: bool, last: ?, taken: set(adt(strata.types.PrincipalId, [])), out: ?; exits exhausted, break, continue] -- Bound a plan to [`BATCH`] persons a segment (SEG-028): the persons whose subject record changed first, then the referrers the store found (in record id order, at most [`BATCH`] + 1 for each referenced record, taken as they are after the change: `after` holds the records the transition changed). What does not fit is left to a continuation in the same write: the remaining referrers of a record from the last one taken, or, when the changed subject records alone are more than a batch, every person of the subject type.").

def $test_predicate :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.segments.Segment, []), [], arrow(adt(strata.kernel.segments.Reads, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.types.SegmentTestResult, []), adt(strata.types.DomainError, [])]))))))).
$test_predicate(State, Caller, DraftSegment, Reads, Person, Now) := hole(adt(strata.types.Result, [adt(strata.types.SegmentTestResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/segments.rs:2707").
note $test_predicate :: doc("rust crates/kernel/src/segments.rs:2707-2744 segments::test_predicate -- Test a draft predicate against one person (CT-293, SEG-035): no state changes; the value and the names of the fields it read; only for a person whose subject record the caller may read, any other being `UnknownRecord`, as a person without one is.").

def $thresholds :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(adt(strata.kernel.expr.Env, []), [], arrow(array(i64), [], array(i64))))).
$thresholds(Expr, Env, AtZero, Out) := hole(array(i64), "crates/kernel/src/segments.rs:1442").
note $thresholds :: doc("rust crates/kernel/src/segments.rs:1442-1483 segments::thresholds [rules: loop-as-recursion, mut-threading] [loops: L1456 for carries nothing; exits exhausted]").

def $walk :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.segments.Raw, []), [], arrow(array(str), [], tuple(adt(strata.kernel.segments.Raw, []), array(str))))).
$walk(Lit(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:741 Lit").
$walk(Var(Scope, Field), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:742 Var").
$walk(Through(Scope, Reference, Field), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:749 Through").
$walk(Param(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:759 Param").
$walk(Now(), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:762 Now").
$walk(Principal(), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:763 Principal").
$walk(HasRole(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:763 HasRole").
$walk(Not(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 Not").
$walk(And(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:773 And").
$walk(Or(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:773 Or").
$walk(Cmp(Op, Left, Right), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 Cmp").
$walk(In(Item, List), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 In").
$walk(IsNull(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 IsNull").
$walk(Len(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 Len").
$walk(Lower(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 Lower").
$walk(Contains(Haystack, Needle), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 Contains").
$walk(StartsWith(Text, Prefix), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 StartsWith").
$walk(IsSlug(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 IsSlug").
$walk(Graphemes(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 Graphemes").
$walk(IsEmoji(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 IsEmoji").
$walk(AncestorOf(X, Y, Object, Via), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:778 AncestorOf").
$walk(If(Condition, Then, Else), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:794 If").
$walk(Arith(Op, Left, Right), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 Arith").
$walk(MsBetween(From, To), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 MsBetween").
$walk(Duration(Unit, Amount), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 Duration").
$walk(Concat(Left, Right), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:790 Concat").
$walk(Text(Value), Raw, Problems) := hole(tuple(adt(strata.kernel.segments.Raw, []), array(str)), "crates/kernel/src/segments.rs:772 Text").
note $walk :: doc("rust crates/kernel/src/segments.rs:739-800 segments::walk [rules: loop-as-recursion, mut-threading] [loops: L774 for carries nothing; exits exhausted]").

