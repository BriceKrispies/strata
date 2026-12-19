module strata.substrate.plain.

def $coerce :: arrow(adt(strata.types.FieldType, []), [], arrow(adt(strata.types.Json, []), [], arrow(arrow(str, [], option(adt(strata.types.RecordId, []))), [], adt(strata.types.Result, [adt(strata.types.Value, []), str])))).
$coerce(Ty, Json, Resolve) := hole(adt(strata.types.Result, [adt(strata.types.Value, []), str]), "crates/substrate/src/plain.rs:59").
note $coerce :: doc("rust crates/substrate/src/plain.rs:59-94 plain::coerce [rules: fn-trait-as-arrow] -- Turn plain JSON into a value of the given field type. `null` stays `null`. `resolve` maps a symbolic reference such as `@ines` to a record id; pass a resolver that returns `None` where symbolic references are not allowed.").

def $coerce_fields :: arrow(adt(strata.types.ObjectTypeDef, []), [], arrow(map(str, adt(strata.types.Json, [])), [], arrow(arrow(str, [], option(adt(strata.types.RecordId, []))), [], adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), str])))).
$coerce_fields(Object, Fields, Resolve) := hole(adt(strata.types.Result, [map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])), str]), "crates/substrate/src/plain.rs:98").
note $coerce_fields :: doc("rust crates/substrate/src/plain.rs:98-116 plain::coerce_fields [rules: fn-trait-as-arrow, loop-as-recursion] [loops: L104 for carries out: map(adt(strata.types.FieldId, []), adt(strata.types.Value, [])); exits exhausted, ?] -- Turn a plain JSON object into field values for an object type. Unknown fields are an error here, so the caller gets the field name rather than a bare type complaint from the kernel.").

def $days_from_civil :: arrow(i64, [], arrow(i64, [], arrow(i64, [], i64))).
$days_from_civil(Year, Month, Day) := hole(i64, "crates/substrate/src/plain.rs:10").
note $days_from_civil :: doc("rust crates/substrate/src/plain.rs:10-17 plain::days_from_civil -- Days since the Unix epoch of a proleptic Gregorian date.").

def $parse_time :: arrow(str, [], adt(strata.types.Result, [i64, str])).
$parse_time(Text) := hole(adt(strata.types.Result, [i64, str]), "crates/substrate/src/plain.rs:20").
note $parse_time :: doc("rust crates/substrate/src/plain.rs:20-53 plain::parse_time -- Parse `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS]Z` (UTC) into milliseconds since the epoch.").

def $to_plain :: arrow(adt(strata.types.Value, []), [], adt(strata.types.Json, [])).
$to_plain(Null()) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:121 Null").
$to_plain(Bool(Value2)) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:122 Bool").
$to_plain(Int(Value2)) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:123 Int").
$to_plain(Str(Value2)) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:124 Str").
$to_plain(Time(Value2)) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:125 Time").
$to_plain(Ref(Value2)) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:126 Ref").
$to_plain(List(Value2)) := hole(adt(strata.types.Json, []), "crates/substrate/src/plain.rs:127 List").
note $to_plain :: doc("rust crates/substrate/src/plain.rs:119-129 plain::to_plain -- Turn a value into plain JSON. Timestamps become milliseconds, references become ids.").

