module strata.storage_api.sealed.

type $Token :: Token(key_id: str, blinds: str, payload: str).
derive $Token :: [eq].
note $Token :: doc("rust crates/storage-api/src/sealed.rs:98 sealed::Token -- The parts of a token: `sealed:v1:<key id>:<blind hashes, comma-separated>:<payload>`.").
type $Plan :: Plan(objects: map(adt(strata.types.ObjectTypeId, []), map(adt(strata.types.FieldId, []), adt(strata.types.PersonalDeclaration, [])))).
note $Plan :: doc("rust crates/storage-api/src/sealed.rs:227 sealed::Plan -- The personal declarations of a schema, by object type and field.").

def $AUDIT_PERSONAL_MEMBERS :: arrow(unit, [], array(str)).
$AUDIT_PERSONAL_MEMBERS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("login"))]), lit(str("email"))]), lit(str("address"))]), lit(str("display_name"))]), lit(str("userName"))]), lit(str("previous"))]), lit(str("value"))]).
note $AUDIT_PERSONAL_MEMBERS :: doc("rust crates/storage-api/src/sealed.rs:86-94 sealed::AUDIT_PERSONAL_MEMBERS [rules: const-as-unit-arrow] -- Members of an audit line that hold a person's data: sealed under the key of the person the first subject member names, when one does.").

def $AUDIT_SCOPE :: arrow(unit, [], str).
$AUDIT_SCOPE(Unit) := lit(str("audit")).
note $AUDIT_SCOPE :: doc("rust crates/storage-api/src/sealed.rs:77-77 sealed::AUDIT_SCOPE [rules: const-as-unit-arrow] -- The scope of the members of an audit line, in place of an object type.").

def $AUDIT_SUBJECT_MEMBERS :: arrow(unit, [], array(str)).
$AUDIT_SUBJECT_MEMBERS(Unit) := prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str("principal"))]), lit(str("actor"))]), lit(str("subject"))]), lit(str("by"))]), lit(str("owner"))]), lit(str("acted_for"))]).
note $AUDIT_SUBJECT_MEMBERS :: doc("rust crates/storage-api/src/sealed.rs:81-82 sealed::AUDIT_SUBJECT_MEMBERS [rules: const-as-unit-arrow] -- Members of an audit line that name a person: each is sealed under the key of the person it names, when it holds a principal id.").

def $BLIND_PREFIX :: arrow(unit, [], str).
$BLIND_PREFIX(Unit) := lit(str("blind:v1:")).
note $BLIND_PREFIX :: doc("rust crates/storage-api/src/sealed.rs:70-70 sealed::BLIND_PREFIX [rules: const-as-unit-arrow] -- The start of the value a lookup of a blind hash names (never stored in a record).").

def $MAX_LAYERS :: arrow(unit, [], int).
$MAX_LAYERS(Unit) := lit(int(16)).
note $MAX_LAYERS :: doc("rust crates/storage-api/src/sealed.rs:74-74 sealed::MAX_LAYERS [rules: const-as-unit-arrow, usize-as-int] -- The most layers a value is opened through: a field whose subject is more principals than this stays sealed.").

def $Plan.declaration :: arrow(adt(strata.storage_api.sealed.Plan, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], option(adt(strata.types.PersonalDeclaration, []))))).
$Plan.declaration(Self, Object, Field) := hole(option(adt(strata.types.PersonalDeclaration, [])), "crates/storage-api/src/sealed.rs:256").
note $Plan.declaration :: doc("rust crates/storage-api/src/sealed.rs:256-260 sealed::Plan::declaration").

def $Plan.is_empty :: arrow(adt(strata.storage_api.sealed.Plan, []), [], bool).
$Plan.is_empty(Self) := hole(bool, "crates/storage-api/src/sealed.rs:252").
note $Plan.is_empty :: doc("rust crates/storage-api/src/sealed.rs:252-254 sealed::Plan::is_empty").

def $Plan.of :: arrow(adt(strata.types.TenantSchema, []), [], adt(strata.storage_api.sealed.Plan, [])).
$Plan.of(Schema) := hole(adt(strata.storage_api.sealed.Plan, []), "crates/storage-api/src/sealed.rs:232").
note $Plan.of :: doc("rust crates/storage-api/src/sealed.rs:232-250 sealed::Plan::of [rules: loop-as-recursion] [loops: L234 for carries plan: adt(strata.storage_api.sealed.Plan, []); exits exhausted]").

def $TOKEN_PREFIX :: arrow(unit, [], str).
$TOKEN_PREFIX(Unit) := lit(str("sealed:v1:")).
note $TOKEN_PREFIX :: doc("rust crates/storage-api/src/sealed.rs:67-67 sealed::TOKEN_PREFIX [rules: const-as-unit-arrow] -- The start of every sealed value.").

def $Token.blind_hashes :: arrow(adt(strata.storage_api.sealed.Token, []), [], array(str)).
$Token.blind_hashes(Self) := hole(array(str), "crates/storage-api/src/sealed.rs:107").
note $Token.blind_hashes :: doc("rust crates/storage-api/src/sealed.rs:107-109 sealed::Token::blind_hashes [rules: iterator-as-array] -- The blind hashes one by one.").

def $blind_matches :: arrow(str, [], arrow(adt(strata.types.Value, []), [], bool)).
$blind_matches(Stored, Wanted) := hole(bool, "crates/storage-api/src/sealed.rs:150").
note $blind_matches :: doc("rust crates/storage-api/src/sealed.rs:150-158 sealed::blind_matches -- Whether a stored token answers a lookup of a blind hash.").

def $blind_value :: arrow(str, [], adt(strata.types.Value, [])).
$blind_value(Hash) := hole(adt(strata.types.Value, []), "crates/storage-api/src/sealed.rs:140").
note $blind_value :: doc("rust crates/storage-api/src/sealed.rs:140-142 sealed::blind_value -- The value a lookup of a blind hash names.").

def $decode_plain(TT) :: arrow(str, [], option(TT)).
$decode_plain(Plain) := hole(option(TT), "crates/storage-api/src/sealed.rs:307").
note $decode_plain :: doc("rust crates/storage-api/src/sealed.rs:307-309 sealed::decode_plain").

def $format_token :: arrow(str, [], arrow(str, [], arrow(str, [], str))).
$format_token(KeyId, Blinds, Payload) := hole(str, "crates/storage-api/src/sealed.rs:130").
note $format_token :: doc("rust crates/storage-api/src/sealed.rs:130-132 sealed::format_token -- The token of a payload sealed under `key_id` with `blinds`.").

def $index_values :: arrow(adt(strata.types.Value, []), [], option(array(adt(strata.types.Value, [])))).
$index_values(Value) := hole(option(array(adt(strata.types.Value, []))), "crates/storage-api/src/sealed.rs:163").
note $index_values :: doc("rust crates/storage-api/src/sealed.rs:163-169 sealed::index_values -- What the record index holds of a field value: `Some` of the blind lookup values of a token (none for a field that is not searchable), `None` for a value that is not sealed and is indexed as it is (WG-5112).").

def $is_blind :: arrow(adt(strata.types.Value, []), [], bool).
$is_blind(Value) := hole(bool, "crates/storage-api/src/sealed.rs:145").
note $is_blind :: doc("rust crates/storage-api/src/sealed.rs:145-147 sealed::is_blind -- Whether a lookup value names a blind hash.").

def $is_sealed :: arrow(adt(strata.types.Value, []), [], bool).
$is_sealed(Value) := hole(bool, "crates/storage-api/src/sealed.rs:135").
note $is_sealed :: doc("rust crates/storage-api/src/sealed.rs:135-137 sealed::is_sealed -- Whether a value is a token: sealed, opened or not.").

def $parse_token :: arrow(str, [], option(adt(strata.storage_api.sealed.Token, []))).
$parse_token(Text) := hole(option(adt(strata.storage_api.sealed.Token, [])), "crates/storage-api/src/sealed.rs:113").
note $parse_token :: doc("rust crates/storage-api/src/sealed.rs:113-127 sealed::parse_token -- The parts of a token, or `None` when `text` is not one.").

def $principals_in :: arrow(option(adt(strata.types.Value, [])), [], array(adt(strata.types.PrincipalId, []))).
$principals_in(Value) := hole(array(adt(strata.types.PrincipalId, [])), "crates/storage-api/src/sealed.rs:265").
note $principals_in :: doc("rust crates/storage-api/src/sealed.rs:265-286 sealed::principals_in -- The principals a text value names: one, or each of a list, in order and once; a token names none.").

def $schema_after :: arrow(adt(strata.types.StateDelta, []), [], option(adt(strata.types.TenantSchema, []))).
$schema_after(Delta) := hole(option(adt(strata.types.TenantSchema, [])), "crates/storage-api/src/sealed.rs:300").
note $schema_after :: doc("rust crates/storage-api/src/sealed.rs:300-305 sealed::schema_after -- The schema a commit's records are sealed under: the last schema the delta writes, or the one it was decided over.").

def $single :: arrow(adt(strata.types.Value, []), [], bool).
$single(Value) := hole(bool, "crates/storage-api/src/sealed.rs:637").
note $single :: doc("rust crates/storage-api/src/sealed.rs:637-639 sealed::single -- Whether a value can be found through the index by its blind hash: a single value.").

def $subjects_of :: arrow(adt(strata.types.PersonalDeclaration, []), [], arrow(adt(strata.types.Record, []), [], array(adt(strata.types.PrincipalId, [])))).
$subjects_of(Declaration, Record) := hole(array(adt(strata.types.PrincipalId, [])), "crates/storage-api/src/sealed.rs:291").
note $subjects_of :: doc("rust crates/storage-api/src/sealed.rs:291-296 sealed::subjects_of -- The data subjects of a personal field of `record`. A field that names no principal (no creator, or a reference to the record of a person, which the store cannot resolve) has none, and its value is stored as it is.").

