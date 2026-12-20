//! serde JSON, written whole (rule `serialize-as-generated`, WG-7251).
//!
//! The kernel hashes and measures values through `serde_json` (`canon::hash_of`, `canonical_json`,
//! `limits::encoded_len`). serde's derived encoding is a Rust convention, so it is written here, next
//! to the Rust it mirrors. For every type whose Rust declaration derives `Serialize`, this writes
//! `strata.kernel.json.<scope>.<Name>`: a function to the JSON tree `serde_json::to_value(v)` gives, as
//! the specification's `Json` (`JNull | JBool | JNum | JStr | JList | JObject`). A `T: Serialize`
//! parameter is that tree (rule `serialize-as-json`), so `canon::hash_of(&x)` is
//! `hash_of(json.<T>(x))`.
//!
//! The serde attributes the crates use are read: `rename` (fields and variants), `rename_all`
//! (`kebab-case`, `snake_case`, `lowercase`, `UPPERCASE` on variants), `skip_serializing_if =
//! "Option::is_none"`, `transparent`, `into = "String"` (a newtype of `String`, whose `into` is the
//! inner text) and `tag` (internal tagging). Enums are otherwise externally tagged.
//!
//! - An object's keys are sorted, as `serde_json::Map` is without `preserve_order` (the workspace does
//!   not enable it). `serde_json::to_string` of a struct writes its fields in declaration order; only
//!   its length is read in the kernel, and the length does not depend on the order.
//! - A map's keys are the text of a string key or the decimal of an integer key (`json.key`); any
//!   other key fails, as `serde_json` does.
//! - Floats (D2) and `bytes` are refused, and so is a type with an attribute not listed above.
//!
//! `json.text` is `serde_json`'s compact text of a tree: `"` and `\` escaped, `\b \f \n \r \t`, and
//! the other controls as `\u00xx` in lowercase hex.

use crate::debug::{split_top, NlType};
use std::collections::{BTreeMap, BTreeSet};

const J: &str = "strata.kernel.json";
const JT: &str = "adt(strata.types.Json, [])";
const UUID: &str = "strata.types.Uuid";
const JSON: &str = "strata.types.Json";

#[derive(Clone, Debug, PartialEq)]
pub enum SFields {
    Unit,
    Tuple(usize),
    /// Per field: its JSON name and when it is left out (`skip_serializing_if`).
    Named(Vec<(String, Skip)>),
}

/// When a field is left out of the encoding (`skip_serializing_if`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skip {
    Never,
    /// `Option::is_none`: the field is the option's element, or absent.
    None,
    /// `BTreeMap::is_empty`, `Vec::is_empty`.
    Empty,
    /// `std::ops::Not::not`: a `bool` left out when false.
    False,
}

/// The test that leaves a field of type `ty`, held in `v`, out of the encoding, for `Skip::Empty` and
/// `Skip::False`.
pub(crate) fn skip_test(skip: Skip, ty: &str, v: &str) -> Result<Option<String>, String> {
    let ty = ty.trim();
    Ok(match skip {
        Skip::Never | Skip::None => None,
        Skip::False if ty == "bool" => Some(format!("prim(boolNot, [{v}])")),
        Skip::Empty => {
            let (head, args) = match ty.split_once('(') {
                Some((h, a)) => (h, split_top(&a[..a.len() - 1], ',').into_iter().map(|x| x.trim().to_string()).collect::<Vec<_>>()),
                None => (ty, vec![]),
            };
            match (head, args.as_slice()) {
                ("map", [k, x]) => Some(format!("prim(intEq, [app(ref(std.map.size, [{k}, {x}]), {v}), lit(int(0))])")),
                ("array", [x]) => Some(format!("prim(intEq, [prim(arrLen({x}), [{v}]), lit(int(0))])")),
                _ => return Err(format!("skip_serializing_if is_empty on a field of type {ty}")),
            }
        }
        Skip::False => return Err(format!("skip_serializing_if Not::not on a field of type {ty}")),
    })
}

#[derive(Clone, Debug)]
pub struct SerdeShape {
    pub serialize: bool,
    pub deserialize: bool,
    /// `try_from = "String"`: decoded by the type's `TryFrom<String>`.
    pub try_from_string: bool,
    /// Why the shape cannot be encoded, if an attribute is outside the subset.
    pub unsupported: Option<String>,
    /// `transparent` or `into = "String"`: the single field's encoding.
    pub transparent: bool,
    pub tag: Option<String>,
    /// `untagged`: decoded (each variant in turn), not encoded.
    pub untagged: bool,
    pub is_enum: bool,
    /// Per variant (one for a struct): its JSON name and fields.
    pub variants: Vec<(String, SFields)>,
    /// Decoding (rule deserialize-as-generated): per variant, per field, `#[serde(default)]`; whether
    /// unknown fields are refused; attributes the decoder cannot follow.
    pub defaults: Vec<Vec<bool>>,
    /// Per variant, per field, `#[serde(deserialize_with = ..)]` naming one of the specification's
    /// distinct-set decoders (`decode_set_*`, `decode_map_*_set_*`): a set that refuses a repeated item.
    pub distinct: Vec<Vec<bool>>,
    pub deny_unknown: bool,
    pub de_unsupported: Option<String>,
}

#[derive(Default)]
struct Attrs {
    rename: Option<String>,
    rename_all: Option<String>,
    tag: Option<String>,
    untagged: bool,
    transparent: bool,
    into_string: bool,
    try_from_string: bool,
    skip: Option<Skip>,
    unsupported: Vec<String>,
    /// Decoding: `#[serde(default)]` (the type's `Default`), and attributes the decoder cannot follow.
    default: bool,
    de_unsupported: Vec<String>,
    deny_unknown: bool,
    /// `deserialize_with` naming a distinct-set decoder of the specification.
    distinct: bool,
}

fn attrs(list: &[syn::Attribute]) -> Attrs {
    let mut a = Attrs::default();
    for at in list.iter().filter(|x| x.path().is_ident("serde")) {
        let _ = at.parse_nested_meta(|m| {
            let key = m.path.get_ident().map(|i| i.to_string()).unwrap_or_default();
            let value = || -> Option<String> { m.value().ok()?.parse::<syn::LitStr>().ok().map(|s| s.value()) };
            match key.as_str() {
                "rename" => a.rename = value(),
                "rename_all" => a.rename_all = value(),
                "tag" => a.tag = value(),
                "untagged" => {
                    a.untagged = true;
                    a.unsupported.push("untagged".into())
                }
                "transparent" => a.transparent = true,
                "into" => {
                    if value().as_deref() == Some("String") {
                        a.into_string = true
                    } else {
                        a.unsupported.push("into".into())
                    }
                }
                "skip_serializing_if" => match value().as_deref() {
                    Some("Option::is_none") => a.skip = Some(Skip::None),
                    Some("BTreeMap::is_empty" | "Vec::is_empty") => a.skip = Some(Skip::Empty),
                    Some("std::ops::Not::not") => a.skip = Some(Skip::False),
                    _ => a.unsupported.push("skip_serializing_if".into()),
                },
                // Decoding only.
                "try_from" => a.try_from_string = value().as_deref() == Some("String"),
                "default" => match value() {
                    None => a.default = true,
                    Some(_) => a.de_unsupported.push("default = path".into()),
                },
                // The specification writes a set field that refuses a repeated item with one of its
                // `decode_set_*` / `decode_map_*_set_*` functions (a `DistinctSet`); any other is
                // outside the subset.
                "deserialize_with" => match value() {
                    Some(f) if f.starts_with("decode_set_") || (f.starts_with("decode_map_") && f.contains("_set_")) => a.distinct = true,
                    _ => a.de_unsupported.push("deserialize_with".into()),
                },
                "deny_unknown_fields" => a.deny_unknown = true,
                other => {
                    let _ = value();
                    a.unsupported.push(other.to_string())
                }
            }
            Ok(())
        });
    }
    a
}

fn derives(list: &[syn::Attribute], name: &str) -> bool {
    list.iter().any(|a| {
        a.path().is_ident("derive") && {
            let mut found = false;
            let _ = a.parse_nested_meta(|m| {
                if m.path.segments.last().is_some_and(|s| s.ident == name) {
                    found = true;
                }
                Ok(())
            });
            found
        }
    })
}

fn rename_case(name: &str, rule: &str) -> Option<String> {
    let words = || {
        let mut w = String::new();
        for (i, c) in name.chars().enumerate() {
            if c.is_uppercase() && i > 0 {
                w.push('\u{0}');
            }
            w.extend(c.to_lowercase());
        }
        w
    };
    Some(match rule {
        "kebab-case" => words().replace('\u{0}', "-"),
        "snake_case" => words().replace('\u{0}', "_"),
        "lowercase" => name.to_lowercase(),
        "UPPERCASE" => name.to_uppercase(),
        _ => return None,
    })
}

/// Per field, whether it reads a distinct set (`deserialize_with` naming the specification's decoder).
fn field_distinct(f: &syn::Fields) -> Vec<bool> {
    f.iter().map(|fl| attrs(&fl.attrs).distinct).collect()
}

/// Per field, whether it is `#[serde(default)]`, and the decoding attributes outside the subset.
fn field_defaults(f: &syn::Fields, de_unsupported: &mut Vec<String>) -> Vec<bool> {
    f.iter()
        .map(|fl| {
            let a = attrs(&fl.attrs);
            de_unsupported.extend(a.de_unsupported.iter().cloned());
            a.default
        })
        .collect()
}

fn sfields(f: &syn::Fields, unsupported: &mut Vec<String>) -> SFields {
    match f {
        syn::Fields::Unit => SFields::Unit,
        syn::Fields::Unnamed(u) => {
            for fl in &u.unnamed {
                unsupported.extend(attrs(&fl.attrs).unsupported);
            }
            SFields::Tuple(u.unnamed.len())
        }
        syn::Fields::Named(n) => SFields::Named(
            n.named
                .iter()
                .map(|fl| {
                    let a = attrs(&fl.attrs);
                    unsupported.extend(a.unsupported.iter().cloned());
                    (a.rename.unwrap_or_else(|| fl.ident.as_ref().unwrap().to_string().trim_start_matches("r#").to_string()), a.skip.unwrap_or(Skip::Never))
                })
                .collect(),
        ),
    }
}

/// The serde shape of a struct or enum item.
pub fn shape_of(item: &syn::Item) -> Option<(String, SerdeShape)> {
    let mut unsupported = vec![];
    let mut de_unsupported = vec![];
    let mut defaults = vec![];
    let mut distinct = vec![];
    let (name, ia, is_enum, variants) = match item {
        syn::Item::Struct(s) => {
            let ia = attrs(&s.attrs);
            let f = sfields(&s.fields, &mut unsupported);
            defaults.push(field_defaults(&s.fields, &mut de_unsupported));
            distinct.push(field_distinct(&s.fields));
            (s.ident.to_string(), ia, false, vec![(s.ident.to_string(), f)])
        }
        syn::Item::Enum(e) => {
            let ia = attrs(&e.attrs);
            let mut vs = vec![];
            for v in &e.variants {
                let va = attrs(&v.attrs);
                unsupported.extend(va.unsupported.iter().cloned());
                let base = v.ident.to_string();
                let jname = match (&va.rename, &ia.rename_all) {
                    (Some(r), _) => r.clone(),
                    (None, Some(rule)) => rename_case(&base, rule).unwrap_or_else(|| {
                        unsupported.push(format!("rename_all = {rule}"));
                        base.clone()
                    }),
                    (None, None) => base.clone(),
                };
                de_unsupported.extend(va.de_unsupported.iter().cloned());
                if va.default {
                    de_unsupported.push("default on a variant".into());
                }
                defaults.push(field_defaults(&v.fields, &mut de_unsupported));
                distinct.push(field_distinct(&v.fields));
                vs.push((jname, sfields(&v.fields, &mut unsupported)));
            }
            (e.ident.to_string(), ia, true, vs)
        }
        _ => return None,
    };
    let attrs_item = match item {
        syn::Item::Struct(s) => &s.attrs,
        syn::Item::Enum(e) => &e.attrs,
        _ => unreachable!(),
    };
    unsupported.extend(ia.unsupported.iter().cloned());
    de_unsupported.extend(ia.de_unsupported.iter().cloned());
    if ia.default {
        de_unsupported.push("default on the container".into());
    }
    de_unsupported.sort();
    de_unsupported.dedup();
    if !is_enum && ia.rename_all.is_some() {
        unsupported.push("rename_all on a struct".into());
    }
    unsupported.sort();
    unsupported.dedup();
    Some((
        name,
        SerdeShape {
            serialize: derives(attrs_item, "Serialize"),
            deserialize: derives(attrs_item, "Deserialize"),
            try_from_string: ia.try_from_string,
            unsupported: if unsupported.is_empty() { None } else { Some(unsupported.join(", ")) },
            transparent: ia.transparent || ia.into_string,
            tag: ia.tag,
            untagged: ia.untagged,
            is_enum,
            variants,
            defaults,
            distinct,
            deny_unknown: ia.deny_unknown,
            de_unsupported: if de_unsupported.is_empty() { None } else { Some(de_unsupported.join(", ")) },
        },
    ))
}

fn s(text: &str) -> String {
    format!("lit(str(\"{}\"))", text.replace('\\', "\\\\").replace('"', "\\\""))
}
fn jcon(c: &str, args: &[String]) -> String {
    format!("con({JSON}, [], '{c}', [{}])", args.join(", "))
}
fn empty_obj() -> String {
    format!("ref(std.map.empty, [str, {JT}])")
}
fn insert(m: &str, k: &str, v: &str) -> String {
    format!("app(app(app(app(ref(std.map.insert, [str, {JT}]), cmp(str)), {m}), {}), {v})", s(k))
}
fn list(items: &[String]) -> String {
    let arr = items.iter().fold(format!("prim(arrEmpty({JT}), [])"), |acc, x| format!("prim(arrPush({JT}), [{acc}, {x}])"));
    jcon("JList", &[arr])
}

/// Set in a dependent crate's run (rule dependency-crate): its own prefix. Its types' functions are
/// written under `<prefix>.json`; every other type's function is the dependency's
/// (`strata.kernel.json`), called and not written again.
static OWN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The prefixes of the dependency crates other than the kernel, whose types' functions are in
/// `<prefix>.json` (the kernel's, and the specification's, are in `{J}`).
static DEPS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

/// In a dependent crate's run, the functions the dependency's `json.nl` defines (`$`-ids below
/// `strata.kernel.json`): a type of the dependency has a function only if it is one of these.
pub(crate) static EXTERNAL: std::sync::OnceLock<std::collections::BTreeSet<String>> = std::sync::OnceLock::new();

/// Sets the dependent crate's prefix and each dependency's prefix and `json.nl` text (once, before
/// `module`).
pub fn set_own(prefix: &str, dependencies: &[(String, String)]) {
    let _ = OWN.set(prefix.to_string());
    let _ = DEPS.set(dependencies.iter().map(|(p, _)| p.clone()).filter(|p| p != "strata.kernel").collect());
    let mut defined = std::collections::BTreeSet::new();
    for (p, text) in dependencies {
        let module = if p == "strata.kernel" { J.to_string() } else { format!("{p}.json") };
        for l in text.lines() {
            if let Some(n) = l.strip_prefix("def $").and_then(|l| l.split([' ', '(']).next()) {
                defined.insert(format!("{module}.{n}"));
            }
        }
    }
    let _ = EXTERNAL.set(defined);
}

/// The module this run writes.
pub(crate) fn own_module() -> String {
    OWN.get().map(|p| format!("{p}.json")).unwrap_or_else(|| J.to_string())
}

/// Whether a type's function is written by this run.
pub(crate) fn is_own(type_id: &str) -> bool {
    OWN.get().is_none_or(|p| type_id.starts_with(&format!("{p}.")))
}

pub fn fn_id(type_id: &str) -> String {
    for p in OWN.get().into_iter().chain(DEPS.get().into_iter().flatten()) {
        if let Some(rest) = type_id.strip_prefix(&format!("{p}.")) {
            return format!("{p}.json.{rest}");
        }
    }
    let rest = type_id.strip_prefix("strata.").unwrap_or(type_id);
    let rest = rest.strip_prefix("kernel.").unwrap_or(rest);
    format!("{J}.{rest}")
}

/// The encoders: a term of type `T -> Json` per Noema type (also the leaves of `text.rs`).
pub(crate) struct Enc<'a> {
    pub(crate) known: &'a BTreeMap<String, usize>,
}

impl Enc<'_> {
    /// The encoder of a Noema type, as a term of type `T -> Json`.
    pub(crate) fn fun(&self, ty: &str, env: &BTreeMap<String, String>) -> Result<String, String> {
        let ty = ty.trim();
        if let Some(f) = env.get(ty) {
            return Ok(f.clone());
        }
        let (head, args) = match ty.split_once('(') {
            Some((h, a)) => (h, split_top(&a[..a.len() - 1], ',').into_iter().map(|x| x.trim().to_string()).collect::<Vec<_>>()),
            None => (ty, vec![]),
        };
        let prim = |p: &str| format!("ref({J}.{p})");
        Ok(match (head, args.as_slice()) {
            ("str", []) => prim("str"),
            ("char", []) => prim("char"),
            ("bool", []) => prim("bool"),
            ("unit", []) => prim("unit"),
            ("int", []) => prim("int"),
            (w @ ("u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128"), []) => format!("ref({J}.{w})"),
            ("f32" | "f64", []) => return Err("a float (D2)".into()),
            ("array", [t]) => format!("app(ref({J}.array, [{t}]), {})", self.fun(t, env)?),
            ("option", [t]) => format!("app(ref({J}.option, [{t}]), {})", self.fun(t, env)?),
            ("set", [t]) => format!("app(ref({J}.set, [{t}]), {})", self.fun(t, env)?),
            ("map", [k, v]) => format!("app(app(ref({J}.map, [{k}, {v}]), {}), {})", self.fun(k, env)?, self.fun(v, env)?),
            ("tuple", ts) if (2..=5).contains(&ts.len()) => {
                let mut f = format!("ref({J}.tuple{}, [{}])", ts.len(), ts.join(", "));
                for t in ts {
                    f = format!("app({f}, {})", self.fun(t, env)?);
                }
                f
            }
            ("adt", [id, targs]) => {
                let targs: Vec<String> = split_top(targs.trim().trim_start_matches('[').trim_end_matches(']'), ',').into_iter().map(|x| x.trim().to_string()).collect();
                if id == JSON {
                    return Ok(prim("identity"));
                }
                if self.known.get(id.as_str()) != Some(&targs.len()) {
                    return Err(format!("{id} has no JSON encoder"));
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

/// A field to write into an object: its JSON name, when it is skipped, its encoder (of the option's
/// element for `Skip::None`), the variable holding it, and the test that skips it (`skip_test`).
pub(crate) type OField = (String, Skip, String, String, Option<String>);

/// An object from `fields` on top of `base`. Each step is bound to a name (`O1`, `O2`, ..), so a
/// skipped field's two arms share the object so far: written inline, the text would double with
/// every `Option` field.
fn object(base: String, fields: &[OField]) -> String {
    let mut binds = vec![format!("O0 is {base}")];
    for (i, (name, skip, enc, v, test)) in fields.iter().enumerate() {
        let prev = format!("O{i}");
        let step = match (skip, test) {
            (Skip::None, _) => format!("case({v}, [[] => {prev}, [X] => {}])", insert(&prev, name, &format!("app({enc}, X)"))),
            (_, Some(test)) => format!("( {test} -> {prev} ; {} )", insert(&prev, name, &format!("app({enc}, {v})"))),
            _ => insert(&prev, name, &format!("app({enc}, {v})")),
        };
        binds.push(format!("O{} is {step}", i + 1));
    }
    format!("({}, {})", binds.join(", "), jcon("JObject", &[format!("O{}", fields.len())]))
}

fn type_fn(t: &NlType, r: &SerdeShape, known: &BTreeMap<String, usize>) -> Result<String, String> {
    if !r.serialize {
        return Err("its Rust declaration derives no Serialize".into());
    }
    if let Some(u) = &r.unsupported {
        return Err(format!("the serde attributes {u}"));
    }
    if r.variants.len() != t.ctors.len() {
        return Err(format!("{} Rust variants, {} Noema constructors", r.variants.len(), t.ctors.len()));
    }
    let full = format!("{}.{}", t.module, t.name);
    let id = fn_id(&full);
    // A dependency's type is checked here too (its users need it known) but written by the dependency.
    let local = id.strip_prefix(&format!("{}.", own_module())).unwrap_or(&id);
    let pvars: Vec<String> = t.params.iter().map(|p| format!("E{p}")).collect();
    let env: BTreeMap<String, String> = t.params.iter().cloned().zip(pvars.iter().cloned()).collect();
    let self_ty = format!("adt({full}, [{}])", t.params.join(", "));
    let mut ty = format!("arrow({self_ty}, [], {JT})");
    for p in t.params.iter().rev() {
        ty = format!("arrow(arrow({p}, [], {JT}), [], {ty})");
    }
    let head = if t.params.is_empty() { format!("${local}") } else { format!("${local}({})", t.params.join(", ")) };
    let mut out = format!("def {head} :: {ty}.\n");
    let g = Enc { known };
    for ((cname, ftys), (jname, fields)) in t.ctors.iter().zip(&r.variants) {
        let fvars: Vec<String> = (1..=ftys.len()).map(|i| format!("F{i}")).collect();
        // Per field: the encoder, of the option's element where `None` is skipped.
        let mut encs = vec![];
        let skips: Vec<Skip> = match fields {
            SFields::Named(ns) if ns.len() == ftys.len() => ns.iter().map(|n| n.1).collect(),
            _ => vec![Skip::Never; ftys.len()],
        };
        let mut tests = vec![];
        for ((fty, skip), v) in ftys.iter().zip(&skips).zip(&fvars) {
            tests.push(skip_test(*skip, fty, v)?);
        }
        for (fty, skip) in ftys.iter().zip(&skips) {
            let fty = fty.trim();
            let enc_ty = if *skip == Skip::None {
                fty.strip_prefix("option(").and_then(|x| x.strip_suffix(')')).ok_or_else(|| format!("a skipped field of type {fty}"))?
            } else {
                fty
            };
            encs.push(g.fun(enc_ty, &env)?);
        }
        let shown: Vec<String> = encs.iter().zip(&fvars).map(|(e, v)| format!("app({e}, {v})")).collect();
        // The content of the variant (or the struct), as serde writes it untagged.
        let content = match fields {
            SFields::Unit if ftys.is_empty() => None,
            SFields::Named(ns) if ns.is_empty() && ftys.is_empty() => Some(jcon("JObject", &[empty_obj()])),
            SFields::Tuple(1) if ftys.len() == 1 => Some(shown[0].clone()),
            SFields::Tuple(n) if *n == ftys.len() && *n > 1 => Some(list(&shown)),
            SFields::Named(ns) if ns.len() == ftys.len() => {
                let fs: Vec<OField> =
                    ns.iter().zip(&encs).zip(&fvars).zip(&tests).map(|((((n, sk), e), v), te)| (n.clone(), *sk, e.clone(), v.clone(), te.clone())).collect();
                Some(object(empty_obj(), &fs))
            }
            other => return Err(format!("variant {jname} is {other:?} in Rust and has {} fields in Noema", ftys.len())),
        };
        let body = if r.transparent {
            if ftys.len() != 1 {
                return Err("a transparent type without exactly one field".into());
            }
            shown[0].clone()
        } else if !r.is_enum {
            content.unwrap_or_else(|| jcon("JNull", &[]))
        } else if let Some(tag) = &r.tag {
            match (fields, content) {
                (_, None) => jcon("JObject", &[insert(&empty_obj(), tag, &jcon("JStr", &[s(jname)]))]),
                (SFields::Named(ns), Some(_)) => {
                    let fs: Vec<OField> =
                        ns.iter().zip(&encs).zip(&fvars).zip(&tests).map(|((((n, sk), e), v), te)| (n.clone(), *sk, e.clone(), v.clone(), te.clone())).collect();
                    object(insert(&empty_obj(), tag, &jcon("JStr", &[s(jname)])), &fs)
                }
                (SFields::Tuple(1), Some(c)) => format!("app(app(app(ref({J}.tagged), {}), {}), {c})", s(tag), s(jname)),
                _ => return Err(format!("the internally tagged tuple variant {jname}")),
            }
        } else {
            match content {
                None => jcon("JStr", &[s(jname)]),
                Some(c) => jcon("JObject", &[insert(&empty_obj(), jname, &c)]),
            }
        };
        let mut args: Vec<String> = pvars.clone();
        args.push(format!("{cname}({})", fvars.join(", ")));
        out += &format!("${local}({}) := {body}.\n", args.join(", "));
    }
    Ok(out)
}

fn helpers() -> String {
    let num = |x: &str| jcon("JNum", &[format!("prim(strOfInt, [{x}])")]);
    let mut o = String::new();
    o += &format!("def $identity :: arrow({JT}, [], {JT}).\n$identity(V) := V.\n");
    o += &format!("def $str :: arrow(str, [], {JT}).\n$str(S) := {}.\n", jcon("JStr", &["S".into()]));
    o += &format!(
        "def $char :: arrow(char, [], {JT}).\n$char(C) := {}.\n",
        jcon("JStr", &["app(ref(std.unicode.encode), prim(arrPush(int), [prim(arrEmpty(int), []), app(ref(std.char.code), C)]))".into()])
    );
    o += &format!("def $bool :: arrow(bool, [], {JT}).\n$bool(B) := {}.\n", jcon("JBool", &["B".into()]));
    o += &format!("def $unit :: arrow(unit, [], {JT}).\n$unit(U) := {}.\n", jcon("JNull", &[]));
    o += &format!("def $int :: arrow(int, [], {JT}).\n$int(N) := {}.\n", num("N"));
    for w in ["u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128"] {
        o += &format!("def ${w} :: arrow({w}, [], {JT}).\n${w}(N) := {}.\n", num(&format!("prim(iToInt({w}), [N])")));
    }
    o += &format!(
        "def $array(A) :: arrow(arrow(A, [], {JT}), [], arrow(array(A), [], {JT})).\n$array(F, Xs) := {}.\n",
        jcon("JList", &[format!("prim(arrMap(A, {JT}), [Xs, F])")])
    );
    o += &format!(
        "def $set(A) :: arrow(arrow(A, [], {JT}), [], arrow(set(A), [], {JT})).\n$set(F, S) := {}.\n",
        jcon("JList", &[format!("prim(arrMap(A, {JT}), [app(ref(std.set.elements, [A]), S), F])")])
    );
    o += &format!(
        "def $option(A) :: arrow(arrow(A, [], {JT}), [], arrow(option(A), [], {JT})).\n$option(F, O) := case(O, [[] => {}, [X] => app(F, X)]).\n",
        jcon("JNull", &[])
    );
    // A map key: the text of a string, the decimal of a number; serde_json refuses any other key.
    o += &format!(
        "def $key :: arrow({JT}, [], str).\n$key(J) := case(J, [[] => fail(str, \"key must be a string\"), [B] => fail(str, \"key must be a string\"), [N] => N, [S] => S, [L] => fail(str, \"key must be a string\"), [M] => fail(str, \"key must be a string\")]).\n"
    );
    o += &format!(
        "def $map(K, V) :: arrow(arrow(K, [], {JT}), [], arrow(arrow(V, [], {JT}), [], arrow(map(K, V), [], {JT}))).\n$map(FK, FV, M) := {}.\n",
        jcon(
            "JObject",
            &[format!(
                "prim(arrFold(tuple(K, V), map(str, {JT})), [app(ref(std.map.entries, [K, V]), M), {}, fn(M1, Acc, map(str, {JT}), [], arrow(tuple(K, V), [], map(str, {JT})), fn(M2, E, tuple(K, V), [], map(str, {JT}), case(E, [[Q, W] => app(app(app(app(ref(std.map.insert, [str, {JT}]), cmp(str)), Acc), app(ref({J}.key), app(FK, Q))), app(FV, W))])))])",
                empty_obj()
            )]
        )
    );
    for n in 2..=5usize {
        let vs: Vec<String> = (1..=n).map(|i| format!("T{i}")).collect();
        let fs: Vec<String> = (1..=n).map(|i| format!("G{i}")).collect();
        let xs: Vec<String> = (1..=n).map(|i| format!("X{i}")).collect();
        let mut ty = format!("arrow(tuple({}), [], {JT})", vs.join(", "));
        for v in vs.iter().rev() {
            ty = format!("arrow(arrow({v}, [], {JT}), [], {ty})");
        }
        let items: Vec<String> = (0..n).map(|i| format!("app({}, {})", fs[i], xs[i])).collect();
        o += &format!("def $tuple{n}({}) :: {ty}.\n", vs.join(", "));
        o += &format!("$tuple{n}({}, P) := case(P, [[{}] => {}]).\n", fs.join(", "), xs.join(", "), list(&items));
    }
    // An internally tagged newtype variant: the tag joins the inner object.
    o += &format!(
        "def $tagged :: arrow(str, [], arrow(str, [], arrow({JT}, [], {JT}))).\n$tagged(Tag, Name, J) := case(J, [[] => fail({JT}, \"cannot serialize tagged newtype variant containing null\"), [B] => fail({JT}, \"cannot serialize tagged newtype variant\"), [N] => fail({JT}, \"cannot serialize tagged newtype variant\"), [S] => fail({JT}, \"cannot serialize tagged newtype variant\"), [L] => fail({JT}, \"cannot serialize tagged newtype variant\"), [M] => {}]).\n",
        jcon("JObject", &[format!("app(app(app(app(ref(std.map.insert, [str, {JT}]), cmp(str)), M), Tag), {})", jcon("JStr", &["Name".into()]))])
    );
    // serde_json's compact text, written into one byte array that is turned into a string once at
    // the end. The text is never built by appending strings: a string append copies both sides, so
    // a text built that way costs the square of its length (a 65537-character string reached the
    // runtime's 4 GiB allocation limit). Every byte appended to the accumulator `A` extends it in
    // place, as `A` is never shared. The escaping works on bytes: serde_json escapes only `"`, `\`
    // and bytes below 0x20, so every byte of a multi-byte character is copied as it is.
    let push = |a: &str, b: u8| format!("prim(arrPush(u8), [{a}, lit(u8({b}))])");
    let put = |a: &str, t: &str| format!("app(app(ref(std.array.concat, [u8]), {a}), app(ref(std.str.bytes), {t}))");
    let byte = "prim(strByteAt, [S, I])";
    let hex = |n: &str| format!("prim(iBin(add, u8), [{n}, ( prim(iCmp(lt, u8), [{n}, lit(u8(10))]) -> lit(u8(48)) ; lit(u8(87)) )])");
    let esc = |c: u8| push(&push("A1", 92), c);
    o += "def $escape_to :: arrow(array(u8), [], arrow(str, [], array(u8))).\n";
    o += &format!(
        "$escape_to(A, S) := prim(arrFold(int, array(u8)), [app(app(ref(std.array.range), lit(int(0))), prim(strByteLen, [S])), A, fn(E1, A1, array(u8), [], arrow(int, [], array(u8)), fn(E2, I, int, [], array(u8), (B is {byte}, ( prim(iCmp(eq, u8), [B, lit(u8(34))]) -> {} ; ( prim(iCmp(eq, u8), [B, lit(u8(92))]) -> {} ; ( prim(iCmp(eq, u8), [B, lit(u8(8))]) -> {} ; ( prim(iCmp(eq, u8), [B, lit(u8(12))]) -> {} ; ( prim(iCmp(eq, u8), [B, lit(u8(10))]) -> {} ; ( prim(iCmp(eq, u8), [B, lit(u8(13))]) -> {} ; ( prim(iCmp(eq, u8), [B, lit(u8(9))]) -> {} ; ( prim(iCmp(lt, u8), [B, lit(u8(32))]) -> prim(arrPush(u8), [prim(arrPush(u8), [{}, {}]), {}]) ; prim(arrPush(u8), [A1, B]) ) ) ) ) ) ) ) ))))]).\n",
        esc(34), esc(92), esc(98), esc(102), esc(110), esc(114), esc(116),
        push(&push(&push(&push("A1", 92), 117), 48), 48),
        hex("prim(iBin(shr, u8), [B, lit(u8(4))])"),
        hex("prim(iBin(and, u8), [B, lit(u8(15))])")
    );
    o += "def $escape :: arrow(str, [], str).\n";
    o += &format!("$escape(S) := prim(strOfBytes, [app(ref(std.unicode.bytes_of), app(app(ref({J}.escape_to), prim(arrEmpty(u8), [])), S))]).\n");
    // A list or an object: `open`, the items separated by commas, `close`. An item follows a comma
    // unless the accumulator still ends in `open` (no JSON value ends in `[` or `{`).
    let items = |xs: &str, elem: &str, open: u8, close: u8, f: &str| {
        let sep = format!("( prim(iCmp(eq, u8), [prim(arrGet(u8), [A1, prim(intSub, [prim(arrLen(u8), [A1]), lit(int(1))])]), lit(u8({open}))]) -> A1 ; {} )", push("A1", 44));
        push(
            &format!("prim(arrFold({elem}, array(u8)), [{xs}, {}, fn(L1, A1, array(u8), [], arrow({elem}, [], array(u8)), fn(L2, X, {elem}, [], array(u8), (A2 is {sep}, {f})))])", push("A", open)),
            close,
        )
    };
    o += &format!("def $text_to :: arrow({JT}, [], arrow(array(u8), [], array(u8))).\n");
    o += &format!(
        "$text_to(J, A) := case(J, [[] => {}, [B] => ( B -> {} ; {} ), [N] => {}, [S] => {}, [L] => {}, [M] => {}]).\n",
        put("A", "lit(str(\"null\"))"),
        put("A", "lit(str(\"true\"))"),
        put("A", "lit(str(\"false\"))"),
        put("A", "N"),
        push(&format!("app(app(ref({J}.escape_to), {}), S)", push("A", 34)), 34),
        items("L", JT, 91, 93, &format!("app(app(ref({J}.text_to), X), A2)")),
        items(
            &format!("app(ref(std.map.entries, [str, {JT}]), M)"),
            &format!("tuple(str, {JT})"),
            123,
            125,
            &format!("case(X, [[Q, W] => app(app(ref({J}.text_to), W), prim(arrPush(u8), [push_q, lit(u8(58))]))])")
                .replace("push_q", &push(&format!("app(app(ref({J}.escape_to), {}), Q)", push("A2", 34)), 34)),
        ),
    );
    o += &format!("def $text :: arrow({JT}, [], str).\n");
    o += &format!("$text(J) := prim(strOfBytes, [app(ref(std.unicode.bytes_of), app(app(ref({J}.text_to), J), prim(arrEmpty(u8), [])))]).\n");
    // serde_json::from_str::<Value>: noema-lang's std.json.parse (serde_json's own parser, step for
    // step) read into the specification's Json. An integer's text is its decimal, as serde_json's
    // Number prints it. A float's text is serde_json's float printing (owner decision D2: Noema's
    // `std.json.f64_text`, serde_json 1.0.154's zmij layout of ryu's shortest digits; a parsed
    // Value's float is finite, so `null` never arises here).
    let sv = "adt(std.json.Value, [])";
    o += &format!("def $of_std :: arrow({sv}, [], {JT}).\n");
    o += &format!(
        "$of_std(V) := case(V, [[] => con(strata.types.Json, [], 'JNull', []), [B] => con(strata.types.Json, [], 'JBool', [B]), [N] => case(N, [[U, _] => con(strata.types.Json, [], 'JNum', [prim(strOfInt, [prim(iToInt(u64), [U])])]), [I, _] => con(strata.types.Json, [], 'JNum', [prim(strOfInt, [prim(iToInt(i64), [I])])]), [F, _] => con(strata.types.Json, [], 'JNum', [app(ref(std.json.f64_text), F)])]), [S] => con(strata.types.Json, [], 'JStr', [S]), [L] => con(strata.types.Json, [], 'JList', [prim(arrMap({sv}, {JT}), [L, ref({J}.of_std)])]), [M] => con(strata.types.Json, [], 'JObject', [prim(arrFold(tuple(str, {sv}), map(str, {JT})), [app(ref(std.map.entries, [str, {sv}]), M), ref(std.map.empty, [str, {JT}]), fn(F1, Acc, map(str, {JT}), [], arrow(tuple(str, {sv}), [], map(str, {JT})), fn(F2, E, tuple(str, {sv}), [], map(str, {JT}), case(E, [[Q, W] => app(app(app(app(ref(std.map.insert, [str, {JT}]), cmp(str)), Acc), Q), app(ref({J}.of_std), W))])))])])]).\n"
    );
    // serde_json::from_str::<Value>(text), the error as its Display text.
    o += &format!("def $from_str :: arrow(str, [], adt(strata.types.Result, [{JT}, str])).\n");
    o += &format!(
        "$from_str(Text) := case(app(ref(std.json.parse), Text), [[V] => con(strata.types.Result, [{JT}, str], 'Ok', [app(ref({J}.of_std), V)]), [E] => con(strata.types.Result, [{JT}, str], 'Err', [app(ref(std.json.error_text), E)])]).\n"
    );
    o
}

/// The module's text and the types left without an encoder, with the reason.
/// Whether a JSON string decodes as the type (`serde_json::from_value::<T>(Value::String(text)).is_ok()`),
/// for the shapes that read a string: an externally tagged enum (one of its unit variants' names), a
/// `try_from = "String"` type with a model constructor (its `new` accepts the text), and a
/// transparent newtype of `str` (always). `None` for any other shape.
fn decodes_fn(t: &NlType, r: &SerdeShape, validators: &BTreeSet<String>) -> Option<String> {
    let full = format!("{}.{}", t.module, t.name);
    if !r.deserialize || r.unsupported.is_some() || !t.params.is_empty() {
        return None;
    }
    let id = format!("decodes.{}", fn_id(&full).strip_prefix(&format!("{}.", own_module())).unwrap_or_default());
    let head = format!("def ${id} :: arrow(str, [], bool).\n");
    let body = if r.is_enum && r.tag.is_none() {
        let names: Vec<&String> = r.variants.iter().filter(|(_, f)| *f == SFields::Unit).map(|(n, _)| n).collect();
        names.iter().fold("lit(bool(false))".to_string(), |acc, n| {
            format!("(app(app(eq(str), Text_), {}) -> lit(bool(true)) ; {acc})", s(n))
        })
    } else if !r.is_enum && r.try_from_string {
        if !validators.contains(&t.name) {
            return None;
        }
        let model = format!("strata.kernel.model.{}.new", t.name);
        format!("case(app(ref({model}), Text_), [[_] => lit(bool(true)), [_] => lit(bool(false))])")
    } else if !r.is_enum && r.transparent && t.ctors.len() == 1 && t.ctors[0].1.len() == 1 && t.ctors[0].1[0] == "str" {
        "lit(bool(true))".to_string()
    } else {
        return None;
    };
    Some(format!("{head}${id}(Text_) := {body}.\n"))
}

#[allow(clippy::type_complexity)]
pub fn module(
    types: &[NlType],
    rust: &BTreeMap<String, SerdeShape>,
    validators: &BTreeSet<String>,
) -> (String, Vec<(String, String)>, Vec<(String, String)>, Vec<(String, String)>, serde_json::Value) {
    let mut known: BTreeMap<String, usize> = types
        .iter()
        .filter(|t| rust.get(&format!("{}.{}", t.module, t.name)).is_some_and(|r| r.serialize))
        .filter(|t| is_own(&format!("{}.{}", t.module, t.name)) || EXTERNAL.get().is_some_and(|e| e.contains(&fn_id(&format!("{}.{}", t.module, t.name)))))
        .map(|t| (format!("{}.{}", t.module, t.name), t.params.len()))
        .collect();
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
            if full == UUID || full == JSON {
                continue;
            }
            let Some(r) = rust.get(&full) else { continue };
            if !known.contains_key(&full) {
                refused.entry(full).or_insert_with(|| "its Rust declaration derives no Serialize".into());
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
        out += &crate::de::helpers();
        out += "\n";
        out += &crate::text::helpers();
        out += "\n";
    }
    if uuid {
        out += &format!("def $types.Uuid :: arrow(adt({UUID}, []), [], {JT}).\n$types.Uuid(Uuid(V)) := {}.\n\n", jcon("JStr", &["V".into()]));
    }
    for (full, text) in &texts {
        if is_own(full) {
            out += text;
            out += "\n";
        }
    }
    // serde's decoding (rule deserialize-as-generated).
    // serde_json's direct text (rule serialize-text-as-generated).
    let (str_text, str_refused) = crate::text::module(types, rust, &known);
    out += &str_text;
    // serde's decoding (rule deserialize-as-generated).
    let (de_text, de_refused, de_shapes) = crate::de::module(types, rust);
    out += &de_text;
    for t in types {
        let full = format!("{}.{}", t.module, t.name);
        if !is_own(&full) {
            continue;
        }
        if let Some(text) = rust.get(&full).and_then(|r| decodes_fn(t, r, validators)) {
            out += &text;
            out += "\n";
        }
    }
    let refused = refused.into_iter().filter(|(k, _)| !texts.contains_key(k)).collect();
    (out, refused, de_refused, str_refused, de_shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug::nl_types;

    fn shapes(srcs: &[&str]) -> BTreeMap<String, SerdeShape> {
        srcs.iter()
            .map(|src| {
                let (n, s) = shape_of(&syn::parse_str(src).unwrap()).unwrap();
                (format!("strata.types.{n}"), s)
            })
            .collect()
    }

    #[test]
    fn a_string_decodes_by_the_types_shape() {
        let text = "module strata.types.\ntype $Kind :: Load() | BulkDelete() | Other(n: u32).\ntype $Name :: Name(v: str).\ntype $TeamId :: TeamId(v: str).\ntype $Wire :: Wire(n: u32).\n";
        let rust = shapes(&[
            "#[derive(Serialize, Deserialize)] #[serde(rename_all = \"kebab-case\")] enum Kind { Load, BulkDelete, Other(u32) }",
            "#[derive(Serialize, Deserialize)] #[serde(transparent)] struct Name(String);",
            "#[derive(Serialize, Deserialize)] #[serde(try_from = \"String\", into = \"String\")] struct TeamId(String);",
            "#[derive(Serialize, Deserialize)] struct Wire(u32);",
        ]);
        let validators: BTreeSet<String> = ["TeamId".to_string()].into();
        let (m, _, _, _, _) = module(&nl_types(text), &rust, &validators);
        assert!(m.contains("$decodes.types.Kind(Text_) := (app(app(eq(str), Text_), lit(str(\"bulk-delete\"))) -> lit(bool(true)) ; (app(app(eq(str), Text_), lit(str(\"load\"))) -> lit(bool(true)) ; lit(bool(false))))."), "{m}");
        assert!(m.contains("$decodes.types.Name(Text_) := lit(bool(true))."), "{m}");
        assert!(m.contains("$decodes.types.TeamId(Text_) := case(app(ref(strata.kernel.model.TeamId.new), Text_)"), "{m}");
        assert!(!m.contains("$decodes.types.Wire"), "{m}");
    }

    /// A raw identifier (`r#type`) is the JSON key `type`, as serde writes and reads it: the generator
    /// once kept the `r#`, so five types hashed differently from Rust.
    #[test]
    fn a_raw_identifier_is_named_without_its_prefix() {
        let text = "module strata.types.\ntype $Field :: Field(name: str, type: str).\n";
        let rust = shapes(&["#[derive(Serialize, Deserialize)] struct Field { name: String, r#type: String }"]);
        let (m, refused, de_refused, _, _) = module(&nl_types(text), &rust, &BTreeSet::new());
        assert!(refused.is_empty() && de_refused.is_empty(), "{refused:?} {de_refused:?}");
        assert!(m.contains("lit(str(\"type\"))"), "{m}");
        assert!(!m.contains("r#"), "{m}");
    }

    #[test]
    fn attributes_choose_the_encoding() {
        let text = "module strata.types.\ntype $Kind :: Load() | BulkDelete().\ntype $Row :: Row(id: str, note: option(str)).\ntype $Shape :: Circle(r: u32) | Dot().\n";
        let rust = shapes(&[
            "#[derive(Serialize)] #[serde(rename_all = \"kebab-case\")] enum Kind { Load, BulkDelete }",
            "#[derive(Serialize)] struct Row { #[serde(rename = \"row-id\")] id: String, #[serde(default, skip_serializing_if = \"Option::is_none\")] note: Option<String> }",
            "#[derive(Serialize)] #[serde(tag = \"type\")] enum Shape { Circle { r: u32 }, Dot }",
        ]);
        let (m, refused, _, _, _) = module(&nl_types(text), &rust, &BTreeSet::new());
        assert!(refused.is_empty(), "{refused:?}");
        assert!(m.contains("$types.Kind(BulkDelete()) := con(strata.types.Json, [], 'JStr', [lit(str(\"bulk-delete\"))])."));
        assert!(m.contains("lit(str(\"row-id\"))"));
        assert!(m.contains("case(F2, [[] => O1,"));
        assert!(m.contains("lit(str(\"type\"))), con(strata.types.Json, [], 'JStr', [lit(str(\"Dot\"))])"));
    }

    #[test]
    fn optional_fields_do_not_double_the_text() {
        let n = 40;
        let fields: Vec<String> = (0..n).map(|i| format!("f{i}: option(u8)")).collect();
        let text = format!("module strata.types.\ntype $Wide :: Wide({}).\n", fields.join(", "));
        let rust_fields: Vec<String> =
            (0..n).map(|i| format!("#[serde(default, skip_serializing_if = \"Option::is_none\")] f{i}: Option<u8>")).collect();
        let rust = shapes(&[&format!("#[derive(Serialize)] struct Wide {{ {} }}", rust_fields.join(", "))]);
        let (m, refused, _, _, _) = module(&nl_types(&text), &rust, &BTreeSet::new());
        assert!(refused.is_empty(), "{refused:?}");
        // Linear in the fields: each adds a bounded amount of text.
        assert!(m.len() < helpers().len() + crate::de::helpers().len() + crate::text::helpers().len() + 800 * n, "{} bytes", m.len());
    }

    #[test]
    fn the_direct_text_keeps_declaration_order() {
        // serde_json::to_string writes `b` before `a`; the sorted Json object would not.
        let text = "module strata.types.\ntype $P :: P(b: u8, a: option(u8)).\n";
        let rust = shapes(&["#[derive(Serialize)] struct P { b: u8, #[serde(skip_serializing_if = \"Option::is_none\")] a: Option<u8> }"]);
        let (m, refused, _, str_refused, _) = module(&nl_types(text), &rust, &BTreeSet::new());
        assert!(refused.is_empty() && str_refused.is_empty(), "{refused:?} {str_refused:?}");
        let w = m.split("def $str.types.P ").nth(1).expect("a writer for P");
        let (b, a) = (w.find("\\\"b\\\":").expect("b"), w.find("\\\"a\\\":").expect("a"));
        assert!(b < a, "{w}");
    }

    #[test]
    fn an_unknown_attribute_is_refused() {
        let text = "module strata.types.\ntype $A :: A(x: u32).\n";
        let rust = shapes(&["#[derive(Serialize)] #[serde(flatten)] struct A { x: u32 }"]);
        let (_, refused, _, _, _) = module(&nl_types(text), &rust, &BTreeSet::new());
        assert_eq!(refused.len(), 1);
        assert!(refused[0].1.contains("flatten"), "{refused:?}");
    }
}
