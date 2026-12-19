module strata.kernel.ledger_policy.

def $RECORD_TYPE :: arrow(unit, [], str).
$RECORD_TYPE(Unit) := hole(str, "crates/kernel/src/ledger_policy.rs:42").
note $RECORD_TYPE :: doc("rust crates/kernel/src/ledger_policy.rs:42-42 ledger_policy::RECORD_TYPE [rules: const-as-unit-arrow] -- The name of the record type a ledger account and entry stand for in a condition.").

def $account_permitted :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(option(adt(strata.types.LedgerOwner, [])), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], bool)))))).
$account_permitted(Tenant, Principal, Now, Owner, Unit, Scope) := hole(bool, "crates/kernel/src/ledger_policy.rs:195").
note $account_permitted :: doc("rust crates/kernel/src/ledger_policy.rs:195-214 ledger_policy::account_permitted -- Whether `principal` may read the account (its balance and its place in a ranking) under the policies of its roles. An account with no owner (its owner was erased) is not read through a policy, since there is no owner to show.").

def $bounded :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], bool)).
$bounded(Tenant, Principal) := hole(bool, "crates/kernel/src/ledger_policy.rs:109").
note $bounded :: doc("rust crates/kernel/src/ledger_policy.rs:109-116 ledger_policy::bounded -- Whether the policies of the roles of `principal` bound what it reads of the ledger: some policy over the ledger that permits `read` names a role it holds.").

def $entry_permitted :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.LedgerAccount, []), [], arrow(adt(strata.types.LedgerEntry, []), [], bool))))).
$entry_permitted(Tenant, Principal, Now, Account, Entry) := hole(bool, "crates/kernel/src/ledger_policy.rs:217").
note $entry_permitted :: doc("rust crates/kernel/src/ledger_policy.rs:217-233 ledger_policy::entry_permitted -- Whether `principal` may read one entry of the account under the policies of its roles.").

def $entry_permitted_for :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.LedgerOwner, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(adt(strata.types.LedgerEntry, []), [], bool))))))).
$entry_permitted_for(Tenant, Principal, Now, Owner, Unit, Scope, Entry) := hole(bool, "crates/kernel/src/ledger_policy.rs:238").
note $entry_permitted_for :: doc("rust crates/kernel/src/ledger_policy.rs:238-255 ledger_policy::entry_permitted_for -- Whether `principal` may read any entry of an account of `owner`, `unit` and `scope` that has `entry`: the same as [`entry_permitted`] for an account that is named by its parts and not by its header, as a read of entries is.").

def $fields :: arrow(unit, [], map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, []))).
$fields(Unit) := hole(map(adt(strata.types.FieldId, []), adt(strata.types.FieldDef, [])), "crates/kernel/src/ledger_policy.rs:45").
note $fields :: doc("rust crates/kernel/src/ledger_policy.rs:45-76 ledger_policy::fields -- The fields a condition of a ledger policy may read, for the check of the schema.").

def $owns :: arrow(adt(strata.types.Principal, []), [], arrow(option(adt(strata.types.LedgerOwner, [])), [], bool)).
$owns(Principal, Owner) := case(Principal, [[] => lit(bool(false)), [] => lit(bool(false)), [Id] => case(Owner, [[] => lit(bool(false)), [O] => case(O, [[Owned] => app(app(eq(adt(strata.types.PrincipalId, [])), Id), Owned), [_] => lit(bool(false))])])]).
note $owns :: doc("rust crates/kernel/src/ledger_policy.rs:162-167 ledger_policy::owns -- Whether `principal` owns the account of `owner`.").

def $permitted :: arrow(adt(strata.types.TenantState, []), [], arrow(adt(strata.types.Principal, []), [], arrow(adt(strata.types.Timestamp, []), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(adt(strata.types.Record, []), [], bool))))).
$permitted(Tenant, Principal, Now, Unit, Record) := hole(bool, "crates/kernel/src/ledger_policy.rs:170").
note $permitted :: doc("rust crates/kernel/src/ledger_policy.rs:170-190 ledger_policy::permitted -- Whether the policies permit `read` of the record, for the unit and for every unit.").

def $policy_problems :: arrow(adt(strata.types.TenantSchema, []), [], arrow(adt(strata.types.PolicyDef, []), [], arrow(str, [], arrow(array(str), [], array(str))))).
$policy_problems(Schema, Policy, At, Problems) := hole(array(str), "crates/kernel/src/ledger_policy.rs:80").
note $policy_problems :: doc("rust crates/kernel/src/ledger_policy.rs:80-105 ledger_policy::policy_problems [rules: mut-threading] -- The problems of a policy over the ledger: it permits `read` and nothing else, and the unit it names is declared. Called by the check of a schema for every policy.").

def $record_of :: arrow(option(adt(strata.types.LedgerOwner, [])), [], arrow(adt(strata.types.LedgerUnit, []), [], arrow(str, [], arrow(option(adt(strata.types.LedgerEntry, [])), [], adt(strata.types.Record, []))))).
$record_of(Owner, Unit, Scope, Entry) := hole(adt(strata.types.Record, []), "crates/kernel/src/ledger_policy.rs:123").
note $record_of :: doc("rust crates/kernel/src/ledger_policy.rs:123-159 ledger_policy::record_of -- The record a condition reads: the account, and the entry when there is one.").

def $text_or_null :: arrow(option(str), [], adt(strata.types.Value, [])).
$text_or_null(Text) := hole(adt(strata.types.Value, []), "crates/kernel/src/ledger_policy.rs:118").
note $text_or_null :: doc("rust crates/kernel/src/ledger_policy.rs:118-120 ledger_policy::text_or_null").

