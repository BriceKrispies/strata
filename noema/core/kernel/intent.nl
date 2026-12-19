module strata.kernel.intent.

def $Check.fail :: arrow(str, [], arrow(str, [], adt(strata.types.Check, []))).
$Check.fail(Rule, Detail) := hole(adt(strata.types.Check, []), "crates/kernel/src/intent.rs:68").
note $Check.fail :: doc("rust crates/kernel/src/intent.rs:68-74 intent::Check::fail [rules: extension-trait-as-functions, into-string-as-str]").

def $Check.pass :: arrow(str, [], arrow(str, [], adt(strata.types.Check, []))).
$Check.pass(Rule, Detail) := hole(adt(strata.types.Check, []), "crates/kernel/src/intent.rs:60").
note $Check.pass :: doc("rust crates/kernel/src/intent.rs:60-66 intent::Check::pass [rules: extension-trait-as-functions, into-string-as-str]").

def $DomainError.describe :: arrow(adt(strata.types.DomainError, []), [], str).
$DomainError.describe(Self) := hole(str, "crates/kernel/src/intent.rs:102").
note $DomainError.describe :: doc("rust crates/kernel/src/intent.rs:102-104 intent::DomainError::describe [rules: extension-trait-as-functions]").

def $DomainError.new :: arrow(adt(strata.types.ErrorKind, []), [], arrow(str, [], adt(strata.types.DomainError, []))).
$DomainError.new(Kind, Message) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/intent.rs:88").
note $DomainError.new :: doc("rust crates/kernel/src/intent.rs:88-95 intent::DomainError::new [rules: extension-trait-as-functions, into-string-as-str]").

def $DomainError.with :: arrow(adt(strata.types.DomainError, []), [], arrow(array(adt(strata.types.Check, [])), [], adt(strata.types.DomainError, []))).
$DomainError.with(Self, Evidence) := hole(adt(strata.types.DomainError, []), "crates/kernel/src/intent.rs:97").
note $DomainError.with :: doc("rust crates/kernel/src/intent.rs:97-100 intent::DomainError::with [rules: extension-trait-as-functions]").

def $Intent.name :: arrow(adt(strata.types.Intent, []), [], str).
$Intent.name(Self) := hole(str, "crates/kernel/src/intent.rs:17").
note $Intent.name :: doc("rust crates/kernel/src/intent.rs:17-47 intent::Intent::name [rules: extension-trait-as-functions]").

