module strata.kernel.rule_reads.

def $balance :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.DomainError, [])]))))).
$balance(Lookup, Principal, Unit, Scope) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/rule_reads.rs:66").
note $balance :: doc("rust crates/kernel/src/rule_reads.rs:66-99 rule_reads::balance -- The value of `balance(unit, scope)` for `principal` over the snapshot `lookup` reads (CMS-1547): the balance of the principal's account, 0 when the account does not exist, null for an anonymous or system principal. A unit the tenant does not declare is an error; an account the snapshot does not cover is `InsufficientState` naming its need.").

def $balance_account :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], arrow(str, [], option(adt(strata.types.LedgerAccountId, [])))))).
$balance_account(Tenant, Principal, Unit, Scope) := hole(option(adt(strata.types.LedgerAccountId, [])), "crates/kernel/src/rule_reads.rs:34").
note $balance_account :: doc("rust crates/kernel/src/rule_reads.rs:34-48 rule_reads::balance_account -- The account `balance(unit, scope)` reads for `principal`: the principal's own account of the unit in the scope. `None` for an anonymous or system principal, which owns no account, and for a unit name that cannot be a unit.").

def $balance_need :: arrow(adt(strata.types.TenantId, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], arrow(str, [], option(adt(strata.types.StateNeed, [])))))).
$balance_need(Tenant, Principal, Unit, Scope) := hole(option(adt(strata.types.StateNeed, [])), "crates/kernel/src/rule_reads.rs:52").
note $balance_need :: doc("rust crates/kernel/src/rule_reads.rs:52-60 rule_reads::balance_need -- The need of `balance(unit, scope)` read by `principal`: the account's derived balance record. `None` when the read loads nothing (an anonymous or system principal).").

def $setting :: arrow(adt(strata.kernel.rules.Lookup, []), [], arrow(adt(strata.types.Principal, []), [], arrow(str, [], adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.DomainError, [])])))).
$setting(Lookup, Principal, Name) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), adt(strata.types.DomainError, [])]), "crates/kernel/src/rule_reads.rs:104").
note $setting :: doc("rust crates/kernel/src/rule_reads.rs:104-116 rule_reads::setting -- The value of `setting(name)` for `principal` (CMS-1549): the value [`settings::resolve`] gives, the person's own override first and the default last. A setting the tenant does not define is the error `resolve` gives.").

