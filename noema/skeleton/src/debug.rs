//! Rust `Debug` text, written whole (rule `debug-as-generated`, WG-7251).
//!
//! Kernel messages print values with `{:?}`. Noema has no `Debug`, and Rust's derived format is a Rust
//! convention, so it belongs here, next to the Rust it mirrors, and not in Noema's library. For every
//! type of the specification and of the crate whose Rust declaration derives `Debug`, this writes
//! `strata.kernel.debug.<scope>.<Name>`: a function to the text `format!("{:?}", v)` gives.
//!
//! - The Noema type line gives the constructors and field types; the Rust declaration gives the
//!   variant names (a spec constructor may be renamed, `JNull` for `Null`), whether each has named
//!   fields, tuple fields or none, and whether it derives `Debug`. The two are matched by position.
//! - A generic type takes one function per type parameter first: `debug.types.Result(A, E)` is
//!   `arrow(A -> str, arrow(E -> str, arrow(Result(A, E), str)))`.
//! - The structural forms have one helper each: `str`, `char`, `array`, `option`, `map`, `set`,
//!   `tuple2`..`tuple4`, `ordering`. Integers print in decimal, `bool` as `true`/`false`, `unit` as `()`.
//! - Floats are not written (D2, the float format, is the owner's open decision): a type with a
//!   float field gets no function and is listed as refused, as is a type whose Rust declaration is
//!   missing, derives no `Debug`, or does not match the Noema constructors.
//!
//! Strings and chars follow `char::escape_debug`: `\0 \t \r \n \\` and the quote are escaped and
//! other ASCII controls are `\u{..}` in lowercase hex. **Stopgap:** a non-ASCII char is written as
//! itself, but Rust escapes the non-ASCII chars that are not printable or that extend a grapheme. The
//! Unicode tables for that are not in Noema's library; the agreement check sees any message where
//! the difference shows.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Fields {
    Unit,
    Tuple(usize),
    Named(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct RustShape {
    pub debug: bool,
    /// One entry for a struct (its own name), one per variant for an enum.
    pub variants: Vec<(String, Fields)>,
}

/// The Rust shape of a struct or enum item.
pub fn shape_of(item: &syn::Item) -> Option<(String, RustShape)> {
    fn fields(f: &syn::Fields) -> Fields {
        match f {
            syn::Fields::Unit => Fields::Unit,
            syn::Fields::Unnamed(u) => Fields::Tuple(u.unnamed.len()),
            syn::Fields::Named(n) => Fields::Named(n.named.iter().map(|f| f.ident.as_ref().unwrap().to_string()).collect()),
        }
    }
    fn derives_debug(attrs: &[syn::Attribute]) -> bool {
        attrs.iter().any(|a| {
            a.path().is_ident("derive") && {
                let mut found = false;
                let _ = a.parse_nested_meta(|m| {
                    if m.path.is_ident("Debug") {
                        found = true;
                    }
                    Ok(())
                });
                found
            }
        })
    }
    match item {
        syn::Item::Struct(s) => Some((
            s.ident.to_string(),
            RustShape { debug: derives_debug(&s.attrs), variants: vec![(s.ident.to_string(), fields(&s.fields))] },
        )),
        syn::Item::Enum(e) => Some((
            e.ident.to_string(),
            RustShape { debug: derives_debug(&e.attrs), variants: e.variants.iter().map(|v| (v.ident.to_string(), fields(&v.fields))).collect() },
        )),
        _ => None,
    }
}

/// A Noema type declaration: `type $Name(A, B) :: C1(f: T, ..) | C2.` in module `module`.
#[derive(Clone, Debug)]
pub struct NlType {
    pub module: String,
    pub name: String,
    pub params: Vec<String>,
    /// Per constructor: its fields' types.
    pub ctors: Vec<(String, Vec<String>)>,
}

/// Split at `sep` outside brackets and quotes.
pub fn split_top(s: &str, sep: char) -> Vec<String> {
    let (mut depth, mut quote, mut cur, mut out) = (0i32, false, String::new(), Vec::new());
    for c in s.chars() {
        match c {
            '"' => quote = !quote,
            '(' | '[' if !quote => depth += 1,
            ')' | ']' if !quote => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 && !quote {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

pub fn nl_types(text: &str) -> Vec<NlType> {
    let mut module = String::new();
    let mut out = vec![];
    for line in text.lines() {
        if let Some(m) = line.strip_prefix("module ") {
            module = m.trim().trim_end_matches('.').to_string();
            continue;
        }
        let Some(rest) = line.strip_prefix("type $") else { continue };
        let Some((head, rhs)) = rest.split_once(" :: ") else { continue };
        let (name, params) = match head.split_once('(') {
            Some((n, p)) => (n.to_string(), p.trim_end_matches(')').split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()),
            None => (head.to_string(), vec![]),
        };
        let rhs = rhs.trim().trim_end_matches('.');
        let ctors = split_top(rhs, '|')
            .into_iter()
            .map(|c| {
                let c = c.trim();
                match c.split_once('(') {
                    Some((cn, fs)) => {
                        let fs = &fs[..fs.len() - 1];
                        let tys = split_top(fs, ',').into_iter().map(|f| f.split_once(':').map(|x| x.1).unwrap_or(&f).trim().to_string()).collect();
                        (cn.trim().to_string(), tys)
                    }
                    None => (c.to_string(), vec![]),
                }
            })
            .collect();
        out.push(NlType { module: module.clone(), name, params, ctors });
    }
    out
}

const D: &str = "strata.kernel.debug";
const UUID: &str = "strata.types.Uuid";

fn s(text: &str) -> String {
    format!("lit(str(\"{}\"))", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn cat(parts: Vec<String>) -> String {
    let mut it = parts.into_iter();
    let first = it.next().unwrap_or_else(|| s(""));
    it.fold(first, |acc, p| format!("prim(strAppend, [{acc}, {p}])"))
}

/// The debug function's id for a declared type id (`strata.types.Value` -> `strata.kernel.debug.types.Value`).
/// Set in a dependent crate's run (rule dependency-crate): its own prefix. Its types' functions are
/// written under `<prefix>.debug`; every other type's function is the dependency's
/// (`strata.kernel.debug`), called and not written again.
static OWN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The prefixes of the dependency crates other than the kernel, whose types' functions are in
/// `<prefix>.debug` (the kernel's, and the specification's, are in `{D}`).
static DEPS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

/// In a dependent crate's run, the functions the dependency's `debug.nl` defines (`$`-ids below
/// `strata.kernel.debug`): a type of the dependency has a function only if it is one of these.
static EXTERNAL: std::sync::OnceLock<std::collections::BTreeSet<String>> = std::sync::OnceLock::new();

/// Sets the dependent crate's prefix and each dependency's prefix and `debug.nl` text (once, before
/// `module`).
pub fn set_own(prefix: &str, dependencies: &[(String, String)]) {
    let _ = OWN.set(prefix.to_string());
    let _ = DEPS.set(dependencies.iter().map(|(p, _)| p.clone()).filter(|p| p != "strata.kernel").collect());
    let mut defined = std::collections::BTreeSet::new();
    for (p, text) in dependencies {
        let module = if p == "strata.kernel" { D.to_string() } else { format!("{p}.debug") };
        for l in text.lines() {
            if let Some(n) = l.strip_prefix("def $").and_then(|l| l.split([' ', '(']).next()) {
                defined.insert(format!("{module}.{n}"));
            }
        }
    }
    let _ = EXTERNAL.set(defined);
}

/// The module this run writes.
fn own_module() -> String {
    OWN.get().map(|p| format!("{p}.debug")).unwrap_or_else(|| D.to_string())
}

/// Whether a type's function is written by this run.
fn is_own(type_id: &str) -> bool {
    OWN.get().is_none_or(|p| type_id.starts_with(&format!("{p}.")))
}

fn fn_id(type_id: &str) -> String {
    for p in OWN.get().into_iter().chain(DEPS.get().into_iter().flatten()) {
        if let Some(rest) = type_id.strip_prefix(&format!("{p}.")) {
            return format!("{p}.debug.{rest}");
        }
    }
    let rest = type_id.strip_prefix("strata.").unwrap_or(type_id);
    let rest = rest.strip_prefix("kernel.").unwrap_or(rest);
    format!("{D}.{rest}")
}

struct Gen<'a> {
    /// Declared types with a debug function, by full id: their parameter count.
    known: &'a BTreeMap<String, usize>,
}

impl Gen<'_> {
    /// A Noema type's debug function as a term of type `T -> str`, or why there is none.
    /// `env` maps a type variable to the term of its function.
    fn fun(&mut self, ty: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
        let ty = ty.trim();
        if let Some(f) = env.get(ty) {
            return Ok(f.clone());
        }
        let (head, args) = match ty.split_once('(') {
            Some((h, a)) => (h, split_top(&a[..a.len() - 1], ',').into_iter().map(|x| x.trim().to_string()).collect::<Vec<_>>()),
            None => (ty, vec![]),
        };
        let prim = |p: &str| format!("ref({D}.{p})");
        Ok(match (head, args.as_slice()) {
            ("str", []) => prim("str"),
            ("char", []) => prim("char"),
            ("bool", []) => prim("bool"),
            ("unit", []) => prim("unit"),
            ("int", []) => prim("int"),
            (w @ ("u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128"), []) => format!("ref({D}.{w})"),
            ("f32" | "f64", []) => return Err("a float (D2)".into()),
            ("array", [t]) => format!("app(ref({D}.array, [{t}]), {})", self.fun(t, env)?),
            ("option", [t]) => format!("app(ref({D}.option, [{t}]), {})", self.fun(t, env)?),
            ("set", [t]) => format!("app(ref({D}.set, [{t}]), {})", self.fun(t, env)?),
            ("map", [k, v]) => format!("app(app(ref({D}.map, [{k}, {v}]), {}), {})", self.fun(k, env)?, self.fun(v, env)?),
            ("tuple", ts) if (2..=4).contains(&ts.len()) => {
                let mut f = format!("ref({D}.tuple{}, [{}])", ts.len(), ts.join(", "));
                for t in ts {
                    f = format!("app({f}, {})", self.fun(t, env)?);
                }
                f
            }
            ("ordering", []) => prim("ordering"),
            ("adt", [id, targs]) => {
                let targs: Vec<String> = split_top(targs.trim().trim_start_matches('[').trim_end_matches(']'), ',').into_iter().map(|x| x.trim().to_string()).collect();
                if id == "std.Ordering" {
                    return Ok(prim("ordering"));
                }
                if self.known.get(id.as_str()) != Some(&targs.len()) {
                    return Err(format!("{id} has no debug function"));
                }
                let mut f = if targs.is_empty() { format!("ref({})", fn_id(id)) } else { format!("ref({}, [{}])", fn_id(id), targs.join(", ")) };
                for t in &targs {
                    f = format!("app({f}, {})", self.fun(t, env)?);
                }
                f
            }
            _ => return Err(format!("the type {ty}")),
        })
    }
}

/// The equations of one type's debug function, or why it has none.
fn type_fn(t: &NlType, r: &RustShape, known: &BTreeMap<String, usize>) -> Result<String, String> {
    if !r.debug {
        return Err("its Rust declaration derives no Debug".into());
    }
    if r.variants.len() != t.ctors.len() {
        return Err(format!("{} Rust variants, {} Noema constructors", r.variants.len(), t.ctors.len()));
    }
    let full = format!("{}.{}", t.module, t.name);
    let id = fn_id(&full);
    // A dependency's type is checked here too (its users need it known) but written by the dependency.
    let local = id.strip_prefix(&format!("{}.", own_module())).unwrap_or(&id);
    let pvars: Vec<String> = t.params.iter().map(|p| format!("D{p}")).collect();
    let env: BTreeMap<String, String> = t.params.iter().cloned().zip(pvars.iter().cloned()).collect();
    let self_ty = format!("adt({full}, [{}])", t.params.join(", "));
    let mut ty = format!("arrow({self_ty}, [], str)");
    for p in t.params.iter().rev() {
        ty = format!("arrow(arrow({p}, [], str), [], {ty})");
    }
    let head = if t.params.is_empty() { format!("${local}") } else { format!("${local}({})", t.params.join(", ")) };
    let mut out = format!("def {head} :: {ty}.\n");
    let mut g = Gen { known };
    for ((cname, ftys), (rname, fields)) in t.ctors.iter().zip(&r.variants) {
        let fvars: Vec<String> = (1..=ftys.len()).map(|i| format!("F{i}")).collect();
        let mut shown = vec![];
        for (v, fty) in fvars.iter().zip(ftys) {
            shown.push(format!("app({}, {v})", g.fun(fty, &env)?));
        }
        let body = match fields {
            Fields::Unit if ftys.is_empty() => s(rname),
            Fields::Named(names) if names.is_empty() && ftys.is_empty() => s(rname),
            Fields::Tuple(n) if *n == ftys.len() && *n > 0 => {
                let mut parts = vec![s(&format!("{rname}("))];
                for (i, x) in shown.into_iter().enumerate() {
                    if i > 0 {
                        parts.push(s(", "));
                    }
                    parts.push(x);
                }
                parts.push(s(")"));
                cat(parts)
            }
            Fields::Named(names) if names.len() == ftys.len() => {
                let mut parts = vec![s(&format!("{rname} {{ "))];
                for (i, (n, x)) in names.iter().zip(shown).enumerate() {
                    parts.push(s(&format!("{}{n}: ", if i > 0 { ", " } else { "" })));
                    parts.push(x);
                }
                parts.push(s(" }"));
                cat(parts)
            }
            other => return Err(format!("variant {rname} is {other:?} in Rust and has {} fields in Noema", ftys.len())),
        };
        let mut args: Vec<String> = pvars.clone();
        args.push(format!("{cname}({})", fvars.join(", ")));
        out += &format!("${local}({}) := {body}.\n", args.join(", "));
    }
    Ok(out)
}

/// The fixed helpers: base types and the structural forms.
fn helpers() -> String {
    let join = |elem: &str, xs: &str, f: &str| {
        // ", "-joined text of `f` over the array `xs` of `elem`.
        format!(
            "case(prim(arrFold({elem}, option(str)), [{xs}, con(std.Option, [str], 'None', []), fn(J1, Acc, option(str), [], arrow({elem}, [], option(str)), fn(J2, X, {elem}, [], option(str), (Y is {f}, case(Acc, [[] => con(std.Option, [str], 'Some', [Y]), [A] => con(std.Option, [str], 'Some', [prim(strAppend, [prim(strAppend, [A, lit(str(\", \"))]), Y])])]))))]), [[] => lit(str(\"\")), [T] => T])"
        )
    };
    let hex = "fn(Hex, N, int, [], str, ( prim(intLt, [N, lit(int(16))]) -> app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), ( prim(intLt, [N, lit(int(10))]) -> prim(intAdd, [N, lit(int(48))]) ; prim(intAdd, [N, lit(int(87))]) )])) ; prim(strAppend, [app(Hex, prim(intDiv, [N, lit(int(16))])), app(Hex, prim(intMod, [N, lit(int(16))]))]) ))";
    let esc = |quote: u32| {
        format!(
            "fn(E1, K, int, [], str, ( prim(intEq, [K, lit(int(0))]) -> lit(str(\"\\\\0\")) ; ( prim(intEq, [K, lit(int(9))]) -> lit(str(\"\\\\t\")) ; ( prim(intEq, [K, lit(int(10))]) -> lit(str(\"\\\\n\")) ; ( prim(intEq, [K, lit(int(13))]) -> lit(str(\"\\\\r\")) ; ( prim(intEq, [K, lit(int(92))]) -> lit(str(\"\\\\\\\\\")) ; ( prim(intEq, [K, lit(int({quote}))]) -> prim(strAppend, [lit(str(\"\\\\\")), app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K]))]) ; ( prim(boolOr, [prim(intLt, [K, lit(int(32))]), prim(intEq, [K, lit(int(127))])]) -> prim(strAppend, [prim(strAppend, [lit(str(\"\\\\u{{\")), app({hex}, K)]), lit(str(\"}}\"))]) ; app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), K])) ) ) ) ) ) ) ))"
        )
    };
    let mut o = String::new();
    o += "def $str :: arrow(str, [], str).\n";
    o += &format!(
        "$str(S) := prim(strAppend, [prim(strAppend, [lit(str(\"\\\"\")), prim(arrFold(char, str), [app(ref(std.str.chars), S), lit(str(\"\")), fn(S1, Acc, str, [], arrow(char, [], str), fn(S2, C, char, [], str, prim(strAppend, [Acc, app({}, app(ref(std.char.code), C))])))])]), lit(str(\"\\\"\"))]).\n",
        esc(34)
    );
    o += "def $char :: arrow(char, [], str).\n";
    o += &format!("$char(C) := prim(strAppend, [prim(strAppend, [lit(str(\"'\")), app({}, app(ref(std.char.code), C))]), lit(str(\"'\"))]).\n", esc(39));
    o += "def $bool :: arrow(bool, [], str).\n$bool(B) := ( B -> lit(str(\"true\")) ; lit(str(\"false\")) ).\n";
    o += "def $unit :: arrow(unit, [], str).\n$unit(U) := lit(str(\"()\")).\n";
    o += "def $int :: arrow(int, [], str).\n$int(N) := prim(strOfInt, [N]).\n";
    for w in ["u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128"] {
        o += &format!("def ${w} :: arrow({w}, [], str).\n${w}(N) := prim(strOfInt, [prim(iToInt({w}), [N])]).\n");
    }
    o += "def $ordering :: arrow(ordering, [], str).\n$ordering(O) := case(O, [[] => lit(str(\"Less\")), [] => lit(str(\"Equal\")), [] => lit(str(\"Greater\"))]).\n";
    o += "def $array(A) :: arrow(arrow(A, [], str), [], arrow(array(A), [], str)).\n";
    o += &format!("$array(F, Xs) := prim(strAppend, [prim(strAppend, [lit(str(\"[\")), {}]), lit(str(\"]\"))]).\n", join("A", "Xs", "app(F, X)"));
    o += "def $option(A) :: arrow(arrow(A, [], str), [], arrow(option(A), [], str)).\n";
    o += "$option(F, O) := case(O, [[] => lit(str(\"None\")), [X] => prim(strAppend, [prim(strAppend, [lit(str(\"Some(\")), app(F, X)]), lit(str(\")\"))])]).\n";
    o += "def $set(A) :: arrow(arrow(A, [], str), [], arrow(set(A), [], str)).\n";
    o += &format!("$set(F, S) := prim(strAppend, [prim(strAppend, [lit(str(\"{{\")), {}]), lit(str(\"}}\"))]).\n", join("A", "app(ref(std.set.elements, [A]), S)", "app(F, X)"));
    o += "def $map(K, V) :: arrow(arrow(K, [], str), [], arrow(arrow(V, [], str), [], arrow(map(K, V), [], str))).\n";
    o += &format!(
        "$map(FK, FV, M) := prim(strAppend, [prim(strAppend, [lit(str(\"{{\")), {}]), lit(str(\"}}\"))]).\n",
        join("tuple(K, V)", "app(ref(std.map.entries, [K, V]), M)", "case(X, [[Q, W] => prim(strAppend, [prim(strAppend, [app(FK, Q), lit(str(\": \"))]), app(FV, W)])])")
    );
    for n in 2..=4usize {
        let vs: Vec<String> = (1..=n).map(|i| format!("T{i}")).collect();
        let fs: Vec<String> = (1..=n).map(|i| format!("G{i}")).collect();
        let xs: Vec<String> = (1..=n).map(|i| format!("X{i}")).collect();
        let mut ty = format!("arrow(tuple({}), [], str)", vs.join(", "));
        for v in vs.iter().rev() {
            ty = format!("arrow(arrow({v}, [], str), [], {ty})");
        }
        o += &format!("def $tuple{n}({}) :: {ty}.\n", vs.join(", "));
        let mut parts = vec![s("(")];
        for i in 0..n {
            if i > 0 {
                parts.push(s(", "));
            }
            parts.push(format!("app({}, {})", fs[i], xs[i]));
        }
        parts.push(s(")"));
        o += &format!("$tuple{n}({}, P) := case(P, [[{}] => {}]).\n", fs.join(", "), xs.join(", "), cat(parts));
    }
    o
}

/// The module's text and the types left without a function, with the reason.
pub fn module(types: &[NlType], rust: &BTreeMap<String, RustShape>) -> (String, Vec<(String, String)>) {
    // Fixed point: a type has a function when its own shape is fine and every field type has one.
    let mut known: BTreeMap<String, usize> = types
        .iter()
        .filter(|t| rust.get(&format!("{}.{}", t.module, t.name)).is_some_and(|r| r.debug))
        .filter(|t| is_own(&format!("{}.{}", t.module, t.name)) || EXTERNAL.get().is_some_and(|e| e.contains(&fn_id(&format!("{}.{}", t.module, t.name)))))
        .map(|t| (format!("{}.{}", t.module, t.name), t.params.len()))
        .collect();
    // `uuid::Uuid` prints its hyphenated text bare, which `Uuid(v)` holds.
    let uuid = types.iter().any(|t| t.module == "strata.types" && t.name == "Uuid");
    if uuid {
        known.insert(UUID.into(), 0);
    }
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut refused: BTreeMap<String, String> = BTreeMap::new();
    loop {
        texts.clear();
        let mut dropped = false;
        for t in types {
            let full = format!("{}.{}", t.module, t.name);
            if full == UUID {
                continue;
            }
            // A type with no Rust declaration here is not a Rust type the crate prints: not a refusal.
            let Some(r) = rust.get(&full) else { continue };
            if !known.contains_key(&full) {
                refused.entry(full).or_insert_with(|| "its Rust declaration derives no Debug".into());
                continue;
            }
            match type_fn(t, r, &known) {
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
    let mut out = format!("module {}.\n\n", own_module());
    // A dependent crate calls the dependency's helpers and Uuid function.
    let uuid = uuid && OWN.get().is_none();
    if OWN.get().is_none() {
        out += &helpers();
        out += "\n";
    }
    if uuid {
        out += &format!("def $types.Uuid :: arrow(adt({UUID}, []), [], str).\n$types.Uuid(Uuid(V)) := V.\n\n");
    }
    for (full, text) in &texts {
        if is_own(full) {
            out += text;
            out += "\n";
        }
    }
    let refused: Vec<(String, String)> = refused.into_iter().filter(|(k, _)| !texts.contains_key(k)).collect();
    (out, refused)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tuple_variant_and_a_named_struct_print_as_derive_debug_does() {
        let text = "module strata.types.\ntype $Value :: JNull() | Str(value: str).\ntype $Check :: Check(rule: str, passed: bool).\n";
        let types = nl_types(text);
        let mut rust = BTreeMap::new();
        let e: syn::Item = syn::parse_str("#[derive(Debug, Clone)] enum Value { Null, Str(String) }").unwrap();
        let c: syn::Item = syn::parse_str("#[derive(Debug)] struct Check { rule: String, passed: bool }").unwrap();
        rust.insert("strata.types.Value".to_string(), shape_of(&e).unwrap().1);
        rust.insert("strata.types.Check".to_string(), shape_of(&c).unwrap().1);
        let (m, refused) = module(&types, &rust);
        assert!(refused.is_empty(), "{refused:?}");
        assert!(m.contains("$types.Value(JNull()) := lit(str(\"Null\"))."));
        assert!(m.contains("$types.Value(Str(F1)) := prim(strAppend, [prim(strAppend, [lit(str(\"Str(\")), app(ref(strata.kernel.debug.str), F1)]), lit(str(\")\"))])."));
        assert!(m.contains("lit(str(\"Check { \")), lit(str(\"rule: \"))"));
    }

    #[test]
    fn a_type_without_debug_refuses_its_users() {
        let text = "module strata.types.\ntype $A :: A(x: f64).\ntype $B :: B(a: adt(strata.types.A, [])).\n";
        let types = nl_types(text);
        let mut rust = BTreeMap::new();
        for src in ["#[derive(Debug)] struct A { x: f64 }", "#[derive(Debug)] struct B { a: A }"] {
            let (n, s) = shape_of(&syn::parse_str(src).unwrap()).unwrap();
            rust.insert(format!("strata.types.{n}"), s);
        }
        let (_, refused) = module(&types, &rust);
        let names: Vec<&str> = refused.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(names, vec!["strata.types.A", "strata.types.B"]);
    }
}
