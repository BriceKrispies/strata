module strata.storage_api.resident.

type $HeldHeader :: HeldHeader(generation: adt(strata.storage_api.generation.Generation, []), name: str, schema: adt(strata.types.TenantSchema, []), members: map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), setting_values: option(adt(strata.types.SettingValues, []))).
derive $HeldHeader :: [eq].
note $HeldHeader :: doc("rust crates/storage-api/src/resident.rs:86 resident::HeldHeader -- A header an adapter may serve from instead of decoding the tenant's documents: what a caller holds for a tenant, with the generation it was read at.").
type $HeldLoad :: HeldLoad(loaded: adt(strata.storage_api.generation.Loaded, []), header_decoded: bool).
derive $HeldLoad :: [eq].
note $HeldLoad :: doc("rust crates/storage-api/src/resident.rs:133 resident::HeldLoad -- What [`Store::load_at_held`] and [`Store::load_complete_at_held`] return.").
type $ResidentStats :: ResidentStats(hits: u64, misses: u64, decodes: u64, resident_bytes: u64, resident_tenants: u64, record_hits: u64, record_misses: u64, hit_saved_bytes: u64, hit_saved_rows: u64, resident_records: u64, evictions: u64, invalidations: u64, rereads: u64).
derive $ResidentStats :: [eq].
note $ResidentStats :: doc("rust crates/storage-api/src/resident.rs:142 resident::ResidentStats -- What a [`ResidentStore`] counts. All read without a lock.").
type $Resident :: Resident(held: adt(strata.storage_api.resident.HeldHeader, []), schema_version: u64, schema_hash: str, bytes: u64).
note $Resident :: doc("rust crates/storage-api/src/resident.rs:180 resident::Resident").
type $RecordEntry :: RecordEntry(record: option(adt(strata.types.Record, [])), bytes: u64, referenced: bool).
note $RecordEntry :: doc("rust crates/storage-api/src/resident.rs:211 resident::RecordEntry -- A record entry: the record, or `None` for a held absence. Valid at the tenant's stamp.").
type $Tenant :: Tenant(header: option(adt(strata.storage_api.resident.Resident, [])), stamp: option(adt(strata.storage_api.generation.Generation, [])), records: map(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), adt(strata.storage_api.resident.RecordEntry, [])), hand: option(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])))).
note $Tenant :: doc("rust crates/storage-api/src/resident.rs:228 resident::Tenant -- Everything held for one tenant, behind the tenant runtime's lock.").
type $Invalidated :: All() | Keys(set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])))).
derive $Invalidated :: [eq].
note $Invalidated :: doc("rust crates/storage-api/src/resident.rs:285 resident::Invalidated -- The record entries a delta invalidates: the invalidation map of the working set.").
type $Read :: Needs(array(adt(strata.types.StateNeed, []))) | Complete().
note $Read :: doc("rust crates/storage-api/src/resident.rs:320 resident::Read -- What a read asks for.").

def $ENTRY_OVERHEAD :: arrow(unit, [], u64).
$ENTRY_OVERHEAD(Unit) := lit(u64(128)).
note $ENTRY_OVERHEAD :: doc("rust crates/storage-api/src/resident.rs:175-175 resident::ENTRY_OVERHEAD [rules: const-as-unit-arrow] -- The fixed charge per header entry, over the canonical length of its documents.").

def $HeldHeader.of :: arrow(adt(strata.storage_api.generation.Generation, []), [], arrow(adt(strata.types.TenantState, []), [], adt(strata.storage_api.resident.HeldHeader, []))).
$HeldHeader.of(Generation, Tenant) := case(Tenant, [[F986, F987, F988, F989, F990, F991, F992, F993, F994, F995, F996] => con(strata.storage_api.resident.HeldHeader, [], 'HeldHeader', [Generation, F987, F991, F992, F994])]).
note $HeldHeader.of :: doc("rust crates/storage-api/src/resident.rs:120-128 resident::HeldHeader::of").

def $HeldHeader.state :: arrow(adt(strata.storage_api.resident.HeldHeader, []), [], arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.StateRevision, []), [], arrow(u64, [], arrow(u64, [], adt(strata.types.TenantState, [])))))).
$HeldHeader.state(Self, Tenant, Revision, NextRecord, EventSeq) := case(Self, [[F997, F998, F999, F1000, F1001] => con(strata.types.TenantState, [], 'TenantState', [Tenant, F998, Revision, NextRecord, EventSeq, F999, F1000, ref(std.map.empty, [adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))]), F1001, con(std.Option, [adt(strata.types.LedgerState, [])], 'None', []), con(std.Option, [map(str, adt(strata.types.SummaryState, []))], 'None', [])])]).
note $HeldHeader.state :: doc("rust crates/storage-api/src/resident.rs:98-118 resident::HeldHeader::state -- The header of a state: the held documents and the counters the store just read. No records, no ledger.").

def $RECORD_OVERHEAD :: arrow(unit, [], u64).
$RECORD_OVERHEAD(Unit) := lit(u64(64)).
note $RECORD_OVERHEAD :: doc("rust crates/storage-api/src/resident.rs:178-178 resident::RECORD_OVERHEAD [rules: const-as-unit-arrow] -- The fixed charge per record entry, over the canonical length of the record.").

def $Resident.admit :: arrow(adt(strata.storage_api.resident.HeldHeader, []), [], adt(strata.storage_api.resident.Resident, [])).
$Resident.admit(Held) := case(Held, [[F1002, F1003, F1004, F1005, F1006] => ((Sch is app(ref(strata.kernel.canon.canonical_json), app(ref(strata.kernel.json.types.TenantSchema), F1004)), MemJ is app(app(app(ref(strata.kernel.json.map, [adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))]), ref(strata.kernel.json.types.PrincipalId)), app(ref(strata.kernel.json.set, [adt(strata.types.RoleId, [])]), ref(strata.kernel.json.types.RoleId))), F1005), MemLen is prim(strByteLen, [app(ref(strata.kernel.canon.canonical_json), MemJ)]), SvLen is case(F1006, [[] => lit(int(0)), [SvX] => prim(strByteLen, [app(ref(strata.kernel.canon.canonical_json), app(ref(strata.kernel.json.types.SettingValues), SvX))])]), Rest is prim(intAdd, [prim(intAdd, [MemLen, SvLen]), prim(strByteLen, [F1003])]), Total is prim(intAdd, [prim(strByteLen, [Sch]), Rest]), Bytes is prim(u64Add, [prim(u64OfInt, [Total]), app(ref(strata.storage_api.resident.ENTRY_OVERHEAD), lit(unit))]), con(strata.storage_api.resident.Resident, [], 'Resident', [Held, case(F1004, [[F1007, F1008, F1009, F1010, F1011, F1012, F1013, F1014, F1015, F1016, F1017, F1018, F1019, F1020, F1021, F1022, F1023, F1024, F1025, F1026, F1027, F1028, F1029, F1030, F1031] => case(F1007, [[F1032] => F1032])]), app(ref(strata.kernel.canon.hash_bytes), app(ref(std.str.bytes), Sch)), Bytes])))]).
note $Resident.admit :: doc("rust crates/storage-api/src/resident.rs:190-204 resident::Resident::admit").

def $entry_bytes :: arrow(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), [], arrow(option(adt(strata.types.Record, [])), [], u64)).
$entry_bytes(Key, Record) := case(Record, [[] => prim(u64Add, [prim(u64OfInt, [prim(intAdd, [prim(strByteLen, [case(Key, [[F1033, F1034] => case(F1033, [[F1035] => F1035])])]), lit(int(8))])]), app(ref(strata.storage_api.resident.RECORD_OVERHEAD), lit(unit))]), [Rr] => prim(u64Add, [prim(u64OfInt, [prim(strByteLen, [app(ref(strata.kernel.canon.canonical_json), app(ref(strata.kernel.json.types.Record), Rr))])]), app(ref(strata.storage_api.resident.RECORD_OVERHEAD), lit(unit))])]).
note $entry_bytes :: doc("rust crates/storage-api/src/resident.rs:218-224 resident::entry_bytes [rules: alias-expanded]").

def $invalidated_by :: arrow(adt(strata.types.StateDelta, []), [], adt(strata.storage_api.resident.Invalidated, [])).
$invalidated_by(Delta) := case(Delta, [[_, _, _, _, _, Ops1036] => (Hit1037 is app(app(ref(std.array.any, [adt(strata.types.DeltaOp, [])]), fn(_, O1042, adt(strata.types.DeltaOp, []), [], bool, case(O1042, [[_] => lit(bool(true)), [_] => lit(bool(true)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_, _, _] => lit(bool(false)), [_, _] => lit(bool(false)), [_] => lit(bool(false)), [_] => lit(bool(false))]))), Ops1036), Ks1038 is prim(arrFold(adt(strata.types.DeltaOp, []), set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])))), [Ops1036, ref(std.set.empty, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))]), fn(_, A1039, set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))), [], arrow(adt(strata.types.DeltaOp, []), [], set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])))), fn(_, E1040, adt(strata.types.DeltaOp, []), [], set(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))), case(E1040, [[_] => A1039, [_] => A1039, [_, _] => A1039, [R1041] => app(app(app(ref(std.set.insert, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])))), A1039), con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])], 'Mk', [case(R1041, [[F1043, F1044, F1045, F1046, F1047, F1048, F1049] => F1044]), case(R1041, [[F1050, F1051, F1052, F1053, F1054, F1055, F1056] => F1050])])), [Ob, Id] => app(app(app(ref(std.set.insert, [tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, []))]), cmp(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])))), A1039), con(std.Tuple2, [adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])], 'Mk', [Ob, Id])), [_] => A1039, [_, _, _] => A1039, [_, _] => A1039, [_] => A1039, [_] => A1039])))]), ( Hit1037 -> con(strata.storage_api.resident.Invalidated, [], 'All', []) ; con(strata.storage_api.resident.Invalidated, [], 'Keys', [Ks1038]) ))]).
note $invalidated_by :: doc("rust crates/storage-api/src/resident.rs:294-316 resident::invalidated_by [rules: loop-as-recursion] [loops: L296 for carries keys: ?; exits exhausted, return] -- The invalidation map. The match is exhaustive, so a new kind of operation must be placed here.").

def $writes_header :: arrow(adt(strata.types.StateDelta, []), [], bool).
$writes_header(Delta) := case(Delta, [[_, _, _, _, _, Ops] => app(app(ref(std.array.any, [adt(strata.types.DeltaOp, [])]), fn(_, O1057, adt(strata.types.DeltaOp, []), [], bool, case(O1057, [[_] => lit(bool(true)), [_] => lit(bool(true)), [_, _] => lit(bool(true)), [_] => lit(bool(false)), [_, _] => lit(bool(false)), [_] => lit(bool(true)), [_, _, _] => lit(bool(true)), [_, _] => lit(bool(true)), [_] => lit(bool(false)), [_] => lit(bool(false))]))), Ops)]).
note $writes_header :: doc("rust crates/storage-api/src/resident.rs:269-281 resident::writes_header -- Whether a delta writes a part of the header: the tenant row, the schema, a member or a setting.").

