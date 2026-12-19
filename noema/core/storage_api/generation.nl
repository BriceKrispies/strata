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
$Generation.display.fmt(Self_) := case(Self_, [[N, C] => prim(strAppend, [prim(strAppend, [app(ref(strata.storage_api.generation.Generation.nonce_hex), Self_), lit(str(":"))]), prim(strOfInt, [prim(u64ToInt, [C])])])]).
note $Generation.display.fmt :: doc("rust crates/storage-api/src/generation.rs:84-86 generation::Generation::fmt [rules: display-as-str]").

def $Generation.first :: arrow(u128, [], adt(strata.storage_api.generation.Generation, [])).
$Generation.first(Nonce) := con(strata.storage_api.generation.Generation, [], 'Generation', [Nonce, lit(u64(1))]).
note $Generation.first :: doc("rust crates/storage-api/src/generation.rs:48-50 generation::Generation::first -- The first generation of a tenant: a freshly drawn nonce and counter 1.").

def $Generation.nonce_hex :: arrow(adt(strata.storage_api.generation.Generation, []), [], str).
$Generation.nonce_hex(Self) := case(Self, [[N, _] => (V is prim(iToInt(u128), [N]), app(ref(std.unicode.encode), app(app(ref(std.array.tabulate, [int]), lit(int(32))), fn(_, I, int, [], int, (Dq is app(app(ref(std.int.div_floor), V), app(app(ref(std.int.pow), lit(int(16))), prim(intSub, [lit(int(31)), I]))), Dg is app(app(ref(std.int.mod_floor), Dq), lit(int(16))), ( prim(intLt, [Dg, lit(int(10))]) -> prim(intAdd, [Dg, lit(int(48))]) ; prim(intAdd, [Dg, lit(int(87))]) ))))))]).
note $Generation.nonce_hex :: doc("rust crates/storage-api/src/generation.rs:70-72 generation::Generation::nonce_hex -- The nonce as the 32 lower-case hex digits a store keeps.").

def $Generation.parse_nonce :: arrow(str, [], option(u128)).
$Generation.parse_nonce(Text) := ( prim(intEq, [prim(strByteLen, [Text]), lit(int(32))]) -> (Val is prim(arrFold(int, int), [app(app(ref(std.array.range), lit(int(0))), lit(int(32))), lit(int(0)), fn(_, Ac, int, [], arrow(int, [], int), fn(_, I, int, [], int, (B is prim(iToInt(u8), [prim(strByteAt, [Text, I])]), Lead is prim(boolAnd, [prim(intEq, [I, lit(int(0))]), prim(intEq, [B, lit(int(43))])]), Dv is ( prim(boolAnd, [prim(intLe, [lit(int(48)), B]), prim(intLe, [B, lit(int(57))])]) -> prim(intSub, [B, lit(int(48))]) ; ( prim(boolAnd, [prim(intLe, [lit(int(65)), B]), prim(intLe, [B, lit(int(70))])]) -> prim(intSub, [B, lit(int(55))]) ; ( prim(boolAnd, [prim(intLe, [lit(int(97)), B]), prim(intLe, [B, lit(int(102))])]) -> prim(intSub, [B, lit(int(87))]) ; prim(intNeg, [lit(int(1))]) ) ) ), ( Lead -> Ac ; ( prim(intLt, [Ac, lit(int(0))]) -> Ac ; ( prim(intLt, [Dv, lit(int(0))]) -> prim(intNeg, [lit(int(1))]) ; prim(intAdd, [prim(intMul, [Ac, lit(int(16))]), Dv]) ) ) ))))]), ( prim(intLt, [Val, lit(int(0))]) -> con(std.Option, [u128], 'None', []) ; con(std.Option, [u128], 'Some', [prim(iOfInt(u128), [Val])]) )) ; con(std.Option, [u128], 'None', []) ).
note $Generation.parse_nonce :: doc("rust crates/storage-api/src/generation.rs:75-80 generation::Generation::parse_nonce -- The nonce of a stored text, or `None` when it is not 32 hex digits.").

def $Generation.raised :: arrow(adt(strata.storage_api.generation.Generation, []), [], adt(strata.storage_api.generation.Generation, [])).
$Generation.raised(Self) := case(Self, [[N, C] => con(strata.storage_api.generation.Generation, [], 'Generation', [N, prim(u64AddChecked, [C, lit(u64(1))])])]).
note $Generation.raised :: doc("rust crates/storage-api/src/generation.rs:54-59 generation::Generation::raised -- This generation with the counter raised by one: what a write transaction that changes a load result leaves.").

def $Generation.rotated :: arrow(adt(strata.storage_api.generation.Generation, []), [], arrow(u128, [], adt(strata.storage_api.generation.Generation, []))).
$Generation.rotated(Self, Nonce) := case(Self, [[_, C] => con(strata.storage_api.generation.Generation, [], 'Generation', [Nonce, C])]).
note $Generation.rotated :: doc("rust crates/storage-api/src/generation.rs:62-67 generation::Generation::rotated -- This generation under a new nonce, with the counter as it is.").

def $RandomNonces.nonce_source.draw :: arrow(adt(strata.storage_api.generation.RandomNonces, []), [], arrow(adt(strata.types.TenantId, []), [], u128)).
$RandomNonces.nonce_source.draw(Self, Tenant) := hole(u128, "crates/storage-api/src/generation.rs:128").
note $RandomNonces.nonce_source.draw :: doc("rust crates/storage-api/src/generation.rs:128-133 generation::RandomNonces::draw [rules: dyn-trait-as-record]").

def $random_nonces :: arrow(unit, [], adt(strata.storage_api.generation.NonceSource, [])).
$random_nonces(Unit) := app(ref(strata.storage_api.generation.RandomNonces.as_nonce_source), con(strata.storage_api.generation.RandomNonces, [], 'RandomNonces', [])).
note $random_nonces :: doc("rust crates/storage-api/src/generation.rs:137-139 generation::random_nonces [rules: dyn-trait-as-record] -- The source a store uses when none is given: the operating system's.").

def $RandomNonces.as_nonce_source :: arrow(adt(strata.storage_api.generation.RandomNonces, []), [], adt(strata.storage_api.generation.NonceSource, [])).
$RandomNonces.as_nonce_source(S) := con(strata.storage_api.generation.NonceSource, [], 'NonceSource', [app(ref(strata.storage_api.generation.RandomNonces.nonce_source.draw), S)]).
note $RandomNonces.as_nonce_source :: doc("rule dyn-trait-as-record: the impl of strata.storage_api.generation.NonceSource for RandomNonces as the record of its methods").

