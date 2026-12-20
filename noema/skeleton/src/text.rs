//! serde_json's text of a value (rule serialize-text-as-generated): what `serde_json::to_string(&v)`
//! writes for a type that derives `Serialize`, as a Noema function `<json module>.str.<path>` of type
//! `T -> str` (a generic type takes each parameter's writer first).
//!
//! The encoder (`json.rs`) gives a `Json` value, whose objects are sorted maps: its text is that of
//! `serde_json::to_value(&v)` written out, keys in string order. `to_string` writes the value
//! directly instead, so it differs in two ways, both kept here:
//! - a struct's (and a struct variant's) fields come in declaration order, an internal tag first;
//! - a map's entries come in its key order (`BTreeMap`'s `Ord`, the order of Noema's map), so an
//!   integer key 10 comes after 9, where the sorted `Json` object puts "10" first.
//!
//! A value whose type has no writer here (a float, or a type with no encoder) is refused when
//! written, as the encoder refuses it. Leaves (strings, integers, `Json`, `Uuid`) are written as the
//! encoder's value is.
use crate::debug::{split_top, NlType};
use crate::json::{fn_id, own_module, skip_test, Enc, OField, SFields, SerdeShape, Skip, EXTERNAL};
use std::collections::BTreeMap;

const J: &str = "strata.kernel.json";
const JT: &str = "adt(strata.types.Json, [])";
const JSON: &str = "strata.types.Json";
const UUID: &str = "strata.types.Uuid";

fn s(text: &str) -> String {
    format!("lit(str(\"{}\"))", text.replace('\\', "\\\\").replace('"', "\\\""))
}
/// `a ++ b ++ ..`.
fn cat(parts: &[String]) -> String {
    let mut it = parts.iter();
    let first = it.next().cloned().unwrap_or_else(|| s(""));
    it.fold(first, |acc, p| format!("prim(strAppend, [{acc}, {p}])"))
}
/// A name as JSON text (`"name"`, escaped as serde_json escapes it).
fn name(n: &str) -> String {
    serde_json::to_string(n).expect("a string")
}

/// The writer of a type: `<json module>.str.<path>`.
pub fn str_id(type_id: &str) -> String {
    let f = fn_id(type_id);
    let m = if f.starts_with(&format!("{J}.")) { J.to_string() } else { f.split(".json.").next().unwrap_or("").to_string() + ".json" };
    format!("{m}.str.{}", &f[m.len() + 1..])
}

/// The helpers every writer uses, written once, in the kernel's json module.
pub fn helpers() -> String {
    let mut o = String::new();
    // Pieces joined by commas between an opening and a closing bracket.
    o += "def $str.join :: arrow(array(str), [], arrow(str, [], arrow(str, [], str))).\n";
    o += "$str.join(Ps, Open, Close) := (Body is prim(arrFold(str, str), [Ps, lit(str(\"\")), fn(Jn1, Acc, str, [], arrow(str, [], str), fn(Jn2, P, str, [], str, ( prim(strEq, [Acc, lit(str(\"\"))]) -> P ; prim(strAppend, [prim(strAppend, [Acc, lit(str(\",\"))]), P]) )))]), prim(strAppend, [prim(strAppend, [Open, Body]), Close])).\n";
    // A leaf: the text of its encoding.
    o += &format!("def $str.via(A) :: arrow(arrow(A, [], {JT}), [], arrow(A, [], str)).\n$str.via(F, X) := app(ref({J}.text), app(F, X)).\n");
    o += "def $str.array(A) :: arrow(arrow(A, [], str), [], arrow(array(A), [], str)).\n";
    o += &format!("$str.array(F, Xs) := app(app(app(ref({J}.str.join), prim(arrMap(A, str), [Xs, F])), lit(str(\"[\"))), lit(str(\"]\"))).\n");
    o += "def $str.set(A) :: arrow(arrow(A, [], str), [], arrow(set(A), [], str)).\n";
    o += &format!("$str.set(F, Xs) := app(app(ref({J}.str.array, [A]), F), app(ref(std.set.elements, [A]), Xs)).\n");
    o += "def $str.option(A) :: arrow(arrow(A, [], str), [], arrow(option(A), [], str)).\n";
    o += "$str.option(F, O) := case(O, [[] => lit(str(\"null\")), [X] => app(F, X)]).\n";
    // A map's entries in its key order; a key is written as the encoder names it, a JSON string.
    o += &format!("def $str.map(K, V) :: arrow(arrow(K, [], {JT}), [], arrow(arrow(V, [], str), [], arrow(map(K, V), [], str))).\n");
    o += &format!(
        "$str.map(FK, FV, M) := app(app(app(ref({J}.str.join), prim(arrMap(tuple(K, V), str), [app(ref(std.map.entries, [K, V]), M), fn(Mp1, E, tuple(K, V), [], str, case(E, [[Q, W] => prim(strAppend, [prim(strAppend, [app(ref({J}.text), con({JSON}, [], 'JStr', [app(ref({J}.key), app(FK, Q))])), lit(str(\":\"))]), app(FV, W)])]))])), lit(str(\"{{\"))), lit(str(\"}}\"))).\n"
    );
    for n in 2..=5usize {
        let ts: Vec<String> = (1..=n).map(|i| format!("A{i}")).collect();
        let mut ty = format!("arrow(tuple({}), [], str)", ts.join(", "));
        for t in ts.iter().rev() {
            ty = format!("arrow(arrow({t}, [], str), [], {ty})");
        }
        let fs: Vec<String> = (1..=n).map(|i| format!("G{i}")).collect();
        let vs: Vec<String> = (1..=n).map(|i| format!("V{i}")).collect();
        let pieces = (1..=n).fold("prim(arrEmpty(str), [])".to_string(), |acc, i| format!("prim(arrPush(str), [{acc}, app(G{i}, V{i})])"));
        o += &format!("def $str.tuple{n}({}) :: {ty}.\n", ts.join(", "));
        o += &format!(
            "$str.tuple{n}({}, T) := case(T, [[{}] => app(app(app(ref({J}.str.join), {pieces}), lit(str(\"[\"))), lit(str(\"]\")))]).\n",
            fs.join(", "),
            vs.join(", ")
        );
    }
    // An internally tagged newtype variant: the tag, then the inner object's fields.
    o += "def $str.tagged :: arrow(str, [], arrow(str, [], str)).\n";
    o += "$str.tagged(Tag, Inner) := ( prim(strEq, [Inner, lit(str(\"{}\"))]) -> prim(strAppend, [prim(strAppend, [lit(str(\"{\")), Tag]), lit(str(\"}\"))]) ; ( prim(strEq, [prim(strSlice, [Inner, lit(int(0)), lit(int(1))]), lit(str(\"{\"))]) -> prim(strAppend, [prim(strAppend, [prim(strAppend, [lit(str(\"{\")), Tag]), lit(str(\",\"))]), prim(strSlice, [Inner, lit(int(1)), prim(intSub, [prim(strByteLen, [Inner]), lit(int(1))])])]) ; fail(str, \"cannot serialize tagged newtype variant\") ) ).\n";
    o
}

struct Gen<'a> {
    /// The types with a writer (those with an encoder), with their parameter count.
    known: &'a BTreeMap<String, usize>,
    enc: Enc<'a>,
}

impl Gen<'_> {
    /// The writer of a Noema type, a term of type `T -> str`.
    fn fun(&self, ty: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
        let ty = ty.trim();
        if let Some(f) = env.get(ty) {
            return Ok(f.clone());
        }
        let (head, args) = match ty.split_once('(') {
            Some((h, a)) => (h, split_top(&a[..a.len() - 1], ',').into_iter().map(|x| x.trim().to_string()).collect::<Vec<_>>()),
            None => (ty, vec![]),
        };
        let via = |t: &str| -> Result<String, String> { Ok(format!("app(ref({J}.str.via, [{t}]), {})", self.enc.fun(t, &BTreeMap::new())?)) };
        Ok(match (head, args.as_slice()) {
            ("str" | "char" | "bool" | "unit" | "int" | "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128", []) => via(ty)?,
            ("f32" | "f64", []) => return Err("a float (D2)".into()),
            ("array", [t]) => format!("app(ref({J}.str.array, [{t}]), {})", self.fun(t, env)?),
            ("option", [t]) => format!("app(ref({J}.str.option, [{t}]), {})", self.fun(t, env)?),
            ("set", [t]) => format!("app(ref({J}.str.set, [{t}]), {})", self.fun(t, env)?),
            ("map", [k, v]) => {
                // The key is named by its encoder: it holds no parameter of the type.
                if env.contains_key(k.as_str()) {
                    return Err(format!("a map key of parameter type {k}"));
                }
                format!("app(app(ref({J}.str.map, [{k}, {v}]), {}), {})", self.enc.fun(k, &BTreeMap::new())?, self.fun(v, env)?)
            }
            ("tuple", ts) if (2..=5).contains(&ts.len()) => {
                let mut f = format!("ref({J}.str.tuple{}, [{}])", ts.len(), ts.join(", "));
                for t in ts {
                    f = format!("app({f}, {})", self.fun(t, env)?);
                }
                f
            }
            ("adt", [id, targs]) => {
                let targs: Vec<String> = split_top(targs.trim().trim_start_matches('[').trim_end_matches(']'), ',').into_iter().map(|x| x.trim().to_string()).collect();
                if id == JSON || id == UUID {
                    return via(ty);
                }
                if self.known.get(id.as_str()) != Some(&targs.len()) {
                    return Err(format!("{id} has no JSON writer"));
                }
                let mut f = if targs.is_empty() { format!("ref({})", str_id(id)) } else { format!("ref({}, [{}])", str_id(id), targs.join(", ")) };
                for t in &targs {
                    f = format!("app({f}, {})", self.fun(t, env)?);
                }
                f
            }
            _ => return Err(format!("the type {ty}")),
        })
    }
}

/// The pieces of an object, `"name":value`, as an array bound step by step (`P0`, `P1`, ..), a
/// skipped `None` adding none; then the object's text.
fn object(first: Option<String>, fields: &[OField]) -> String {
    let mut binds = vec!["P0 is prim(arrEmpty(str), [])".to_string()];
    let mut k = 0;
    if let Some(f) = first {
        binds.push(format!("P1 is prim(arrPush(str), [P0, {f}])"));
        k = 1;
    }
    for (fname, skip, w, v, test) in fields {
        let prev = format!("P{k}");
        let piece = |x: &str| cat(&[s(&format!("{}:", name(fname))), format!("app({w}, {x})")]);
        let step = match (skip, test) {
            (Skip::None, _) => format!("case({v}, [[] => {prev}, [X] => prim(arrPush(str), [{prev}, {}])])", piece("X")),
            (_, Some(test)) => format!("( {test} -> {prev} ; prim(arrPush(str), [{prev}, {}]) )", piece(v)),
            _ => format!("prim(arrPush(str), [{prev}, {}])", piece(v)),
        };
        k += 1;
        binds.push(format!("P{k} is {step}"));
    }
    format!("({}, app(app(app(ref({J}.str.join), P{k}), lit(str(\"{{\"))), lit(str(\"}}\"))))", binds.join(", "))
}

fn type_fn(t: &NlType, r: &SerdeShape, g: &Gen) -> Result<String, String> {
    let full = format!("{}.{}", t.module, t.name);
    let id = str_id(&full);
    let local = id.strip_prefix(&format!("{}.", own_module())).unwrap_or(&id).to_string();
    let pvars: Vec<String> = t.params.iter().map(|p| format!("W{p}")).collect();
    let env: BTreeMap<String, String> = t.params.iter().cloned().zip(pvars.iter().cloned()).collect();
    let self_ty = format!("adt({full}, [{}])", t.params.join(", "));
    let mut ty = format!("arrow({self_ty}, [], str)");
    for p in t.params.iter().rev() {
        ty = format!("arrow(arrow({p}, [], str), [], {ty})");
    }
    let head = if t.params.is_empty() { format!("${local}") } else { format!("${local}({})", t.params.join(", ")) };
    let mut out = format!("def {head} :: {ty}.\n");
    for ((cname, ftys), (jname, fields)) in t.ctors.iter().zip(&r.variants) {
        let fvars: Vec<String> = (1..=ftys.len()).map(|i| format!("F{i}")).collect();
        let skips: Vec<Skip> = match fields {
            SFields::Named(ns) if ns.len() == ftys.len() => ns.iter().map(|n| n.1).collect(),
            _ => vec![Skip::Never; ftys.len()],
        };
        let mut tests = vec![];
        for ((fty, skip), v) in ftys.iter().zip(&skips).zip(&fvars) {
            tests.push(skip_test(*skip, fty, v)?);
        }
        let mut ws = vec![];
        for (fty, skip) in ftys.iter().zip(&skips) {
            let fty = fty.trim();
            let wty = if *skip == Skip::None { fty.strip_prefix("option(").and_then(|x| x.strip_suffix(')')).ok_or_else(|| format!("a skipped field of type {fty}"))? } else { fty };
            ws.push(g.fun(wty, &env)?);
        }
        let shown: Vec<String> = ws.iter().zip(&fvars).map(|(w, v)| format!("app({w}, {v})")).collect();
        let named = |ns: &Vec<(String, Skip)>| -> Vec<OField> {
            ns.iter().zip(&ws).zip(&fvars).zip(&tests).map(|((((n, sk), w), v), te)| (n.clone(), *sk, w.clone(), v.clone(), te.clone())).collect()
        };
        let list = |xs: &[String]| {
            let arr = xs.iter().fold("prim(arrEmpty(str), [])".to_string(), |acc, x| format!("prim(arrPush(str), [{acc}, {x}])"));
            format!("app(app(app(ref({J}.str.join), {arr}), lit(str(\"[\"))), lit(str(\"]\")))")
        };
        let content = match fields {
            SFields::Unit if ftys.is_empty() => None,
            SFields::Tuple(1) if ftys.len() == 1 => Some(shown[0].clone()),
            SFields::Tuple(n) if *n == ftys.len() && *n > 1 => Some(list(&shown)),
            SFields::Named(ns) if ns.len() == ftys.len() => Some(object(None, &named(ns))),
            other => return Err(format!("variant {jname} is {other:?} in Rust and has {} fields in Noema", ftys.len())),
        };
        let body = if r.transparent {
            if ftys.len() != 1 {
                return Err("a transparent type without exactly one field".into());
            }
            shown[0].clone()
        } else if !r.is_enum {
            content.unwrap_or_else(|| s("null"))
        } else if let Some(tag) = &r.tag {
            let tag_piece = format!("{}:{}", name(tag), name(jname));
            match (fields, content) {
                (_, None) => s(&format!("{{{tag_piece}}}")),
                (SFields::Named(ns), Some(_)) => object(Some(s(&tag_piece)), &named(ns)),
                (SFields::Tuple(1), Some(c)) => format!("app(app(ref({J}.str.tagged), {}), {c})", s(&tag_piece)),
                _ => return Err(format!("the internally tagged tuple variant {jname}")),
            }
        } else {
            match content {
                None => s(&name(jname)),
                Some(c) => cat(&[s(&format!("{{{}:", name(jname))), c, s("}")]),
            }
        };
        let mut args: Vec<String> = pvars.clone();
        args.push(format!("{cname}({})", fvars.join(", ")));
        out += &format!("${local}({}) := {body}.\n", args.join(", "));
    }
    Ok(out)
}

/// The writers of the types this run encodes (`encoded`: each type with an encoder, own or a
/// dependency's, with its parameter count), and the types refused a writer, with the reason.
pub fn module(types: &[NlType], rust: &BTreeMap<String, SerdeShape>, encoded: &BTreeMap<String, usize>) -> (String, Vec<(String, String)>) {
    let mut known: BTreeMap<String, usize> = encoded
        .iter()
        .filter(|(id, _)| id.as_str() != UUID && id.as_str() != JSON)
        .filter(|(id, _)| crate::json::is_own(id) || EXTERNAL.get().is_some_and(|e| e.contains(&str_id(id))))
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut refused: BTreeMap<String, String> = BTreeMap::new();
    loop {
        texts.clear();
        let mut dropped = false;
        for t in types {
            let full = format!("{}.{}", t.module, t.name);
            if !known.contains_key(&full) {
                continue;
            }
            let Some(r) = rust.get(&full) else { continue };
            let g = Gen { known: &known, enc: Enc { known: encoded } };
            match type_fn(t, r, &g) {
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
        if crate::json::is_own(full) {
            out += text;
            out += "\n";
        }
    }
    let refused = refused.into_iter().filter(|(k, _)| crate::json::is_own(k) && !texts.contains_key(k)).collect();
    (out, refused)
}
