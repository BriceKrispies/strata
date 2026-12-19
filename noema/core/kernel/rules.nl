module strata.kernel.rules.

type $Lookup :: Lookup(tenant: adt(strata.types.TenantState, []), coverage: adt(strata.types.Coverage, [])).
note $Lookup :: doc("rust crates/kernel/src/rules.rs:26 rules::Lookup -- State access that refuses to answer from a snapshot that does not cover the question. Every record the kernel looks at goes through here, so a decision can never rest on a record that was simply not loaded.").
type $RolePower :: Grant(adt(strata.types.Grant, [])) | Policy(policy: adt(strata.types.PolicyId, []), action: adt(strata.types.Action, []), resource: adt(strata.types.Resource, []), condition: option(adt(strata.types.Expr, []))).
note $RolePower :: doc("rust crates/kernel/src/rules.rs:364 rules::RolePower -- One power a role holds: a grant of its permissions, or a power that one of its policies gives it (ADM-1085). A policy power is what [`holds_policy_power`] reads: the action on the resource under the condition, as the policy names them.").
type $Subject :: Subject(old: option(adt(strata.types.Record, [])), new: option(adt(strata.types.Record, []))).
note $Subject :: doc("rust crates/kernel/src/rules.rs:486 rules::Subject -- The records a policy condition may read.").
type $Failure :: Failure(check: adt(strata.types.Check, []), kind: adt(strata.types.ErrorKind, [])).
derive $Failure :: [eq].
note $Failure :: doc("rust crates/kernel/src/rules.rs:764 rules::Failure -- A failed check together with the error it maps to.").
type $Validation :: Validation(passed: array(adt(strata.types.Check, [])), failed: array(adt(strata.kernel.rules.Failure, []))).
derive $Validation :: [eq].
note $Validation :: doc("rust crates/kernel/src/rules.rs:771 rules::Validation -- The outcome of validating one record against a schema.").

def $Lookup.all_of :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]))).
$Lookup.all_of(Self, Object) := hole(adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:139").
note $Lookup.all_of :: doc("rust crates/kernel/src/rules.rs:139-145 rules::Lookup::all_of").

def $Lookup.by_field :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.FieldId, []), [], arrow(adt(strata.types.Value, []), [], adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]))))).
$Lookup.by_field(Self, Object, Field, Value) := hole(adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:67").
note $Lookup.by_field :: doc("rust crates/kernel/src/rules.rs:67-89 rules::Lookup::by_field -- Records of `object` whose `field` equals `value`, or contains it when the field is a list.").

def $Lookup.by_fields :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), [], adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])])))).
$Lookup.by_fields(Self, Object, Fields) := hole(adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:93").
note $Lookup.by_fields :: doc("rust crates/kernel/src/rules.rs:93-114 rules::Lookup::by_fields -- Records of `object` whose every field in `fields` equals its value: the lookup of a composite unique constraint (D-6558), one need however many fields it names.").

def $Lookup.page_of :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(option(adt(strata.types.RecordId, [])), [], arrow(u32, [], adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]))))).
$Lookup.page_of(Self, Object, After, Limit) := hole(adt(strata.types.Result, [array(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:117").
note $Lookup.page_of :: doc("rust crates/kernel/src/rules.rs:117-137 rules::Lookup::page_of -- At most `limit` records of `object` with an id above `after`, in id order.").

def $Lookup.record :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeId, []), [], arrow(adt(strata.types.RecordId, []), [], adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])])))).
$Lookup.record(Self, Object, Id) := hole(adt(strata.types.Result, [option(adt(strata.types.Record, [])), adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:51").
note $Lookup.record :: doc("rust crates/kernel/src/rules.rs:51-64 rules::Lookup::record").

def $Subject.record :: arrow(adt(strata.kernel.rules.Subject, []), [], option(adt(strata.types.Record, []))).
$Subject.record(Self) := hole(option(adt(strata.types.Record, [])), "crates/kernel/src/rules.rs:499").
note $Subject.record :: doc("rust crates/kernel/src/rules.rs:499-501 rules::Subject::record").

def $Subject.stored :: arrow(adt(strata.types.Record, []), [], adt(strata.kernel.rules.Subject, [])).
$Subject.stored(Record) := hole(adt(strata.kernel.rules.Subject, []), "crates/kernel/src/rules.rs:492").
note $Subject.stored :: doc("rust crates/kernel/src/rules.rs:492-497 rules::Subject::stored").

def $Validation.fail :: arrow(adt(strata.kernel.rules.Validation, []), [], arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], arrow(str, [], adt(strata.kernel.rules.Validation, []))))).
$Validation.fail(Self, Kind, Rule, Detail) := hole(adt(strata.kernel.rules.Validation, []), "crates/kernel/src/rules.rs:781").
note $Validation.fail :: doc("rust crates/kernel/src/rules.rs:781-786 rules::Validation::fail [rules: into-string-as-str, mut-threading]").

def $Validation.into_result :: arrow(adt(strata.kernel.rules.Validation, []), [], arrow(array(adt(strata.types.Check, [])), [], tuple(adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))))).
$Validation.into_result(Self, Evidence) := case(Self, [[Passed, Failed] => (Ev1 is app(app(ref(std.array.concat, [adt(strata.types.Check, [])]), Evidence), Passed), ( prim(intLt, [lit(int(0)), prim(arrLen(adt(strata.kernel.rules.Failure, [])), [Failed])]) -> (First is prim(arrGet(adt(strata.kernel.rules.Failure, [])), [Failed, lit(int(0))]), case(First, [[Chk, Kind] => (Ev2 is app(app(ref(std.array.concat, [adt(strata.types.Check, [])]), Ev1), prim(arrMap(adt(strata.kernel.rules.Failure, []), adt(strata.types.Check, [])), [Failed, fn(_, F, adt(strata.kernel.rules.Failure, []), [], adt(strata.types.Check, []), case(F, [[C, _] => C]))])), con(std.Tuple2, [adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))], 'Mk', [con(strata.types.Result, [unit, adt(strata.types.DomainError, [])], 'Err', [app(app(ref(strata.kernel.intent.DomainError.with), app(app(ref(strata.kernel.intent.DomainError.new), Kind), case(Chk, [[Rule, _, Detail] => prim(strAppend, [prim(strAppend, [Rule, lit(str(": "))]), Detail])]))), Ev2)]), Ev2]))])) ; con(std.Tuple2, [adt(strata.types.Result, [unit, adt(strata.types.DomainError, [])]), array(adt(strata.types.Check, []))], 'Mk', [con(strata.types.Result, [unit, adt(strata.types.DomainError, [])], 'Ok', [lit(unit)]), Ev1]) ))]).
note $Validation.into_result :: doc("rust crates/kernel/src/rules.rs:789-798 rules::Validation::into_result [rules: mut-threading] -- Turn the outcome into an error if anything failed. The first failure names the kind.").

def $Validation.pass :: arrow(adt(strata.kernel.rules.Validation, []), [], arrow(str, [], arrow(str, [], adt(strata.kernel.rules.Validation, [])))).
$Validation.pass(Self, Rule, Detail) := hole(adt(strata.kernel.rules.Validation, []), "crates/kernel/src/rules.rs:777").
note $Validation.pass :: doc("rust crates/kernel/src/rules.rs:777-779 rules::Validation::pass [rules: into-string-as-str, mut-threading]").

def $assigned_roles :: arrow(map(adt(strata.types.PrincipalId, []), set(adt(strata.types.RoleId, []))), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], set(adt(strata.types.RoleId, []))))).
$assigned_roles(Members, Schema, Id) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/rules.rs:150").
note $assigned_roles :: doc("rust crates/kernel/src/rules.rs:150-162 rules::assigned_roles [rules: loop-as-recursion] [loops: L156 for carries roles: set(adt(strata.types.RoleId, [])); exits exhausted] -- The roles a person holds through the table of members and the teams of a schema: the roles assigned to it directly and the roles of each team it belongs to, and no other.").

def $authorize :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], arrow(adt(strata.kernel.rules.Subject, []), [], arrow(option(adt(strata.kernel.rules.Lookup, [])), [], tuple(bool, array(adt(strata.types.Check, []))))))))))).
$authorize(Tenant, Schema, Principal, Now, Action, Resource, Subject, Lookup) := hole(tuple(bool, array(adt(strata.types.Check, []))), "crates/kernel/src/rules.rs:510").
note $authorize :: doc("rust crates/kernel/src/rules.rs:510-524 rules::authorize -- Decide whether `principal` may perform `action` on `resource`. Default deny. The `owner` role is allowed everything in its tenant. Otherwise at least one policy must match role, resource and action, and its condition must evaluate to `true`. A condition that fails to evaluate denies. `lookup` lets a condition follow a reference into another record; without it, following one is an evaluation error and so denies.").

def $authorize_needing :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], arrow(adt(strata.kernel.rules.Subject, []), [], arrow(option(adt(strata.kernel.rules.Lookup, [])), [], tuple(bool, array(adt(strata.types.Check, [])), option(adt(strata.types.StateNeed, []))))))))))).
$authorize_needing(Tenant, Schema, Principal, Now, Action, Resource, Subject, Lookup) := hole(tuple(bool, array(adt(strata.types.Check, [])), option(adt(strata.types.StateNeed, []))), "crates/kernel/src/rules.rs:530").
note $authorize_needing :: doc("rust crates/kernel/src/rules.rs:530-700 rules::authorize_needing [rules: loop-as-recursion] [loops: L564 for carries checks: ?, needed: ?; exits exhausted, continue, return | L607 for carries checks: ?, needed: ?; exits exhausted, continue, return | L645 for (nested 1) carries checks: ?, needed: ?; exits exhausted, continue, return] -- [`authorize`], also naming the first record a condition that failed to evaluate could not follow a reference into because the snapshot does not cover it. A caller that is refused and gets a need answers `InsufficientState` for it, so a decision never rests on a record that was merely not loaded.").

def $constraint_breaks :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])])))))).
$constraint_breaks(Lookup, Object, Candidate, Principal, Now) := hole(adt(strata.types.Result, [bool, adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:1020").
note $constraint_breaks :: doc("rust crates/kernel/src/rules.rs:1020-1052 rules::constraint_breaks [rules: loop-as-recursion] [loops: L1039 for carries nothing; exits exhausted, return] -- Whether one constraint of `object` fails on `candidate`: a constraint that is `false` or cannot be evaluated (WG-5664). `null` and `true` do not fail. This is the test a delete applies to each record its clearing of a set-null reference rewrites: the delete is refused rather than leave a stored record violating a constraint. A missing record that the snapshot does not cover is the need it names, as in [`validate_record`].").

def $describe_grant :: arrow(adt(strata.types.Grant, []), [], str).
$describe_grant(Capability(Value)) := prim(strAppend, [lit(str("capability ")), Value]).
$describe_grant(Object(Object, Action)) := prim(strAppend, [case(Object, [[V] => V]), prim(strAppend, [lit(str(":")), case(Action, [[] => lit(str("read")), [] => lit(str("create")), [] => lit(str("update")), [] => lit(str("delete"))])])]).
note $describe_grant :: doc("rust crates/kernel/src/rules.rs:229-237 rules::describe_grant -- A grant as a sentence fragment: `capability <name>` or `<object>:<verb>`.").

def $describe_role_power :: arrow(adt(strata.kernel.rules.RolePower, []), [], str).
$describe_role_power(Grant(F1)) := hole(str, "crates/kernel/src/rules.rs:449 Grant").
$describe_role_power(Policy(Policy, Action, Resource, Condition)) := hole(str, "crates/kernel/src/rules.rs:455 Policy").
note $describe_role_power :: doc("rust crates/kernel/src/rules.rs:447-457 rules::describe_role_power -- A role power as a sentence fragment: `capability <name>`, `<object>:<verb>`, or the policy that gives it with its action and resource.").

def $effective_permissions :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], set(adt(strata.types.Grant, [])))).
$effective_permissions(Tenant, Principal) := hole(set(adt(strata.types.Grant, [])), "crates/kernel/src/rules.rs:201").
note $effective_permissions :: doc("rust crates/kernel/src/rules.rs:201-206 rules::effective_permissions -- The permissions a principal holds (ADM-151): exactly the union of the permissions of every role in [`roles_of`], that is of each role assigned to it directly and of each role of each team it belongs to. The `owner` role is built in and also holds every permission; that is decided by [`holds_any`], not listed here.").

def $held_capabilities :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], set(str))).
$held_capabilities(Tenant, Principal) := hole(set(str), "crates/kernel/src/rules.rs:477").
note $held_capabilities :: doc("rust crates/kernel/src/rules.rs:477-482 rules::held_capabilities -- The tenant capabilities a principal holds (ADM-151): those named by a role assigned to it directly or by a role of a team it belongs to, and no other. This is what the generated authorizer's `AuthHoles::holding` fills a principal's tenant roles and teams from; a capability is never held because of a role's name, only because a role names it. The owner holds what its own role names, like any role.").

def $holds_any :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.Grant, [])), [], bool))).
$holds_any(Tenant, Principal, Wanted) := hole(bool, "crates/kernel/src/rules.rs:209").
note $holds_any :: doc("rust crates/kernel/src/rules.rs:209-212 rules::holds_any -- Whether the principal holds at least one of `wanted`. The owner holds all of them.").

def $holds_policy_power :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], arrow(option(adt(strata.types.Expr, [])), [], bool))))).
$holds_policy_power(Tenant, Principal, Action, Resource, Condition) := hole(bool, "crates/kernel/src/rules.rs:253").
note $holds_policy_power :: doc("rust crates/kernel/src/rules.rs:253-275 rules::holds_policy_power -- Whether `principal` holds the power one policy of a role confers: `action` on `resource` under `condition`. The owner holds every power. Otherwise the principal holds it through a role permission on the object type, or through a policy of one of its roles that names the action, reaches the resource and is either unconditional or carries the very same condition (two different conditions cannot be compared, so the wider one is not assumed to include the other).").

def $holds_power :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], bool)))).
$holds_power(Tenant, Principal, Action, Resource) := hole(bool, "crates/kernel/src/rules.rs:281").
note $holds_power :: doc("rust crates/kernel/src/rules.rs:281-288 rules::holds_power -- Whether `principal` holds `action` on `resource` without a condition: the owner does, a role permission on the object type gives it, and so does a policy of one of its roles that names the action, reaches the resource and has no condition. What a tenant operation's steps use must be held this way by its definer (D-6547).").

def $holds_role_power :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.kernel.rules.RolePower, []), [], bool))).
$holds_role_power(Tenant, Principal, Grant(F1)) := hole(bool, "crates/kernel/src/rules.rs:425 Grant").
$holds_role_power(Tenant, Principal, Policy(Policy, Action, Resource, Condition)) := hole(bool, "crates/kernel/src/rules.rs:441 Policy").
note $holds_role_power :: doc("rust crates/kernel/src/rules.rs:423-443 rules::holds_role_power -- Whether `principal` holds one power: a capability or an object permission, as a role grants it (through its permissions, or through a policy without a condition), or a policy power under its condition. The owner holds every power.").

def $insufficient :: arrow(adt(strata.types.StateNeed, []), [], adt(strata.types.DomainError, [])).
$insufficient(Need) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/rules.rs:31").
note $insufficient :: doc("rust crates/kernel/src/rules.rs:31-41 rules::insufficient").

def $may_attempt :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], bool)))).
$may_attempt(Tenant, Principal, Action, Resource) := hole(bool, "crates/kernel/src/rules.rs:704").
note $may_attempt :: doc("rust crates/kernel/src/rules.rs:704-728 rules::may_attempt -- Whether some policy could grant the action, ignoring conditions. For user interfaces that need to know what to offer; the real decision is always `authorize`.").

def $may_attempt_through_a_scope :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Action, []), [], arrow(adt(strata.types.Resource, []), [], bool)))).
$may_attempt_through_a_scope(Tenant, System(), Action, Resource) := lit(bool(false)).
$may_attempt_through_a_scope(Tenant, Anonymous(), Action, Resource) := lit(bool(false)).
$may_attempt_through_a_scope(Tenant, User(Id), Action, Object(ObjT)) := case(Tenant, [[_, _, _, _, _, Sch, _, _, _, _, _] => case(Sch, [[_, _, _, _, _, _, Pols, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] => app(app(ref(std.array.any, [adt(strata.types.ScopedRole, [])]), fn(_, Sc, adt(strata.types.ScopedRole, []), [], bool, case(Sc, [[_, Role, _, _] => prim(boolOr, [case(app(ref(strata.kernel.schema.ObjectAction.of), Action), [[] => lit(bool(false)), [Verb] => app(app(app(ref(std.set.has, [adt(strata.types.Grant, [])]), cmp(adt(strata.types.Grant, []))), app(app(ref(strata.kernel.schema.TenantSchema.grants_of), Sch), Role)), con(strata.types.Grant, [], 'Object', [ObjT, Verb]))]), app(app(ref(std.array.any, [adt(strata.types.PolicyDef, [])]), fn(_, Pol, adt(strata.types.PolicyDef, []), [], bool, case(Pol, [[_, PRole, PRes, PActs, _] => prim(boolAnd, [app(app(eq(adt(strata.types.RoleId, [])), PRole), Role), prim(boolAnd, [app(app(app(ref(std.set.has, [adt(strata.types.Action, [])]), cmp(adt(strata.types.Action, []))), PActs), Action), prim(boolOr, [app(app(eq(adt(strata.types.Resource, [])), PRes), con(strata.types.Resource, [], 'AnyObject', [])), app(app(eq(adt(strata.types.Resource, [])), PRes), con(strata.types.Resource, [], 'Object', [ObjT]))])])])]))), app(ref(std.map.values, [adt(strata.types.PolicyId, []), adt(strata.types.PolicyDef, [])]), Pols))])]))), app(app(ref(std.array.filter, [adt(strata.types.ScopedRole, [])]), fn(_, S2, adt(strata.types.ScopedRole, []), [], bool, case(S2, [[_, _, O, _] => app(app(eq(adt(strata.types.ObjectTypeId, [])), O), ObjT)]))), app(app(ref(strata.kernel.scoped.of), Sch), Id)))])]).
$may_attempt_through_a_scope(Tenant, User(Id), Action, AnyObject()) := lit(bool(false)).
$may_attempt_through_a_scope(Tenant, User(Id), Action, Schema()) := lit(bool(false)).
$may_attempt_through_a_scope(Tenant, User(Id), Action, Members()) := lit(bool(false)).
$may_attempt_through_a_scope(Tenant, User(Id), Action, Ledger(Ledg)) := lit(bool(false)).
note $may_attempt_through_a_scope :: doc("rust crates/kernel/src/rules.rs:734-760 rules::may_attempt_through_a_scope -- D-8403: whether a role the principal holds only through a scope on this object type could grant the action on some record of it, the scope and the conditions aside. A reader who holds a role through a scope is admitted to what the role reads, and the real decision on each record is still [`authorize`].").

def $may_confer :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.RoleId, []), [], adt(strata.types.Check, [])))).
$may_confer(Tenant, Principal, Role) := hole(adt(strata.types.Check, []), "crates/kernel/src/rules.rs:326").
note $may_confer :: doc("rust crates/kernel/src/rules.rs:326-359 rules::may_confer -- ADM-152: whether `principal` may confer `role`, which it may only when it holds **every** permission and capability the role grants (a strict superset, not an overlap), whether the role grants it through its permissions or through a policy of the schema. A role that grants nothing has nothing to over-grant, except the built-in `owner`, which only an owner confers. The check names the rule and the role; a refusal names what the principal lacks. Taking a role away asks the same (ADM-1080).").

def $missing_error :: arrow(adt(strata.types.Expr, []), [], arrow(adt(strata.kernel.expr.Env, []), [], option(adt(strata.types.DomainError, [])))).
$missing_error(Rule, Env) := hole(option(adt(strata.types.DomainError, [])), "crates/kernel/src/rules.rs:46").
note $missing_error :: doc("rust crates/kernel/src/rules.rs:46-48 rules::missing_error -- `InsufficientState` naming the record a failed evaluation of `expr` could not follow a reference into because the snapshot does not cover it, or `None` when every reference the expression follows is covered and the evaluation failed for another reason.").

def $missing_grants :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(set(adt(strata.types.Grant, [])), [], set(adt(strata.types.Grant, []))))).
$missing_grants(Tenant, Principal, Wanted) := hole(set(adt(strata.types.Grant, [])), "crates/kernel/src/rules.rs:216").
note $missing_grants :: doc("rust crates/kernel/src/rules.rs:216-226 rules::missing_grants -- The grants of `wanted` the principal does not hold. The owner holds every one, so for the owner this is empty.").

def $missing_policy_powers :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.RoleId, []), [], tuple(int, array(str))))).
$missing_policy_powers(Tenant, Principal, Role) := hole(tuple(int, array(str)), "crates/kernel/src/rules.rs:293").
note $missing_policy_powers :: doc("rust crates/kernel/src/rules.rs:293-318 rules::missing_policy_powers [rules: loop-as-recursion, usize-as-int] [loops: L300 for carries total: ?, missing: ?; exits exhausted | L301 for (nested 1) carries total: ?, missing: ?; exits exhausted] -- The powers the policies of `role` confer, as `(count, the ones `principal` does not hold)`, each described as a sentence fragment. `authorize` grants through `schema.policies` as well as through role permissions, so a role is as strong as both together (ADM-152).").

def $owners_of :: arrow(adt(strata.types.TenantState, []), [], set(adt(strata.types.PrincipalId, []))).
$owners_of(Tenant) := hole(set(adt(strata.types.PrincipalId, [])), "crates/kernel/src/rules.rs:166").
note $owners_of :: doc("rust crates/kernel/src/rules.rs:166-176 rules::owners_of [rules: loop-as-recursion] [loops: L168 for carries candidates: set(adt(strata.types.PrincipalId, [])); exits exhausted] -- The principals who hold the `owner` role in effect, directly or through a team (ADM-1081, ADM-1624): what a path that disables an owner outside the kernel counts.").

def $powers_added :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.SchemaChange, []), [], array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))))).
$powers_added(Schema, DefineObject(Id, Label)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineObject").
$powers_added(Schema, DefineField(Object, Field)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineField").
$powers_added(Schema, DefineRelationship(Object, Field, Label, Target, OnDelete, Required)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineRelationship").
$powers_added(Schema, RemoveField(Object, Field)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveField").
$powers_added(Schema, DefineConstraint(Object, Constraint)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineConstraint").
$powers_added(Schema, RemoveConstraint(Object, Constraint)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveConstraint").
$powers_added(Schema, DefineRole(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineRole").
$powers_added(Schema, DefineRolePermissions(Role, Permissions)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:379 DefineRolePermissions").
$powers_added(Schema, DefinePolicy(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:391 DefinePolicy").
$powers_added(Schema, RemovePolicy(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemovePolicy").
$powers_added(Schema, DefineWorkflow(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineWorkflow").
$powers_added(Schema, RemoveWorkflow(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveWorkflow").
$powers_added(Schema, DefineQuery(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineQuery").
$powers_added(Schema, RemoveQuery(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveQuery").
$powers_added(Schema, DefineView(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineView").
$powers_added(Schema, RemoveView(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveView").
$powers_added(Schema, DefineTrigger(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineTrigger").
$powers_added(Schema, RemoveTrigger(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveTrigger").
$powers_added(Schema, DefineAutomation(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineAutomation").
$powers_added(Schema, RemoveAutomation(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveAutomation").
$powers_added(Schema, DefineOperation(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineOperation").
$powers_added(Schema, RemoveOperation(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveOperation").
$powers_added(Schema, DefineUnique(Object, Unique)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineUnique").
$powers_added(Schema, RemoveUnique(Object, Unique)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveUnique").
$powers_added(Schema, DefineSetting(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineSetting").
$powers_added(Schema, RemoveSetting(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveSetting").
$powers_added(Schema, DefineCapability(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineCapability").
$powers_added(Schema, RemoveCapability(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveCapability").
$powers_added(Schema, DeclareLedgerUnit(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DeclareLedgerUnit").
$powers_added(Schema, DeclareLedgerPool(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DeclareLedgerPool").
$powers_added(Schema, SetLedgerLimit(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetLedgerLimit").
$powers_added(Schema, RemoveLedgerDefinition(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveLedgerDefinition").
$powers_added(Schema, SetRetention(Object, Retention)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetRetention").
$powers_added(Schema, ClearRetention(Object)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 ClearRetention").
$powers_added(Schema, SetPublication(Object, Publication)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetPublication").
$powers_added(Schema, ClearPublication(Object)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 ClearPublication").
$powers_added(Schema, SetLanguageField(Object, Field)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetLanguageField").
$powers_added(Schema, ClearLanguageField(Object)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 ClearLanguageField").
$powers_added(Schema, SetTranslationGroup(Object, Field)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetTranslationGroup").
$powers_added(Schema, ClearTranslationGroup(Object)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 ClearTranslationGroup").
$powers_added(Schema, RemoveObject(Id, DeleteRecords)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveObject").
$powers_added(Schema, RemoveRole(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveRole").
$powers_added(Schema, DefineMailTemplate(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineMailTemplate").
$powers_added(Schema, RemoveMailTemplate(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveMailTemplate").
$powers_added(Schema, DefineNoticeTemplate(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineNoticeTemplate").
$powers_added(Schema, RemoveNoticeTemplate(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveNoticeTemplate").
$powers_added(Schema, DefineToken(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineToken").
$powers_added(Schema, RemoveToken(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveToken").
$powers_added(Schema, RecordProduct(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RecordProduct").
$powers_added(Schema, RemoveProduct(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveProduct").
$powers_added(Schema, SetSearchable(Object, Fields)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetSearchable").
$powers_added(Schema, ClearSearchable(Object)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 ClearSearchable").
$powers_added(Schema, SetAppendOnly(Object)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 SetAppendOnly").
$powers_added(Schema, RenameField(Object, From, To)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RenameField").
$powers_added(Schema, MoveField(Object, Field, Via, ToField)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 MoveField").
$powers_added(Schema, RetypeField(Object, Field, Ty, Encode, Decode, DeprecationEnds)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RetypeField").
$powers_added(Schema, DefineUiElement(Id, Element)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineUiElement").
$powers_added(Schema, RemoveUiElement(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveUiElement").
$powers_added(Schema, DefineHoldRule(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineHoldRule").
$powers_added(Schema, RemoveHoldRule(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveHoldRule").
$powers_added(Schema, DefineSeparation(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 DefineSeparation").
$powers_added(Schema, RemoveSeparation(Value)) := hole(array(tuple(adt(strata.types.RoleId, []), adt(strata.kernel.rules.RolePower, []))), "crates/kernel/src/rules.rs:416 RemoveSeparation").
note $powers_added :: doc("rust crates/kernel/src/rules.rs:377-418 rules::powers_added -- The powers a schema change adds to the roles it names, each with its role. A permission the role already grants, and a policy power the same policy already gives the same role, is not added again. A change that names no role adds nothing here.").

def $resource_covers :: arrow(adt(strata.types.Resource, []), [], arrow(adt(strata.types.Resource, []), [], bool)).
$resource_covers(Held, Wanted) := ( app(app(eq(adt(strata.types.Resource, [])), Held), Wanted) -> lit(bool(true)) ; case(Held, [[_] => lit(bool(false)), [] => case(Wanted, [[_] => lit(bool(true)), [] => lit(bool(true)), [] => lit(bool(false)), [] => lit(bool(false)), [_] => lit(bool(false))]), [] => lit(bool(false)), [] => lit(bool(false)), [_] => lit(bool(false))]) ).
note $resource_covers :: doc("rust crates/kernel/src/rules.rs:241-246 rules::resource_covers -- Whether a policy resource `held` reaches `wanted`: the same resource, or `AnyObject` over an object type or over `AnyObject`.").

def $role_capabilities :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.RoleId, []), [], set(str))).
$role_capabilities(Schema, Role) := app(app(ref(std.set.of_array, [str]), cmp(str)), prim(arrFold(adt(strata.types.Grant, []), array(str)), [app(ref(std.set.elements, [adt(strata.types.Grant, [])]), app(app(ref(strata.kernel.schema.TenantSchema.grants_of), Schema), Role)), prim(arrEmpty(str), []), fn(F, Acc, array(str), [], arrow(adt(strata.types.Grant, []), [], array(str)), fn(G, Gr, adt(strata.types.Grant, []), [], array(str), case(Gr, [[Name] => prim(arrPush(str), [Acc, Name]), [_, _] => Acc])))])).
note $role_capabilities :: doc("rust crates/kernel/src/rules.rs:461-470 rules::role_capabilities -- The capabilities a role names among its permissions: its capability strings, and nothing of its object-type permissions.").

def $roles_of :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], set(adt(strata.types.RoleId, [])))).
$roles_of(Tenant, System()) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/rules.rs:183 System").
$roles_of(Tenant, Anonymous()) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/rules.rs:184 Anonymous").
$roles_of(Tenant, User(Value)) := hole(set(adt(strata.types.RoleId, [])), "crates/kernel/src/rules.rs:185 User").
note $roles_of :: doc("rust crates/kernel/src/rules.rs:181-195 rules::roles_of -- The roles a principal holds in a tenant, directly or through a team. Everyone but the system holds `public`, except an automation principal, which holds the run-as roles of its automation and no other ([`crate::automation`]).").

def $validate_record :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(adt(strata.types.Record, []), [], arrow(option(adt(strata.types.Record, [])), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], adt(strata.types.Result, [adt(strata.kernel.rules.Validation, []), adt(strata.types.DomainError, [])])))))))).
$validate_record(Lookup, Schema, Object, Candidate, Old, Principal, Now) := hole(adt(strata.types.Result, [adt(strata.kernel.rules.Validation, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/rules.rs:806").
note $validate_record :: doc("rust crates/kernel/src/rules.rs:806-1013 rules::validate_record [rules: loop-as-recursion] [loops: L830 for carries nothing; exits exhausted | L840 for carries nothing; exits exhausted, ?, continue | L905 for (nested 1) carries nothing; exits exhausted, ? | L921 for carries nothing; exits exhausted, ?, continue | L959 for carries nothing; exits exhausted | L989 for carries nothing; exits exhausted, return] -- Validate a whole candidate record: known fields, types, required fields, workflow state, constraints, uniqueness and references. `old` is the stored record on update, `None` on create and when re-validating existing data against a proposed schema.").

