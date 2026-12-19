module strata.kernel.transition.

type $Draft :: Draft(tenant: adt(strata.types.TenantState, []), ctx: adt(strata.types.Context, []), lookup: adt(strata.kernel.rules.Lookup, []), ops: array(adt(strata.types.DeltaOp, [])), events: array(adt(strata.types.EventBody, [])), effects: array(adt(strata.types.Effect, [])), evidence: array(adt(strata.types.Check, [])), next_record: u64).
note $Draft :: doc("rust crates/kernel/src/transition.rs:685 transition::Draft -- Accumulates the result of one transition.").
type $Violation :: Violation(object: adt(strata.types.ObjectTypeId, []), id: adt(strata.types.RecordId, []), check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
derive $Violation :: [eq].
note $Violation :: doc("rust crates/kernel/src/transition.rs:2362 transition::Violation -- One existing record that does not conform to a proposed schema.").
type $Migration :: Migration(schema: adt(strata.types.TenantSchema, []), summary: array(str), rewritten: array(tuple(adt(strata.types.Record, []), adt(strata.types.Record, []))), violations: array(adt(strata.kernel.transition.Violation, []))).
derive $Migration :: [eq].
note $Migration :: doc("rust crates/kernel/src/transition.rs:2371 transition::Migration -- The outcome of applying schema changes to a working copy and re-validating existing data.").

def $Draft.finish :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.Output, []), [], adt(strata.types.TransitionResult, []))).
$Draft.finish(Self, Output) := hole(adt(strata.types.TransitionResult, []), "crates/kernel/src/transition.rs:756").
note $Draft.finish :: doc("rust crates/kernel/src/transition.rs:756-792 transition::Draft::finish").

def $Draft.new :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], adt(strata.kernel.transition.Draft, [])))).
$Draft.new(Tenant, Ctx, Lookup) := hole(adt(strata.kernel.transition.Draft, []), "crates/kernel/src/transition.rs:697").
note $Draft.new :: doc("rust crates/kernel/src/transition.rs:697-708 transition::Draft::new").

def $Draft.reject :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], adt(strata.types.DomainError, [])))).
$Draft.reject(Self, Kind, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/transition.rs:713").
note $Draft.reject :: doc("rust crates/kernel/src/transition.rs:713-723 transition::Draft::reject [rules: into-string-as-str] -- A rejection always names at least one failed check. Refusals that come from a rule or a policy already carry it. The others (an unknown record, a stale version, an intent that makes no sense) get one here, named after the kind of refusal.").

def $Draft.require :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], arrow(adt(strata.kernel.rules.Subject, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$Draft.require(Self, Action, Resource, Subject) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:725").
note $Draft.require :: doc("rust crates/kernel/src/transition.rs:725-754 transition::Draft::require [rules: mut-threading]").

def $INVITATION_LIFETIME_MS :: arrow(unit, [], i64).
$INVITATION_LIFETIME_MS(Unit) := hole(i64, "crates/kernel/src/transition.rs:1813").
note $INVITATION_LIFETIME_MS :: doc("rust crates/kernel/src/transition.rs:1813-1813 transition::INVITATION_LIFETIME_MS [rules: const-as-unit-arrow] -- How long an invitation stays redeemable after it is issued, in milliseconds: fourteen days (ADM-1082).").

def $TEAM_PREFIX :: arrow(unit, [], str).
$TEAM_PREFIX(Unit) := hole(str, "crates/kernel/src/transition.rs:378").
note $TEAM_PREFIX :: doc("rust crates/kernel/src/transition.rs:378-378 transition::TEAM_PREFIX [rules: const-as-unit-arrow] -- The prefix of the principal that stands for a team in events. A person may not hold an id that starts with it, or a change to a team would reach that person's sessions and notices.").

def $apply_change :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])))).
$apply_change(Schema, Change) := hole(tuple(adt(strata.types.Result, [str, str]), adt(strata.types.TenantSchema, [])), "crates/kernel/src/transition.rs:2014").
note $apply_change :: doc("rust crates/kernel/src/transition.rs:2014-2326 transition::apply_change [rules: mut-threading] -- Apply one schema change to a working copy and describe it.").

def $apply_delta :: arrow(option(adt(strata.types.TenantState, [])), [], arrow(adt(strata.types.StateDelta, []), [], adt(strata.types.Result, [adt(strata.types.TenantState, []), adt(strata.types.DomainError, [])]))).
$apply_delta(Tenant, Delta) := hole(adt(strata.types.Result, [adt(strata.types.TenantState, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:3063").
note $apply_delta :: doc("rust crates/kernel/src/transition.rs:3063-3146 transition::apply_delta -- Apply an accepted delta to the tenant state it was computed against. Fails with `VersionConflict` if the state is not at the delta's base revision.").

def $assess_changes :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.TenantSchema, []), [], array(adt(strata.kernel.dependencies.Assessment, []))))).
$assess_changes(Base, Changes, After) := hole(array(adt(strata.kernel.dependencies.Assessment, [])), "crates/kernel/src/transition.rs:2548").
note $assess_changes :: doc("rust crates/kernel/src/transition.rs:2548-2592 transition::assess_changes -- The class and the impact of each change of a list, as the list is applied to `base` and leaves `after`. A change is classified against the schema as it stands when it is applied; its impact is read in the graph of `base` and the graph of `after` (see [`dependencies::impact_between`]). Stops at a change that cannot be applied.").

def $assign_scoped_role :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Expr, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []))))))).
$assign_scoped_role(Draft, Principal, Role, Object, Scope) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1448").
note $assign_scoped_role :: doc("rust crates/kernel/src/transition.rs:1448-1518 transition::assign_scoped_role [rules: mut-threading] -- D-8403, ADM-1611: give a principal a role narrowed by a predicate over the records of one object type. Asked as much of the acting principal as a direct assignment of the role (ADM-152): it must hold every permission and capability the role grants, so a scope never lets someone hand out a role they could not hand out whole. The owner role and `public` are not narrowed. The predicate is checked against the fields of the object type, and a field it does not declare is `ScopeUnknownField`. The assignment replaces one of the same role to the same principal on the same object type, and adds nothing to the roles the principal holds (see [`crate::scoped`]), so it is not a way around the owner count or the widening check.").

def $change_member :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(bool, [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$change_member(Draft, Principal, Role, Grant) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1373").
note $change_member :: doc("rust crates/kernel/src/transition.rs:1373-1438 transition::change_member [rules: mut-threading]").

def $change_schema :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(option(adt(strata.types.SchemaVersion, [])), [], arrow(adt(strata.types.ExistingData, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []), adt(strata.kernel.evolution.PinBook, [])))))))).
$change_schema(Draft, Lookup, Changes, ExpectedVersion, Existing, Pins) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []), adt(strata.kernel.evolution.PinBook, [])), "crates/kernel/src/transition.rs:2594").
note $change_schema :: doc("rust crates/kernel/src/transition.rs:2594-2887 transition::change_schema [rules: mut-threading]").

def $check_version :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.Record, []), [], arrow(option(u64), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])])))).
$check_version(Draft, Record, Expected) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:884").
note $check_version :: doc("rust crates/kernel/src/transition.rs:884-899 transition::check_version").

def $create_invitation :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.InvitationId, []), [], arrow(str, [], arrow(set(adt(strata.types.RoleId, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$create_invitation(Draft, Invitation, Address, Roles) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1764").
note $create_invitation :: doc("rust crates/kernel/src/transition.rs:1764-1809 transition::create_invitation [rules: mut-threading]").

def $create_record :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$create_record(Draft, Lookup, Object, Fields) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:901").
note $create_record :: doc("rust crates/kernel/src/transition.rs:901-1034 transition::create_record [rules: mut-threading]").

def $create_tenant :: arrow(adt(strata.types.Context, []), [], arrow(str, [], arrow(adt(strata.types.PrincipalId, []), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])])))).
$create_tenant(Ctx, Name, Owner) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:795").
note $create_tenant :: doc("rust crates/kernel/src/transition.rs:795-848 transition::create_tenant").

def $decide_intent :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(bool, [], adt(strata.types.Result, [tuple(adt(strata.types.TransitionResult, []), adt(strata.kernel.evolution.PinBook, [])), adt(strata.types.DomainError, [])])))))).
$decide_intent(State, Intent, Ctx, Pins, Holding) := hole(adt(strata.types.Result, [tuple(adt(strata.types.TransitionResult, []), adt(strata.kernel.evolution.PinBook, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:71").
note $decide_intent :: doc("rust crates/kernel/src/transition.rs:71-84 transition::decide_intent").

def $decide_unguarded :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], arrow(bool, [], adt(strata.types.Result, [tuple(adt(strata.types.TransitionResult, []), adt(strata.kernel.evolution.PinBook, [])), adt(strata.types.DomainError, [])])))))).
$decide_unguarded(State, Intent, Ctx, Pins, Holding) := hole(adt(strata.types.Result, [tuple(adt(strata.types.TransitionResult, []), adt(strata.kernel.evolution.PinBook, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:86").
note $decide_unguarded :: doc("rust crates/kernel/src/transition.rs:86-374 transition::decide_unguarded").

def $define_team :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.TeamId, []), [], arrow(str, [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []))))).
$define_team(Draft, Team, Label) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1655").
note $define_team :: doc("rust crates/kernel/src/transition.rs:1655-1672 transition::define_team [rules: mut-threading]").

def $delete_record :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(option(u64), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []))))))).
$delete_record(Draft, Lookup, Object, Id, ExpectedVersion) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1239").
note $delete_record :: doc("rust crates/kernel/src/transition.rs:1239-1345 transition::delete_record [rules: mut-threading]").

def $duplicate_pair :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.UniqueDef, []), [], adt(strata.types.Result, [option(tuple(adt(strata.types.RecordId, []), adt(strata.types.RecordId, []))), adt(strata.types.DomainError, [])])))).
$duplicate_pair(Lookup, Object, Unique) := hole(adt(strata.types.Result, [option(tuple(adt(strata.types.RecordId, []), adt(strata.types.RecordId, []))), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:2341").
note $duplicate_pair :: doc("rust crates/kernel/src/transition.rs:2341-2358 transition::duplicate_pair -- Two records of `object`, in id order, with equal values in every field of `unique`, none of them null (D-6558, CMS-1556): the first such pair, or `None`.").

def $effective_owners :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], set(adt(strata.types.PrincipalId, [])))).
$effective_owners(Members, Schema) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/transition.rs:1593").
note $effective_owners :: doc("rust crates/kernel/src/transition.rs:1593-1606 transition::effective_owners -- The principals who hold `owner` in effect, directly or through a team.").

def $erase_subject :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(option(adt(strata.types.ObjectTypeId, [])), [], arrow(option(adt(strata.types.RecordId, [])), [], arrow(array(adt(strata.types.ObjectTypeId, [])), [], arrow(array(adt(strata.types.InvitationId, [])), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []))))))))).
$erase_subject(Draft, Lookup, Subject, ResumeObject, ResumeAfter, HeldObjects, AddressedInvitations) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1348").
note $erase_subject :: doc("rust crates/kernel/src/transition.rs:1348-1371 transition::erase_subject [rules: mut-threading] -- Erase one data subject, one batch of it (the module [`crate::erasure`]).").

def $field_needs :: arrow(adt(strata.types.TenantSchema, []), [], arrow(set(adt(strata.types.StateNeed, [])), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], set(adt(strata.types.StateNeed, [])))))).
$field_needs(Schema, Out, Object, Fields) := hole(set(adt(strata.types.StateNeed, [])), "crates/kernel/src/transition.rs:534").
note $field_needs :: doc("rust crates/kernel/src/transition.rs:534-583 transition::field_needs [rules: mut-threading] -- The unique-value and reference lookups validating `fields` of an `object` record makes.").

def $needs :: arrow(option(adt(strata.types.TenantSchema, [])), [], arrow(adt(strata.types.Intent, []), [], array(adt(strata.types.StateNeed, [])))).
$needs(Schema, Intent) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/transition.rs:426").
note $needs :: doc("rust crates/kernel/src/transition.rs:426-531 transition::needs -- The state an intent is expected to need. The shell loads these before calling `transition`. This is a plan, not a proof: `transition` guards every lookup itself and answers `InsufficientState` with the missing need if the plan fell short.").

def $object_def :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.Action, []), [], tuple(adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []))))).
$object_def(Draft, Object, Action) := hole(tuple(adt(strata.types.Result, [adt(strata.types.ObjectTypeDef, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:854").
note $object_def :: doc("rust crates/kernel/src/transition.rs:854-882 transition::object_def [rules: mut-threading] -- The definition of `object`, for an intent that does `action` on it. A caller whom no policy could allow that action on the type gets the refusal for lack of permission whether or not the type exists, so a refusal never tells anyone which types exist; only a caller who could act on a type learns that it is missing.").

def $plan_migration :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.kernel.transition.Migration, []), adt(strata.types.DomainError, [])])))).
$plan_migration(Lookup, Changes, Now) := hole(adt(strata.types.Result, [adt(strata.kernel.transition.Migration, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:2383").
note $plan_migration :: doc("rust crates/kernel/src/transition.rs:2383-2542 transition::plan_migration -- Work out what a list of schema changes would do, without deciding whether to accept it. Returns `InvalidSchema` when the changes do not produce a consistent schema.").

def $put_team :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.TeamDef, []), [], adt(strata.kernel.transition.Draft, [])))).
$put_team(Draft, Schema, Team) := hole(adt(strata.kernel.transition.Draft, []), "crates/kernel/src/transition.rs:1639").
note $put_team :: doc("rust crates/kernel/src/transition.rs:1639-1653 transition::put_team [rules: mut-threading] -- Record a changed team: the new schema, an event for the team and one for each member whose roles it changes.").

def $redeem_invitation :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.InvitationId, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$redeem_invitation(Draft, Invitation) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1859").
note $redeem_invitation :: doc("rust crates/kernel/src/transition.rs:1859-2011 transition::redeem_invitation [rules: mut-threading] -- ADM-153: the roles of an invitation go to the one person who redeems it with the address it names, once. The address is the one the shell verified for the acting person (`Context::verified_address`); the intent carries none. The refusal for a wrong address does not say which address the invitation names.").

def $refine_needs :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], array(adt(strata.types.StateNeed, [])))).
$refine_needs(State, Intent) := hole(array(adt(strata.types.StateNeed, [])), "crates/kernel/src/transition.rs:590").
note $refine_needs :: doc("rust crates/kernel/src/transition.rs:590-638 transition::refine_needs -- The state an intent needs that only the state already loaded can say. Validating an update looks up every reference and unique value of the whole candidate, the stored fields as well as the supplied ones, and the stored record is not known until it is loaded. Given a snapshot that holds it, this names all of those lookups at once, so the shell reloads once instead of once per missing reference. Empty when the snapshot holds nothing more to say.").

def $refuse :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.types.DomainError, [])))).
$refuse(Kind, Rule, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/transition.rs:417").
note $refuse :: doc("rust crates/kernel/src/transition.rs:417-420 transition::refuse [rules: into-string-as-str] -- A rejection made before any rule of the tenant is consulted. It still names the check that failed, so that every refused transition says why.").

def $refuse_reserved_principals :: arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]))).
$refuse_reserved_principals(Intent, Ctx) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:382").
note $refuse_reserved_principals :: doc("rust crates/kernel/src/transition.rs:382-413 transition::refuse_reserved_principals -- Refuse a person whose id starts with the team prefix, as the caller, as the owner of a new tenant, or as a member being assigned a role or added to a team.").

def $require_an_owner_remains :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])])))).
$require_an_owner_remains(Draft, Members, Schema) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:1612").
note $require_an_owner_remains :: doc("rust crates/kernel/src/transition.rs:1612-1622 transition::require_an_owner_remains -- ADM-1081: a change that takes a role away from someone, a team or a team's membership must leave the tenant an owner. `members` and `schema` are the state after the change; counting goes through teams as well as direct assignments. A tenant that has no owner before the change is not made worse by it, so it is not held to this.").

def $require_capability :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(str, [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$require_capability(Draft, Name) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:3000").
note $require_capability :: doc("rust crates/kernel/src/transition.rs:3000-3017 transition::require_capability [rules: mut-threading] -- The acting principal holds the capability `name`; the owner holds every capability.").

def $require_conferrable :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(array(adt(strata.types.RoleId, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$require_conferrable(Draft, Roles) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1573").
note $require_conferrable :: doc("rust crates/kernel/src/transition.rs:1573-1590 transition::require_conferrable [rules: iterator-as-array, mut-threading] -- ADM-152: every role in `roles` must be one the acting principal may confer, which is to say the principal holds every permission and capability the role grants. The first role it may not confer refuses the intent.").

def $require_definition_authority :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$require_definition_authority(Draft, Changes) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:2913").
note $require_definition_authority :: doc("rust crates/kernel/src/transition.rs:2913-2958 transition::require_definition_authority [rules: mut-threading] -- The authority a change of definitions asks of the principal making it, beyond Manage on Schema: the capability automations-define for any change of a trigger or an automation (WFL-1520); for an automation, every role of its run-as is one the principal may confer (ADM-152, WFL-1528); for a tenant operation, every power its steps use (D-6547, OPR-1547). Checked in the order of the changes, the capability first.").

def $require_duties_apart :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])])))).
$require_duties_apart(Draft, Members, Schema) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:1549").
note $require_duties_apart :: doc("rust crates/kernel/src/transition.rs:1549-1568 transition::require_duties_apart -- ADM-1630: a change must not give a principal two duties the platform keeps apart ([`crate::duties`]). `members` and the schema are the state after the change; a pair the tenant held before it is not made worse by it. The refusal is `ConflictingRoles`.").

def $require_operation_powers :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.TenantOperationDef, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$require_operation_powers(Draft, Op) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:3022").
note $require_operation_powers :: doc("rust crates/kernel/src/transition.rs:3022-3058 transition::require_operation_powers [rules: mut-threading] -- D-6547, OPR-1547: a tenant operation grants its invokers no more than its definer holds, so the definer must hold, unconditionally, each action on an object type its record steps use and the capability of its posting steps.").

def $require_owner_role_kept :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]))).
$require_owner_role_kept(Draft, Changes) := hole(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:2893").
note $require_owner_role_kept :: doc("rust crates/kernel/src/transition.rs:2893-2906 transition::require_owner_role_kept -- ADM-1624: a change of role definitions does not remove or redefine the built-in `owner` role while the tenant has an owner, because every owner would be demoted with it. A product's install, upgrade and staged upgrade reach the schema through this same change, so the rule holds for them too. The refusal is `LastOwner`.").

def $require_powers_held :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.SchemaChange, []), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$require_powers_held(Draft, Change) := hole(tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:2970").
note $require_powers_held :: doc("rust crates/kernel/src/transition.rs:2970-2997 transition::require_powers_held [rules: mut-threading] -- ADM-1085, ADM-152: a change that adds a power to a role (a permission or capability the role grants, or a power one of its policies gives it) is refused unless the acting principal holds every power the change adds. The owner holds them all. Each power the principal lacks is named in the refusal. A change that adds nothing to a role, and a change that only removes a power, is not refused here. The check runs against the schema before the change, so the powers a change adds are the ones the role did not hold before it. It covers every path that changes a role's powers through `ChangeSchema`, which includes a product's install, upgrade and staged upgrade. Team roles and operation invokers keep their own checks (ADM-152, D-6547).").

def $revoke_invitation :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.InvitationId, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))).
$revoke_invitation(Draft, Invitation) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1819").
note $revoke_invitation :: doc("rust crates/kernel/src/transition.rs:1819-1853 transition::revoke_invitation [rules: mut-threading] -- ADM-1083: withdraw an invitation that was not redeemed. Authorised as Manage on Members, and the acting principal must be one who could confer every role the invitation offers; the invitation stays in the schema, marked with who revoked it, and is never redeemable again.").

def $revoke_scoped_role :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$revoke_scoped_role(Draft, Principal, Role, Object) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1524").
note $revoke_scoped_role :: doc("rust crates/kernel/src/transition.rs:1524-1544 transition::revoke_scoped_role [rules: mut-threading] -- ADM-1643: take away the one scoped assignment of `role` that `principal` holds on `object`. Asked as much of the acting principal as taking the role away (ADM-1080). The role a person holds directly, and the same role scoped to another object type, are untouched, and an assignment that does not exist is `InvalidIntent`, so a refusal never hides a typing mistake.").

def $snake_case :: arrow(str, [], str).
$snake_case(Name) := app(ref(std.unicode.encode), prim(arrFold(char, array(int)), [app(ref(std.str.chars), Name), prim(arrEmpty(int), []), fn(_, Acc, array(int), [], arrow(char, [], array(int)), fn(_, C, char, [], array(int), (Cp is app(ref(std.char.code), C), ( app(ref(std.char.is_ascii_upper), C) -> (Sep is ( prim(intEq, [prim(arrLen(int), [Acc]), lit(int(0))]) -> Acc ; prim(arrPush(int), [Acc, lit(int(95))]) ), prim(arrPush(int), [Sep, prim(intAdd, [Cp, lit(int(32))])])) ; prim(arrPush(int), [Acc, Cp]) ))))])).
note $snake_case :: doc("rust crates/kernel/src/transition.rs:3149-3162 transition::snake_case -- `UnknownRecord` as `unknown_record`, for the rule name of a refusal.").

def $stored :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(adt(strata.types.Action, []), [], tuple(adt(strata.types.Result, [adt(strata.types.Record, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, []))))))).
$stored(Draft, Lookup, Object, Id, Action) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Record, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1040").
note $stored :: doc("rust crates/kernel/src/transition.rs:1040-1058 transition::stored [rules: mut-threading] -- The stored record, for an intent that does `action` on it. When there is none, the caller is asked for the permission first, with no record to test a condition against: one who could not act on it gets the refusal for lack of permission, the same as for a record that exists, and only one who could learns that it is missing.").

def $team_member :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.TeamId, []), [], arrow(adt(strata.types.PrincipalId, []), [], arrow(bool, [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$team_member(Draft, Team, Principal, Add) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1725").
note $team_member :: doc("rust crates/kernel/src/transition.rs:1725-1762 transition::team_member [rules: mut-threading]").

def $team_of :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.TeamId, []), [], adt(strata.types.Result, [adt(strata.types.TeamDef, []), adt(strata.types.DomainError, [])]))).
$team_of(Draft, Team) := hole(adt(strata.types.Result, [adt(strata.types.TeamDef, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:1629").
note $team_of :: doc("rust crates/kernel/src/transition.rs:1629-1635 transition::team_of").

def $team_principal :: arrow(adt(strata.types.TeamId, []), [], adt(strata.types.PrincipalId, [])).
$team_principal(Team) := con(strata.types.PrincipalId, [], 'PrincipalId', [prim(strAppend, [lit(str("team:")), case(Team, [[V] => V])])]).
note $team_principal :: doc("rust crates/kernel/src/transition.rs:1625-1627 transition::team_principal -- The id under which a team appears in events: a team is assigned roles like a principal.").

def $team_role :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.types.TeamId, []), [], arrow(adt(strata.types.RoleId, []), [], arrow(bool, [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))).
$team_role(Draft, Team, Role, Grant) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1674").
note $team_role :: doc("rust crates/kernel/src/transition.rs:1674-1723 transition::team_role [rules: mut-threading]").

def $touched_objects :: arrow(adt(strata.types.TenantSchema, []), [], arrow(array(adt(strata.types.SchemaChange, [])), [], set(adt(strata.types.ObjectTypeId, [])))).
$touched_objects(Schema, Changes) := hole(set(adt(strata.types.ObjectTypeId, [])), "crates/kernel/src/transition.rs:642").
note $touched_objects :: doc("rust crates/kernel/src/transition.rs:642-682 transition::touched_objects -- Object types whose records must be re-validated after these changes, plus the targets of any reference fields they introduce.").

def $transition :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])])))).
$transition(State, Intent, Ctx) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:37").
note $transition :: doc("rust crates/kernel/src/transition.rs:37-43 transition::transition -- Decide an intent against a snapshot. Pure: the result depends only on the three arguments. An accepted intent yields the state delta, the events, the requested effects and the checks that passed. A rejected intent yields the error and the checks that led to it. Nothing is changed either way; the caller commits the delta.").

def $transition_pinned :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], adt(strata.types.Result, [tuple(adt(strata.types.TransitionResult, []), adt(strata.kernel.evolution.PinBook, [])), adt(strata.types.DomainError, [])]))))).
$transition_pinned(State, Intent, Ctx, Pins) := hole(adt(strata.types.Result, [tuple(adt(strata.types.TransitionResult, []), adt(strata.kernel.evolution.PinBook, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:50").
note $transition_pinned :: doc("rust crates/kernel/src/transition.rs:50-57 transition::transition_pinned -- [`transition`] with the book of structural versions and pins of the tenant ([`crate::evolution`]): a breaking change that reaches only dependents pinned at the version in force, and that has a left inverse, is accepted. Returns the book after the decision, which the shell stores with the transition; it is the book given, unchanged, for every intent but a change of schema.").

def $transition_unheld :: arrow(adt(strata.types.State, []), [], arrow(adt(strata.types.Intent, []), [], arrow(adt(strata.types.Context, []), [], arrow(adt(strata.kernel.evolution.PinBook, []), [], adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]))))).
$transition_unheld(State, Intent, Ctx, Pins) := hole(adt(strata.types.Result, [adt(strata.types.TransitionResult, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/transition.rs:62").
note $transition_unheld :: doc("rust crates/kernel/src/transition.rs:62-69 transition::transition_unheld -- [`transition`] of a change as it is made once a hold has let it through: the hold rules are not asked, so the change a hold applies is decided by the same code as the direct change, once (D-8400). Only [`crate::holds`] calls it, for the dry run of a filing and for an approval.").

def $update_record :: arrow(adt(strata.kernel.transition.Draft, []), [], arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], arrow(option(u64), [], tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])))))))).
$update_record(Draft, Lookup, Object, Id, Fields, ExpectedVersion) := hole(tuple(adt(strata.types.Result, [adt(strata.types.Output, []), adt(strata.types.DomainError, [])]), adt(strata.kernel.transition.Draft, [])), "crates/kernel/src/transition.rs:1060").
note $update_record :: doc("rust crates/kernel/src/transition.rs:1060-1237 transition::update_record [rules: mut-threading]").

