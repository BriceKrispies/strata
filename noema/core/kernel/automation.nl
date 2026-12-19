module strata.kernel.automation.

def $AUTOMATION_PREFIX :: arrow(unit, [], str).
$AUTOMATION_PREFIX(Unit) := hole(str, "crates/kernel/src/automation.rs:17").
note $AUTOMATION_PREFIX :: doc("rust crates/kernel/src/automation.rs:17-17 automation::AUTOMATION_PREFIX [rules: const-as-unit-arrow] -- The prefix of the principal an automation acts as.").

def $RESERVED_PREFIXES :: arrow(unit, [], array(str)).
$RESERVED_PREFIXES(Unit) := hole(array(str), "crates/kernel/src/automation.rs:24").
note $RESERVED_PREFIXES :: doc("rust crates/kernel/src/automation.rs:24-24 automation::RESERVED_PREFIXES [rules: const-as-unit-arrow] -- The prefixes no person's principal id may start with: `team:` stands for a team in events, and `automation:` for an automation (WFL-1527). Every place a person's id enters the tenant refuses them: the kernel for the owner of a new tenant, a role assignment, a team membership and a caller with a session ([`reserved_problem`]), and the backend for a session, a SCIM user, an identity from a provider and an invitation ([`reserved_prefix`]).").

def $automation_named :: arrow(adt(strata.types.PrincipalId, []), [], option(str)).
$automation_named(Id) := hole(option(str), "crates/kernel/src/automation.rs:40").
note $automation_named :: doc("rust crates/kernel/src/automation.rs:40-42 automation::automation_named -- The automation a principal id names, when it starts with the reserved prefix.").

def $automation_principal :: arrow(adt(strata.types.WorkflowId, []), [], adt(strata.types.PrincipalId, [])).
$automation_principal(Automation) := con(strata.types.PrincipalId, [], 'PrincipalId', [prim(strAppend, [app(ref($AUTOMATION_PREFIX), lit(unit)), case(Automation, [[S] => S])])]).
note $automation_principal :: doc("rust crates/kernel/src/automation.rs:34-37 automation::automation_principal -- The principal an automation acts as: `automation:<workflow-id>`.").

def $automation_roles :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PrincipalId, []), [], option(set(adt(strata.types.RoleId, []))))).
$automation_roles(Schema, Id) := hole(option(set(adt(strata.types.RoleId, []))), "crates/kernel/src/automation.rs:47").
note $automation_roles :: doc("rust crates/kernel/src/automation.rs:47-62 automation::automation_roles -- The roles of an automation principal under `schema`: exactly the run-as roles of its automation, and none when the schema holds no such automation or the automation is suspended (WFL-1527, WFL-1529). `None` for any other principal.").

def $reserved_prefix :: arrow(adt(strata.types.PrincipalId, []), [], option(str)).
$reserved_prefix(Id) := hole(option(str), "crates/kernel/src/automation.rs:27").
note $reserved_prefix :: doc("rust crates/kernel/src/automation.rs:27-31 automation::reserved_prefix -- The reserved prefix a principal id starts with, if any.").

def $reserved_problem :: arrow(option(adt(strata.types.PrincipalId, [])), [], arrow(adt(strata.types.Principal, []), [], arrow(bool, [], option(str)))).
$reserved_problem(Named, Caller, HasSession) := hole(option(str), "crates/kernel/src/automation.rs:67").
note $reserved_problem :: doc("rust crates/kernel/src/automation.rs:67-83 automation::reserved_problem -- Why an intent names the automation prefix where a person is meant, or `None`: `named` is the owner of a new tenant, or the principal a role is assigned to or that is added to a team; the caller is refused when it has a session, since an automation acts without one.").

