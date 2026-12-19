module strata.storage_api.conformance.read_differential.

def $first_difference :: arrow(str, [], arrow(str, [], option(str))).
$first_difference(Want, Got) := hole(option(str), "crates/storage-api/src/conformance/read_differential.rs:115").
note $first_difference :: doc("rust crates/storage-api/src/conformance/read_differential.rs:115-129 conformance::read_differential::first_difference [rules: loop-as-recursion] [loops: L117 for carries scenario: str; exits exhausted, return] -- The first line on which `got` differs from the kernel's `want`, with its scenario.").

def $kind :: arrow(adt(strata.storage_api.ExecuteError, []), [], adt(strata.types.ErrorKind, [])).
$kind(Domain(F1)) := hole(adt(strata.types.ErrorKind, []), "crates/storage-api/src/conformance/read_differential.rs:56 Domain").
$kind(Store(F1)) := hole(adt(strata.types.ErrorKind, []), "crates/storage-api/src/conformance/read_differential.rs:57 Store").
note $kind :: doc("rust crates/storage-api/src/conformance/read_differential.rs:54-59 conformance::read_differential::kind").

def $page_names :: arrow(unit, [], array(tuple(str, adt(strata.types.Value, [])))).
$page_names(Unit) := hole(array(tuple(str, adt(strata.types.Value, []))), "crates/storage-api/src/conformance/read_differential.rs:210").
note $page_names :: doc("rust crates/storage-api/src/conformance/read_differential.rs:210-215 conformance::read_differential::page_names -- The names of [`index_pages_follow_the_need`]: four words, and keys of 230, 239, 240 and 241 bytes (`{\"Str\":\"k…\"}` is ten bytes more than the name), as scenario tokens and values.").

def $random :: arrow(int, [], str).
$random(Cases) := hole(str, "crates/storage-api/src/conformance/read_differential.rs:395").
note $random :: doc("rust crates/storage-api/src/conformance/read_differential.rs:395-400 conformance::read_differential::random [rules: usize-as-int] -- `cases` random sequences of the Lean differential's generator, with its reads and fills, and the query drops and definitions only the stores run (`lean_diff::generate_store_reads`), as one scenario file.").

