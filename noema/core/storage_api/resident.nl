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
$HeldHeader.of(Generation, Tenant) := hole(adt(strata.storage_api.resident.HeldHeader, []), "crates/storage-api/src/resident.rs:120").
note $HeldHeader.of :: doc("rust crates/storage-api/src/resident.rs:120-128 resident::HeldHeader::of").

def $HeldHeader.state :: arrow(adt(strata.storage_api.resident.HeldHeader, []), [], arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.StateRevision, []), [], arrow(u64, [], arrow(u64, [], adt(strata.types.TenantState, [])))))).
$HeldHeader.state(Self, Tenant, Revision, NextRecord, EventSeq) := hole(adt(strata.types.TenantState, []), "crates/storage-api/src/resident.rs:98").
note $HeldHeader.state :: doc("rust crates/storage-api/src/resident.rs:98-118 resident::HeldHeader::state -- The header of a state: the held documents and the counters the store just read. No records, no ledger.").

def $RECORD_OVERHEAD :: arrow(unit, [], u64).
$RECORD_OVERHEAD(Unit) := lit(u64(64)).
note $RECORD_OVERHEAD :: doc("rust crates/storage-api/src/resident.rs:178-178 resident::RECORD_OVERHEAD [rules: const-as-unit-arrow] -- The fixed charge per record entry, over the canonical length of the record.").

def $Resident.admit :: arrow(adt(strata.storage_api.resident.HeldHeader, []), [], adt(strata.storage_api.resident.Resident, [])).
$Resident.admit(Held) := hole(adt(strata.storage_api.resident.Resident, []), "crates/storage-api/src/resident.rs:190").
note $Resident.admit :: doc("rust crates/storage-api/src/resident.rs:190-204 resident::Resident::admit").

def $entry_bytes :: arrow(tuple(adt(strata.types.ObjectTypeId, []), adt(strata.types.RecordId, [])), [], arrow(option(adt(strata.types.Record, [])), [], u64)).
$entry_bytes(Key, Record) := hole(u64, "crates/storage-api/src/resident.rs:218").
note $entry_bytes :: doc("rust crates/storage-api/src/resident.rs:218-224 resident::entry_bytes [rules: alias-expanded]").

def $invalidated_by :: arrow(adt(strata.types.StateDelta, []), [], adt(strata.storage_api.resident.Invalidated, [])).
$invalidated_by(Delta) := hole(adt(strata.storage_api.resident.Invalidated, []), "crates/storage-api/src/resident.rs:294").
note $invalidated_by :: doc("rust crates/storage-api/src/resident.rs:294-316 resident::invalidated_by [rules: loop-as-recursion] [loops: L296 for carries keys: ?; exits exhausted, return] -- The invalidation map. The match is exhaustive, so a new kind of operation must be placed here.").

def $writes_header :: arrow(adt(strata.types.StateDelta, []), [], bool).
$writes_header(Delta) := hole(bool, "crates/storage-api/src/resident.rs:269").
note $writes_header :: doc("rust crates/storage-api/src/resident.rs:269-281 resident::writes_header -- Whether a delta writes a part of the header: the tenant row, the schema, a member or a setting.").

