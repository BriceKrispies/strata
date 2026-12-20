//! What crosses the bridge when the plain conversions (`ToNm`/`OfNm`, module `bridge`) cannot carry
//! it (WG-7259, `docs/design/noema-swap-in.md`, "Borrowed results and generic parameters"):
//!
//! - **Borrowed results** (`&T`, `Option<&T>`, `&str`, `Vec<&T>`, `impl Iterator<Item = &T>`, ..):
//!   the Noema definition computes the *value* of the part the Rust returned; the bridge resolves it
//!   against the borrowed arguments. It enumerates the places of the arguments the result's lifetime
//!   names (`NmPlaces`: every field, element, key and value, through `Box`/`Arc`), and returns a
//!   reference to the first place whose value equals the Noema value (`PartialEq`), or, for `&str`,
//!   to the first occurrence of the text in a text of the arguments. A `'static` result is resolved
//!   against the constants and string literals its Rust body names. Each resolution is checked by
//!   construction: the bridge can only return a reference into an argument (or a constant), and only
//!   one whose value equals the Noema value; a value found nowhere is a panic naming the function's
//!   type, never a wrong reference. Equal places are interchangeable: a caller sees the same value,
//!   only pointer identity may differ (the crate compares no pointers).
//! - **Generic and `impl Trait` parameters**: crossed without knowing the type where the crossing
//!   does not depend on it: `impl Into<String>` / `AsRef<str>` / `ToString` through the conversion,
//!   an iterator collected into a `Vec` (rule iterator-as-array), `T: Serialize` as its JSON tree
//!   (rule serialize-as-json), and a type parameter the Noema definition holds abstract (no
//!   dictionary, never named in its equations, absent from its result) instantiated at `unit`: by
//!   parametricity the result is the same at every type, so one export (a generated companion
//!   definition, `<prefix>.nm_inst.<name>`) answers for every instantiation. A type parameter whose
//!   crossing depends on the type (a dictionary, a trait other crates implement) stays Rust with its
//!   reason: an unchanged signature offers no bound to dispatch on.
//!
//! The plan decides (`Cross`, written into the plan for each export); the generator applies it.

use std::collections::{BTreeMap, BTreeSet};

use quote::ToTokens;
use serde::{Deserialize, Serialize};

use crate::bridge::{Dir, Nl, Pairing, RustDecl};
use crate::Def;

/// How one export's values cross, where it is not the plain conversion.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Cross {
    /// By Rust input position (a receiver counts): how the argument crosses.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<usize, Arg>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Borrowed>,
    /// The companion definition the export names in place of the function's own (a monomorphic
    /// instance of a polymorphic definition).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<Instance>,
}

impl Cross {
    pub fn is_empty(&self) -> bool {
        self.args.is_empty() && self.result.is_none() && self.instance.is_none()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Arg {
    /// `impl Into<String>`: converted to `String` first.
    IntoString,
    /// `impl AsRef<str>`.
    AsRefStr,
    /// `impl ToString` / `impl Display`: its text.
    ToText,
    /// `impl Iterator<Item = X>` / `impl IntoIterator<Item = X>`: collected (rule iterator-as-array).
    Collect,
    /// `&T` or `T` with `T: Serialize` (rule serialize-as-json): its JSON tree.
    Json,
    /// A type parameter the Noema definition holds abstract: `unit` (parametricity).
    Parametric,
}

/// A borrowed result: the owned type read back from Noema (`shadow`), the types of the places it is
/// resolved against, and where those places are (`roots`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Borrowed {
    /// The result with each `&T` as `T`, `&str` as `String`, an owned part as `Own<T>`, and an
    /// iterator as a `Vec`.
    pub shadow: String,
    /// The Rust types of the places searched (`&T` leaves).
    pub places: Vec<String>,
    /// Whether a `&str` leaf is searched in the texts.
    pub text: bool,
    pub roots: Vec<Root>,
    /// The result is an `impl Iterator`: the resolved `Vec`'s `into_iter()`.
    pub iter: bool,
}

/// Where the places of a borrowed result are.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Root {
    /// An expression of type `&'a X` (an argument, a field of a borrowing argument, a constant).
    Ref(String),
    /// An expression of type `Option<&'a X>`.
    Opt(String),
    /// A collected iterator parameter: its items, each a `&'a X`.
    Items(String),
    /// A string literal of the Rust body (a `'static` text).
    Lit(String),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Instance {
    /// The companion definition's id.
    pub id: String,
    /// Its text, a module of its own (`swap.py` commits it before the emission).
    pub nl: String,
}

/// What the plan knows of a function beyond its signature.
pub struct Ctx<'a> {
    /// The crate's `.nl` texts (a definition's equations, for parametricity).
    pub texts: &'a [String],
    /// The module prefix (`strata.kernel`).
    pub prefix: &'a str,
    /// The constants and statics the function's Rust body names: (path from the crate root, type).
    pub statics: Vec<(String, syn::Type)>,
}

type Why = (String, String);

fn borrowed_why(r: impl Into<String>) -> Why {
    ("borrowed-result".to_string(), r.into())
}

fn generic_why(r: impl Into<String>) -> Why {
    ("generic".to_string(), r.into())
}

fn text_of(t: &impl ToTokens) -> String {
    t.to_token_stream().to_string()
}

/// Whether a Rust type holds a reference or a lifetime.
pub fn borrows(t: &syn::Type) -> bool {
    let s = text_of(t);
    s.contains('&') || s.contains('\'')
}

/// The last segment of a path type: its name and type arguments.
fn segment(t: &syn::Type) -> Option<(String, Vec<syn::Type>, bool)> {
    let syn::Type::Path(p) = t else { return None };
    if p.qself.is_some() {
        return None;
    }
    let seg = p.path.segments.last()?;
    let (mut tys, mut lifetimes) = (vec![], false);
    if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
        for g in &a.args {
            match g {
                syn::GenericArgument::Type(t) => tys.push(t.clone()),
                syn::GenericArgument::Lifetime(_) => lifetimes = true,
                _ => {}
            }
        }
    }
    Some((seg.ident.to_string(), tys, lifetimes))
}

/// The `Item` type of `impl Iterator<Item = X>` / `impl IntoIterator<Item = X>` (other bounds, such
/// as `Clone`, are allowed).
fn iterator_item(bounds: &syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>) -> Option<syn::Type> {
    for b in bounds {
        let syn::TypeParamBound::Trait(t) = b else { continue };
        let seg = t.path.segments.last()?;
        if seg.ident != "Iterator" && seg.ident != "IntoIterator" && seg.ident != "DoubleEndedIterator" && seg.ident != "ExactSizeIterator" {
            continue;
        }
        if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
            for g in &a.args {
                if let syn::GenericArgument::AssocType(at) = g {
                    if at.ident == "Item" {
                        return Some(at.ty.clone());
                    }
                }
            }
        }
    }
    None
}

/// The single trait of an `impl Trait` parameter (marker traits aside), with its generic argument
/// text: `Into<String>` gives ("Into", "String").
fn impl_trait(bounds: &syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>) -> Vec<(String, String)> {
    bounds
        .iter()
        .filter_map(|b| match b {
            syn::TypeParamBound::Trait(t) => t.path.segments.last().map(|s| {
                let arg = match &s.arguments {
                    syn::PathArguments::AngleBracketed(a) => a.args.iter().map(text_of).collect::<Vec<_>>().join(","),
                    _ => String::new(),
                };
                (s.ident.to_string(), arg.replace(' ', ""))
            }),
            _ => None,
        })
        .filter(|(n, _)| !matches!(n.as_str(), "Clone" | "Copy" | "Send" | "Sync" | "Debug" | "Sized"))
        .collect()
}

// ------------------------------------------------------------------------------------------------
// Generic and `impl Trait` parameters

/// The equations of a definition, as written in the texts (`$name(..) := ..` lines of its module).
fn equations(texts: &[String], id: &str) -> Vec<String> {
    let (module, name) = id.rsplit_once('.').unwrap_or(("", id));
    let mut out = vec![];
    for text in texts {
        let mut here = String::new();
        for line in text.lines() {
            if let Some(m) = line.strip_prefix("module ") {
                here = m.trim().trim_end_matches('.').to_string();
            } else if here == module && line.starts_with(&format!("${name}(")) {
                out.push(line.to_string());
            }
        }
    }
    out
}

/// The definition's type as written (`def $x(TT) :: T.`): its type variables and its type text.
fn def_type(texts: &[String], id: &str) -> Option<(Vec<String>, String)> {
    let (module, name) = id.rsplit_once('.').unwrap_or(("", id));
    for text in texts {
        let mut here = String::new();
        for line in text.lines() {
            if let Some(m) = line.strip_prefix("module ") {
                here = m.trim().trim_end_matches('.').to_string();
            } else if here == module {
                let Some(rest) = line.strip_prefix(&format!("def ${name}")) else { continue };
                let (vars, ty) = if let Some(r) = rest.strip_prefix('(') {
                    let (v, t) = r.split_once(')')?;
                    (v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(), t)
                } else {
                    (vec![], rest)
                };
                let ty = ty.trim().strip_prefix("::")?.trim().trim_end_matches('.').to_string();
                return Some((vars, ty));
            }
        }
    }
    None
}

/// Whether `word` occurs in `text` as a whole word.
fn names(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    let w = word.len();
    let is_id = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut at = 0;
    while let Some(k) = text[at..].find(word) {
        let s = at + k;
        let before = s == 0 || !is_id(b[s - 1]);
        let after = s + w >= b.len() || !is_id(b[s + w]);
        if before && after {
            return true;
        }
        at = s + w;
    }
    false
}

/// `word` replaced by `with` wherever it occurs as a whole word.
fn replace_word(text: &str, word: &str, with: &str) -> String {
    let b = text.as_bytes();
    let is_id = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = String::new();
    let mut at = 0;
    while let Some(k) = text[at..].find(word) {
        let s = at + k;
        let e = s + word.len();
        out += &text[at..s];
        if (s == 0 || !is_id(b[s - 1])) && (e >= b.len() || !is_id(b[e])) {
            out += with;
        } else {
            out += word;
        }
        at = e;
    }
    out + &text[at..]
}

/// How each type parameter of a generic function crosses, by Rust name; and the companion
/// definition when one is instantiated at `unit`. Refuses with the precise reason.
pub fn generics(d: &Def, sig: &syn::Signature, ctx: &Ctx, export_name: &str) -> Result<(BTreeMap<String, Arg>, Option<Instance>), Why> {
    let mut by_name: BTreeMap<String, Arg> = BTreeMap::new();
    let mut parametric: Vec<String> = vec![];
    let out_text = match &sig.output {
        syn::ReturnType::Default => String::new(),
        syn::ReturnType::Type(_, t) => text_of(t),
    };
    for g in &sig.generics.params {
        let syn::GenericParam::Type(tp) = g else { continue };
        let name = tp.ident.to_string();
        let mut bounds: Vec<syn::TypeParamBound> = tp.bounds.iter().cloned().collect();
        if let Some(w) = &sig.generics.where_clause {
            for pred in &w.predicates {
                if let syn::WherePredicate::Type(pt) = pred {
                    if text_of(&pt.bounded_ty) == name {
                        bounds.extend(pt.bounds.iter().cloned());
                    }
                }
            }
        }
        let traits: Vec<String> = bounds
            .iter()
            .filter_map(|b| match b {
                syn::TypeParamBound::Trait(t) => t.path.segments.last().map(|s| s.ident.to_string()),
                _ => None,
            })
            .collect();
        if d.rules.contains("single-impl-bound") && !traits.iter().all(|t| matches!(t.as_str(), "Clone" | "Copy" | "Send" | "Sync" | "Debug" | "Sized")) {
            let shown: Vec<String> = bounds.iter().map(text_of).collect();
            return Err(generic_why(format!(
                "`{name}: {}` (rule single-impl-bound): its Noema definition is specialised to the crate's one impl, but other crates may implement the trait and an unchanged signature offers no bound to dispatch on, so no export can answer for every `{name}`",
                shown.join(" + ")
            )));
        }
        if names(&out_text, &name) {
            return Err(generic_why(format!("the type parameter `{name}` is in the result: Noema exports monomorphic instances, and an unchanged signature offers no bound to dispatch on")));
        }
        let marker = |t: &str| matches!(t, "Clone" | "Copy" | "Send" | "Sync" | "Debug" | "Sized" | "Hash" | "Eq" | "PartialEq");
        if traits.iter().any(|t| t == "Serialize") && traits.iter().all(|t| t == "Serialize" || t == "Sized" || marker(t)) && d.rules.contains("serialize-as-json") {
            by_name.insert(name, Arg::Json);
            continue;
        }
        let tv = format!("T{name}");
        if traits.iter().all(|t| marker(t)) && d.tvars.contains(&tv) {
            parametric.push(name);
            continue;
        }
        let shown: Vec<String> = bounds.iter().map(text_of).collect();
        if d.rules.contains("single-impl-bound") {
            return Err(generic_why(format!(
                "`{name}: {}` (rule single-impl-bound): its Noema definition is specialised to the crate's one impl, but an unchanged signature offers no way to tell that impl from another crate's, so no export can answer for every `{name}`",
                shown.join(" + ")
            )));
        }
        return Err(generic_why(format!(
            "`{name}: {}`: its crossing depends on the type (a dictionary or a trait the bridge cannot dispatch on with the signature unchanged)",
            shown.join(" + ")
        )));
    }
    if parametric.is_empty() {
        if !d.tvars.is_empty() {
            return Err(generic_why(format!("Noema type variables {} without a Rust type parameter", d.tvars.join(", "))));
        }
        return Ok((by_name, None));
    }
    // Parametricity: the definition may not inspect a value of the variable. It names no operation
    // at the variable (every polymorphic operation and lambda is written with its type), and the
    // variable is not in its result.
    let (vars, ty) = def_type(ctx.texts, &d.id).ok_or_else(|| generic_why("no Noema declaration of the definition"))?;
    if vars.len() != parametric.len() || parametric.iter().any(|p| !vars.contains(&format!("T{p}"))) {
        return Err(generic_why(format!("the Noema type variables ({}) are not the parameters held abstract ({})", vars.join(", "), parametric.join(", "))));
    }
    let eqs = equations(ctx.texts, &d.id);
    if eqs.is_empty() {
        return Err(generic_why("the Noema definition has no equation"));
    }
    for v in &vars {
        if let Some(e) = eqs.iter().find(|e| names(e, v)) {
            return Err(generic_why(format!("its Noema equations name the type variable {v} (`{}`): the definition may depend on the type", e.chars().take(120).collect::<String>())));
        }
    }
    let ret_text = ty.rsplit("[], ").next().unwrap_or("");
    if vars.iter().any(|v| names(ret_text, v)) {
        return Err(generic_why("the Noema result names a type variable"));
    }
    let mut mono = ty.clone();
    for v in &vars {
        mono = replace_word(&mono, v, "unit");
    }
    let arity = d.params.len();
    let module = format!("{}.nm_inst", ctx.prefix);
    let params: Vec<String> = (0..arity).map(|k| format!("A{k}")).collect();
    let mut call = format!("ref({}, [{}])", d.id, vars.iter().map(|_| "unit").collect::<Vec<_>>().join(", "));
    for p in &params {
        call = format!("app({call}, {p})");
    }
    let nl = format!(
        "module {module}.\n\ndef ${export_name} :: {mono}.\n${export_name}({}) := {call}.\nnote ${export_name} :: doc(\"generated by noema/skeleton (bridge): {} at unit for every type parameter it holds abstract (parametricity; docs/design/noema-swap-in.md)\").\n",
        params.join(", "),
        d.id
    );
    for p in parametric {
        by_name.insert(p, Arg::Parametric);
    }
    Ok((by_name, Some(Instance { id: format!("{module}.{export_name}"), nl })))
}

/// How one parameter crosses when its type is an `impl Trait` or a type parameter (`None`: the
/// plain conversion). Checks the pairing itself.
pub fn param(p: &Pairing, ty: &syn::Type, n: &Nl, generic: &BTreeMap<String, Arg>) -> Result<Option<Arg>, Why> {
    let inner = match ty {
        syn::Type::Reference(r) if r.mutability.is_none() => &*r.elem,
        t => t,
    };
    if let syn::Type::Path(tp) = inner {
        if let Some(id) = tp.path.get_ident() {
            if let Some(a) = generic.get(&id.to_string()) {
                return match (a, n) {
                    (Arg::Json, Nl::Adt(j, _)) if j == "strata.types.Json" => Ok(Some(Arg::Json)),
                    (Arg::Parametric, Nl::Name(_)) => Ok(Some(Arg::Parametric)),
                    _ => Err(generic_why(format!("the type parameter `{id}` against the Noema type {n:?}"))),
                };
            }
        }
    }
    let syn::Type::ImplTrait(it) = ty else {
        if text_of(ty).contains("impl ") {
            return Err(generic_why(format!("an `impl Trait` inside a parameter type (`{}`)", text_of(ty))));
        }
        return Ok(None);
    };
    if let Some(item) = iterator_item(&it.bounds) {
        let Nl::Array(e) = n else { return Err(generic_why(format!("an iterator parameter against the Noema type {n:?}"))) };
        p.pair(&item, e, Dir::To).map_err(|e| ("type".to_string(), format!("an iterator's item: {e}")))?;
        return Ok(Some(Arg::Collect));
    }
    let traits = impl_trait(&it.bounds);
    let is_str = *n == Nl::Name("str".into());
    match traits.as_slice() {
        [(t, a)] if t == "Into" && a == "String" && is_str => Ok(Some(Arg::IntoString)),
        [(t, a)] if t == "AsRef" && a == "str" && is_str => Ok(Some(Arg::AsRefStr)),
        [(t, _)] if (t == "ToString" || t == "Display") && is_str => Ok(Some(Arg::ToText)),
        _ => Err(generic_why(format!("an `impl Trait` parameter the bridge cannot convert (`{}`)", text_of(ty)))),
    }
}

/// The argument expression of a parameter that crosses by `a` (`n` its Rust name).
pub fn arg_expr(a: &Arg, n: &str) -> String {
    match a {
        Arg::IntoString => format!("crate::nm_bridge::to(&Into::<String>::into({n}))"),
        Arg::AsRefStr => format!("crate::nm_bridge::to(AsRef::<str>::as_ref(&{n}))"),
        Arg::ToText => format!("crate::nm_bridge::to(&ToString::to_string(&{n}))"),
        Arg::Collect => format!("crate::nm_bridge::to(&{n})"),
        Arg::Json => format!("crate::nm_bridge::to(&crate::nm_bridge::json_of(&{n}))"),
        Arg::Parametric => "crate::nm_bridge::to(&())".to_string(),
    }
}

/// The statements before the call for a parameter that crosses by `a`.
pub fn arg_pre(a: &Arg, n: &str) -> String {
    match a {
        // Collected once: the items are both the argument and, for a borrowed result, its places.
        Arg::Collect => format!("let {n}: Vec<_> = {n}.into_iter().collect();\n"),
        // The value is not looked at (parametricity).
        Arg::Parametric => format!("let _ = &{n};\n"),
        _ => String::new(),
    }
}

// ------------------------------------------------------------------------------------------------
// Borrowed results

/// A lifetime a borrowed result names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Lt {
    Elided,
    Static,
    Named(String),
}

fn lt_of(l: &Option<syn::Lifetime>) -> Lt {
    match l {
        None => Lt::Elided,
        Some(l) if l.ident == "_" => Lt::Elided,
        Some(l) if l.ident == "static" => Lt::Static,
        Some(l) => Lt::Named(l.ident.to_string()),
    }
}

struct Shape {
    /// The owned type paired with the Noema result.
    pair: String,
    /// The owned type read back (owned parts as `Own<T>`).
    code: String,
    places: BTreeSet<String>,
    text: bool,
    lifetimes: BTreeSet<Lt>,
    /// Place leaves: (Rust type, for the `PartialEq` check).
    leaves: Vec<syn::Type>,
}

fn shape(t: &syn::Type, s: &mut Shape) -> Result<(String, String), Why> {
    match t {
        syn::Type::Paren(p) => shape(&p.elem, s),
        syn::Type::Group(g) => shape(&g.elem, s),
        syn::Type::Reference(r) => {
            if r.mutability.is_some() {
                return Err(borrowed_why("borrowed: a `&mut` result"));
            }
            s.lifetimes.insert(lt_of(&r.lifetime));
            match &*r.elem {
                syn::Type::Path(p) if p.path.is_ident("str") => {
                    s.text = true;
                    Ok(("String".into(), "String".into()))
                }
                syn::Type::Slice(_) => Err(borrowed_why(format!("borrowed: a slice result (`{}`): a slice is no place of a value", text_of(t)))),
                e if borrows(e) => Err(borrowed_why(format!("borrowed: a reference to a type that borrows (`{}`)", text_of(t)))),
                e @ syn::Type::Path(_) => {
                    let et = text_of(e);
                    s.places.insert(et.clone());
                    s.leaves.push(e.clone());
                    Ok((et.clone(), et))
                }
                _ => Err(borrowed_why(format!("borrowed: a reference to `{}`", text_of(&r.elem)))),
            }
        }
        syn::Type::Tuple(tt) if !tt.elems.is_empty() => {
            let (mut a, mut b) = (vec![], vec![]);
            for e in &tt.elems {
                let (x, y) = shape(e, s)?;
                a.push(x);
                b.push(y);
            }
            Ok((format!("({},)", a.join(", ")), format!("({},)", b.join(", "))))
        }
        t if !borrows(t) => {
            let x = text_of(t);
            Ok((x.clone(), format!("crate::nm_bridge::Own<{x}>")))
        }
        syn::Type::Path(_) => {
            let (name, args, lifetimes) = segment(t).ok_or_else(|| borrowed_why(format!("borrowed: the result `{}`", text_of(t))))?;
            if lifetimes {
                return Err(borrowed_why(format!("borrowed: a struct holding borrows (`{}`)", text_of(t))));
            }
            match (name.as_str(), args.len()) {
                ("Option" | "Vec" | "BTreeSet", 1) => {
                    let (a, b) = shape(&args[0], s)?;
                    Ok((format!("{name}<{a}>"), format!("{name}<{b}>")))
                }
                ("Result", 2) => {
                    let (a, b) = shape(&args[0], s)?;
                    let (c, e) = shape(&args[1], s)?;
                    Ok((format!("Result<{a}, {c}>"), format!("Result<{b}, {e}>")))
                }
                _ => Err(borrowed_why(format!("borrowed: a `{name}` holding borrows (`{}`)", text_of(t)))),
            }
        }
        _ => Err(borrowed_why(format!("borrowed: the result `{}`", text_of(t)))),
    }
}

/// Whether a Rust declaration derives `PartialEq`.
fn derives(item: &syn::Item, tr: &str) -> bool {
    let attrs = match item {
        syn::Item::Struct(s) => &s.attrs,
        syn::Item::Enum(e) => &e.attrs,
        _ => return false,
    };
    attrs.iter().any(|a| a.path().is_ident("derive") && text_of(&a.meta).split(|c: char| !c.is_alphanumeric()).any(|w| w == tr))
}

/// Whether the places of a leaf type compare with `==` as their values do.
fn comparable(t: &syn::Type, rust: &BTreeMap<String, RustDecl>, aliases: &BTreeMap<String, syn::Type>) -> Result<(), String> {
    let Some((name, args, _)) = segment(t) else { return Err(format!("`{}`", text_of(t))) };
    match name.as_str() {
        "Box" | "Arc" | "Rc" | "Option" | "Vec" | "BTreeSet" if args.len() == 1 => comparable(&args[0], rust, aliases),
        "BTreeMap" if args.len() == 2 => comparable(&args[0], rust, aliases).and(comparable(&args[1], rust, aliases)),
        "String" | "bool" | "char" | "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128" | "usize" | "isize" | "Value" | "Uuid" => Ok(()),
        _ => {
            if let Some(a) = aliases.get(&name) {
                return comparable(a, rust, aliases);
            }
            let found: Vec<&RustDecl> = rust.values().filter(|d| crate::bridge::item_name(&d.item).as_deref() == Some(name.as_str())).collect();
            if found.is_empty() {
                return Err(format!("no declaration of `{name}`"));
            }
            if found.iter().all(|d| derives(&d.item, "PartialEq")) {
                Ok(())
            } else {
                Err(format!("`{name}` does not derive PartialEq"))
            }
        }
    }
}

/// The places a parameter (or the receiver) of type `ty`, written `expr`, holds at the result's
/// lifetime: a reference is a root; a struct holding references gives its reference fields.
fn roots_of(expr: &str, ty: &syn::Type, collected: bool, rust: &BTreeMap<String, RustDecl>) -> Result<Vec<Root>, String> {
    if collected {
        return Ok(vec![Root::Items(expr.to_string())]);
    }
    match ty {
        syn::Type::Reference(r) => match segment(&r.elem) {
            Some((name, _, true)) => fields_of(expr, &name, rust),
            _ => Ok(vec![Root::Ref(expr.to_string())]),
        },
        t => match segment(t) {
            Some((name, args, false)) if name == "Option" && args.len() == 1 && matches!(args[0], syn::Type::Reference(_)) => Ok(vec![Root::Opt(expr.to_string())]),
            Some((name, _, true)) => fields_of(expr, &name, rust),
            _ => Err(format!("`{expr}: {}` holds no place", text_of(ty))),
        },
    }
}

/// The reference fields of a borrowing struct (`Lookup<'a> { tenant: &'a TenantState, .. }`).
fn fields_of(expr: &str, name: &str, rust: &BTreeMap<String, RustDecl>) -> Result<Vec<Root>, String> {
    let found: Vec<&RustDecl> = rust
        .values()
        .filter(|d| matches!(&d.item, syn::Item::Struct(s) if s.ident == name && s.generics.lifetimes().next().is_some()))
        .collect();
    let [d] = found.as_slice() else { return Err(format!("the borrowing type `{name}` ({} declarations)", found.len())) };
    let syn::Item::Struct(s) = &d.item else { unreachable!() };
    let mut out = vec![];
    for f in &s.fields {
        let Some(id) = &f.ident else { return Err(format!("`{name}` has unnamed fields")) };
        match &f.ty {
            syn::Type::Reference(r) if r.mutability.is_none() && !borrows(&r.elem) => out.push(Root::Ref(format!("{expr}.{id}"))),
            _ => {}
        }
    }
    if out.is_empty() {
        return Err(format!("`{name}` holds no reference field"));
    }
    Ok(out)
}

/// The constants a `'static` result is resolved against: those whose type is made of texts and
/// arrays of texts (a reference to one is promoted to `'static`).
fn static_text(t: &syn::Type) -> bool {
    match t {
        syn::Type::Reference(r) => matches!(&*r.elem, syn::Type::Path(p) if p.path.is_ident("str")) || static_text(&r.elem),
        syn::Type::Array(a) => static_text(&a.elem),
        syn::Type::Slice(s) => static_text(&s.elem),
        _ => false,
    }
}

/// The string literals of a body.
fn literals(b: &syn::Block) -> BTreeSet<String> {
    struct V(BTreeSet<String>);
    impl<'ast> syn::visit::Visit<'ast> for V {
        fn visit_lit_str(&mut self, l: &'ast syn::LitStr) {
            self.0.insert(l.value());
        }
        fn visit_macro(&mut self, m: &'ast syn::Macro) {
            // Literals inside macros (`format!`) are format strings, not results.
            let _ = m;
        }
    }
    let mut v = V(BTreeSet::new());
    syn::visit::visit_block(&mut v, b);
    v.0
}

/// The borrowed result of a function: how it is read back and resolved. Refuses with the precise
/// reason (class `borrowed-result`, or `type` when the owned form does not convert).
pub fn borrowed(p: &Pairing, d: &Def, sig: &syn::Signature, out: &syn::Type, ret: &Nl, ctx: &Ctx, collected: &BTreeSet<usize>) -> Result<Borrowed, Why> {
    let (iter, inner) = match out {
        syn::Type::ImplTrait(it) => match iterator_item(&it.bounds) {
            Some(item) => (true, item),
            None => return Err(borrowed_why(format!("borrowed: an `impl Trait` result that is no iterator (`{}`)", text_of(out)))),
        },
        t if text_of(t).contains("impl ") => return Err(borrowed_why(format!("borrowed: an `impl Trait` inside the result (`{}`)", text_of(t)))),
        t => (false, t.clone()),
    };
    let mut s = Shape { pair: String::new(), code: String::new(), places: BTreeSet::new(), text: false, lifetimes: BTreeSet::new(), leaves: vec![] };
    let (pair, code) = shape(&inner, &mut s)?;
    (s.pair, s.code) = if iter { (format!("Vec<{pair}>"), format!("Vec<{code}>")) } else { (pair, code) };
    let pair_ty: syn::Type = syn::parse_str(&s.pair).map_err(|e| borrowed_why(format!("borrowed: the owned form `{}`: {e}", s.pair)))?;
    p.pair(&pair_ty, ret, Dir::Of).map_err(|e| ("type".to_string(), format!("result (owned form `{}`): {e}", s.pair)))?;
    for leaf in &s.leaves {
        comparable(leaf, p.rust, p.aliases).map_err(|e| borrowed_why(format!("borrowed: a place of `{}` cannot be compared with the Noema value: {e}", text_of(leaf))))?;
    }
    // The roots: the arguments (or constants) each lifetime of the result names.
    let self_ty = d.self_rust.as_ref();
    let mut roots: Vec<Root> = vec![];
    let inputs: Vec<(String, syn::Type, bool)> = sig
        .inputs
        .iter()
        .enumerate()
        .filter_map(|(k, i)| match i {
            syn::FnArg::Receiver(r) => {
                let st = self_ty?.clone();
                Some(("self".to_string(), if r.reference.is_some() { syn::Type::Reference(syn::parse_quote!(& #st)) } else { st }, false))
            }
            syn::FnArg::Typed(pt) => match &*pt.pat {
                syn::Pat::Ident(pi) => Some((pi.ident.to_string(), (*pt.ty).clone(), collected.contains(&k))),
                _ => None,
            },
        })
        .collect();
    let receiver_ref = sig.inputs.iter().any(|i| matches!(i, syn::FnArg::Receiver(r) if r.reference.is_some()));
    for lt in &s.lifetimes {
        let chosen: Vec<&(String, syn::Type, bool)> = match lt {
            Lt::Static => {
                for (path, _) in ctx.statics.iter().filter(|(_, t)| static_text(t)) {
                    roots.push(Root::Ref(format!("&{path}")));
                }
                if let Some(b) = &d.body {
                    for l in literals(b) {
                        roots.push(Root::Lit(l));
                    }
                }
                if !roots.iter().any(|r| matches!(r, Root::Lit(_)) || matches!(r, Root::Ref(x) if x.starts_with('&'))) {
                    return Err(borrowed_why("borrowed: a 'static result whose body names no text constant or literal to resolve it against"));
                }
                continue;
            }
            Lt::Elided if receiver_ref => inputs.iter().filter(|(n, _, _)| n == "self").collect(),
            Lt::Elided => {
                let with: Vec<&(String, syn::Type, bool)> = inputs.iter().filter(|(_, t, _)| borrows(t)).collect();
                if with.len() != 1 {
                    return Err(borrowed_why(format!("borrowed: an elided result lifetime with {} borrowed inputs", with.len())));
                }
                with
            }
            Lt::Named(l) => {
                let tick = format!("'{l}");
                inputs
                    .iter()
                    .filter(|(n, t, _)| {
                        let tt = text_of(t).replace("' ", "'");
                        names_lifetime(&tt, &tick) || (n == "self" && self_ty.is_some_and(|st| names_lifetime(&text_of(st).replace("' ", "'"), &tick)))
                    })
                    .collect()
            }
        };
        if chosen.is_empty() {
            return Err(borrowed_why(format!("borrowed: no argument holds the result's lifetime {lt:?}")));
        }
        for (n, t, c) in chosen {
            // A receiver whose type holds the lifetime (`impl<'a> Lookup<'a>`): its reference fields.
            let t2: syn::Type = if n == "self" {
                match (t, self_ty) {
                    (syn::Type::Reference(_), Some(st)) if segment(st).is_some_and(|x| x.2) => st.clone(),
                    _ => t.clone(),
                }
            } else {
                t.clone()
            };
            roots.extend(roots_of(n, &t2, *c, p.rust).map_err(|e| borrowed_why(format!("borrowed: {e}")))?);
        }
    }
    roots.sort();
    roots.dedup();
    Ok(Borrowed { shadow: s.code, places: s.places.into_iter().collect(), text: s.text, roots, iter })
}

fn names_lifetime(text: &str, tick: &str) -> bool {
    let b = text.as_bytes();
    let mut at = 0;
    while let Some(k) = text[at..].find(tick) {
        let e = at + k + tick.len();
        if e >= b.len() || !(b[e].is_ascii_alphanumeric() || b[e] == b'_') {
            return true;
        }
        at = e;
    }
    false
}

/// The statements and the tail expression that resolve the call's result `r` (a variable holding
/// the emitted value) against the result's places.
pub fn resolve_tail(b: &Borrowed, r: &str) -> String {
    let mut s = String::new();
    let types: Vec<String> = b.places.iter().map(|t| format!("std::any::TypeId::of::<{t}>()")).collect();
    s += &format!("let mut places = crate::nm_bridge::Places::new(vec![{}], {});\n", types.join(", "), b.text);
    for root in &b.roots {
        s += &match root {
            Root::Ref(e) => format!("places.add({e});\n"),
            Root::Opt(e) => format!("if let Some(x) = {e} {{\nplaces.add(x);\n}}\n"),
            Root::Items(e) => format!("for x in &{e} {{\nplaces.add(*x);\n}}\n"),
            Root::Lit(l) => format!("places.add({});\n", text_of(&syn::LitStr::new(l, proc_macro2::Span::call_site()))),
        };
    }
    // An iterator result names the resolved Vec: `.into_iter()` alone does not tell the compiler
    // which type to resolve into (E0282, `definitions::uniques`).
    s += &format!("crate::nm_bridge::resolve::<{}, _, {}>(&mut places, {r}){}\n", b.shadow, if b.iter { "Vec<_>" } else { "_" }, if b.iter { ".into_iter()" } else { "" });
    s
}

// ------------------------------------------------------------------------------------------------
// The bridge's part: places, resolution and the parameter conversions

/// The fixed part of the bridge for borrowed results and generic parameters.
pub fn prelude() -> String {
    r#"
/// A part of a result Noema computed by value, read back as it is (rule: the bridge resolves only the
/// borrowed parts of a result).
pub(crate) struct Own<T>(pub T);

impl<T: OfNm<N>, N> OfNm<N> for Own<T> {
    fn of_nm(n: &N) -> Self {
        Own(T::of_nm(n))
    }
}

/// A value's JSON tree (rule serialize-as-json), as `serde_json::to_value` gives it.
pub(crate) fn json_of<T: serde::Serialize + ?Sized>(x: &T) -> serde_json::Value {
    serde_json::to_value(x).unwrap_or_else(|e| panic!("kernel values serialise to JSON: {e}"))
}

/// The places of the arguments a borrowed result may point into (docs/design/noema-swap-in.md,
/// "Borrowed results"): every place of one of the wanted types, and every text, in the order a
/// walk of the arguments meets them.
pub(crate) struct Places<'a> {
    want: Vec<std::any::TypeId>,
    texts: bool,
    any: Vec<&'a dyn std::any::Any>,
    text: Vec<&'a str>,
    /// Where the last resolution was found: a result's parts usually come in the arguments' order.
    at: usize,
    text_at: usize,
}

impl<'a> Places<'a> {
    pub(crate) fn new(want: Vec<std::any::TypeId>, texts: bool) -> Self {
        Places { want, texts, any: vec![], text: vec![], at: 0, text_at: 0 }
    }

    /// Adds the places of a root: an argument the result borrows from.
    pub(crate) fn add<X: NmPlaces + ?Sized>(&mut self, x: &'a X) {
        x.nm_places(self);
    }

    /// A place (called by `NmPlaces`).
    pub(crate) fn place<T: std::any::Any>(&mut self, x: &'a T) {
        if self.want.contains(&std::any::TypeId::of::<T>()) {
            self.any.push(x);
        }
    }

    /// A text place (called by `NmPlaces`).
    pub(crate) fn text(&mut self, x: &'a str) {
        if self.texts {
            self.text.push(x);
        }
    }

    /// The first place of type `T`, from where the last one was found, whose value is `want`.
    pub(crate) fn find<T: std::any::Any + PartialEq>(&mut self, want: &T) -> &'a T {
        let n = self.any.len();
        for k in 0..n {
            let i = (self.at + k) % n;
            if let Some(x) = self.any[i].downcast_ref::<T>() {
                if x == want {
                    self.at = i + 1;
                    return x;
                }
            }
        }
        unresolved(std::any::type_name::<T>())
    }

    /// The first occurrence of `want` in a text of the arguments.
    pub(crate) fn find_text(&mut self, want: &str) -> &'a str {
        if want.is_empty() {
            return "";
        }
        let n = self.text.len();
        for k in 0..n {
            let i = (self.text_at + k) % n;
            let t: &'a str = self.text[i];
            if let Some(at) = t.find(want) {
                self.text_at = i;
                return &t[at..at + want.len()];
            }
        }
        unresolved("str")
    }
}

fn unresolved(what: &str) -> ! {
    panic!("the bridge found no place of type {what} in the arguments whose value is the Noema result: the Noema definition returned a value the Rust could not have borrowed")
}

/// Every place of a value: itself, then its fields, elements, keys and values.
pub(crate) trait NmPlaces {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>);
}

macro_rules! leaf_places {
    ($($t:ty),*) => { $(
        impl NmPlaces for $t {
            fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
                c.place(self);
            }
        }
    )* };
}
leaf_places!(bool, char, u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64, usize, isize, (), uuid::Uuid);

impl NmPlaces for str {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.text(self);
    }
}
impl NmPlaces for &str {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.text(self);
    }
}
impl<T: NmPlaces> NmPlaces for &[T] {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        for x in self.iter() {
            x.nm_places(c);
        }
    }
}
impl NmPlaces for String {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        c.text(self);
    }
}
impl<T: NmPlaces + ?Sized + 'static> NmPlaces for Box<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        (**self).nm_places(c);
    }
}
impl<T: NmPlaces + ?Sized + 'static> NmPlaces for Arc<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        (**self).nm_places(c);
    }
}
impl<T: NmPlaces + ?Sized + 'static> NmPlaces for Rc<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        (**self).nm_places(c);
    }
}
impl<T: NmPlaces + 'static> NmPlaces for Option<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        if let Some(x) = self {
            x.nm_places(c);
        }
    }
}
impl<T: NmPlaces> NmPlaces for [T] {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        for x in self {
            x.nm_places(c);
        }
    }
}
impl<T: NmPlaces + 'static, const K: usize> NmPlaces for [T; K] {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        for x in self {
            x.nm_places(c);
        }
    }
}
impl<T: NmPlaces + 'static> NmPlaces for Vec<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        for x in self {
            x.nm_places(c);
        }
    }
}
impl<T: NmPlaces + 'static> NmPlaces for VecDeque<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        for x in self {
            x.nm_places(c);
        }
    }
}
impl<T: NmPlaces + 'static> NmPlaces for BTreeSet<T> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        for x in self {
            x.nm_places(c);
        }
    }
}
impl<K: NmPlaces + 'static, V: NmPlaces + 'static> NmPlaces for BTreeMap<K, V> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        for (k, v) in self {
            k.nm_places(c);
            v.nm_places(c);
        }
    }
}
macro_rules! tuple_places {
    ($(($($v:ident $i:tt),*)),*) => { $(
        impl<$($v: NmPlaces + 'static),*> NmPlaces for ($($v,)*) {
            fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
                c.place(self);
                $(self.$i.nm_places(c);)*
            }
        }
    )* };
}
tuple_places!((A 0, B 1), (A 0, B 1, C 2), (A 0, B 1, C 2, D 3), (A 0, B 1, C 2, D 3, E 4), (A 0, B 1, C 2, D 3, E 4, F 5));
impl NmPlaces for serde_json::Value {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        match self {
            serde_json::Value::String(s) => s.nm_places(c),
            serde_json::Value::Array(xs) => xs.nm_places(c),
            serde_json::Value::Object(m) => m.nm_places(c),
            _ => {}
        }
    }
}
impl NmPlaces for serde_json::Map<String, serde_json::Value> {
    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {
        c.place(self);
        for (k, v) in self {
            k.nm_places(c);
            v.nm_places(c);
        }
    }
}

/// A result read back owned (`S`, the shadow) resolved into the borrowed result the Rust returns.
pub(crate) trait Resolve<'a, S>: Sized {
    fn resolve(s: S, c: &mut Places<'a>) -> Self;
}
impl<'a, T: std::any::Any + PartialEq> Resolve<'a, T> for &'a T {
    fn resolve(s: T, c: &mut Places<'a>) -> Self {
        c.find(&s)
    }
}
impl<'a> Resolve<'a, String> for &'a str {
    fn resolve(s: String, c: &mut Places<'a>) -> Self {
        c.find_text(&s)
    }
}
impl<'a, T> Resolve<'a, Own<T>> for T {
    fn resolve(s: Own<T>, _: &mut Places<'a>) -> Self {
        s.0
    }
}
impl<'a, S, R: Resolve<'a, S>> Resolve<'a, Option<S>> for Option<R> {
    fn resolve(s: Option<S>, c: &mut Places<'a>) -> Self {
        s.map(|x| R::resolve(x, c))
    }
}
impl<'a, S, R: Resolve<'a, S>, F, E: Resolve<'a, F>> Resolve<'a, Result<S, F>> for Result<R, E> {
    fn resolve(s: Result<S, F>, c: &mut Places<'a>) -> Self {
        match s {
            Ok(x) => Ok(R::resolve(x, c)),
            Err(x) => Err(E::resolve(x, c)),
        }
    }
}
impl<'a, S, R: Resolve<'a, S>> Resolve<'a, Vec<S>> for Vec<R> {
    fn resolve(s: Vec<S>, c: &mut Places<'a>) -> Self {
        s.into_iter().map(|x| R::resolve(x, c)).collect()
    }
}
impl<'a, S, R: Resolve<'a, S> + Ord> Resolve<'a, BTreeSet<S>> for BTreeSet<R> {
    fn resolve(s: BTreeSet<S>, c: &mut Places<'a>) -> Self {
        s.into_iter().map(|x| R::resolve(x, c)).collect()
    }
}
impl<'a, S0, S1, R0: Resolve<'a, S0>, R1: Resolve<'a, S1>> Resolve<'a, (S0, S1)> for (R0, R1) {
    fn resolve(s: (S0, S1), c: &mut Places<'a>) -> Self {
        (R0::resolve(s.0, c), R1::resolve(s.1, c))
    }
}
impl<'a, S0, S1, S2, R0: Resolve<'a, S0>, R1: Resolve<'a, S1>, R2: Resolve<'a, S2>> Resolve<'a, (S0, S1, S2)> for (R0, R1, R2) {
    fn resolve(s: (S0, S1, S2), c: &mut Places<'a>) -> Self {
        (R0::resolve(s.0, c), R1::resolve(s.1, c), R2::resolve(s.2, c))
    }
}

/// Reads the emitted value back owned (`S`) and resolves it against the places.
pub(crate) fn resolve<'a, S: OfNm<N>, N, R: Resolve<'a, S>>(c: &mut Places<'a>, n: &N) -> R {
    R::resolve(S::of_nm(n), c)
}
"#
    .to_string()
}

/// `NmPlaces` for a declared type the bridge converts into Noema (not one that borrows).
pub fn places_impl(rd: &RustDecl) -> Option<String> {
    let generics = match &rd.item {
        syn::Item::Struct(s) => &s.generics,
        syn::Item::Enum(e) => &e.generics,
        _ => return None,
    };
    if !generics.params.is_empty() {
        return None;
    }
    let path = &rd.path;
    let mut arms = vec![];
    let item_fields: Vec<(String, &syn::Fields)> = match &rd.item {
        syn::Item::Struct(s) => vec![(path.clone(), &s.fields)],
        syn::Item::Enum(e) => e.variants.iter().map(|v| (format!("{path}::{}", v.ident), &v.fields)).collect(),
        _ => unreachable!(),
    };
    for (head, fields) in item_fields {
        let vars: Vec<String> = (0..fields.len()).map(|k| format!("x{k}")).collect();
        let pat = match fields {
            syn::Fields::Named(n) => format!("{head} {{ {} }}", n.named.iter().zip(&vars).map(|(f, v)| format!("{}: {v}", f.ident.as_ref().unwrap())).collect::<Vec<_>>().join(", ")),
            syn::Fields::Unnamed(_) => format!("{head}({})", vars.join(", ")),
            syn::Fields::Unit => head.clone(),
        };
        let visits: Vec<String> = vars.iter().map(|v| format!("{v}.nm_places(c);")).collect();
        arms.push(format!("{pat} => {{ {} }}", visits.join(" ")));
    }
    Some(format!(
        "impl NmPlaces for {path} {{\n    fn nm_places<'a>(&'a self, c: &mut Places<'a>) {{\n        c.place(self);\n        #[allow(unreachable_patterns)]\n        match self {{ {} }}\n    }}\n}}\n",
        arms.join(", ")
    ))
}

/// The constants and statics a definition's Rust body names (call-graph edges to them), by their
/// path from the crate root, with their types.
pub fn statics_of(i: usize, defs: &[Def], edges: &[Vec<usize>]) -> Vec<(String, syn::Type)> {
    let mut out = vec![];
    for &j in &edges[i] {
        let c = &defs[j];
        if (c.kind == "const" || c.kind == "static") && !c.file.starts_with("../") && !c.module.starts_with("model_core") {
            // A text or an array of texts (its Noema type): a reference to it is promoted to `'static`.
            if c.ret == "str" || c.ret == "array(str)" {
                out.push((format!("crate::{}", c.rust.trim_start_matches(':')), syn::parse_quote!(&'static str)));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge::{convertible, nl_decls, sig_problem};

    const NL: &str = "module strata.types.\ntype $Schema :: Schema(ui: map(str, adt($El, [])), name: str).\ntype $El :: El(id: str, n: u64).\ntype $State :: State(n: u64).\ntype $Cov :: Cov(n: u64).\n";

    fn rust() -> BTreeMap<String, RustDecl> {
        let mut rs = BTreeMap::new();
        for src in [
            "#[derive(Debug, Clone, PartialEq)] pub struct Schema { pub ui: BTreeMap<String, El>, pub name: String }",
            "#[derive(Debug, Clone, PartialEq)] pub struct El { pub id: String, pub n: u64 }",
            "#[derive(Debug, Clone)] pub struct State { pub n: u64 }",
            "#[derive(Debug, Clone)] pub struct Cov { pub n: u64 }",
            "pub struct Lookup<'a> { pub tenant: &'a State, pub coverage: &'a Cov }",
        ] {
            let item: syn::Item = syn::parse_str(src).unwrap();
            let name = crate::bridge::item_name(&item).unwrap();
            rs.insert(format!("strata.types.{name}"), RustDecl { path: format!("t::{name}"), item, open: Ok(()) });
        }
        rs
    }

    fn def(src: &str, params: &[&str], ret: &str, tvars: &[&str], rules: &[&str], self_rust: Option<&str>) -> Def {
        let f: syn::ItemFn = syn::parse_str(src).unwrap();
        Def {
            id: "strata.kernel.m.f".into(),
            module: "m".into(),
            file: "src/m.rs".into(),
            line: 1,
            end_line: 1,
            rust: "m::f".into(),
            kind: "fn",
            tvars: tvars.iter().map(|s| s.to_string()).collect(),
            params: params.iter().map(|t| ("X".to_string(), t.to_string())).collect(),
            ret: ret.into(),
            rules: rules.iter().map(|s| s.to_string()).collect(),
            doc: String::new(),
            body: Some((*f.block).clone()),
            owner: None,
            rust_name: "f".into(),
            rust_params: vec![],
            rust_param_tys: vec![],
            sig: Some(f.sig.clone()),
            self_rust: self_rust.map(|s| syn::parse_str(s).unwrap()),
            public: true,
            trait_impl: false,
            trait_own: false,
        }
    }

    /// The plan's verdict on a function (with `texts` as the crate's `.nl`).
    fn verdict(d: &Def, texts: &[String], statics: Vec<(String, syn::Type)>) -> Result<Cross, (String, String)> {
        let nl = nl_decls(&[NL.to_string()]);
        let rs = rust();
        let aliases = BTreeMap::new();
        let c = convertible(&nl, &rs, &aliases);
        let p = Pairing { nl: &nl, rust: &rs, aliases: &aliases, assume_to: c.to, assume_of: c.of };
        let cx = Ctx { texts, prefix: "strata.kernel", statics };
        sig_problem(&p, d, &cx, "m__f")
    }

    #[test]
    fn a_reference_into_an_argument_is_resolved_against_its_places() {
        let d = def("pub fn element<'a>(schema: &'a Schema, id: &str) -> Option<&'a El> { None }", &["adt(strata.types.Schema, [])", "str"], "option(adt(strata.types.El, []))", &[], &[], None);
        let c = verdict(&d, &[], vec![]).expect("a borrowed result swaps");
        let b = c.result.unwrap();
        assert_eq!(b.shadow, "Option<El>");
        assert_eq!(b.places, vec!["El".to_string()]);
        assert_eq!(b.roots, vec![Root::Ref("schema".into())]);
        let tail = resolve_tail(&b, "&r");
        assert!(tail.contains("places.add(schema);") && tail.contains("resolve::<Option<El>, _, _>(&mut places, &r)"), "{tail}");
        // Without the capability the result is refused: a place that cannot be compared is.
        let d2 = def("pub fn state<'a>(l: &'a State) -> &'a State { l }", &["adt(strata.types.State, [])"], "adt(strata.types.State, [])", &[], &[], None);
        let e = verdict(&d2, &[], vec![]).unwrap_err();
        assert!(e.0 == "borrowed-result" && e.1.contains("PartialEq"), "{e:?}");
    }

    #[test]
    fn an_elided_text_borrows_from_the_one_borrowed_argument() {
        let d = def("pub fn named(schema: &Schema) -> Option<&str> { None }", &["adt(strata.types.Schema, [])"], "option(str)", &[], &[], None);
        let b = verdict(&d, &[], vec![]).unwrap().result.unwrap();
        assert!(b.text && b.places.is_empty());
        assert_eq!(b.shadow, "Option<String>");
        assert_eq!(b.roots, vec![Root::Ref("schema".into())]);
    }

    #[test]
    fn an_iterator_result_is_a_resolved_vec_and_owned_parts_are_read_back() {
        let d = def("pub fn els(schema: &Schema) -> impl Iterator<Item = (&String, &El)> { todo!() }", &["adt(strata.types.Schema, [])"], "array(tuple(str, adt(strata.types.El, [])))", &[], &[], None);
        let b = verdict(&d, &[], vec![]).unwrap().result.unwrap();
        assert!(b.iter);
        assert_eq!(b.shadow, "Vec<(String, El,)>");
        assert!(resolve_tail(&b, "&r").contains("resolve::<Vec<(String, El,)>, _, Vec<_>>(&mut places, &r).into_iter()"), "{}", resolve_tail(&b, "&r"));
        let d = def("pub fn pairs(schema: &Schema) -> Vec<(&El, bool)> { todo!() }", &["adt(strata.types.Schema, [])"], "array(tuple(adt(strata.types.El, []), bool))", &[], &[], None);
        let b = verdict(&d, &[], vec![]).unwrap().result.unwrap();
        assert_eq!(b.shadow, "Vec<(El, crate::nm_bridge::Own<bool>,)>");
    }

    #[test]
    fn a_borrowing_receiver_gives_its_reference_fields() {
        let d = def("pub fn tenant(&self) -> Option<&'a El> { None }", &["adt(strata.types.Schema, [])"], "option(adt(strata.types.El, []))", &[], &[], Some("Lookup<'a>"));
        // The receiver's Noema type does not matter here: Lookup converts into Noema only.
        let mut d = d;
        d.sig = Some(syn::parse_str::<syn::ImplItemFn>("pub fn tenant(&self) -> Option<&'a El> { None }").unwrap().sig);
        let nl = nl_decls(&[NL.to_string()]);
        let rs = rust();
        let aliases = BTreeMap::new();
        let c = convertible(&nl, &rs, &aliases);
        let p = Pairing { nl: &nl, rust: &rs, aliases: &aliases, assume_to: c.to, assume_of: c.of };
        let cx = Ctx { texts: &[], prefix: "strata.kernel", statics: vec![] };
        let out: syn::Type = syn::parse_str("Option<&'a El>").unwrap();
        let ret = crate::bridge::parse_nl("option(adt(strata.types.El, []))", "").unwrap();
        let b = borrowed(&p, &d, d.sig.as_ref().unwrap(), &out, &ret, &cx, &BTreeSet::new()).unwrap();
        assert_eq!(b.roots, vec![Root::Ref("self.coverage".into()), Root::Ref("self.tenant".into())]);
    }

    #[test]
    fn a_static_text_is_resolved_against_the_literals_and_text_constants_of_its_body() {
        let d = def("pub fn as_str(k: u64) -> &'static str { match k { 0 => \"zero\", _ => PREFIX } }", &["u64"], "str", &[], &[], None);
        let b = verdict(&d, &[], vec![("crate::m::PREFIX".into(), syn::parse_quote!(&'static str))]).unwrap().result.unwrap();
        assert_eq!(b.roots, vec![Root::Ref("&crate::m::PREFIX".into()), Root::Lit("zero".into())]);
        assert!(resolve_tail(&b, "&r").contains("places.add(\"zero\");"));
        // A slice is no place of a value: refused by name.
        let d = def("pub fn outs(k: u64) -> &'static [&'static str] { &[] }", &["u64"], "array(str)", &[], &[], None);
        let e = verdict(&d, &[], vec![]).unwrap_err();
        assert!(e.1.contains("slice"), "{e:?}");
    }

    #[test]
    fn conversion_and_iterator_parameters_cross_through_their_traits() {
        let d = def("pub fn new(rule: impl Into<String>, els: impl IntoIterator<Item = &'a El> + Clone) -> u64 { 0 }", &["str", "array(adt(strata.types.El, []))"], "u64", &[], &[], None);
        let c = verdict(&d, &[], vec![]).unwrap();
        assert_eq!(c.args, BTreeMap::from([(0, Arg::IntoString), (1, Arg::Collect)]));
        let body = crate::bridge::body(&d, "m__f", None, Some(&c), &crate::bridge::Names::of("nmk"));
        assert!(body.contains("let els: Vec<_> = els.into_iter().collect();"), "{body}");
        assert!(body.contains("to(&Into::<String>::into(rule))"), "{body}");
        // A borrowed result over a collected iterator borrows from its items.
        let d = def("pub fn due<'a>(els: impl Iterator<Item = &'a El>) -> Vec<&'a El> { vec![] }", &["array(adt(strata.types.El, []))"], "array(adt(strata.types.El, []))", &[], &[], None);
        let c = verdict(&d, &[], vec![]).unwrap();
        assert_eq!(c.result.unwrap().roots, vec![Root::Items("els".into())]);
    }

    #[test]
    fn a_type_parameter_held_abstract_is_instantiated_at_unit() {
        let texts = vec!["module strata.kernel.m.\n\ndef $f(TT) :: arrow(adt(strata.types.Schema, []), [], arrow(TT, [], u64)).\n$f(S, X) := lit(u64(0)).\n".to_string()];
        let d = def("pub fn f<T: std::fmt::Debug>(schema: &Schema, x: &T) -> u64 { 0 }", &["adt(strata.types.Schema, [])", "TT"], "u64", &["TT"], &[], None);
        let c = verdict(&d, &texts, vec![]).unwrap();
        assert_eq!(c.args, BTreeMap::from([(1, Arg::Parametric)]));
        let inst = c.instance.unwrap();
        assert_eq!(inst.id, "strata.kernel.nm_inst.m__f");
        assert!(inst.nl.contains("def $m__f :: arrow(adt(strata.types.Schema, []), [], arrow(unit, [], u64))."), "{}", inst.nl);
        assert!(inst.nl.contains("$m__f(A0, A1) := app(app(ref(strata.kernel.m.f, [unit]), A0), A1)."), "{}", inst.nl);
        // An equation that names the variable may depend on the type: refused.
        let texts = vec!["module strata.kernel.m.\n\ndef $f(TT) :: arrow(adt(strata.types.Schema, []), [], arrow(TT, [], u64)).\n$f(S, X) := app(ref(g, [TT]), X).\n".to_string()];
        let e = verdict(&d, &texts, vec![]).unwrap_err();
        assert!(e.0 == "generic" && e.1.contains("name the type variable"), "{e:?}");
        // A bound the crossing depends on: refused.
        let d = def("pub fn f<T: Ord>(schema: &Schema, x: &T) -> u64 { 0 }", &["adt(strata.types.Schema, [])", "TT"], "u64", &["TT"], &[], None);
        assert_eq!(verdict(&d, &texts, vec![]).unwrap_err().0, "generic");
    }

    #[test]
    fn a_serialisable_parameter_crosses_as_its_json_tree() {
        let d = def("pub fn hash_of<T: Serialize>(value: &T) -> String { String::new() }", &["adt(strata.types.Json, [])"], "str", &[], &["serialize-as-json"], None);
        let nlx = nl_decls(&[NL.to_string()]);
        let rs = rust();
        let aliases = BTreeMap::new();
        let c = convertible(&nlx, &rs, &aliases);
        let p = Pairing { nl: &nlx, rust: &rs, aliases: &aliases, assume_to: c.to, assume_of: c.of };
        let cx = Ctx { texts: &[], prefix: "strata.kernel", statics: vec![] };
        let c = sig_problem(&p, &d, &cx, "m__f").unwrap();
        assert_eq!(c.args, BTreeMap::from([(0, Arg::Json)]));
        assert!(crate::bridge::body(&d, "m__f", None, Some(&c), &crate::bridge::Names::of("nmk")).contains("crate::nm_bridge::json_of(&value)"));
    }

    #[test]
    fn a_declared_type_lists_its_places() {
        let rs = rust();
        let i = places_impl(&rs["strata.types.Schema"]).unwrap();
        assert!(i.contains("t::Schema { ui: x0, name: x1 } => { x0.nm_places(c); x1.nm_places(c); }"), "{i}");
        assert!(places_impl(&rs["strata.types.Lookup"]).is_none());
    }
}
