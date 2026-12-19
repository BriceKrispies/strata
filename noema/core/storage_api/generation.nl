module strata.storage_api.generation.

type $Generation :: Generation(nonce: u128, counter: u64).
derive $Generation :: [eq, cmp].
note $Generation :: doc("rust crates/storage-api/src/generation.rs:36 generation::Generation -- Changes, to a value never used before, with every change to what a load returns.").
type $Loaded :: Loaded(state: adt(strata.types.State, []), generation: option(adt(strata.storage_api.generation.Generation, []))).
derive $Loaded :: [eq].
note $Loaded :: doc("rust crates/storage-api/src/generation.rs:107 generation::Loaded -- What [`Store::load_at`](crate::Store::load_at) and [`Store::load_complete_at`](crate::Store::load_complete_at) return: the state, and the generation read in the same read transaction as its rows.").
type $NonceSource :: NonceSource(draw: arrow(adt(strata.types.TenantId, []), [], u128)).
note $NonceSource :: doc("rust crates/storage-api/src/generation.rs:118 generation::NonceSource -- Where the nonce of a new generation comes from. A store takes one at construction. In deployment it is the operating system's random source ([`random_nonces`]). In tests and in the simulator it is seeded ([`SeededNonces`]): a pure function of the seed, the tenant and the number of draws for that tenant so far, so that a run is reproduced from its seed.").
type $RandomNonces :: RandomNonces().
note $RandomNonces :: doc("rust crates/storage-api/src/generation.rs:125 generation::RandomNonces -- The operating system's random source.").

def $Generation.display.fmt :: arrow(adt(strata.storage_api.generation.Generation, []), [], str).
$Generation.display.fmt(Self_) := hole(str, "crates/storage-api/src/generation.rs:84").
note $Generation.display.fmt :: doc("rust crates/storage-api/src/generation.rs:84-86 generation::Generation::fmt [rules: display-as-str]").

def $Generation.first :: arrow(u128, [], adt(strata.storage_api.generation.Generation, [])).
$Generation.first(Nonce) := hole(adt(strata.storage_api.generation.Generation, []), "crates/storage-api/src/generation.rs:48").
note $Generation.first :: doc("rust crates/storage-api/src/generation.rs:48-50 generation::Generation::first -- The first generation of a tenant: a freshly drawn nonce and counter 1.").

def $Generation.nonce_hex :: arrow(adt(strata.storage_api.generation.Generation, []), [], str).
$Generation.nonce_hex(Self) := hole(str, "crates/storage-api/src/generation.rs:70").
note $Generation.nonce_hex :: doc("rust crates/storage-api/src/generation.rs:70-72 generation::Generation::nonce_hex -- The nonce as the 32 lower-case hex digits a store keeps.").

def $Generation.parse_nonce :: arrow(str, [], option(u128)).
$Generation.parse_nonce(Text) := hole(option(u128), "crates/storage-api/src/generation.rs:75").
note $Generation.parse_nonce :: doc("rust crates/storage-api/src/generation.rs:75-80 generation::Generation::parse_nonce -- The nonce of a stored text, or `None` when it is not 32 hex digits.").

def $Generation.raised :: arrow(adt(strata.storage_api.generation.Generation, []), [], adt(strata.storage_api.generation.Generation, [])).
$Generation.raised(Self) := hole(adt(strata.storage_api.generation.Generation, []), "crates/storage-api/src/generation.rs:54").
note $Generation.raised :: doc("rust crates/storage-api/src/generation.rs:54-59 generation::Generation::raised -- This generation with the counter raised by one: what a write transaction that changes a load result leaves.").

def $Generation.rotated :: arrow(adt(strata.storage_api.generation.Generation, []), [], arrow(u128, [], adt(strata.storage_api.generation.Generation, []))).
$Generation.rotated(Self, Nonce) := hole(adt(strata.storage_api.generation.Generation, []), "crates/storage-api/src/generation.rs:62").
note $Generation.rotated :: doc("rust crates/storage-api/src/generation.rs:62-67 generation::Generation::rotated -- This generation under a new nonce, with the counter as it is.").

def $RandomNonces.nonce_source.draw :: arrow(adt(strata.storage_api.generation.RandomNonces, []), [], arrow(adt(strata.types.TenantId, []), [], u128)).
$RandomNonces.nonce_source.draw(Self, Tenant) := hole(u128, "crates/storage-api/src/generation.rs:128").
note $RandomNonces.nonce_source.draw :: doc("rust crates/storage-api/src/generation.rs:128-133 generation::RandomNonces::draw [rules: dyn-trait-as-record]").

def $random_nonces :: arrow(unit, [], adt(strata.storage_api.generation.NonceSource, [])).
$random_nonces(Unit) := hole(adt(strata.storage_api.generation.NonceSource, []), "crates/storage-api/src/generation.rs:137").
note $random_nonces :: doc("rust crates/storage-api/src/generation.rs:137-139 generation::random_nonces [rules: dyn-trait-as-record] -- The source a store uses when none is given: the operating system's.").

def $RandomNonces.as_nonce_source :: arrow(adt(strata.storage_api.generation.RandomNonces, []), [], adt(strata.storage_api.generation.NonceSource, [])).
$RandomNonces.as_nonce_source(S) := con(strata.storage_api.generation.NonceSource, [], 'NonceSource', [app(ref(strata.storage_api.generation.RandomNonces.nonce_source.draw), S)]).
note $RandomNonces.as_nonce_source :: doc("rule dyn-trait-as-record: the impl of strata.storage_api.generation.NonceSource for RandomNonces as the record of its methods").

