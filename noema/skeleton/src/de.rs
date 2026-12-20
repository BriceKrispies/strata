//! serde JSON decoding, written whole (rule `deserialize-as-generated`, WG-7251).
//!
//! For every type whose Rust declaration derives `Deserialize`, this writes `<json module>.de.<rest>`:
//! `serde_json::from_value::<T>(v)` as a function from the specification's `Json` to
//! `Result(T, str)`, the error as serde_json's `Display` text. A type parameter's decoder is an
//! argument, as the encoder's is.
//!
//! The derived visitors are followed as serde 1 and serde_json 1.0.154 run them, read from their
//! sources and checked against them (`noema/core/check_de.py`):
//!
//! - A named struct reads an object or an array. From an object, the present keys are visited in
//!   order (`serde_json::Map` is sorted): the first key whose value fails, or that is unknown under
//!   `deny_unknown_fields`, is the error. Then the fields are checked in declaration order: a missing
//!   `Option` field is `None`, a missing `#[serde(default)]` field its type's default, any other
//!   missing field `missing field `name``. From an array, field `i` is element `i`; a missing element
//!   is the field's default, or `invalid length i, expected struct S with n elements`; extra elements
//!   are `invalid length len, expected fewer elements in array`.
//! - A tuple struct reads an array the same way; a newtype struct and a `transparent` type read as
//!   their field; a unit struct reads `null`.
//! - An externally tagged enum reads a string (a unit variant) or a one-key object (any variant).
//! - `try_from = "String"` reads a string and calls the model constructor, its error the violation's
//!   `Display`.
//! - A map with integer keys parses each key as serde_json's `MapKeyDeserializer` does: serde_json's
//!   number parser on the key's text (`std.json.integer`), its errors with their positions, the
//!   visitor's errors at the column after the number, and `expected key to be a number in quotes` for
//!   a key that does not start a number or has bytes after it. A 128-bit key reads digits only
//!   (`do_deserialize_i128`).
//! - A JSON number that is not an integer, read into an integer, is `invalid type: floating point
//!   `X``, `X` the f64 as serde_json writes it (its `JsonUnexpected` uses zmij's text, not serde's
//!   `WithDecimalPoint`): `std.f64.to_text`, ryu's digits ported to Noema's standard library (D2).
//! - `uuid::Uuid` reads `Uuid::parse_str`'s forms, its error `InvalidUuid::into_err`'s text.
//!
//! An internally tagged enum reads an object (the tag names the variant, the rest is its content) or an
//! array (the first element names it); an untagged one tries each variant in turn.
//! Refused when written: an internally tagged tuple variant, `default = path`, `deserialize_with`, floats, and a type whose field has no decoder.
//!
//! `usize` is Noema's `int` (rule usize-as-int); its decoder's expected text is `usize`. The
//! workspace has no `isize` field that is decoded.

use crate::debug::{split_top, NlType};
use crate::json::{fn_id, is_own, own_module, SFields, SerdeShape, EXTERNAL};
use std::collections::BTreeMap;

const J: &str = "strata.kernel.json";
const JT: &str = "adt(strata.types.Json, [])";
const JSON: &str = "strata.types.Json";
const DEBUG_STR: &str = "strata.kernel.debug.str";

fn r(t: &str) -> String {
    format!("adt(strata.types.Result, [{t}, str])")
}
fn ok(t: &str, x: &str) -> String {
    format!("con(strata.types.Result, [{t}, str], 'Ok', [{x}])")
}
fn err(t: &str, m: &str) -> String {
    format!("con(strata.types.Result, [{t}, str], 'Err', [{m}])")
}
fn s(text: &str) -> String {
    format!("lit(str(\"{}\"))", text.replace('\\', "\\\\").replace('"', "\\\""))
}
fn int(n: &str) -> String {
    format!("lit(int({n}))")
}
/// `a ++ b ++ ..`.
fn cat(parts: &[String]) -> String {
    let mut it = parts.iter();
    let first = it.next().cloned().unwrap_or_else(|| s(""));
    it.fold(first, |acc, p| format!("prim(strAppend, [{acc}, {p}])"))
}
fn some(t: &str, x: &str) -> String {
    format!("con(std.Option, [{t}], 'Some', [{x}])")
}
fn none(t: &str) -> String {
    format!("con(std.Option, [{t}], 'None', [])")
}
fn app(f: &str, args: &[String]) -> String {
    args.iter().fold(f.to_string(), |acc, a| format!("app({acc}, {a})"))
}
/// A case over a `Json` value: null, bool `B`, number `N`, string `S`, list `L`, object `M`.
fn jcase(j: &str, arms: [String; 6], v: &str) -> String {
    format!(
        "case({j}, [[] => {}, [B{v}] => {}, [N{v}] => {}, [S{v}] => {}, [L{v}] => {}, [M{v}] => {}])",
        arms[0], arms[1], arms[2], arms[3], arms[4], arms[5]
    )
}
/// `invalid type: <unexpected>, expected <what>` as a `Result(t, str)`.
fn invalid(t: &str, j: &str, what: &str) -> String {
    app(&format!("ref({J}.de.invalid, [{t}])"), &[j.to_string(), s(what)])
}
/// serde's list of names in `unknown field` and `unknown variant`.
fn one_of(names: &[String]) -> String {
    let q: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
    match q.len() {
        0 => "there are no fields".into(),
        1 => format!("expected {}", q[0]),
        2 => format!("expected {} or {}", q[0], q[1]),
        _ => format!("expected one of {}", q.join(", ")),
    }
}

const WIDTHS: [(&str, &str, &str); 10] = [
    ("u8", "0", "255"),
    ("u16", "0", "65535"),
    ("u32", "0", "4294967295"),
    ("u64", "0", "18446744073709551615"),
    ("u128", "0", "340282366920938463463374607431768211455"),
    ("i8", "-128", "127"),
    ("i16", "-32768", "32767"),
    ("i32", "-2147483648", "2147483647"),
    ("i64", "-9223372036854775808", "9223372036854775807"),
    ("i128", "-170141183460469231731687303715884105728", "170141183460469231731687303715884105727"),
];

/// The helpers every decoder uses, written once, in the kernel's json module.
pub fn helpers() -> String {
    let mut o = String::new();
    let all = |x: &str| -> [String; 6] { std::array::from_fn(|_| x.to_string()) };
    // serde's `Unexpected` text for a serde_json value.
    o += &format!("def $de.unexpected :: arrow({JT}, [], str).\n");
    o += &format!(
        "$de.unexpected(J) := {}.\n",
        jcase(
            "J",
            [
                s("null"),
                format!("( B1 -> {} ; {} )", s("boolean `true`"), s("boolean `false`")),
                cat(&[s("integer `"), "N1".into(), s("`")]),
                cat(&[s("string "), format!("app(ref({DEBUG_STR}), S1)")]),
                s("sequence"),
                s("map"),
            ],
            "1"
        )
    );
    o += &format!("def $de.invalid(T) :: arrow({JT}, [], arrow(str, [], {})).\n", r("T"));
    o += &format!(
        "$de.invalid(J, X) := {}.\n",
        err("T", &cat(&[s("invalid type: "), format!("app(ref({J}.de.unexpected), J)"), s(", expected "), "X".into()]))
    );
    // The integer a decimal text names: `-?[0-9]+`.
    let digit = format!(
        "fn(D1, Acc, option(int), [], arrow(char, [], option(int)), fn(D2, C, char, [], option(int), (K is app(ref(std.char.code), C), case(Acc, [[] => {n}, [X] => ( prim(intLt, [K, {z}]) -> {n} ; ( prim(intLt, [{nine}, K]) -> {n} ; {sm} ) )]))))",
        n = none("int"),
        z = int("48"),
        nine = int("57"),
        sm = some("int", &format!("prim(intAdd, [prim(intMul, [X, {}]), prim(intSub, [K, {}])])", int("10"), int("48")))
    );
    o += "def $de.digits :: arrow(str, [], option(int)).\n";
    o += &format!(
        "$de.digits(S) := (Neg is app(app(ref(std.str.starts_with), S), {dash}), B is ( Neg -> prim(strSlice, [S, {one}, prim(intSub, [prim(strByteLen, [S]), {one}])]) ; S ), V is prim(arrFold(char, option(int)), [app(ref(std.str.chars), B), {zero}, {digit}]), ( prim(intEq, [prim(strByteLen, [B]), {z}]) -> {n} ; case(V, [[] => {n}, [X] => {sx}]) )).\n",
        dash = s("-"),
        one = int("1"),
        zero = some("int", &int("0")),
        z = int("0"),
        n = none("int"),
        sx = some("int", "( Neg -> prim(intNeg, [X]) ; X )")
    );
    // A float in an error: serde_json's `de::Error::invalid_type` prints `Unexpected::Float` through
    // its own `JsonUnexpected` (serde_json 1.0.154 `error.rs`), as `zmij::Buffer::format` writes the
    // f64, not through serde's `WithDecimalPoint`: `1e+21`, `1e-7`, `0.00001`, `-0.0`. That is
    // `std.f64.to_text` (ryu's shortest digits in zmij's layout, owner decision D2).
    o += "def $de.float :: arrow(f64, [], str).\n$de.float(F) := app(ref(std.f64.to_text), F).\n";
    // serde_json's number parser at the start of a text (`Deserializer::parse_integer`, after the
    // sign): `std.json.integer`, which keeps serde_json's classification and error positions.
    let nres = "adt(std.Result, [tuple(adt(std.json.Number, []), int), tuple(adt(std.json.ErrorCode, []), int)])";
    o += &format!("def $de.number_of :: arrow(str, [], {nres}).\n");
    o += &format!(
        "$de.number_of(S) := ( app(app(ref(std.str.starts_with), S), {dash}) -> app(app(app(app(ref(std.json.integer), S), {z}), lit(bool(false))), {one}) ; app(app(app(app(ref(std.json.integer), S), {z}), lit(bool(true))), {z}) ).\n",
        dash = s("-"),
        z = int("0"),
        one = int("1")
    );
    // A number visited as an integer of a range, `X` its Rust type (serde's primitive visitors):
    // `visit_u64`/`visit_i64` check the range, `visit_f64` refuses a float.
    let range = err("int", &cat(&[s("invalid value: integer `"), "prim(strOfInt, [V])".into(), s("`, expected "), "X".into()]));
    let in_range = format!("( prim(intLt, [V, Lo]) -> {range} ; ( prim(intLt, [Hi, V]) -> {range} ; {} ) )", ok("int", "V"));
    o += &format!(
        "def $de.visit_int :: arrow(adt(std.json.Number, []), [], arrow(str, [], arrow(int, [], arrow(int, [], {})))).\n",
        r("int")
    );
    o += &format!(
        "$de.visit_int(N, X, Lo, Hi) := case(N, [[U, T1] => (V is prim(iToInt(u64), [U]), {in_range}), [I, T2] => (V is prim(iToInt(i64), [I]), {in_range}), [F, T3] => {}]).\n",
        err("int", &cat(&[s("invalid type: floating point `"), format!("app(ref({J}.de.float), F)"), s("`, expected "), "X".into()]))
    );
    // An integer of a range from a JSON number (`serde_json::Value` read by a primitive visitor). The
    // number's text is serde_json's (`Number`'s Display): an integer is read directly; anything else
    // is a float's text, written by zmij exactly as `JsonUnexpected` writes it in the error, so the
    // text is the error's float as it stands. It is never parsed back: serde_json's parser (without
    // `float_roundtrip`) is not the inverse of the shortest printing, so `-7.123135103657027e+267`
    // reads back one unit in the last place away (check_de found it with random bit patterns).
    let inv = invalid("int", "J", "X").replace("lit(str(\"X\"))", "X");
    let bad = err("int", &cat(&[s("invalid value: integer `"), "N1".into(), s("`, expected "), "X".into()]));
    let num = format!(
        "case(app(ref({J}.de.digits), N1), [[] => {float}, [V] => ( prim(intLt, [V, Lo]) -> {bad} ; ( prim(intLt, [Hi, V]) -> {bad} ; {} ) )])",
        ok("int", "V"),
        float = err("int", &cat(&[s("invalid type: floating point `"), "N1".into(), s("`, expected "), "X".into()])),
    );
    o += &format!("def $de.int_in :: arrow({JT}, [], arrow(str, [], arrow(int, [], arrow(int, [], {})))).\n", r("int"));
    let mut arms = all(&inv);
    arms[2] = num;
    o += &format!("$de.int_in(J, X, Lo, Hi) := {}.\n", jcase("J", arms, "1"));
    o += &format!("def $de.int :: arrow({JT}, [], {}).\n", r("int"));
    o += &format!("$de.int(J) := {}.\n", app(&format!("ref({J}.de.int_in)"), &["J".into(), s("usize"), int("0"), int("18446744073709551615")]));
    for (w, lo, hi) in WIDTHS {
        o += &format!("def $de.{w} :: arrow({JT}, [], {}).\n", r(w));
        o += &format!(
            "$de.{w}(J) := case({}, [[V] => {}, [E] => {}]).\n",
            app(&format!("ref({J}.de.int_in)"), &["J".into(), s(w), int(lo), int(hi)]),
            ok(w, &format!("prim(iOfInt({w}), [V])")),
            err(w, "E")
        );
    }
    // A map key read as an integer (serde_json 1.0.154 `value/de.rs`, `MapKeyDeserializer`'s
    // `deserialize_numeric_key!`): the key must start with a digit or `-`, else `expected key to be a
    // number in quotes` (no position). The key's text is then read by serde_json's number parser
    // (`deserialize_number`), whose own errors carry their position; the number is visited (an
    // integer out of range, or a float, is the visitor's error, at the column after the number); and
    // a byte left after the number is again `expected key to be a number in quotes`.
    let quotes = |t: &str| err(t, &s("invalid value: expected key to be a number in quotes"));
    let first_ok = |rest: &str, t: &str| {
        format!(
            "( prim(intEq, [prim(strByteLen, [S]), {z}]) -> {q} ; (F is prim(iToInt(u8), [prim(strByteAt, [S, {z}])]), ( prim(intEq, [F, {minus}]) -> {rest} ; ( prim(intLt, [F, {d0}]) -> {q} ; ( prim(intLt, [{d9}, F]) -> {q} ; {rest} ) ) )) )",
            z = int("0"),
            q = quotes(t),
            minus = int("45"),
            d0 = int("48"),
            d9 = int("57"),
        )
    };
    let at_col = |m: &str| cat(&[m.to_string(), s(" at line 1 column "), "prim(strOfInt, [Kn])".into()]);
    let perr = |t: &str| err(t, "app(ref(std.json.error_text), app(app(app(ref(std.json.error_at), S), C), Kc))");
    o += &format!("def $de.key_number :: arrow(str, [], arrow(str, [], arrow(int, [], arrow(int, [], {})))).\n", r("int"));
    o += &format!(
        "$de.key_number(S, X, Lo, Hi) := {}.\n",
        first_ok(
            &format!(
                "case(app(ref({J}.de.number_of), S), [[P] => case(P, [[Nm, Kn] => case(app(app(app(app(ref({J}.de.visit_int), Nm), X), Lo), Hi), [[V] => ( prim(intLt, [Kn, prim(strByteLen, [S])]) -> {q} ; {okv} ), [Ve] => {verr}])]), [E] => case(E, [[C, Kc] => {perr}])])",
                q = quotes("int"),
                okv = ok("int", "V"),
                verr = err("int", &at_col("Ve")),
                perr = perr("int"),
            ),
            "int"
        )
    );
    // A 128-bit integer key is read by `do_deserialize_i128`/`do_deserialize_u128` instead: an
    // optional `-` (for `u128`, `number out of range` at the `-`), then only digits (one leading `0`
    // at most: `scan_integer128`), parsed by Rust's `str::parse`, whose failure is `number out of
    // range` after the digits. No fraction or exponent is read: `1.5` stops at the point.
    let code = |c: &str| format!("con(std.json.ErrorCode, [], '{c}', [])");
    let fail_at = |c: &str, k: &str| err("int", &format!("app(ref(std.json.error_text), app(app(app(ref(std.json.error_at), S), {}), {k}))", code(c)));
    o += &format!("def $de.key_number128 :: arrow(str, [], arrow(bool, [], arrow(int, [], arrow(int, [], {})))).\n", r("int"));
    let digits_at = |i: &str| {
        format!(
            "( prim(intLe, [prim(strByteLen, [S]), {i}]) -> {eof} ; (C0 is prim(iToInt(u8), [prim(strByteAt, [S, {i}])]), ( prim(intEq, [C0, {d0}]) -> ( prim(intLt, [prim(intAdd, [{i}, {one}]), prim(strByteLen, [S])]) -> ( {dig1} -> {lead} ; End ) ; End ) ; ( prim(intLt, [C0, {d0}]) -> {inv} ; ( prim(intLt, [{d9}, C0]) -> {inv} ; End ) ) )) )",
            eof = fail_at("InvalidNumber", i),
            d0 = int("48"),
            d9 = int("57"),
            one = int("1"),
            dig1 = format!("(C1 is prim(iToInt(u8), [prim(strByteAt, [S, prim(intAdd, [{i}, {one}])])]), ( prim(intLt, [C1, {d0}]) -> lit(bool(false)) ; prim(intLe, [C1, {d9}]) ))", one = int("1"), d0 = int("48"), d9 = int("57")),
            lead = fail_at("InvalidNumber", &format!("prim(intAdd, [{i}, {}])", int("2"))),
            inv = fail_at("InvalidNumber", &format!("prim(intAdd, [{i}, {}])", int("1"))),
        )
        .replace(
            "End",
            &format!(
                "(Kn is ( prim(intEq, [C0, {d0}]) -> prim(intAdd, [{i}, {one}]) ; app(app(ref(std.json.skip_digits), S), prim(intAdd, [{i}, {one}])) ), Mag is case(app(ref({J}.de.digits), prim(strSlice, [S, {i}, prim(intSub, [Kn, {i}])])), [[] => {z}, [M] => M]), V is ( prim(intEq, [{i}, {z}]) -> Mag ; prim(intNeg, [Mag]) ), ( prim(intLt, [V, Lo]) -> {oor} ; ( prim(intLt, [Hi, V]) -> {oor} ; ( prim(intLt, [Kn, prim(strByteLen, [S])]) -> {q} ; {okv} ) ) ))",
                d0 = int("48"),
                one = int("1"),
                z = int("0"),
                oor = fail_at("NumberOutOfRange", "Kn"),
                q = quotes("int"),
                okv = ok("int", "V"),
            ),
        )
    };
    o += &format!(
        "$de.key_number128(S, Signed, Lo, Hi) := {}.\n",
        first_ok(
            &format!(
                "( prim(intEq, [prim(iToInt(u8), [prim(strByteAt, [S, {z}])]), {minus}]) -> ( Signed -> {neg} ; {oor1} ) ; {pos} )",
                z = int("0"),
                minus = int("45"),
                neg = digits_at(&int("1")),
                oor1 = fail_at("NumberOutOfRange", &int("1")),
                pos = digits_at(&int("0")),
            ),
            "int"
        )
    );
    o += &format!("def $de.key_str :: arrow(str, [], {}).\n$de.key_str(S) := {}.\n", r("str"), ok("str", "S"));
    for (w, lo, hi) in WIDTHS.iter().copied().chain([("int", "0", "18446744073709551615")]) {
        let name = if w == "int" { "usize" } else { w };
        let conv = if w == "int" { "V".to_string() } else { format!("prim(iOfInt({w}), [V])") };
        o += &format!("def $de.key_{w} :: arrow(str, [], {}).\n", r(w));
        o += &format!(
            "$de.key_{w}(S) := case({}, [[V] => {}, [E] => {}]).\n",
            match w {
                "u128" | "i128" => app(&format!("ref({J}.de.key_number128)"), &["S".into(), format!("lit(bool({}))", w == "i128"), int(lo), int(hi)]),
                _ => app(&format!("ref({J}.de.key_number)"), &["S".into(), s(name), int(lo), int(hi)]),
            },
            ok(w, &conv),
            err(w, "E")
        );
    }
    // A key of a type read from a string: the type's decoder of that string.
    o += &format!(
        "def $de.key(K) :: arrow(arrow({JT}, [], {}), [], arrow(str, [], {})).\n$de.key(D, S) := app(D, con({JSON}, [], 'JStr', [S])).\n",
        r("K"),
        r("K")
    );
    let simple = |name: &str, ty: &str, what: &str, pos: usize, body: &str| -> String {
        let inv = invalid(ty, "J", what);
        let mut arms = all(&inv);
        arms[pos] = body.to_string();
        format!("def $de.{name} :: arrow({JT}, [], {}).\n$de.{name}(J) := {}.\n", r(ty), jcase("J", arms, "1"))
    };
    o += &simple("str", "str", "a string", 3, &ok("str", "S1"));
    o += &simple("bool", "bool", "a boolean", 1, &ok("bool", "B1"));
    o += &simple("unit", "unit", "unit", 0, &ok("unit", "lit(unit)"));
    o += &simple(
        "char",
        "char",
        "a character",
        3,
        &format!(
            "( prim(intEq, [app(ref(std.str.char_len), S1), {}]) -> {} ; {} )",
            int("1"),
            ok("char", &format!("prim(arrGet(char), [app(ref(std.str.chars), S1), {}])", int("0"))),
            err("char", &cat(&[s("invalid value: string "), format!("app(ref({DEBUG_STR}), S1)"), s(", expected a character")]))
        ),
    );
    o += &format!("def $de.identity :: arrow({JT}, [], {}).\n$de.identity(J) := {}.\n", r(JT), ok(JT, "J"));
    // uuid 1.29.3's Deserialize: `Uuid::parse_str` of a string (four forms; the `urn:uuid:` prefix
    // in any case), read as the lowercase hyphenated text; a failure is `UUID parsing failed: ` and
    // the text `InvalidUuid::into_err` gives (uuid's src/error.rs), written out below.
    let byte = |i: &str| format!("prim(iToInt(u8), [prim(strByteAt, [S, {i}])])");
    let hexk = |k: &str| format!("( prim(intLt, [{k}, {a}]) -> lit(bool(false)) ; ( prim(intLe, [{k}, {b}]) -> lit(bool(true)) ; ( prim(intLt, [{k}, {c}]) -> lit(bool(false)) ; ( prim(intLe, [{k}, {d}]) -> lit(bool(true)) ; ( prim(intLt, [{k}, {e}]) -> lit(bool(false)) ; prim(intLe, [{k}, {f}]) ) ) ) ) )",
        a = int("48"), b = int("57"), c = int("65"), d = int("70"), e = int("97"), f = int("102"));
    o += "def $de.hex :: arrow(u8, [], bool).\n";
    o += &format!("$de.hex(B) := (K is prim(iToInt(u8), [B]), {}).\n", hexk("K"));
    o += "def $de.hex_run :: arrow(str, [], arrow(int, [], arrow(int, [], bool))).\n";
    o += &format!(
        "$de.hex_run(S, Lo, Hi) := prim(arrFold(int, bool), [app(app(ref(std.array.range), Lo), Hi), lit(bool(true)), fn(H1, Acc, bool, [], arrow(int, [], bool), fn(H2, I, int, [], bool, ( Acc -> app(ref({J}.de.hex), prim(strByteAt, [S, I])) ; lit(bool(false)) )))]).\n"
    );
    let run = |lo: &str, hi: &str| app(&format!("ref({J}.de.hex_run)"), &["S".into(), int(lo), int(hi)]);
    let dash = |i: &str| format!("prim(intEq, [{}, {}])", byte(&int(i)), int("45"));
    let and = |xs: Vec<String>| xs.into_iter().rev().fold("lit(bool(true))".to_string(), |acc, x| format!("( {x} -> {acc} ; lit(bool(false)) )"));
    // The `urn:uuid:` prefix, ASCII case ignored (S has at least 9 bytes).
    let urn = [117, 114, 110, 58, 117, 117, 105, 100, 58];
    o += "def $de.urn_prefix :: arrow(str, [], bool).\n";
    o += &format!(
        "$de.urn_prefix(S) := {}.\n",
        and(urn
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let b = byte(&int(&i.to_string()));
                format!("prim(intEq, [( prim(intLe, [{}, {b}]) -> ( prim(intLe, [{b}, {}]) -> prim(intAdd, [{b}, {}]) ; {b} ) ; {b} ), {}])", int("65"), int("90"), int("32"), int(&c.to_string()))
            })
            .collect())
    );
    o += "def $de.uuid36 :: arrow(str, [], option(str)).\n";
    o += &format!(
        "$de.uuid36(S) := ( {} -> {} ; {} ).\n",
        and(vec![
            format!("prim(intEq, [prim(strByteLen, [S]), {}])", int("36")),
            dash("8"), dash("13"), dash("18"), dash("23"),
            run("0", "8"), run("9", "13"), run("14", "18"), run("19", "23"), run("24", "36"),
        ]),
        some("str", "app(ref(std.str.lower_ascii), S)"),
        none("str")
    );
    let sl = |off: &str, len: &str| format!("prim(strSlice, [S, {}, {}])", int(off), int(len));
    let braces = and(vec![
        format!("prim(intEq, [{}, {}])", byte(&int("0")), int("123")),
        format!("prim(intEq, [{}, {}])", byte(&int("37")), int("125")),
    ]);
    // `try_parse`'s shapes: the text to parse as hyphenated (or simple), and the format requested.
    o += "def $de.uuid_shape :: arrow(str, [], tuple(str, int)).\n";
    let mk = |x: &str, r: &str| format!("con(std.Tuple2, [str, int], 'Mk', [{x}, {}])", int(r));
    o += &format!(
        "$de.uuid_shape(S) := (L is prim(strByteLen, [S]), ( prim(intEq, [L, {n36}]) -> {h} ; ( prim(intEq, [L, {n38}]) -> ( {braces} -> {mid} ; {any} ) ; ( prim(intEq, [L, {n45}]) -> ( app(ref({J}.de.urn_prefix), S) -> {rest} ; {any} ) ; {any} ) ) )).\n",
        n36 = int("36"), n38 = int("38"), n45 = int("45"),
        h = mk("S", "2"),
        mid = mk(&sl("1", "36"), "2"),
        rest = mk(&sl("9", "36"), "2"),
        any = mk("S", "0"),
    );
    o += "def $de.uuid_text :: arrow(str, [], option(str)).\n";
    o += &format!(
        "$de.uuid_text(S) := ( prim(intEq, [prim(strByteLen, [S]), {n32}]) -> ( {r32} -> (T is {joined}, app(ref({J}.de.uuid36), T)) ; {none} ) ; case(app(ref({J}.de.uuid_shape), S), [[X, R] => ( prim(intEq, [R, {two}]) -> app(ref({J}.de.uuid36), X) ; {none} )]) ).\n",
        n32 = int("32"),
        two = int("2"),
        r32 = run("0", "32"),
        joined = cat(&[sl("0", "8"), s("-"), sl("8", "4"), s("-"), sl("12", "4"), s("-"), sl("16", "4"), s("-"), sl("20", "12")]),
        none = none("str")
    );
    // `InvalidUuid::into_err(bytes, requested)`; requested 0 any, 1 braced, 2 hyphenated, 3 urn.
    let st = "tuple(int, int, array(int), option(str), int)";
    let mk5 = |f: &str, h: &str, g: &str, e: &str, i: &str| format!("con(std.Tuple5, [int, int, array(int), option(str), int], 'Mk', [{f}, {h}, {g}, {e}, {i}])");
    let lenmsg = cat(&[s("invalid length: found "), "prim(strOfInt, [N])".into()]);
    let blen = format!("( prim(intLt, [K, {}]) -> {} ; ( prim(intLt, [K, {}]) -> {} ; ( prim(intLt, [K, {}]) -> {} ; {} ) ) )", int("128"), int("1"), int("2048"), int("2"), int("65536"), int("3"), int("4"));
    let charmsg = cat(&[s("invalid character: found `"), format!("app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K]))"), s("` at "), "prim(strOfInt, [prim(intAdd, [Ix, Start])])".into()]);
    let step = format!(
        "fn(U1, Acc, {st}, [], arrow(char, [], {st}), fn(U2, C, char, [], {st}, case(Acc, [[Fm, Hc, Gb, Er, Ix] => case(Er, [[] => (K is app(ref(std.char.code), C), Nx is prim(intAdd, [Ix, {blen}]), ( {hx} -> {keep} ; ( prim(intEq, [K, {d}]) -> {hy} ; {bad} ) )), [_] => Acc])])))",
        hx = hexk("K"),
        d = int("45"),
        keep = mk5("Fm", "Hc", "Gb", &none("str"), "Nx"),
        hy = mk5(&format!("( prim(intEq, [Fm, {}]) -> {} ; Fm )", int("0"), int("2")), &format!("prim(intAdd, [Hc, {}])", int("1")), &format!("( prim(intLt, [Hc, {}]) -> prim(arrPush(int), [Gb, Ix]) ; Gb )", int("4")), &none("str"), "Nx"),
        bad = mk5("Fm", "Hc", "Gb", &some("str", &charmsg), "Nx"),
    );
    let g = |i: usize| format!("prim(arrGet(int), [Gb, {}])", int(&i.to_string()));
    let glen = |i: usize, e: &str, l: String| cat(&[s(&format!("invalid group length in group {i}: expected {e}, found ")), format!("prim(strOfInt, [{l}])")]);
    let groups = format!(
        "( prim(intEq, [{g0}, {e8}]) -> ( prim(intEq, [{g1}, {e13}]) -> ( prim(intEq, [{g2}, {e18}]) -> ( prim(intEq, [{g3}, {e23}]) -> {last} ; {l3} ) ; {l2} ) ; {l1} ) ; {l0} )",
        g0 = g(0), g1 = g(1), g2 = g(2), g3 = g(3),
        e8 = int("8"), e13 = int("13"), e18 = int("18"), e23 = int("23"),
        l0 = glen(0, "8", g(0)),
        l1 = glen(1, "4", format!("prim(intSub, [{}, {}])", g(1), int("9"))),
        l2 = glen(2, "4", format!("prim(intSub, [{}, {}])", g(2), int("14"))),
        l3 = glen(3, "4", format!("prim(intSub, [{}, {}])", g(3), int("19"))),
        last = glen(4, "12", format!("prim(intSub, [prim(intSub, [Stop, Start]), {}])", int("24"))),
    );
    let fin = format!(
        "( prim(intEq, [Fm, {z}]) -> {lenmsg} ; ( prim(intEq, [Hc, {four}]) -> {groups} ; {cnt} ) )",
        z = int("0"),
        four = int("4"),
        cnt = cat(&[s("invalid group count: expected 5, found "), format!("prim(strOfInt, [prim(intAdd, [Hc, {}])])", int("1"))]),
    );
    o += "def $de.uuid_err :: arrow(str, [], arrow(int, [], str)).\n";
    o += &format!(
        "$de.uuid_err(S, Req) := (N is prim(strByteLen, [S]), ( prim(intEq, [N, {z}]) -> {lenmsg} ; ( prim(intLt, [{n45}, N]) -> {lenmsg} ; (Br is ( prim(intEq, [Req, {z}]) -> ( prim(intLe, [{two}, N]) -> ( prim(intEq, [{b0}, {lb}]) -> prim(intEq, [{bl}, {rb}]) ; lit(bool(false)) ) ; lit(bool(false)) ) ; lit(bool(false)) ), Ur is ( Br -> lit(bool(false)) ; ( prim(intEq, [Req, {z}]) -> ( prim(intLe, [{nine}, N]) -> app(ref({J}.de.urn_prefix), S) ; lit(bool(false)) ) ; lit(bool(false)) ) ), Start is ( Br -> {one} ; ( Ur -> {nine} ; {z} ) ), Stop is ( Br -> prim(intSub, [N, {one}]) ; N ), F0 is ( Br -> {one} ; ( Ur -> {three} ; Req ) ), T is prim(strSlice, [S, Start, prim(intSub, [Stop, Start])]), St is prim(arrFold(char, {st}), [app(ref(std.str.chars), T), {init}, {step}]), case(St, [[Fm, Hc, Gb, Er, _] => case(Er, [[] => {fin}, [M] => M])])) ) )).\n",
        z = int("0"), one = int("1"), two = int("2"), three = int("3"), nine = int("9"), n45 = int("45"),
        b0 = byte(&int("0")),
        bl = byte(&format!("prim(intSub, [N, {}])", int("1"))),
        lb = int("123"), rb = int("125"),
        init = mk5("F0", &int("0"), "prim(arrEmpty(int), [])", &none("str"), &int("0")),
    );
    let ut = "adt(strata.types.Uuid, [])";
    let mut arms = all(&invalid(ut, "J", "a formatted UUID string"));
    arms[3] = format!(
        "case(app(ref({J}.de.uuid_text), S1), [[] => {}, [U] => {}])",
        err(ut, &cat(&[s("UUID parsing failed: "), format!("case(app(ref({J}.de.uuid_shape), S1), [[X, R] => (S is X, ( prim(intEq, [prim(strByteLen, [S1]), {}]) -> app(app(ref({J}.de.uuid_err), S1), {}) ; app(app(ref({J}.de.uuid_err), X), R) ))])", int("32"), int("0"))])),
        ok(ut, "con(strata.types.Uuid, [], 'Uuid', [U])")
    );
    o += &format!("def $de.types.Uuid :: arrow({JT}, [], {}).\n$de.types.Uuid(J) := {}.\n", r(ut), jcase("J", arms, "1"));

    // Option: null is None; anything else is the inner type's.
    let somearm = format!("case(app(D, J), [[V] => {}, [E] => {}])", ok("option(A)", &some("A", "V")), err("option(A)", "E"));
    let mut arms = all(&somearm);
    arms[0] = ok("option(A)", &none("A"));
    o += &format!("def $de.option(A) :: arrow(arrow({JT}, [], {}), [], arrow({JT}, [], {})).\n", r("A"), r("option(A)"));
    o += &format!("$de.option(D, J) := {}.\n", jcase("J", arms, "1"));
    // Vec: each element in order; the first failure is the error.
    let ra = r("array(A)");
    let fold = format!(
        "prim(arrFold({JT}, {ra}), [L1, {}, fn(A1, Acc, {ra}, [], arrow({JT}, [], {ra}), fn(A2, X, {JT}, [], {ra}, case(Acc, [[Xs] => case(app(D, X), [[V] => {}, [E] => {}]), [E] => {}])))])",
        ok("array(A)", "prim(arrEmpty(A), [])"),
        ok("array(A)", "prim(arrPush(A), [Xs, V])"),
        err("array(A)", "E"),
        err("array(A)", "E")
    );
    let mut arms = all(&invalid("array(A)", "J", "a sequence"));
    arms[4] = fold;
    o += &format!("def $de.array(A) :: arrow(arrow({JT}, [], {}), [], arrow({JT}, [], {ra})).\n", r("A"));
    o += &format!("$de.array(D, J) := {}.\n", jcase("J", arms, "1"));
    let cmp = |a: &str| format!("arrow({a}, [], arrow({a}, [], ordering))");
    // `DistinctSet` (the specification's `decode_set_*`): an array whose items are all distinct.
    o += &format!("def $de.distinct_set(A) :: arrow({}, [], arrow(arrow({JT}, [], {}), [], arrow({JT}, [], {}))).\n", cmp("A"), r("A"), r("set(A)"));
    {
        let rs = r("set(A)");
        let mut arms = all(&invalid("set(A)", "J", "an array of distinct items"));
        arms[4] = format!(
            "prim(arrFold({JT}, {rs}), [L1, {}, fn(Ds1, Acc, {rs}, [], arrow({JT}, [], {rs}), fn(Ds2, X, {JT}, [], {rs}, case(Acc, [[S] => case(app(D, X), [[V] => ( app(app(app(ref(std.set.has, [A]), C), S), V) -> {} ; {} ), [E] => {}]), [_] => Acc])))])",
            ok("set(A)", "ref(std.set.empty, [A])"),
            err("set(A)", &cat(&[s("item "), "prim(strOfInt, [app(ref(std.set.size, [A]), S)])".into(), s(" of a set repeats an earlier item")])),
            ok("set(A)", "app(app(app(ref(std.set.insert, [A]), C), S), V)"),
            err("set(A)", "E")
        );
        o += &format!("$de.distinct_set(C, D, J) := {}.\n", jcase("J", arms, "1"));
    }
    o += &format!("def $de.set(A) :: arrow({}, [], arrow(arrow({JT}, [], {}), [], arrow({JT}, [], {}))).\n", cmp("A"), r("A"), r("set(A)"));
    o += &format!(
        "$de.set(C, D, J) := case(app(app(ref({J}.de.array, [A]), D), J), [[Xs] => {}, [E] => {}]).\n",
        ok("set(A)", "app(app(ref(std.set.of_array, [A]), C), Xs)"),
        err("set(A)", "E")
    );
    // Map: each entry in key order, the key before the value.
    let rm = r("map(K, V)");
    let fold = format!(
        "prim(arrFold(tuple(str, {JT}), {rm}), [app(ref(std.map.entries, [str, {JT}]), M1), {}, fn(A1, Acc, {rm}, [], arrow(tuple(str, {JT}), [], {rm}), fn(A2, P, tuple(str, {JT}), [], {rm}, case(Acc, [[Mm] => case(P, [[Q, W] => case(app(DK, Q), [[Kv] => case(app(DV, W), [[Vv] => {}, [E] => {}]), [E] => {}])]), [E] => {}])))])",
        ok("map(K, V)", "ref(std.map.empty, [K, V])"),
        ok("map(K, V)", "app(app(app(app(ref(std.map.insert, [K, V]), C), Mm), Kv), Vv)"),
        err("map(K, V)", "E"),
        err("map(K, V)", "E"),
        err("map(K, V)", "E")
    );
    let mut arms = all(&invalid("map(K, V)", "J", "a map"));
    arms[5] = fold;
    o += &format!(
        "def $de.map(K, V) :: arrow({}, [], arrow(arrow(str, [], {}), [], arrow(arrow({JT}, [], {}), [], arrow({JT}, [], {rm})))).\n",
        cmp("K"),
        r("K"),
        r("V")
    );
    o += &format!("$de.map(C, DK, DV, J) := {}.\n", jcase("J", arms, "1"));
    // Tuples: an array of exactly n elements.
    for n in 2..=5usize {
        let ts: Vec<String> = (1..=n).map(|i| format!("T{i}")).collect();
        let tt = format!("tuple({})", ts.join(", "));
        let mut ty = format!("arrow({JT}, [], {})", r(&tt));
        for t in ts.iter().rev() {
            ty = format!("arrow(arrow({JT}, [], {}), [], {ty})", r(t));
        }
        let fields: Vec<Field> = ts.iter().enumerate().map(|(i, t)| Field { dec: format!("G{}", i + 1), ty: t.clone(), default: None, json: String::new(), option: false }).collect();
        let build = ok(&tt, &format!("con(std.Tuple{n}, [{}], 'Mk', [{}])", ts.join(", "), (1..=n).map(|i| format!("V{i}")).collect::<Vec<_>>().join(", ")));
        let seq = seq_form("L1", &tt, &fields, &format!("a tuple of size {n}"), &build);
        let mut arms = all(&invalid(&tt, "J", &format!("a tuple of size {n}")));
        arms[4] = seq;
        o += &format!("def $de.tuple{n}({}) :: {ty}.\n", ts.join(", "));
        o += &format!("$de.tuple{n}({}, J) := {}.\n", (1..=n).map(|i| format!("G{i}")).collect::<Vec<_>>().join(", "), jcase("J", arms, "1"));
    }
    o
}

/// A field to decode: its decoder term, Noema type, default (if `#[serde(default)]`), JSON name and
/// whether it is an `Option` (missing is `None`).
struct Field {
    dec: String,
    ty: String,
    default: Option<String>,
    json: String,
    option: bool,
}

/// The fields from the array `l`, then `build` (which names them `V1`, `V2`, ..).
fn seq_form(l: &str, t: &str, fields: &[Field], expecting: &str, build: &str) -> String {
    seq_form_many(l, t, fields, expecting, build, "fewer elements in array")
}

/// [`seq_form`], with the text after `invalid length L, expected ` when the array is too long: serde_json
/// reads an array as `fewer elements in array`, serde's buffered content (an internally tagged
/// variant) as `n elements in sequence`.
fn seq_form_many(l: &str, t: &str, fields: &[Field], expecting: &str, build: &str, many: &str) -> String {
    let n = fields.len();
    let mut body = format!(
        "( prim(intLt, [{}, SeqLen_]) -> {} ; {build} )",
        int(&n.to_string()),
        err(t, &cat(&[s("invalid length "), "prim(strOfInt, [SeqLen_])".into(), s(&format!(", expected {many}"))]))
    );
    for (i, f) in fields.iter().enumerate().rev() {
        let missing = match &f.default {
            Some(d) => ok(&f.ty, d),
            None => err(&f.ty, &s(&format!("invalid length {i}, expected {expecting}"))),
        };
        body = format!(
            "(W{k} is ( prim(intLt, [{i}, SeqLen_]) -> app({}, prim(arrGet({JT}), [{l}, {i}])) ; {missing} ), case(W{k}, [[V{k}] => {body}, [E] => {}]))",
            f.dec,
            err(t, "E"),
            k = i + 1,
            i = int(&i.to_string())
        );
    }
    format!("(SeqLen_ is prim(arrLen({JT}), [{l}]), {body})")
}

/// The fields from the object `m`, then `build`.
fn object_form(m: &str, t: &str, fields: &[Field], deny_unknown: bool, build: &str) -> String {
    let lookup = |name: &str| format!("app(app(app(ref(std.map.get, [str, {JT}]), cmp(str)), {m}), {})", s(name));
    let mut binds = vec![];
    for (i, f) in fields.iter().enumerate() {
        binds.push(format!(
            "R{k} is case({}, [[] => {}, [X] => {}])",
            lookup(&f.json),
            none(&r(&f.ty)),
            some(&r(&f.ty), &format!("app({}, X)", f.dec)),
            k = i + 1
        ));
    }
    // The errors of present keys (and unknown keys, if refused), as (key, message); the least key is
    // the one serde meets first.
    let pt = "tuple(str, str)";
    // The errors of present keys (and unknown keys, if refused), as (key, message), bound step by
    // step; the least key is the one serde meets first.
    let mut steps = vec![format!("Q0 is prim(arrEmpty({pt}), [])")];
    for (i, f) in fields.iter().enumerate() {
        steps.push(format!(
            "Q{k} is case(R{k}, [[] => Q{i}, [X] => case(X, [[_] => Q{i}, [E] => prim(arrPush({pt}), [Q{i}, con(std.Tuple2, [str, str], 'Mk', [{}, E])])])])",
            s(&f.json),
            k = i + 1
        ));
    }
    let nq = fields.len();
    let mut all_errs = format!("Q{nq}");
    if deny_unknown {
        let names: Vec<String> = fields.iter().map(|f| f.json.clone()).collect();
        let known = names.iter().fold("lit(bool(false))".to_string(), |acc, n| format!("( prim(strEq, [U, {}]) -> lit(bool(true)) ; {acc} )", s(n)));
        steps.push(format!(
            "QU is prim(arrFold(str, array({pt})), [app(ref(std.map.keys, [str, {JT}]), {m}), Q{nq}, fn(U1, Acc, array({pt}), [], arrow(str, [], array({pt})), fn(U2, U, str, [], array({pt}), ( {known} -> Acc ; prim(arrPush({pt}), [Acc, con(std.Tuple2, [str, str], 'Mk', [U, {}])]) )))])",
            cat(&[s("unknown field `"), "U".into(), s(&format!("`, {}", one_of(&names)))])
        ));
        all_errs = "QU".into();
    }
    let least = format!(
        "prim(arrFold({pt}, option({pt})), [{all_errs}, {}, fn(Fl1, Acc, option({pt}), [], arrow({pt}, [], option({pt})), fn(Fl2, P, {pt}, [], option({pt}), case(Acc, [[] => {}, [Pr] => case(Pr, [[Ka, _] => case(P, [[Kb, _] => ( prim(strLt, [Kb, Ka]) -> {} ; Acc )])])])))])",
        none(pt),
        some(pt, "P"),
        some(pt, "P")
    );
    // Then each field in declaration order: present (decoded above), or missing.
    let mut body = build.to_string();
    for (i, f) in fields.iter().enumerate().rev() {
        let missing = if let Some(d) = &f.default {
            ok(&f.ty, d)
        } else if f.option {
            ok(&f.ty, &none(f.ty.strip_prefix("option(").and_then(|x| x.strip_suffix(')')).unwrap_or(&f.ty)))
        } else {
            err(&f.ty, &s(&format!("missing field `{}`", f.json)))
        };
        body = format!(
            "case(case(R{k}, [[] => {missing}, [X] => X]), [[V{k}] => {body}, [E] => {}])",
            err(t, "E"),
            k = i + 1
        );
    }
    format!(
        "({}, {}, case({least}, [[] => {body}, [P] => case(P, [[_, Msg] => {}])]))",
        if binds.is_empty() { "Z0 is lit(unit)".to_string() } else { binds.join(", ") },
        steps.join(", "),
        err(t, "Msg")
    )
}

/// The default of a field type (`#[serde(default)]`), for the types the workspace defaults.
fn default_of(ty: &str) -> Option<String> {
    let ty = ty.trim();
    let (head, args) = match ty.split_once('(') {
        Some((h, a)) => (h, split_top(&a[..a.len() - 1], ',').into_iter().map(|x| x.trim().to_string()).collect::<Vec<_>>()),
        None => (ty, vec![]),
    };
    Some(match (head, args.as_slice()) {
        ("str", []) => s(""),
        ("bool", []) => "lit(bool(false))".into(),
        ("int", []) => int("0"),
        (w @ ("u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128"), []) => format!("prim(iOfInt({w}), [{}])", int("0")),
        ("option", [t]) => none(t),
        ("array", [t]) => format!("prim(arrEmpty({t}), [])"),
        ("set", [t]) => format!("ref(std.set.empty, [{t}])"),
        ("map", [k, v]) => format!("ref(std.map.empty, [{k}, {v}])"),
        _ => return None,
    })
}

/// A decoder's id: the encoder's, below `.de`.
pub fn de_id(type_id: &str) -> String {
    let f = fn_id(type_id);
    let m = if f.starts_with(&format!("{J}.")) { J.to_string() } else { f.split(".json.").next().unwrap_or("").to_string() + ".json" };
    format!("{m}.de.{}", &f[m.len() + 1..])
}

struct Gen<'a> {
    known: &'a BTreeMap<String, usize>,
    /// The newtype and transparent structs over an integer, with its width: serde reads such a map
    /// key as the integer (a number in quotes), not as a string.
    int_keys: &'a BTreeMap<String, String>,
}

impl Gen<'_> {
    /// The decoder of a Noema type, a term of type `Json -> Result(T, str)`.
    fn de(&self, ty: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
        let ty = ty.trim();
        if let Some(f) = env.get(ty) {
            return Ok(f.clone());
        }
        let (head, args) = split_ty(ty);
        let h = |p: &str| format!("ref({J}.de.{p})");
        Ok(match (head.as_str(), args.as_slice()) {
            ("str" | "char" | "bool" | "unit" | "int", []) => h(&head),
            (w @ ("u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128"), []) => h(w),
            ("f32" | "f64", []) => return Err("a float (D2)".into()),
            ("array", [t]) => format!("app(ref({J}.de.array, [{t}]), {})", self.de(t, env)?),
            ("option", [t]) => format!("app(ref({J}.de.option, [{t}]), {})", self.de(t, env)?),
            ("set", [t]) => {
                closed(t, env)?;
                format!("app(app(ref({J}.de.set, [{t}]), cmp({t})), {})", self.de(t, env)?)
            }
            ("map", [k, v]) => {
                closed(k, env)?;
                format!("app(app(app(ref({J}.de.map, [{k}, {v}]), cmp({k})), {}), {})", self.key(k, env)?, self.de(v, env)?)
            }
            ("tuple", ts) if (2..=5).contains(&ts.len()) => {
                let mut f = format!("ref({J}.de.tuple{}, [{}])", ts.len(), ts.join(", "));
                for t in ts {
                    f = format!("app({f}, {})", self.de(t, env)?);
                }
                f
            }
            ("adt", [id, targs]) => {
                if id == JSON {
                    return Ok(h("identity"));
                }
                let targs = targ_list(targs);
                if self.known.get(id.as_str()) != Some(&targs.len()) {
                    return Err(format!("{id} has no JSON decoder"));
                }
                let mut f = if targs.is_empty() { format!("ref({})", de_id(id)) } else { format!("ref({}, [{}])", de_id(id), targs.join(", ")) };
                for t in &targs {
                    f = format!("app({f}, {})", self.de(t, env)?);
                }
                f
            }
            _ => return Err(format!("the type {ty}")),
        })
    }

    /// A map key's decoder, from the key's text.
    /// The decoder of a field the specification reads as a distinct set: `set(T)`, or a map whose
    /// values are `set(T)`.
    fn distinct(&self, ty: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
        let (head, args) = split_ty(ty.trim());
        let set = |t: &str| -> Result<String, String> { Ok(format!("app(app(ref({J}.de.distinct_set, [{t}]), cmp({t})), {})", self.de(t, env)?)) };
        match (head.as_str(), args.as_slice()) {
            ("set", [t]) => set(t),
            ("map", [k, v]) => match split_ty(v) {
                (h, a) if h == "set" && a.len() == 1 => Ok(format!("app(app(app(ref({J}.de.map, [{k}, {v}]), cmp({k})), {}), {})", self.key(k, env)?, set(&a[0])?)),
                _ => Err(format!("a distinct-set field of type {ty}")),
            },
            _ => Err(format!("a distinct-set field of type {ty}")),
        }
    }

    fn key(&self, ty: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
        let (head, args) = split_ty(ty.trim());
        Ok(match (head.as_str(), args.as_slice()) {
            ("str", []) => format!("ref({J}.de.key_str)"),
            (w @ ("int" | "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128"), []) => format!("ref({J}.de.key_{w})"),
            ("adt", [id, _]) if self.int_keys.contains_key(id) => {
                let w = &self.int_keys[id];
                let rt = r(ty);
                format!(
                    "fn(Kn1, Ks, str, [], {rt}, case(app(ref({J}.de.key_{w}), Ks), [[Kv] => app({}, con({JSON}, [], 'JNum', [prim(strOfInt, [prim(iToInt({w}), [Kv])])])), [Ke] => {}]))",
                    self.de(ty, env)?,
                    err(ty, "Ke")
                )
            }
            ("adt", [_, _]) => format!("app(ref({J}.de.key, [{ty}]), {})", self.de(ty, env)?),
            _ => return Err(format!("a map key of type {ty}")),
        })
    }
}

fn split_ty(ty: &str) -> (String, Vec<String>) {
    match ty.split_once('(') {
        Some((h, a)) => (h.to_string(), split_top(&a[..a.len() - 1], ',').into_iter().map(|x| x.trim().to_string()).collect()),
        None => (ty.to_string(), vec![]),
    }
}
fn targ_list(t: &str) -> Vec<String> {
    let inner = t.trim().trim_start_matches('[').trim_end_matches(']');
    if inner.trim().is_empty() {
        return vec![];
    }
    split_top(inner, ',').into_iter().map(|x| x.trim().to_string()).collect()
}
/// `cmp(T)` needs a closed type: no parameter of the type being decoded.
fn closed(t: &str, env: &BTreeMap<String, String>) -> Result<(), String> {
    for p in env.keys() {
        if t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == p) {
            return Err(format!("a set or map keyed by the parameter {p}"));
        }
    }
    Ok(())
}

fn type_fn(t: &NlType, sh: &SerdeShape, known: &BTreeMap<String, usize>, int_keys: &BTreeMap<String, String>) -> Result<String, String> {
    if !sh.deserialize {
        return Err("its Rust declaration derives no Deserialize".into());
    }
    if let Some(u) = &sh.unsupported {
        // `untagged` and `skip_serializing_if` are outside the encoder's subset, not the decoder's.
        let u: Vec<&str> = u.split(", ").filter(|x| *x != "untagged" && *x != "skip_serializing_if").collect();
        if !u.is_empty() {
            return Err(format!("the serde attributes {}", u.join(", ")));
        }
    }
    if let Some(u) = &sh.de_unsupported {
        return Err(format!("the serde attributes {u}"));
    }
    if sh.variants.len() != t.ctors.len() {
        return Err(format!("{} Rust variants, {} Noema constructors", sh.variants.len(), t.ctors.len()));
    }
    let full = format!("{}.{}", t.module, t.name);
    let id = de_id(&full);
    let local = id.strip_prefix(&format!("{}.", own_module())).unwrap_or(&id).to_string();
    let pvars: Vec<String> = t.params.iter().map(|p| format!("D{p}")).collect();
    let env: BTreeMap<String, String> = t.params.iter().cloned().zip(pvars.iter().cloned()).collect();
    let self_ty = format!("adt({full}, [{}])", t.params.join(", "));
    let mut ty = format!("arrow({JT}, [], {})", r(&self_ty));
    for p in t.params.iter().rev() {
        ty = format!("arrow(arrow({JT}, [], {}), [], {ty})", r(p));
    }
    let head = if t.params.is_empty() { format!("${local}") } else { format!("${local}({})", t.params.join(", ")) };
    let g = Gen { known, int_keys };
    let con = |cname: &str, n: usize| format!("con({full}, [{}], '{cname}', [{}])", t.params.join(", "), (1..=n).map(|i| format!("V{i}")).collect::<Vec<_>>().join(", "));
    let fields_of = |vi: usize, ftys: &[String], f: &SFields| -> Result<Vec<Field>, String> {
        let defaults = sh.defaults.get(vi).cloned().unwrap_or_default();
        let mut out = vec![];
        for (i, fty) in ftys.iter().enumerate() {
            let fty = fty.trim().to_string();
            let default = if defaults.get(i).copied().unwrap_or(false) {
                Some(default_of(&fty).ok_or_else(|| format!("the default of a field of type {fty}"))?)
            } else {
                None
            };
            let json = match f {
                SFields::Named(ns) => ns.get(i).map(|n| n.0.clone()).unwrap_or_default(),
                _ => String::new(),
            };
            let dec = if sh.distinct.get(vi).and_then(|d| d.get(i)).copied().unwrap_or(false) { g.distinct(&fty, &env)? } else { g.de(&fty, &env)? };
            out.push(Field { dec, option: fty.starts_with("option("), ty: fty, default, json });
        }
        Ok(out)
    };
    let all = |x: &str| -> [String; 6] { std::array::from_fn(|_| x.to_string()) };
    let body = if sh.try_from_string {
        // `try_from = "String"`: a string, then the model constructor.
        if t.ctors.len() != 1 {
            return Err("try_from on an enum".into());
        }
        let model = format!("strata.kernel.model.{}.new", t.name);
        format!(
            "case(app(ref({J}.de.str), J), [[S] => case(app(ref({model}), S), [[V] => {}, [Vi] => case(Vi, [[Ty, Cn] => {}])]), [E] => {}])",
            ok(&self_ty, "V"),
            err(&self_ty, &cat(&[s("a value of type "), "Ty".into(), s(" breaks its "), "Cn".into(), s(" constraint")])),
            err(&self_ty, "E")
        )
    } else if sh.transparent || (!sh.is_enum && matches!(sh.variants[0].1, SFields::Tuple(1))) {
        // `transparent`, `into = "String"` with a derived Deserialize, or a newtype struct: the field.
        let (cname, ftys) = &t.ctors[0];
        if ftys.len() != 1 {
            return Err("a transparent type without exactly one field".into());
        }
        format!("case(app({}, J), [[V1] => {}, [E] => {}])", g.de(&ftys[0], &env)?, ok(&self_ty, &con(cname, 1)), err(&self_ty, "E"))
    } else if !sh.is_enum {
        let (cname, ftys) = &t.ctors[0];
        let name = &t.name;
        match &sh.variants[0].1 {
            SFields::Unit => {
                let mut arms = all(&invalid(&self_ty, "J", &format!("unit struct {name}")));
                arms[0] = ok(&self_ty, &con(cname, 0));
                jcase("J", arms, "0")
            }
            SFields::Tuple(n) => {
                if *n != ftys.len() || *n == 0 {
                    return Err(format!("tuple struct of {n} fields"));
                }
                let fs = fields_of(0, ftys, &sh.variants[0].1)?;
                let build = ok(&self_ty, &con(cname, *n));
                let mut arms = all(&invalid(&self_ty, "J", &format!("tuple struct {name}")));
                arms[4] = seq_form("L0", &self_ty, &fs, &format!("tuple struct {name} with {n} element{}", if *n == 1 { "" } else { "s" }), &build);
                jcase("J", arms, "0")
            }
            SFields::Named(ns) => {
                if ns.len() != ftys.len() {
                    return Err("field count".into());
                }
                let fs = fields_of(0, ftys, &sh.variants[0].1)?;
                let n = fs.len();
                let build = ok(&self_ty, &con(cname, n));
                let mut arms = all(&invalid(&self_ty, "J", &format!("struct {name}")));
                arms[4] = seq_form("L0", &self_ty, &fs, &format!("struct {name} with {n} element{}", if n == 1 { "" } else { "s" }), &build);
                arms[5] = object_form("M0", &self_ty, &fs, sh.deny_unknown, &build);
                jcase("J", arms, "0")
            }
        }
    } else if let Some(tag) = &sh.tag {
        // Internally tagged: an object whose `tag` names the variant, the rest of it the content; or an
        // array whose first element names it, the rest the content. serde reads either through its
        // buffered content, so a too-long array says `n elements in sequence`.
        let names: Vec<String> = sh.variants.iter().map(|v| v.0.clone()).collect();
        let unknown = err(&self_ty, &cat(&[s("unknown variant `"), "Key_".into(), s(&format!("`, {}", one_of(&names).replace("there are no fields", "there are no variants")))]));
        let mut by_map = unknown.clone();
        let mut by_seq = unknown;
        let in_seq = |n: usize| format!("{n} element{} in sequence", if n == 1 { "" } else { "s" });
        for (vi, ((cname, ftys), (jname, f))) in t.ctors.iter().zip(&sh.variants).enumerate().rev() {
            let vname = format!("{}::{}", t.name, cname);
            let (from_map, from_seq) = match f {
                SFields::Unit => (
                    ok(&self_ty, &con(cname, 0)),
                    format!(
                        "( prim(intEq, [prim(arrLen({JT}), [RL_]), {}]) -> {} ; {} )",
                        int("0"),
                        ok(&self_ty, &con(cname, 0)),
                        err(&self_ty, &cat(&[s("invalid length "), format!("prim(strOfInt, [prim(arrLen({JT}), [RL_])])"), s(&format!(", expected {}", in_seq(0)))]))
                    ),
                ),
                SFields::Tuple(1) => {
                    if ftys.len() != 1 {
                        return Err(format!("variant {jname}: field count"));
                    }
                    let d = g.de(&ftys[0], &env)?;
                    let wrap = |j: &str| format!("case(app({d}, {j}), [[V1] => {}, [E] => {}])", ok(&self_ty, &con(cname, 1)), err(&self_ty, "E"));
                    (wrap(&format!("con({JSON}, [], 'JObject', [RM_])")), wrap(&format!("con({JSON}, [], 'JList', [RL_])")))
                }
                SFields::Tuple(_) => return Err(format!("the internally tagged tuple variant {jname}")),
                SFields::Named(ns) => {
                    if ns.len() != ftys.len() {
                        return Err(format!("variant {jname}: field count"));
                    }
                    let fs = fields_of(vi, ftys, f)?;
                    let n = fs.len();
                    let build = ok(&self_ty, &con(cname, n));
                    (
                        object_form("RM_", &self_ty, &fs, sh.deny_unknown, &build),
                        seq_form_many("RL_", &self_ty, &fs, &format!("struct variant {vname} with {n} element{}", if n == 1 { "" } else { "s" }), &build, &in_seq(n)),
                    )
                }
            };
            by_map = format!("( prim(strEq, [Key_, {}]) -> {from_map} ; {by_map} )", s(jname));
            by_seq = format!("( prim(strEq, [Key_, {}]) -> {from_seq} ; {by_seq} )", s(jname));
        }
        let ident = |tv: &str, by: &str| {
            let mut arms = all(&invalid(&self_ty, tv, "variant identifier"));
            arms[3] = format!("(Key_ is S3, {by})");
            jcase(tv, arms, "3")
        };
        let missing = err(&self_ty, &s(&format!("missing field `{tag}`")));
        let mut arms = all(&invalid(&self_ty, "J", &format!("internally tagged enum {}", t.name)));
        arms[4] = format!(
            "( prim(intEq, [prim(arrLen({JT}), [L0]), {}]) -> {missing} ; (RL_ is prim(arrSlice({JT}), [L0, {}, prim(intSub, [prim(arrLen({JT}), [L0]), {}])]), {}) )",
            int("0"),
            int("1"),
            int("1"),
            ident(&format!("prim(arrGet({JT}), [L0, {}])", int("0")), &by_seq)
        );
        arms[5] = format!(
            "case(app(app(app(ref(std.map.get, [str, {JT}]), cmp(str)), M0), {}), [[] => {missing}, [TagV_] => (RM_ is app(app(app(ref(std.map.remove, [str, {JT}]), cmp(str)), M0), {}), {})])",
            s(tag),
            s(tag),
            ident("TagV_", &by_map)
        );
        jcase("J", arms, "0")
    } else if sh.untagged {
        // Untagged: each variant in turn, the first that reads the value; serde keeps none of their
        // errors.
        let mut body = err(&self_ty, &s(&format!("data did not match any variant of untagged enum {}", t.name)));
        for (vi, ((cname, ftys), (jname, f))) in t.ctors.iter().zip(&sh.variants).enumerate().rev() {
            let attempt = match f {
                SFields::Unit => {
                    let mut arms = all(&err(&self_ty, &s("")));
                    arms[0] = ok(&self_ty, &con(cname, 0));
                    jcase("J", arms, "4")
                }
                SFields::Tuple(1) => {
                    if ftys.len() != 1 {
                        return Err(format!("variant {jname}: field count"));
                    }
                    format!("case(app({}, J), [[V1] => {}, [E] => {}])", g.de(&ftys[0], &env)?, ok(&self_ty, &con(cname, 1)), err(&self_ty, "E"))
                }
                SFields::Tuple(n) => {
                    if *n != ftys.len() {
                        return Err(format!("variant {jname}: field count"));
                    }
                    let fs = fields_of(vi, ftys, f)?;
                    let mut arms = all(&err(&self_ty, &s("")));
                    arms[4] = seq_form("L4", &self_ty, &fs, "", &ok(&self_ty, &con(cname, *n)));
                    jcase("J", arms, "4")
                }
                SFields::Named(ns) => {
                    if ns.len() != ftys.len() {
                        return Err(format!("variant {jname}: field count"));
                    }
                    let fs = fields_of(vi, ftys, f)?;
                    let mut arms = all(&err(&self_ty, &s("")));
                    arms[5] = object_form("M4", &self_ty, &fs, sh.deny_unknown, &ok(&self_ty, &con(cname, fs.len())));
                    jcase("J", arms, "4")
                }
            };
            body = format!("case({attempt}, [[V] => {}, [_] => {body}])", ok(&self_ty, "V"));
        }
        body
    } else {
        // Externally tagged: a string names a unit variant; a one-key object any variant.
        let names: Vec<String> = sh.variants.iter().map(|v| v.0.clone()).collect();
        let unknown = err(&self_ty, &cat(&[s("unknown variant `"), "Key_".into(), s(&format!("`, {}", one_of(&names).replace("there are no fields", "there are no variants")))]));
        let mut by_string = unknown.clone();
        let mut by_object = unknown;
        for (vi, ((cname, ftys), (jname, f))) in t.ctors.iter().zip(&sh.variants).enumerate().rev() {
            let what = match f {
                SFields::Unit => None,
                SFields::Tuple(1) => Some("newtype variant"),
                SFields::Tuple(_) => Some("tuple variant"),
                SFields::Named(_) => Some("struct variant"),
            };
            let from_string = match what {
                None => ok(&self_ty, &con(cname, 0)),
                Some(w) => err(&self_ty, &s(&format!("invalid type: unit variant, expected {w}"))),
            };
            let vname = format!("{}::{}", t.name, cname);
            let unit_value = |w: &str| err(&self_ty, &s(&format!("invalid type: null, expected {w} {vname}")));
            let content = match f {
                SFields::Unit => {
                    let mut arms = all(&invalid(&self_ty, "Content_", "unit"));
                    arms[0] = ok(&self_ty, &con(cname, 0));
                    jcase("Content_", arms, "2")
                }
                SFields::Tuple(1) => {
                    if ftys.len() != 1 {
                        return Err(format!("variant {jname}: field count"));
                    }
                    format!("case(app({}, Content_), [[V1] => {}, [E] => {}])", g.de(&ftys[0], &env)?, ok(&self_ty, &con(cname, 1)), err(&self_ty, "E"))
                }
                SFields::Tuple(n) => {
                    if *n != ftys.len() {
                        return Err(format!("variant {jname}: field count"));
                    }
                    let fs = fields_of(vi, ftys, f)?;
                    let build = ok(&self_ty, &con(cname, *n));
                    let mut arms = all(&invalid(&self_ty, "Content_", "tuple variant"));
                    arms[4] = format!(
                        "( prim(intEq, [prim(arrLen({JT}), [L2]), {}]) -> {} ; {} )",
                        int("0"),
                        unit_value("tuple variant"),
                        seq_form("L2", &self_ty, &fs, &format!("tuple variant {vname} with {n} elements"), &build)
                    );
                    jcase("Content_", arms, "2")
                }
                SFields::Named(ns) => {
                    if ns.len() != ftys.len() {
                        return Err(format!("variant {jname}: field count"));
                    }
                    let fs = fields_of(vi, ftys, f)?;
                    let n = fs.len();
                    let build = ok(&self_ty, &con(cname, n));
                    let mut arms = all(&invalid(&self_ty, "Content_", "struct variant"));
                    arms[5] = object_form("M2", &self_ty, &fs, sh.deny_unknown, &build);
                    jcase("Content_", arms, "2")
                }
            };
            by_string = format!("( prim(strEq, [Key_, {}]) -> {from_string} ; {by_string} )", s(jname));
            by_object = format!("( prim(strEq, [Key_, {}]) -> {content} ; {by_object} )", s(jname));
        }
        let mut arms = all(&invalid(&self_ty, "J", "string or map"));
        arms[3] = format!("(Key_ is S0, {by_string})");
        arms[5] = format!(
            "( prim(intEq, [app(ref(std.map.size, [str, {JT}]), M0), {}]) -> case(prim(arrGet(tuple(str, {JT})), [app(ref(std.map.entries, [str, {JT}]), M0), {}]), [[Key_, Content_] => {by_object}]) ; {} )",
            int("1"),
            int("0"),
            err(&self_ty, &s("invalid value: map, expected map with a single key"))
        );
        jcase("J", arms, "0")
    };
    let mut args = pvars.clone();
    args.push("J".into());
    Ok(format!("def {head} :: {ty}.\n{head_eq}({}) := {body}.\n", args.join(", "), head_eq = format!("${local}")))
}

/// The decoders of the types this run writes, the types refused a decoder with the reason, and the
/// serde shape of each type given a decoder (`de_shapes.json`, read by `noema/core/check_de.py` to
/// build its samples).
pub fn module(types: &[NlType], rust: &BTreeMap<String, SerdeShape>) -> (String, Vec<(String, String)>, serde_json::Value) {
    let mut known: BTreeMap<String, usize> = types
        .iter()
        .filter(|t| rust.get(&format!("{}.{}", t.module, t.name)).is_some_and(|r| r.deserialize))
        .filter(|t| {
            let full = format!("{}.{}", t.module, t.name);
            is_own(&full) || EXTERNAL.get().is_some_and(|e| e.contains(&de_id(&full)))
        })
        .map(|t| (format!("{}.{}", t.module, t.name), t.params.len()))
        .collect();
    // `uuid::Uuid`'s decoder is a helper (written with the kernel's).
    if types.iter().any(|t| t.module == "strata.types" && t.name == "Uuid") {
        known.insert("strata.types.Uuid".into(), 0);
    }
    let int_keys: BTreeMap<String, String> = types
        .iter()
        .filter_map(|t| {
            let sh = rust.get(&format!("{}.{}", t.module, t.name))?;
            let newtype = sh.transparent || (!sh.is_enum && matches!(sh.variants.first().map(|v| &v.1), Some(SFields::Tuple(1))));
            match (newtype, t.ctors.as_slice()) {
                (true, [(_, fs)]) if fs.len() == 1 && WIDTHS.iter().any(|w| w.0 == fs[0].trim()) => Some((format!("{}.{}", t.module, t.name), fs[0].trim().to_string())),
                _ => None,
            }
        })
        .collect();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut refused: BTreeMap<String, String> = BTreeMap::new();
    loop {
        texts.clear();
        let mut dropped = false;
        for t in types {
            let full = format!("{}.{}", t.module, t.name);
            if full == JSON || full == "strata.types.Uuid" || !known.contains_key(&full) {
                continue;
            }
            let Some(sh) = rust.get(&full) else { continue };
            match type_fn(t, sh, &known, &int_keys) {
                Ok(text) => {
                    texts.insert(full, text);
                }
                Err(e) => {
                    known.remove(&full);
                    refused.insert(full, e);
                    dropped = true;
                }
            }
        }
        if !dropped {
            break;
        }
    }
    let mut out = String::new();
    for (full, text) in &texts {
        if is_own(full) {
            out += text;
            out += "\n";
        }
    }
    let refused = refused.into_iter().filter(|(k, _)| is_own(k) && !texts.contains_key(k)).collect();
    let mut shapes = serde_json::Map::new();
    for t in types {
        let full = format!("{}.{}", t.module, t.name);
        let (Some(sh), true) = (rust.get(&full), texts.contains_key(&full) && is_own(&full)) else { continue };
        let variants: Vec<serde_json::Value> = t
            .ctors
            .iter()
            .zip(&sh.variants)
            .enumerate()
            .map(|(vi, ((cname, ftys), (jname, f)))| {
                let (kind, names): (&str, Vec<String>) = match f {
                    SFields::Unit => ("unit", vec![]),
                    SFields::Tuple(_) => ("tuple", vec![]),
                    SFields::Named(ns) => ("named", ns.iter().map(|n| n.0.clone()).collect()),
                };
                serde_json::json!({
                    "ctor": cname, "json": jname, "kind": kind, "names": names, "types": ftys,
                    "defaults": sh.defaults.get(vi).cloned().unwrap_or_default(),
                })
            })
            .collect();
        shapes.insert(
            full,
            serde_json::json!({
                "decoder": de_id(&format!("{}.{}", t.module, t.name)), "name": t.name, "params": t.params,
                "enum": sh.is_enum, "transparent": sh.transparent, "try_from_string": sh.try_from_string,
                "deny_unknown": sh.deny_unknown, "serialize": sh.serialize, "variants": variants,
                "distinct": sh.distinct,
                "tag": sh.tag, "untagged": sh.untagged,
            }),
        );
    }
    (out, refused, serde_json::Value::Object(shapes))
}
