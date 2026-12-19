module strata.kernel.world.

type $World :: World(tenants: map(adt(strata.types.TenantId, []), adt(strata.types.TenantState, []))).
derive $World :: [eq].
note $World :: doc("rust crates/kernel/src/world.rs:16 world::World").
type $SnapshotSource :: SnapshotSource(state: adt(strata.types.State, [])).
note $SnapshotSource :: doc("rust crates/kernel/src/world.rs:80 world::SnapshotSource -- A snapshot of one tenant as the source of a search: the records of each object type are scanned for the index probes, and the snapshot holds every record, so it never asks for more state.").

def $SnapshotSource.candidates :: arrow(adt(strata.kernel.world.SnapshotSource, []), [], arrow(adt(strata.kernel.search.Probe, []), [], tuple(adt(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])]), adt(strata.kernel.world.SnapshotSource, [])))).
$SnapshotSource.candidates(Self, Probe) := case(Self, [[St] => case(St, [[_, Tn, _] => case(Tn, [[] => con(std.Tuple2, [adt(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])]), adt(strata.kernel.world.SnapshotSource, [])], 'Mk', [con(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])], 'Ok', [prim(arrEmpty(adt(strata.kernel.search.Candidate, [])), [])]), Self]), [T] => case(T, [[_, _, _, _, _, Sch, _, Recs, _, _, _] => case(Sch, [[_, Objs, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => case(Probe, [[Ob, _, _, _, _] => case(app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), adt(strata.types.ObjectTypeDef, [])]), cmp(adt(strata.types.ObjectTypeId, []))), Objs), Ob), [[] => con(std.Tuple2, [adt(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])]), adt(strata.kernel.world.SnapshotSource, [])], 'Mk', [con(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])], 'Ok', [prim(arrEmpty(adt(strata.kernel.search.Candidate, [])), [])]), Self]), [Def] => con(std.Tuple2, [adt(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])]), adt(strata.kernel.world.SnapshotSource, [])], 'Mk', [con(strata.types.Result, [array(adt(strata.kernel.search.Candidate, [])), adt(strata.types.DomainError, [])], 'Ok', [app(app(app(ref(strata.kernel.search.candidates_in), case(app(app(app(ref(std.map.get, [adt(strata.types.ObjectTypeId, []), map(adt(strata.types.RecordId, []), adt(strata.types.Record, []))]), cmp(adt(strata.types.ObjectTypeId, []))), Recs), Ob), [[] => prim(arrEmpty(adt(strata.types.Record, [])), []), [M] => app(ref(std.map.values, [adt(strata.types.RecordId, []), adt(strata.types.Record, [])]), M)])), Def), Probe)]), Self])])])])])])])]).
note $SnapshotSource.candidates :: doc("rust crates/kernel/src/world.rs:91-103 world::SnapshotSource::candidates [rules: extension-trait-as-functions, mut-threading]").

def $SnapshotSource.domain :: arrow(adt(strata.kernel.world.SnapshotSource, []), [], arrow(adt(strata.types.DomainError, []), [], adt(strata.types.DomainError, []))).
$SnapshotSource.domain(Self, Error) := Error.
note $SnapshotSource.domain :: doc("rust crates/kernel/src/world.rs:87-89 world::SnapshotSource::domain [rules: extension-trait-as-functions]").

def $SnapshotSource.load :: arrow(adt(strata.kernel.world.SnapshotSource, []), [], arrow(array(adt(strata.types.StateNeed, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.State, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.world.SnapshotSource, [])))).
$SnapshotSource.load(Self, Needs) := case(Self, [[St] => con(std.Tuple2, [adt(strata.types.Result, [adt(strata.types.State, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.world.SnapshotSource, [])], 'Mk', [con(strata.types.Result, [adt(strata.types.State, []), adt(strata.types.DomainError, [])], 'Ok', [St]), Self])]).
note $SnapshotSource.load :: doc("rust crates/kernel/src/world.rs:105-107 world::SnapshotSource::load [rules: extension-trait-as-functions, mut-threading]").

def $World.aggregate :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.AggregateRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.AggregateResult, []), adt(strata.types.DomainError, [])])))).
$World.aggregate(Self, Request, Ctx) := case(Ctx, [[T, _, _, _, _, _, _, _, _, _] => app(app(app(ref(strata.kernel.aggregates.run), app(app(ref(strata.kernel.world.World.state), Self), T)), Request), Ctx)]).
note $World.aggregate :: doc("rust crates/kernel/src/world.rs:59-65 world::World::aggregate -- One aggregate of a named query of the tenant of `ctx`, over this world's records.").

def $World.hash :: arrow(adt(strata.kernel.world.World, []), [], str).
$World.hash(Self) := app(ref(strata.kernel.canon.hash_of), app(ref(strata.kernel.json.world.World), Self)).
note $World.hash :: doc("rust crates/kernel/src/world.rs:68-70 world::World::hash -- Stable hash of the whole world.").

def $World.read :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.ReadRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.ReadResult, []), adt(strata.types.DomainError, [])])))).
$World.read(Self, Request, Ctx) := case(Ctx, [[T, _, _, _, _, _, _, _, _, _] => app(app(app(ref(strata.kernel.read.read), app(app(ref(strata.kernel.world.World.state), Self), T)), Request), Ctx)]).
note $World.read :: doc("rust crates/kernel/src/world.rs:41-43 world::World::read").

def $World.search :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.kernel.search.SearchRequest, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.kernel.search.SearchResult, []), adt(strata.types.DomainError, [])])))).
$World.search(Self, Request, Ctx) := case(Ctx, [[T, _, _, _, _, _, _, _, _, _] => (Out is app(ref(strata.kernel.search.run), con(strata.kernel.world.SnapshotSource, [], 'SnapshotSource', [app(ref(strata.kernel.world.World.state), Self, T)]), Request, Ctx), case(Out, [[R, _] => R]))]).
note $World.search :: doc("rust crates/kernel/src/world.rs:47-56 world::World::search -- A search of the tenant of `ctx`, over this world's records: the index probes are answered by scanning the records of each object type (`search::candidates_in`).").

def $World.state :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.TenantId, []), [], adt(strata.types.State, []))).
$World.state(Self, Tenant) := case(Self, [[Ts] => case(app(app(app(ref(std.map.get, [adt(strata.types.TenantId, []), adt(strata.types.TenantState, [])]), cmp(adt(strata.types.TenantId, []))), Ts), Tenant), [[] => app(ref(strata.kernel.state.State.absent), Tenant), [Found] => app(ref(strata.kernel.state.State.complete), Found)])]).
note $World.state :: doc("rust crates/kernel/src/world.rs:22-27 world::World::state -- The complete snapshot of one tenant, as `transition` wants it.").

def $World.step :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [tuple(adt(strata.kernel.world.World, []), adt(strata.types.TransitionResult, [])), adt(strata.types.DomainError, [])])))).
$World.step(Self, Intent, Ctx) := case(Self, [[Ts] => case(Ctx, [[T, _, _, _, _, _, _, _, _, _] => (Out is app(ref(strata.kernel.transition.transition), app(ref(strata.kernel.world.World.state), Self, T), Intent, Ctx), case(Out, [[O] => (Old is app(app(app(ref(std.map.get, [adt(strata.types.TenantId, []), adt(strata.types.TenantState, [])]), cmp(adt(strata.types.TenantId, []))), Ts), T), (Nx is app(ref(strata.kernel.transition.apply_delta), Old, case(O, [[D, _, _, _, _] => D])), case(Nx, [[Next] => con(strata.types.Result, [adt(std.Tuple2, [adt(strata.kernel.world.World, []), adt(strata.types.TransitionResult, [])]), adt(strata.types.DomainError, [])], 'Ok', [con(std.Tuple2, [adt(strata.kernel.world.World, []), adt(strata.types.TransitionResult, [])], 'Mk', [con(strata.kernel.world.World, [], 'World', [app(app(app(app(ref(std.map.insert, [adt(strata.types.TenantId, []), adt(strata.types.TenantState, [])]), cmp(adt(strata.types.TenantId, []))), Ts), T), Next)]), O])]), [E] => con(strata.types.Result, [adt(std.Tuple2, [adt(strata.kernel.world.World, []), adt(strata.types.TransitionResult, [])]), adt(strata.types.DomainError, [])], 'Err', [E])]))), [E] => con(strata.types.Result, [adt(std.Tuple2, [adt(strata.kernel.world.World, []), adt(strata.types.TransitionResult, [])]), adt(strata.types.DomainError, [])], 'Err', [E])]))])]).
note $World.step :: doc("rust crates/kernel/src/world.rs:30-39 world::World::step -- Run one intent and return the world after it. `self` is untouched.").

def $World.tenant_hash :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.types.TenantId, []), [], str)).
$World.tenant_hash(Self, Tenant) := app(ref(strata.kernel.canon.hash_of), app(app(ref(strata.kernel.json.option, [adt(strata.types.TenantState, [])]), ref(strata.kernel.json.types.TenantState)), case(Self, [[Ts] => app(app(app(ref(std.map.get, [adt(strata.types.TenantId, []), adt(strata.types.TenantState, [])]), cmp(adt(strata.types.TenantId, []))), Ts), Tenant)]))).
note $World.tenant_hash :: doc("rust crates/kernel/src/world.rs:73-75 world::World::tenant_hash -- Stable hash of one tenant, or of its absence.").

