//! `--bridge-plan` / `--bridge-generate`: the bridge between a crate's Rust and the Rust Noema emits
//! from its translation (WG-7259, `docs/design/noema-swap-in.md`).
//!
//! The skeleton already pairs every Rust type of the crate with its Noema type. The bridge uses that
//! pairing at the crate's public boundary:
//!
//! - **Plan.** Which public functions and methods are swapped: those whose Noema definition is filled
//!   and reaches no hole, whose Rust signature the bridge can convert (no closures; a borrowed result
//!   or a generic parameter crosses as module `crossing` says, or names its reason), whose Rust reaches no planted defect (`planted-bugs`) that a planted Noema
//!   definition does not carry, that is not held (`held.json`, a stopgap), and that no function
//!   staying Rust calls (rule `boundary-at-the-edge`: Rust that stays Rust never calls into Noema, so a
//!   value is converted only where a caller outside the crate hands it over). Every public function
//!   left Rust is listed with its reason. The plan is the export list of `noema-emit-app --library`.
//! - **Planted defects.** A planted definition (`<nl-dir>/planted/*.nl`) replaces a definition of the
//!   translation whose Rust body plants a defect (`cfg(feature = "planted-bugs")`), at the same type,
//!   and names the crate's switch for it. A swapped function whose Noema definition reaches one is
//!   marked with the switch; it is also emitted from a store holding the planted definitions (crates
//!   `nmkp_*`), and its body calls that emission while the switch is on.
//! - **Generate.** From the emission's `interface.txt` (each type instance's code name and program
//!   type) and its crates (each type's emitted shape), one conversion each way per type instance:
//!   traits `ToNm<N>` and `OfNm<N>`, implemented structurally for the Rust containers and per instance
//!   for each emitted type: a record's fields by the names of its Noema declaration, a sum's
//!   constructors by position. Then each swapped function's body is rewritten to convert its arguments,
//!   call `nm_export_<name>` and convert the result back, writing each `&mut` argument back from the
//!   threaded result as the skeleton threads it (rule `mut-threading`). Signatures do not change.
//!
//! A type is convertible when its Noema and Rust declarations have the same shape and every field is
//! convertible; this is a greatest fixed point (types are recursive). A type the bridge cannot convert
//! is named in the plan with its reason, and so is every function whose signature needs it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use quote::ToTokens;
use serde::Serialize;

use crate::{Def, Module};

// ------------------------------------------------------------------------------------------------
// Noema types

/// A Noema type as written in a declaration or signature.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nl {
    /// A base type (`int`, `str`, `u64`, `unit`, `ordering`, `bytes`, ..) or a type variable.
    Name(String),
    Array(Box<Nl>),
    Option(Box<Nl>),
    Map(Box<Nl>, Box<Nl>),
    Set(Box<Nl>),
    Tuple(Vec<Nl>),
    Adt(String, Vec<Nl>),
    /// A function type: never converted.
    Arrow,
}

struct P<'a> {
    s: &'a [u8],
    i: usize,
    module: &'a str,
}

impl P<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.i < self.s.len() && self.s[self.i] == c {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn word(&mut self) -> String {
        self.ws();
        let st = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_alphanumeric() || matches!(self.s[self.i], b'_' | b'.' | b'$')) {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[st..self.i]).into_owned()
    }
    fn list(&mut self, close: u8) -> Result<Vec<Nl>, String> {
        let mut out = vec![];
        if self.eat(close) {
            return Ok(out);
        }
        loop {
            out.push(self.ty()?);
            if self.eat(close) {
                return Ok(out);
            }
            if !self.eat(b',') {
                return Err(format!("expected , at {}", self.i));
            }
        }
    }
    fn ty(&mut self) -> Result<Nl, String> {
        let w = self.word();
        if w.is_empty() {
            return Err(format!("expected a type at {}", self.i));
        }
        if !self.eat(b'(') {
            return Ok(Nl::Name(w));
        }
        let ty = match w.as_str() {
            "adt" => {
                let id = self.word();
                let id = match id.strip_prefix('$') {
                    Some(rest) => format!("{}.{rest}", self.module),
                    None => id,
                };
                if !self.eat(b',') || !self.eat(b'[') {
                    return Err("adt without its arguments".into());
                }
                let args = self.list(b']')?;
                if !self.eat(b')') {
                    return Err("adt not closed".into());
                }
                return Ok(Nl::Adt(id, args));
            }
            // `arrow(A, [effects], B)`: a function type, never converted; its effect list is not a type.
            "arrow" => {
                let mut depth = 1;
                while self.i < self.s.len() && depth > 0 {
                    match self.s[self.i] {
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                    self.i += 1;
                }
                if depth != 0 {
                    return Err("arrow not closed".into());
                }
                return Ok(Nl::Arrow);
            }
            _ => {
                let mut args = self.list(b')')?;
                match (w.as_str(), args.len()) {
                    ("array", 1) => Nl::Array(Box::new(args.remove(0))),
                    ("option", 1) => Nl::Option(Box::new(args.remove(0))),
                    ("set", 1) => Nl::Set(Box::new(args.remove(0))),
                    ("map", 2) => {
                        let v = args.remove(1);
                        Nl::Map(Box::new(args.remove(0)), Box::new(v))
                    }
                    ("tuple", _) => Nl::Tuple(args),
                    _ => return Err(format!("the type form {w}")),
                }
            }
        };
        Ok(ty)
    }
}

/// Reads a Noema type; `$X` names `X` of `module`.
pub fn parse_nl(text: &str, module: &str) -> Result<Nl, String> {
    let mut p = P { s: text.as_bytes(), i: 0, module };
    let t = p.ty()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("trailing text in `{text}`"));
    }
    Ok(t)
}

/// A Noema type declaration: its parameters and its constructors' fields (name, type).
#[derive(Clone, Debug)]
pub struct NlDecl {
    pub params: Vec<String>,
    pub ctors: Vec<(String, Vec<(Option<String>, Nl)>)>,
}

/// Every `type $X(..) :: ..` line of the texts, by full id.
pub fn nl_decls(texts: &[String]) -> BTreeMap<String, NlDecl> {
    let mut out = BTreeMap::new();
    for text in texts {
        let mut module = String::new();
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
            let mut ctors = vec![];
            let mut ok = true;
            for c in crate::debug::split_top(rhs, '|') {
                let c = c.trim();
                let (cname, fields) = match c.split_once('(') {
                    Some((cn, fs)) => (cn.trim().to_string(), &fs[..fs.len() - 1]),
                    None => (c.to_string(), ""),
                };
                let mut fs = vec![];
                for f in crate::debug::split_top(fields, ',') {
                    let f = f.trim();
                    // `name: type` or a bare type; a type never holds a `:`.
                    let (fname, fty) = match f.split_once(':') {
                        Some((n, t)) if !n.contains('(') => (Some(n.trim().to_string()), t.trim()),
                        _ => (None, f),
                    };
                    match parse_nl(fty, &module) {
                        Ok(t) => fs.push((fname, t)),
                        Err(_) => ok = false,
                    }
                }
                ctors.push((cname, fs));
            }
            if ok {
                out.entry(format!("{module}.{name}")).or_insert(NlDecl { params, ctors });
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------
// Noema definitions: which are filled and reach no hole

/// The definitions of the `.nl` texts, each with the ids it refers to, and those holding a hole or a
/// refusal.
pub fn nl_defs(texts: &[String]) -> (BTreeMap<String, BTreeSet<String>>, BTreeSet<String>) {
    let mut refs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut holes = BTreeSet::new();
    for text in texts {
        let mut module = String::new();
        for line in text.lines() {
            if let Some(m) = line.strip_prefix("module ") {
                module = m.trim().trim_end_matches('.').to_string();
                continue;
            }
            if let Some(rest) = line.strip_prefix("def $") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.').collect();
                refs.entry(format!("{module}.{name}")).or_default();
                continue;
            }
            let Some(rest) = line.strip_prefix('$') else { continue };
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.').collect();
            let id = format!("{module}.{name}");
            let body = line.split_once(":=").map(|x| x.1).unwrap_or(line);
            let e = refs.entry(id.clone()).or_default();
            let mut rest = body;
            while let Some(at) = rest.find("ref(") {
                rest = &rest[at + 4..];
                let r: String = rest.trim_start().chars().take_while(|c| c.is_alphanumeric() || matches!(*c, '_' | '.' | '$')).collect();
                let r = match r.strip_prefix('$') {
                    Some(x) => format!("{module}.{x}"),
                    None => r,
                };
                if !r.is_empty() {
                    e.insert(r);
                }
            }
            // A hole, or a refusal the scan names (`refused(T, "float-d2")`): neither can be emitted.
            let marked = |word: &str| {
                body.match_indices(word).any(|(at, _)| !body[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.' || c == '$'))
            };
            if marked("hole(") || marked("refused(") {
                holes.insert(id);
            }
        }
    }
    (refs, holes)
}

/// The holes (and refusals) a definition reaches, itself included.
pub fn holes_reached(refs: &BTreeMap<String, BTreeSet<String>>, holes: &BTreeSet<String>, id: &str) -> BTreeSet<String> {
    let mut seen: BTreeSet<&str> = BTreeSet::from([id]);
    let mut stack = vec![id];
    while let Some(x) = stack.pop() {
        for y in refs.get(x).into_iter().flatten() {
            if seen.insert(y.as_str()) {
                stack.push(y.as_str());
            }
        }
    }
    seen.into_iter().filter(|x| holes.contains(*x)).map(String::from).collect()
}

/// The definitions that reach a hole (themselves included).
pub fn reaching_holes(refs: &BTreeMap<String, BTreeSet<String>>, holes: &BTreeSet<String>) -> BTreeSet<String> {
    let mut rev: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (d, rs) in refs {
        for r in rs {
            rev.entry(r.as_str()).or_default().push(d.as_str());
        }
    }
    let mut out: BTreeSet<String> = holes.clone();
    let mut stack: Vec<String> = holes.iter().cloned().collect();
    while let Some(x) = stack.pop() {
        for y in rev.get(x.as_str()).into_iter().flatten() {
            if out.insert(y.to_string()) {
                stack.push(y.to_string());
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------
// Rust declarations

/// A Rust struct or enum that a Noema declared type stands for.
#[derive(Clone)]
pub struct RustDecl {
    /// The path the bridge names it by (`strata_model_core::types::State`, `crate::blocks::Walk`).
    pub path: String,
    pub item: syn::Item,
    /// Reachable from a sibling module of the crate: the item and its fields are `pub` or `pub(crate)`.
    pub open: Result<(), String>,
}

fn visible(v: &syn::Visibility) -> bool {
    match v {
        syn::Visibility::Public(_) => true,
        syn::Visibility::Restricted(r) => r.path.is_ident("crate"),
        syn::Visibility::Inherited => false,
    }
}

fn openness(item: &syn::Item, external: bool) -> Result<(), String> {
    let (vis, fields): (&syn::Visibility, Vec<&syn::Field>) = match item {
        syn::Item::Struct(s) => (&s.vis, s.fields.iter().collect()),
        syn::Item::Enum(e) => (&e.vis, vec![]),
        _ => return Err("not a struct or enum".into()),
    };
    let ok = |v: &syn::Visibility| if external { matches!(v, syn::Visibility::Public(_)) } else { visible(v) };
    if !ok(vis) {
        return Err("the type is private to its module".into());
    }
    if let Some(f) = fields.iter().find(|f| !ok(&f.vis)) {
        return Err(format!("the field `{}` is private to its module", f.ident.as_ref().map(|i| i.to_string()).unwrap_or_else(|| "0".into())));
    }
    Ok(())
}

/// The Rust declarations of the specification's types (in `model-core/src`) and of the crate's own
/// (its modules, under their Noema ids).
///
/// A module of a dependency crate (rule dependency-crate: `strata_kernel::world`) is named by its own
/// crate's path, and a module that crate reads in turn (`strata_kernel::model_core::..`) by the
/// crate it comes from (`strata_model_core::..`); `foreign` lists the dependency crates' names. A
/// dependency's type converts only if it and its fields are `pub`.
pub fn rust_decls(core_dir: &Path, modules: &[Module], module_id: &dyn Fn(&str) -> String, foreign: &BTreeSet<String>) -> BTreeMap<String, RustDecl> {
    let mut out: BTreeMap<String, RustDecl> = BTreeMap::new();
    // The specification's types: model-core's `types`, then `prelude`, then the rule language's own.
    for (file, module) in [("types.rs", "types"), ("prelude.rs", "prelude"), ("tenant_rule_language.rs", "tenant_rule_language")] {
        let Ok(text) = fs::read_to_string(core_dir.join(file)) else { continue };
        let Ok(parsed) = syn::parse_file(&text) else { continue };
        for item in parsed.items {
            let name = match &item {
                syn::Item::Struct(s) => s.ident.to_string(),
                syn::Item::Enum(e) => e.ident.to_string(),
                _ => continue,
            };
            let open = openness(&item, true);
            out.entry(format!("strata.types.{name}")).or_insert(RustDecl { path: format!("strata_model_core::{module}::{name}"), item, open });
        }
    }
    for m in modules {
        let external = m.file.starts_with("../");
        let first = m.rust_path.split("::").next().unwrap_or_default();
        let below = if foreign.contains(first) { m.rust_path[first.len()..].trim_start_matches("::") } else { m.rust_path.as_str() };
        let path = match below.strip_prefix("model_core::") {
            Some(rest) => format!("strata_model_core::{rest}"),
            None if foreign.contains(first) => m.rust_path.clone(),
            None if m.rust_path.is_empty() => "crate".to_string(),
            None => format!("crate::{}", m.rust_path),
        };
        let mid = module_id(&m.rust_path);
        for item in &m.items {
            let name = match item {
                syn::Item::Struct(s) => s.ident.to_string(),
                syn::Item::Enum(e) => e.ident.to_string(),
                _ => continue,
            };
            out.insert(format!("{mid}.{name}"), RustDecl { path: format!("{path}::{name}"), item: item.clone(), open: openness(item, external) });
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------
// Pairing a Rust type with its Noema type

/// The directions a value crosses the boundary in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    /// Into Noema only (a parameter taken by reference or by value).
    To,
    /// Back to Rust only (a result).
    Of,
    /// Both (a field, a `&mut` parameter).
    Both,
}

const SPECIAL_UUID: &str = "strata.types.Uuid";
const SPECIAL_JSON: &str = "strata.types.Json";
const SPECIAL_RESULT: &str = "strata.types.Result";

pub struct Pairing<'a> {
    pub nl: &'a BTreeMap<String, NlDecl>,
    pub rust: &'a BTreeMap<String, RustDecl>,
    /// Non-generic type aliases of the crate, by name: what they stand for.
    pub aliases: &'a BTreeMap<String, syn::Type>,
    /// The declared types assumed convertible into Noema in this round of the fixed point.
    pub assume_to: BTreeSet<String>,
    /// And back to Rust.
    pub assume_of: BTreeSet<String>,
}

fn last_seg(p: &syn::Path) -> (&syn::PathSegment, Vec<&syn::Type>) {
    let seg = p.segments.last().unwrap();
    let args = match &seg.arguments {
        syn::PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|g| match g {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => vec![],
    };
    (seg, args)
}

impl Pairing<'_> {
    /// Whether a Rust type converts to and from its Noema type in `dir` (the reason if not).
    pub fn pair(&self, r: &syn::Type, n: &Nl, dir: Dir) -> Result<(), String> {
        let bad = || Err(format!("the Rust type `{}` against the Noema type {n:?}", r.to_token_stream()));
        match r {
            syn::Type::Paren(p) => self.pair(&p.elem, n, dir),
            syn::Type::Group(g) => self.pair(&g.elem, n, dir),
            // A borrowed part is read, never written back.
            syn::Type::Reference(rf) if dir == Dir::To => self.pair(&rf.elem, n, dir),
            syn::Type::Reference(_) => Err(format!("a reference inside a value read back (`{}`)", r.to_token_stream())),
            syn::Type::Array(a) => match n {
                Nl::Array(e) => self.pair(&a.elem, e, dir),
                _ => bad(),
            },
            syn::Type::Tuple(t) if t.elems.is_empty() => {
                if *n == Nl::Name("unit".into()) {
                    Ok(())
                } else {
                    bad()
                }
            }
            syn::Type::Tuple(t) => match n {
                Nl::Tuple(ns) if ns.len() == t.elems.len() => {
                    for (r, n) in t.elems.iter().zip(ns) {
                        self.pair(r, n, dir)?;
                    }
                    Ok(())
                }
                _ => bad(),
            },
            // `[T]` behind a reference: read only.
            syn::Type::Slice(s) if dir == Dir::To => match n {
                Nl::Array(e) => self.pair(&s.elem, e, dir),
                _ => bad(),
            },
            syn::Type::Path(p) if p.qself.is_none() => {
                let (seg, args) = last_seg(&p.path);
                let name = seg.ident.to_string();
                let base = |want: &str| if *n == Nl::Name(want.into()) { Ok(()) } else { bad() };
                match name.as_str() {
                    "bool" | "char" | "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128" | "f32" | "f64" => return base(&name),
                    "usize" | "isize" => return base("int"),
                    "String" => return base("str"),
                    "str" if dir == Dir::To => return base("str"),
                    _ => {}
                }
                let arg = |i: usize| args.get(i).copied().ok_or_else(|| format!("`{name}` without its type arguments"));
                match name.as_str() {
                    "Box" | "Arc" | "Rc" => {
                        let inner = arg(0)?;
                        return match inner {
                            syn::Type::Slice(s) => match n {
                                Nl::Array(e) if dir == Dir::To || name != "Rc" => self.pair(&s.elem, e, dir),
                                _ => bad(),
                            },
                            syn::Type::Path(ip) if ip.path.is_ident("str") => {
                                if name == "Rc" && dir != Dir::To {
                                    return Err("`Rc<str>` is not read back".into());
                                }
                                base("str")
                            }
                            other => self.pair(other, n, dir),
                        };
                    }
                    "Cow" if dir == Dir::To => {
                        let inner = arg(0)?;
                        return match inner {
                            syn::Type::Path(ip) if ip.path.is_ident("str") => base("str"),
                            other => self.pair(other, n, dir),
                        };
                    }
                    // A byte buffer (Noema `bytes`, lowered to `Arc<Vec<u8>>` as an array of `u8` is).
                    "Vec" if *n == Nl::Name("bytes".into()) => {
                        return match arg(0)? {
                            syn::Type::Path(e) if e.path.is_ident("u8") => Ok(()),
                            _ => bad(),
                        }
                    }
                    "Vec" | "VecDeque" => {
                        return match n {
                            Nl::Array(e) => self.pair(arg(0)?, e, dir),
                            _ => bad(),
                        }
                    }
                    "Option" => {
                        return match n {
                            Nl::Option(e) => self.pair(arg(0)?, e, dir),
                            _ => bad(),
                        }
                    }
                    // Not `HashMap`/`HashSet`: a pure crate does not hold them (KRN-012), and the
                    // bridge, which is the crate's own source, names neither.
                    "BTreeMap" => {
                        return match n {
                            Nl::Map(k, v) => {
                                self.pair(arg(0)?, k, dir)?;
                                self.pair(arg(1)?, v, dir)
                            }
                            _ => bad(),
                        }
                    }
                    "BTreeSet" => {
                        return match n {
                            Nl::Set(e) => self.pair(arg(0)?, e, dir),
                            _ => bad(),
                        }
                    }
                    "Ordering" => return base("ordering"),
                    "Result" if args.len() == 2 => {
                        return match n {
                            Nl::Adt(id, ns) if id == SPECIAL_RESULT && ns.len() == 2 => {
                                self.pair(args[0], &ns[0], dir)?;
                                self.pair(args[1], &ns[1], dir)
                            }
                            _ => bad(),
                        }
                    }
                    _ => {}
                }
                match n {
                    // serde_json's tree is the specification's `Json`; `uuid::Uuid` its `Uuid`.
                    // The skeleton maps only serde_json's `Value` (under any import name) to `Json`.
                    Nl::Adt(id, ns) if id == SPECIAL_JSON && ns.is_empty() => Ok(()),
                    Nl::Map(k, v) if name == "Map" && **k == Nl::Name("str".into()) && **v == Nl::Adt(SPECIAL_JSON.into(), vec![]) => Ok(()),
                    // And only `uuid::Uuid` to `Uuid`.
                    Nl::Adt(id, ns) if id == SPECIAL_UUID && ns.is_empty() => Ok(()),
                    Nl::Adt(id, ns) => {
                        if args.len() != ns.len() {
                            return bad();
                        }
                        if !ns.is_empty() {
                            return Err(format!("the generic type `{id}`"));
                        }
                        if dir != Dir::Of && !self.assume_to.contains(id) {
                            return Err(format!("the type {id} is not convertible"));
                        }
                        if dir != Dir::To && !self.assume_of.contains(id) {
                            return Err(format!("the type {id} is not read back"));
                        }
                        Ok(())
                    }
                    _ => match self.aliases.get(&name) {
                        Some(t) if p.path.segments.len() == 1 => self.pair(t, n, dir),
                        _ => bad(),
                    },
                }
            }
            _ => Err(format!("the Rust type `{}`", r.to_token_stream())),
        }
    }

    /// Whether a declared type's Rust and Noema declarations match and each field pairs (given the
    /// types assumed convertible).
    fn local(&self, id: &str, dir: Dir) -> Result<(), String> {
        let decl = self.nl.get(id).ok_or("no Noema declaration")?;
        if !decl.params.is_empty() {
            return Err("a generic type".into());
        }
        let rd = self.rust.get(id).ok_or("no Rust declaration")?;
        rd.open.clone()?;
        if let Some(g) = match &rd.item {
            syn::Item::Struct(s) => Some(&s.generics),
            syn::Item::Enum(e) => Some(&e.generics),
            _ => None,
        } {
            if g.params.iter().any(|p| !matches!(p, syn::GenericParam::Lifetime(_))) {
                return Err("a generic Rust type".into());
            }
            if !g.params.is_empty() && dir != Dir::To {
                return Err("a Rust type with a lifetime (it borrows)".into());
            }
        }
        let variants = rust_variants(&rd.item);
        if variants.len() != decl.ctors.len() {
            return Err(format!("{} Rust variants, {} Noema constructors", variants.len(), decl.ctors.len()));
        }
        for ((_, nfields), (_, rfields)) in decl.ctors.iter().zip(&variants) {
            let order = field_order(nfields, rfields)?;
            for (k, (_, nty)) in nfields.iter().enumerate() {
                self.pair(&rfields[order[k]].1, nty, dir)?;
            }
        }
        Ok(())
    }
}

/// A Rust struct (one variant, named after it) or enum's variants: (name, fields (name or none, type)),
/// and whether a variant is written with braces, parentheses or nothing.
/// The name of a struct or enum.
pub fn item_name(item: &syn::Item) -> Option<String> {
    match item {
        syn::Item::Struct(s) => Some(s.ident.to_string()),
        syn::Item::Enum(e) => Some(e.ident.to_string()),
        _ => None,
    }
}

pub fn rust_variants(item: &syn::Item) -> Vec<(String, Vec<(Option<String>, syn::Type)>)> {
    let fields = |f: &syn::Fields| f.iter().map(|f| (f.ident.as_ref().map(|i| i.to_string()), f.ty.clone())).collect::<Vec<_>>();
    match item {
        syn::Item::Struct(s) => vec![(s.ident.to_string(), fields(&s.fields))],
        syn::Item::Enum(e) => e.variants.iter().map(|v| (v.ident.to_string(), fields(&v.fields))).collect(),
        _ => vec![],
    }
}

fn unraw(s: &str) -> &str {
    s.strip_prefix("r#").unwrap_or(s)
}

/// For each Noema field, the index of its Rust field: by name when the Rust fields are named, by
/// position when they are not.
fn field_order(nfields: &[(Option<String>, Nl)], rfields: &[(Option<String>, syn::Type)]) -> Result<Vec<usize>, String> {
    if nfields.len() != rfields.len() {
        return Err(format!("{} Rust fields, {} Noema fields", rfields.len(), nfields.len()));
    }
    let named = rfields.first().is_some_and(|f| f.0.is_some());
    if !named {
        return Ok((0..nfields.len()).collect());
    }
    nfields
        .iter()
        .map(|(n, _)| {
            let n = n.as_deref().ok_or("a Noema field without a name against a named Rust field")?;
            rfields.iter().position(|(r, _)| r.as_deref().map(unraw) == Some(n)).ok_or_else(|| format!("no Rust field `{n}`"))
        })
        .collect()
}

/// The declared types that convert into Noema, and those that convert back: the greatest fixed
/// point of `local`, with the reason for each type left out (`to:` / `of:`).
pub struct Convertible {
    pub to: BTreeSet<String>,
    pub of: BTreeSet<String>,
    pub why: BTreeMap<String, String>,
}

pub fn convertible(nl: &BTreeMap<String, NlDecl>, rust: &BTreeMap<String, RustDecl>, aliases: &BTreeMap<String, syn::Type>) -> Convertible {
    let start: BTreeSet<String> = nl.keys().filter(|id| rust.contains_key(*id) || *id == SPECIAL_UUID || *id == SPECIAL_JSON).cloned().collect();
    let mut why: BTreeMap<String, String> = BTreeMap::new();
    for id in nl.keys() {
        if !start.contains(id) {
            why.insert(id.clone(), "no Rust declaration".into());
        }
    }
    let (mut to, mut of) = (start.clone(), start);
    loop {
        let p = Pairing { nl, rust, aliases, assume_to: to.clone(), assume_of: of.clone() };
        let mut dropped = vec![];
        for (set, dir) in [(&to, Dir::To), (&of, Dir::Of)] {
            for id in set {
                if id == SPECIAL_UUID || id == SPECIAL_JSON {
                    continue;
                }
                if let Err(e) = p.local(id, dir) {
                    dropped.push((id.clone(), dir, e));
                }
            }
        }
        if dropped.is_empty() {
            return Convertible { to, of, why };
        }
        for (id, dir, e) in dropped {
            if dir == Dir::To {
                to.remove(&id);
            } else {
                of.remove(&id);
            }
            why.entry(id).or_insert(e);
        }
    }
}

// ------------------------------------------------------------------------------------------------
// The plan

#[derive(Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Export {
    /// The Noema definition.
    pub id: String,
    /// `nm_export_<name>`.
    pub name: String,
    pub rust: String,
    pub file: String,
    /// The switch of the planted defect its Noema definition reaches, if it reaches one: the Rust
    /// function (`crate::summary::key_bug_planted`) that turns the planted emission on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planted: Option<String>,
    /// How its values cross where the plain conversions cannot (module `crossing`: borrowed
    /// results, generic and `impl Trait` parameters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cross: Option<crate::crossing::Cross>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Kept {
    pub id: String,
    pub rust: String,
    pub class: String,
    pub reason: String,
}

#[derive(Serialize)]
pub struct Plan {
    pub exports: Vec<Export>,
    /// Public functions and methods that stay Rust, and why.
    pub kept: Vec<Kept>,
    /// Declared types the bridge cannot convert, and why (only those a public signature names).
    pub types: BTreeMap<String, String>,
    /// The planted definitions (`noema/core/<crate>/planted`) the planted emission replaces.
    pub planted: Vec<PlantedDef>,
}

// ------------------------------------------------------------------------------------------------
// Planted defects

/// A planted definition: a replacement, in `noema/core/<crate>/planted/*.nl`, for a definition of the
/// crate's translation, holding a defect the crate's tests must catch (feature `planted-bugs`). Its
/// doc note begins `planted switch <rust fn> --`: the crate's `fn() -> bool` that turns it on.
#[derive(Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlantedDef {
    pub id: String,
    pub switch: String,
    pub file: String,
}

/// Every `def $x :: T.` of the texts: its id and its type as written.
pub fn nl_def_types(texts: &[String]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for text in texts {
        let mut module = String::new();
        for line in text.lines() {
            if let Some(m) = line.strip_prefix("module ") {
                module = m.trim().trim_end_matches('.').to_string();
            } else if let Some((name, ty)) = line.strip_prefix("def $").and_then(|r| r.split_once(" :: ")) {
                let ty: String = ty.trim().trim_end_matches('.').split_whitespace().collect::<Vec<_>>().join(" ");
                out.insert(format!("{module}.{name}"), ty);
            }
        }
    }
    out
}

/// The planted definitions of `planted` (file name, text), checked against the crate's texts: each
/// replaces a definition of the crate with the same type, and has a switch in `switches` (typed
/// data, `<nl-dir>/planted/switches.json`: definition -> the crate's `fn() -> bool`; never read from
/// a doc note, WG-7255). Refuses by name.
pub fn planted_defs(crate_texts: &[String], planted: &[(String, String)], switches: &BTreeMap<String, String>) -> Result<Vec<PlantedDef>, String> {
    let originals = nl_def_types(crate_texts);
    let mut out = vec![];
    let mut problems = vec![];
    let mut defined: BTreeSet<String> = BTreeSet::new();
    for (file, text) in planted {
        let types = nl_def_types(std::slice::from_ref(text));
        defined.extend(types.keys().cloned());
        for line in text.lines() {
            if line.starts_with("type ") || line.starts_with("derive ") {
                problems.push(format!("{file}: a planted file replaces definitions only, not types: `{line}`"));
            }
        }
        for (id, ty) in &types {
            match originals.get(id) {
                None => problems.push(format!("{file}: the planted definition {id} replaces nothing: the translation defines no {id}")),
                Some(orig) if orig != ty => problems.push(format!("{file}: the planted definition {id} has type {ty}, but the definition it replaces has type {orig}")),
                Some(_) => match switches.get(id) {
                    Some(sw) if !sw.is_empty() => out.push(PlantedDef { id: id.clone(), switch: sw.clone(), file: file.clone() }),
                    _ => problems.push(format!("{file}: the planted definition {id} names no switch: give it one in planted/switches.json (definition -> the crate's fn() -> bool)")),
                },
            }
        }
    }
    for id in switches.keys().filter(|id| !defined.contains(*id)) {
        problems.push(format!("planted/switches.json names {id}, which no planted file defines"));
    }
    out.sort();
    for w in out.windows(2) {
        if w[0].id == w[1].id {
            problems.push(format!("the planted definition {} is planted twice ({} and {})", w[0].id, w[0].file, w[1].file));
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems.join("\n"))
    }
}

/// The export's name: the id below the crate prefix, `.` as `__`.
fn export_name(id: &str, prefix: &str) -> String {
    id.strip_prefix(&format!("{prefix}.")).unwrap_or(id).replace('.', "__")
}

/// Why a function's Rust signature cannot cross the boundary, if it cannot.
pub(crate) fn sig_problem(p: &Pairing, d: &Def, cx: &crate::crossing::Ctx, export: &str) -> Result<crate::crossing::Cross, (String, String)> {
    let sig = d.sig.as_ref().ok_or(("no-signature".to_string(), "a generated definition".to_string()))?;
    let cls = |c: &str, r: String| (c.to_string(), r);
    let mut cross = crate::crossing::Cross::default();
    // Type parameters cross where the crossing does not depend on the type (module `crossing`).
    let mut generic = BTreeMap::new();
    if !d.tvars.is_empty() || sig.generics.params.iter().any(|g| !matches!(g, syn::GenericParam::Lifetime(_))) {
        let (g, inst) = crate::crossing::generics(d, sig, cx, export)?;
        generic = g;
        cross.instance = inst;
    }
    if sig.constness.is_some() {
        return Err(cls("const-fn", "a const fn (its body must stay const-evaluable)".into()));
    }
    for r in ["fnmut-as-state", "dyn-trait-as-record", "formatter-as-str", "mut-return-as-lens", "single-impl-bound", "serialize-as-json"] {
        // serialize-as-json crosses as the value's JSON tree (`crossing::Arg::Json`).
        if d.rules.contains(r) && !(r == "serialize-as-json" && generic.values().any(|a| *a == crate::crossing::Arg::Json)) {
            return Err(cls("rule", format!("rule {r} has no bridge")));
        }
    }
    let self_ty = d.self_rust.as_ref();
    let subst = |t: &syn::Type| -> syn::Type {
        // `Self` is the impl's type.
        if let (syn::Type::Path(tp), Some(st)) = (t, self_ty) {
            if tp.path.is_ident("Self") {
                return st.clone();
            }
        }
        t.clone()
    };
    // A function of no arguments takes `unit` in Noema (the skeleton adds it when writing the def).
    let unit_only = d.params.is_empty() || (d.params.len() == 1 && parse_nl(&d.params[0].1, "").ok() == Some(Nl::Name("unit".into())));
    if (sig.inputs.is_empty() && !unit_only) || (!sig.inputs.is_empty() && d.params.len() != sig.inputs.len()) {
        return Err(cls("signature", "parameter count".into()));
    }
    let mut threaded = vec![];
    for (k, input) in sig.inputs.iter().enumerate() {
        let nty = &d.params.get(k).ok_or(cls("signature", "parameter count".into()))?.1;
        let n = parse_nl(nty, "").map_err(|e| cls("noema-type", e))?;
        let (rty, dir) = match input {
            syn::FnArg::Receiver(r) => {
                let st = self_ty.ok_or(cls("signature", "a receiver outside an impl".into()))?.clone();
                let dir = if r.reference.is_some() && r.mutability.is_some() { Dir::Both } else { Dir::To };
                (st, dir)
            }
            syn::FnArg::Typed(pt) => {
                match &*pt.pat {
                    syn::Pat::Ident(pi) if pi.subpat.is_none() && pi.by_ref.is_none() => {}
                    _ => return Err(cls("pattern-parameter", "a parameter is a pattern".into())),
                }
                if let Some(a) = crate::crossing::param(p, &pt.ty, &n, &generic)? {
                    cross.args.insert(k, a);
                    continue;
                }
                match &*pt.ty {
                    syn::Type::Reference(r) if r.mutability.is_some() => (subst(&r.elem), Dir::Both),
                    syn::Type::Reference(r) => (subst(&r.elem), Dir::To),
                    t if t.to_token_stream().to_string().contains("impl ") => return Err(cls("generic", "an `impl Trait` parameter".into())),
                    t => (subst(t), Dir::To),
                }
            }
        };
        if dir == Dir::Both {
            threaded.push(());
        }
        p.pair(&rty, &n, dir).map_err(|e| cls("type", format!("parameter {}: {e}", k + 1)))?;
    }
    // The result: the Rust result, before the threaded values (rule mut-threading).
    let ret = parse_nl(&d.ret, "").map_err(|e| cls("noema-type", e))?;
    match &sig.output {
        syn::ReturnType::Default => {}
        syn::ReturnType::Type(_, t) => {
            let text = t.to_token_stream().to_string();
            let borrowed = text.contains('&') || text.contains('\'') || text.contains("impl ");
            if borrowed && !threaded.is_empty() {
                return Err(cls("borrowed-result", "borrowed: a borrowed result beside a `&mut` argument written back".into()));
            }
            let base = if threaded.is_empty() {
                ret.clone()
            } else {
                match &ret {
                    Nl::Tuple(parts) if parts.len() == threaded.len() + 1 => parts[0].clone(),
                    _ => return Err(cls("signature", "a threaded result of unexpected shape".into())),
                }
            };
            if borrowed {
                // Resolved against the borrowed arguments (module `crossing`).
                let collected = cross.args.iter().filter(|(_, a)| **a == crate::crossing::Arg::Collect).map(|(k, _)| *k).collect();
                cross.result = Some(crate::crossing::borrowed(p, d, sig, &subst(t), &base, cx, &collected)?);
            } else {
                p.pair(&subst(t), &base, Dir::Of).map_err(|e| cls("type", format!("result: {e}")))?;
            }
        }
    }
    Ok(cross)
}

pub struct PlanInput<'a> {
    pub defs: &'a [Def],
    /// The Rust call graph over `defs`, by index.
    pub edges: &'a [Vec<usize>],
    /// Rust that is no definition (a function the translation refused), by Rust path, with the
    /// definitions it calls: it stays Rust, so rule boundary-at-the-edge keeps what it calls.
    pub rust_callers: &'a [(String, Vec<usize>)],
    pub prefix: &'a str,
    pub nl: &'a BTreeMap<String, NlDecl>,
    pub rust: &'a BTreeMap<String, RustDecl>,
    pub aliases: &'a BTreeMap<String, syn::Type>,
    /// The `.nl` texts of the crate (its definitions).
    pub nl_texts: &'a [String],
    /// The `.nl` texts of its dependency crates (rule dependency-crate), emitted again with it: a
    /// hole of theirs that a crate's definition reaches keeps that definition in Rust.
    pub dep_texts: &'a [String],
    /// The planted definitions (`planted_defs`).
    pub planted: &'a [PlantedDef],
    /// STOPGAP: functions held in Rust though they could swap (`noema/core/<crate>/held.json`, Rust
    /// path to reason): each names a flaw of the emitted code that the swap would expose.
    pub held: &'a BTreeMap<String, String>,
}

/// Whether a definition belongs to the crate (not a module read from another crate).
fn own(d: &Def) -> bool {
    !d.file.starts_with("../") && !d.module.starts_with("model_core")
}

pub fn plan(inp: &PlanInput) -> Result<Plan, String> {
    let conv = convertible(inp.nl, inp.rust, inp.aliases);
    let why_not = conv.why.clone();
    let pairing = Pairing { nl: inp.nl, rust: inp.rust, aliases: inp.aliases, assume_to: conv.to.clone(), assume_of: conv.of.clone() };
    let (refs, holes) = nl_defs(&[inp.nl_texts, inp.dep_texts].concat());
    let holed = reaching_holes(&refs, &holes);
    let defs = inp.defs;
    // A planted defect is a `cfg(feature = "planted-bugs")` in a body (a site). A site whose definition
    // a planted Noema definition replaces is carried across: the swapped functions that reach it in
    // Noema call the planted emission while its switch is on. A site no planted definition replaces
    // keeps every definition whose Rust reaches it in Rust: swapping one would remove the defect its
    // tests must catch. (The Rust call graph over-approximates, by method name; the Noema references
    // are exact, so they decide which swapped functions call the planted emission.)
    let planted_ids: BTreeSet<&str> = inp.planted.iter().map(|p| p.id.as_str()).collect();
    let sites: BTreeSet<usize> = defs
        .iter()
        .enumerate()
        .filter(|(_, d)| {
            // A swapped body's own `cfg(feature = "planted-bugs")` is its call of the planted emission,
            // not a site: the swap reads its own output (`--check`).
            own(d) && d.body.as_ref().is_some_and(|b| {
                let t = b.to_token_stream().to_string();
                t.contains("\"planted-bugs\"") && !t.contains("nm_bridge")
            })
        })
        .map(|(i, _)| i)
        .collect();
    let mut problems = vec![];
    for p in inp.planted {
        if !sites.iter().any(|&i| defs[i].id == p.id) {
            problems.push(format!("{}: the planted definition {} replaces a definition whose Rust plants no defect (no `cfg(feature = \"planted-bugs\")` in its body)", p.file, p.id));
        }
    }
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    let mut planted: BTreeMap<usize, usize> = sites.iter().filter(|&&i| !planted_ids.contains(defs[i].id.as_str())).map(|&i| (i, i)).collect();
    loop {
        let more: Vec<(usize, usize)> =
            (0..defs.len()).filter(|i| !planted.contains_key(i)).filter_map(|i| inp.edges[i].iter().find_map(|j| planted.get(j)).map(|&s| (i, s))).collect();
        if more.is_empty() {
            break;
        }
        planted.extend(more);
    }
    // The Noema definitions that reach a planted definition, with the switches of those they reach.
    let mut nm_planted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for p in inp.planted {
        for id in reaching_holes(&refs, &BTreeSet::from([p.id.clone()])) {
            nm_planted.entry(id).or_default().insert(p.switch.clone());
        }
    }
    let mut held_used: BTreeSet<String> = BTreeSet::new();
    let mut kept: BTreeMap<usize, (String, String)> = BTreeMap::new();
    let mut swap: BTreeSet<usize> = BTreeSet::new();
    let mut crosses: BTreeMap<usize, crate::crossing::Cross> = BTreeMap::new();
    let mut used_types: BTreeSet<String> = BTreeSet::new();
    for (i, d) in defs.iter().enumerate() {
        if !(d.kind == "fn" || d.kind == "method") || !own(d) || !d.public {
            continue;
        }
        let verdict: Result<(), (String, String)> = (|| {
            // A method of a trait the crate declares (an extension trait) is swapped like a free
            // function: the crate's own calls of it are edges of the call graph, so rule
            // boundary-at-the-edge sees them. A trait declared elsewhere is called by Rust the graph
            // does not read (std's collections and formatting, another crate's evaluator through
            // `dyn`), each call a crossing the rule cannot see: it stays Rust.
            if d.trait_impl && !d.trait_own {
                return Err(("foreign-trait".into(), "a method of a trait declared outside the crate (std's, or another crate's): Rust the call graph does not read calls it".into()));
            }
            if !refs.contains_key(&d.id) {
                return Err(("no-definition".into(), "no Noema definition".into()));
            }
            if holed.contains(&d.id) {
                let which = holes_reached(&refs, &holes, &d.id);
                return Err(("reaches-hole".into(), format!("its Noema definition reaches a hole or refusal ({})", which.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))));
            }
            let cx = crate::crossing::Ctx { texts: inp.nl_texts, prefix: inp.prefix, statics: crate::crossing::statics_of(i, defs, inp.edges) };
            let cross = sig_problem(&pairing, d, &cx, &export_name(&d.id, inp.prefix))?;
            if !cross.is_empty() {
                crosses.insert(i, cross);
            }
            if let Some(&site) = planted.get(&i) {
                return Err((
                    "planted".into(),
                    format!("its Rust reaches a planted defect (feature planted-bugs, in {}) that no planted Noema definition carries", defs[site].rust),
                ));
            }
            if let Some(sw) = nm_planted.get(&d.id).filter(|sw| sw.len() > 1) {
                return Err(("planted".into(), format!("it reaches the planted defects of more than one switch ({}), which one planted emission cannot keep apart", sw.iter().cloned().collect::<Vec<_>>().join(", "))));
            }
            if let Some(why) = inp.held.get(&d.rust) {
                held_used.insert(d.rust.clone());
                return Err(("held".into(), format!("STOPGAP (noema/core/<crate>/held.json): {why}")));
            }
            Ok(())
        })();
        match verdict {
            Ok(()) => {
                swap.insert(i);
            }
            Err((c, r)) => {
                if c == "type" {
                    for id in why_not.keys() {
                        if r.contains(&format!("the type {id} ")) {
                            used_types.insert(id.clone());
                        }
                    }
                }
                kept.insert(i, (c, r));
            }
        }
    }
    // A held function must be one that would otherwise swap: a stale entry is refused by name.
    let stale: Vec<&String> = inp.held.keys().filter(|r| !held_used.contains(*r)).collect();
    if !stale.is_empty() {
        return Err(format!(
            "held.json holds {}, which would not swap anyway (no such public function, or kept Rust for another reason): remove it",
            stale.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    // Rule boundary-at-the-edge: a function stays Rust while a function that stays Rust (and is used)
    // calls it. Used: public and not swapped, a trait's method, or called by a used function.
    loop {
        let mut live: BTreeSet<usize> = (0..defs.len())
            .filter(|i| !swap.contains(i) && own(&defs[*i]) && (defs[*i].public || defs[*i].trait_impl || !(defs[*i].kind == "fn" || defs[*i].kind == "method")))
            .collect();
        // Breadth first, so each function made live by a call names a shortest chain to a root.
        let mut parent: BTreeMap<usize, usize> = BTreeMap::new();
        // What Rust that is no definition calls is live too (and a swapped callee of it is kept).
        live.extend(inp.rust_callers.iter().flat_map(|(_, cs)| cs.iter().copied()).filter(|j| !swap.contains(j)));
        let mut queue: std::collections::VecDeque<usize> = live.iter().copied().collect();
        while let Some(x) = queue.pop_front() {
            // A dependency crate's function never calls this crate's (the dependency does not depend
            // on it): an edge out of it is a method name the graph matched, not a call.
            if !own(&defs[x]) {
                continue;
            }
            for &y in &inp.edges[x] {
                if !swap.contains(&y) && live.insert(y) {
                    parent.insert(y, x);
                    queue.push_back(y);
                }
            }
        }
        let called: BTreeMap<usize, usize> = live.iter().filter(|&&g| own(&defs[g])).flat_map(|&g| inp.edges[g].iter().filter(|j| swap.contains(j)).map(move |&j| (j, g))).collect();
        let by_refused: BTreeMap<usize, &str> =
            inp.rust_callers.iter().flat_map(|(r, cs)| cs.iter().filter(|j| swap.contains(j)).map(move |&j| (j, r.as_str()))).collect();
        if called.is_empty() && by_refused.is_empty() {
            break;
        }
        for (f, r) in by_refused {
            if called.contains_key(&f) {
                continue;
            }
            swap.remove(&f);
            kept.insert(f, ("called-by-rust".into(), format!("{r} stays Rust (the translation refused it) and calls it")));
        }
        for (f, g) in called {
            swap.remove(&f);
            // A private caller is used because a root reaches it: name the chain.
            let mut chain = vec![];
            let mut at = g;
            while let Some(&up) = parent.get(&at) {
                chain.push(defs[up].rust.as_str());
                at = up;
            }
            let via = if chain.is_empty() { String::new() } else { format!(" (used through {})", chain.join(" <- ")) };
            kept.insert(f, ("called-by-rust".into(), format!("{} stays Rust and calls it{via}", defs[g].rust)));
        }
    }
    // A held function that Rust staying for another reason calls would stay Rust without its hold:
    // the hold is stale, and is refused by name like one that would not swap at all. Reached from the
    // roots without passing through a held function. A root stays Rust for a reason of its own: a
    // function kept only because Rust that stays calls it (`called-by-rust`) is no root, since that
    // Rust may be the hold itself. Two held functions that call each other (`World::step` and
    // `operations::invoke`) each kept the other in Rust, so each hold was refused as stale, yet
    // without both holds both swapped (test `a_hold_in_a_cycle_is_not_stale`).
    let held_ix: BTreeSet<usize> = kept.iter().filter(|(_, (c, _))| c == "held").map(|(i, _)| *i).collect();
    let derived = |i: &usize| kept.get(i).is_some_and(|(c, _)| c == "called-by-rust");
    let mut live: BTreeSet<usize> = (0..defs.len())
        .filter(|i| {
            !swap.contains(i) && !held_ix.contains(i) && !derived(i) && own(&defs[*i]) && (defs[*i].public || defs[*i].trait_impl || !(defs[*i].kind == "fn" || defs[*i].kind == "method"))
        })
        .collect();
    live.extend(inp.rust_callers.iter().flat_map(|(_, cs)| cs.iter().copied()).filter(|j| !swap.contains(j) && !held_ix.contains(j)));
    let mut queue: std::collections::VecDeque<usize> = live.iter().copied().collect();
    while let Some(x) = queue.pop_front() {
        if !own(&defs[x]) {
            continue;
        }
        for &y in &inp.edges[x] {
            if !swap.contains(&y) && !held_ix.contains(&y) && live.insert(y) {
                queue.push_back(y);
            }
        }
    }
    let redundant: Vec<String> = held_ix
        .iter()
        .filter_map(|&h| {
            let by = live.iter().find(|&&g| own(&defs[g]) && inp.edges[g].contains(&h)).map(|&g| defs[g].rust.clone());
            let by = by.or_else(|| inp.rust_callers.iter().find(|(_, cs)| cs.contains(&h)).map(|(r, _)| r.clone()));
            by.map(|g| format!("{} ({g} stays Rust and calls it)", defs[h].rust))
        })
        .collect();
    if !redundant.is_empty() {
        return Err(format!("held.json holds {}, which would stay Rust anyway (rule boundary-at-the-edge): remove it", redundant.join(", ")));
    }
    // A function an earlier swap rewrote has no Rust body left (its body calls the emission, and the
    // private Rust it called was removed as dead): it cannot be kept in Rust. Keeping it would leave a
    // call of an export the emission no longer has. Refused by name: bring its Rust back from the
    // pre-swap source first, or let it stay swapped.
    let unswap: Vec<String> = kept
        .iter()
        .filter(|(i, _)| defs[**i].body.as_ref().is_some_and(|b| b.to_token_stream().to_string().contains("nm_export_")))
        .map(|(i, (class, reason))| format!("{} ({class}: {reason})", defs[*i].rust))
        .collect();
    if !unswap.is_empty() {
        return Err(format!(
            "the plan keeps in Rust functions an earlier swap replaced, whose Rust body is gone: {}. A swap cannot be undone from the swapped crate; restore their Rust from the pre-swap source (noema/core/<crate>/pre-swap-rev) or let them stay swapped",
            unswap.join("; ")
        ));
    }
    let exports = swap
        .iter()
        .map(|&i| {
            let d = &defs[i];
            let planted = nm_planted.get(&d.id).and_then(|sw| sw.iter().next().cloned());
            Export { id: d.id.clone(), name: export_name(&d.id, inp.prefix), rust: d.rust.clone(), file: d.file.clone(), planted, cross: crosses.get(&i).cloned() }
        })
        .collect();
    let kept = kept.into_iter().map(|(i, (class, reason))| Kept { id: defs[i].id.clone(), rust: defs[i].rust.clone(), class, reason }).collect();
    let types = why_not.into_iter().filter(|(k, _)| used_types.contains(k)).collect();
    Ok(Plan { exports, kept, types, planted: inp.planted.to_vec() })
}

// ------------------------------------------------------------------------------------------------
// The emission: type instances and their shapes

/// A program type of `interface.txt`: `std.Map[str, strata.types.X[]]`, `array[int]`, `int`.
#[derive(Clone, Debug, PartialEq)]
pub struct Pt {
    pub head: String,
    pub args: Vec<Pt>,
    /// The text as the interface writes it (the key of the type table).
    pub text: String,
}

pub fn parse_pt(s: &str) -> Pt {
    let s = s.trim();
    match s.find('[') {
        None => Pt { head: s.to_string(), args: vec![], text: s.to_string() },
        Some(at) => {
            let inner = &s[at + 1..s.len() - 1];
            let mut args = vec![];
            let (mut depth, mut start) = (0i32, 0usize);
            for (k, c) in inner.char_indices() {
                match c {
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    ',' if depth == 0 => {
                        args.push(parse_pt(&inner[start..k]));
                        start = k + 1;
                    }
                    _ => {}
                }
            }
            if !inner.trim().is_empty() {
                args.push(parse_pt(&inner[start..]));
            }
            Pt { head: s[..at].to_string(), args, text: s.to_string() }
        }
    }
}

/// An emitted type's shape: a record's field count, or a sum's constructors' field counts.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Record(usize),
    Sum(Vec<usize>),
}

fn top_level_count(s: &str) -> usize {
    if s.trim().is_empty() {
        return 0;
    }
    let mut depth = 0i32;
    let mut n = 1;
    let b = s.as_bytes();
    for (k, &c) in b.iter().enumerate() {
        match c {
            b'<' | b'(' | b'[' => depth += 1,
            b'>' if k > 0 && b[k - 1] == b'-' => {}
            b'>' | b')' | b']' => depth -= 1,
            b',' if depth == 0 => n += 1,
            _ => {}
        }
    }
    n
}

/// The emitted types' shapes, read from the crates' sources.
pub fn emitted_shapes(texts: &[String]) -> BTreeMap<String, Shape> {
    let mut out = BTreeMap::new();
    for text in texts {
        let lines: Vec<&str> = text.lines().collect();
        let mut k = 0;
        while k < lines.len() {
            let l = lines[k];
            if let Some(rest) = l.strip_prefix("pub struct ") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if rest.contains("{ pub v: Arc<__nm_") {
                    k += 1;
                    continue;
                }
                if rest.trim_end().ends_with('{') {
                    let mut n = 0;
                    k += 1;
                    while k < lines.len() && lines[k].trim() != "}" {
                        if lines[k].starts_with("pub f_") {
                            n += 1;
                        }
                        k += 1;
                    }
                    out.insert(name, Shape::Record(n));
                } else if rest.trim_end().ends_with("{}") || rest.trim_end().ends_with(';') {
                    out.insert(name, Shape::Record(0));
                }
            } else if let Some(rest) = l.strip_prefix("pub enum __nm_") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                let mut ctors = vec![];
                k += 1;
                while k < lines.len() && lines[k].trim() != "}" {
                    let c = lines[k].trim().trim_end_matches(',');
                    match c.find('(') {
                        Some(at) => ctors.push(top_level_count(&c[at + 1..c.len() - 1])),
                        None => ctors.push(0),
                    }
                    k += 1;
                }
                out.insert(name, Shape::Sum(ctors));
            }
            k += 1;
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------
// Generation

/// The crate names of one swapped crate's emissions, from its emitted-crate prefix (`nmk` for the
/// kernel, `nmj` for projections, ..; `noema/core/swap.py`'s table): each swapped crate has its own
/// emitted crate set, since two emissions cannot share crates.
#[derive(Clone, Debug)]
pub struct Names {
    pub app: String,
    pub rt: String,
    /// The planted emission's crates (`noema/core/<crate>/planted`, feature `planted-bugs`).
    pub planted_app: String,
    pub planted_rt: String,
}

impl Names {
    pub fn of(prefix: &str) -> Names {
        Names { app: format!("{prefix}_app"), rt: format!("{prefix}_rt"), planted_app: format!("{prefix}p_app"), planted_rt: format!("{prefix}p_rt") }
    }
}

/// The part of the bridge one emitted crate set needs of its own: its integer type and its call.
fn per_set(app: &str, rt: &str) -> String {
    format!(
        r#"use {rt}::Big;

/// Runs one call of the emitted code: its guards (fuel, depth, allocation) start afresh, as for a
/// root call. A Noema `fail` is a panic in the caller's thread, as the Rust it replaces panicked;
/// its payload (the failing definition and the reason, `recursion.depth`, `alloc.total`, a `fail`'s
/// message) is panicked again as text, so the panic message says it.
pub(crate) fn call<R>(f: impl FnOnce() -> R) -> R {{
    {app}::__nm_guard_begin(u64::MAX);
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {{
        Ok(r) => r,
        Err(p) => match p.downcast::<(&'static str, String)>() {{
            Ok(why) => panic!("Noema failure in {{}}: {{}}", why.0, why.1),
            Err(p) => std::panic::resume_unwind(p),
        }},
    }}
}}

impl ToNm<Big> for usize {{
    fn to_nm(&self) -> Big {{
        {rt}::__nm_bofu(*self as u128)
    }}
}}
impl OfNm<Big> for usize {{
    fn of_nm(n: &Big) -> Self {{
        usize::try_from({rt}::__nm_btos(n.clone())).expect("a Noema int read back as usize is in range")
    }}
}}
impl ToNm<Big> for isize {{
    fn to_nm(&self) -> Big {{
        {rt}::__nm_bofs(*self as i128)
    }}
}}
impl OfNm<Big> for isize {{
    fn of_nm(n: &Big) -> Self {{
        isize::try_from({rt}::__nm_btos(n.clone())).expect("a Noema int read back as isize is in range")
    }}
}}
"#
    )
}

/// The fixed part of the bridge: the traits, the base types and the structural containers.
fn prelude() -> String {
    format!(
        r#"use std::collections::{{BTreeMap, BTreeSet, VecDeque}};
use std::rc::Rc;
use std::sync::Arc;

/// A Rust value as the emitted code's value of type `N`.
pub(crate) trait ToNm<N> {{
    fn to_nm(&self) -> N;
}}

/// A Rust value read back from the emitted code's value of type `N`.
pub(crate) trait OfNm<N>: Sized {{
    fn of_nm(n: &N) -> Self;
}}

/// Converts an argument.
pub(crate) fn to<T: ToNm<N> + ?Sized, N>(x: &T) -> N {{
    x.to_nm()
}}

/// Converts a result back.
pub(crate) fn of<T: OfNm<N>, N>(n: &N) -> T {{
    T::of_nm(n)
}}

macro_rules! same {{
    ($($t:ty),*) => {{ $(
        impl ToNm<$t> for $t {{
            fn to_nm(&self) -> $t {{
                *self
            }}
        }}
        impl OfNm<$t> for $t {{
            fn of_nm(n: &$t) -> Self {{
                *n
            }}
        }}
    )* }};
}}
same!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, f32, f64);

impl ToNm<u8> for bool {{
    fn to_nm(&self) -> u8 {{
        u8::from(*self)
    }}
}}
impl OfNm<u8> for bool {{
    fn of_nm(n: &u8) -> Self {{
        *n != 0
    }}
}}
impl ToNm<u8> for () {{
    fn to_nm(&self) -> u8 {{
        0
    }}
}}
impl OfNm<u8> for () {{
    fn of_nm(_: &u8) -> Self {{}}
}}
impl ToNm<u32> for char {{
    fn to_nm(&self) -> u32 {{
        u32::from(*self)
    }}
}}
impl OfNm<u32> for char {{
    fn of_nm(n: &u32) -> Self {{
        char::from_u32(*n).expect("a Noema char is a Unicode scalar value")
    }}
}}
impl ToNm<Arc<String>> for str {{
    fn to_nm(&self) -> Arc<String> {{
        Arc::new(self.to_owned())
    }}
}}
impl ToNm<Arc<String>> for String {{
    fn to_nm(&self) -> Arc<String> {{
        Arc::new(self.clone())
    }}
}}
impl ToNm<Arc<String>> for std::borrow::Cow<'_, str> {{
    fn to_nm(&self) -> Arc<String> {{
        Arc::new(self.to_string())
    }}
}}
impl OfNm<Arc<String>> for String {{
    fn of_nm(n: &Arc<String>) -> Self {{
        n.as_str().to_owned()
    }}
}}
impl OfNm<Arc<String>> for Arc<str> {{
    fn of_nm(n: &Arc<String>) -> Self {{
        Arc::from(n.as_str())
    }}
}}
impl OfNm<Arc<String>> for Box<str> {{
    fn of_nm(n: &Arc<String>) -> Self {{
        Box::from(n.as_str())
    }}
}}
impl<T: ToNm<N> + ?Sized, N> ToNm<N> for &T {{
    fn to_nm(&self) -> N {{
        (**self).to_nm()
    }}
}}
impl<T: ToNm<N> + ?Sized, N> ToNm<N> for &mut T {{
    fn to_nm(&self) -> N {{
        (**self).to_nm()
    }}
}}
impl<T: ToNm<N> + ?Sized, N> ToNm<N> for Box<T> {{
    fn to_nm(&self) -> N {{
        (**self).to_nm()
    }}
}}
impl<T: ToNm<N> + ?Sized, N> ToNm<N> for Arc<T> {{
    fn to_nm(&self) -> N {{
        (**self).to_nm()
    }}
}}
impl<T: ToNm<N> + ?Sized, N> ToNm<N> for Rc<T> {{
    fn to_nm(&self) -> N {{
        (**self).to_nm()
    }}
}}
impl<T: OfNm<N>, N> OfNm<N> for Box<T> {{
    fn of_nm(n: &N) -> Self {{
        Box::new(T::of_nm(n))
    }}
}}
impl<T: OfNm<N>, N> OfNm<N> for Arc<T> {{
    fn of_nm(n: &N) -> Self {{
        Arc::new(T::of_nm(n))
    }}
}}
impl<T: OfNm<N>, N> OfNm<N> for Rc<T> {{
    fn of_nm(n: &N) -> Self {{
        Rc::new(T::of_nm(n))
    }}
}}
impl<T: ToNm<N>, N> ToNm<Arc<Vec<N>>> for [T] {{
    fn to_nm(&self) -> Arc<Vec<N>> {{
        Arc::new(self.iter().map(ToNm::to_nm).collect())
    }}
}}
impl<T: ToNm<N>, N> ToNm<Arc<Vec<N>>> for Vec<T> {{
    fn to_nm(&self) -> Arc<Vec<N>> {{
        Arc::new(self.iter().map(ToNm::to_nm).collect())
    }}
}}
impl<T: ToNm<N>, N> ToNm<Arc<Vec<N>>> for VecDeque<T> {{
    fn to_nm(&self) -> Arc<Vec<N>> {{
        Arc::new(self.iter().map(ToNm::to_nm).collect())
    }}
}}
impl<T: ToNm<N>, N, const K: usize> ToNm<Arc<Vec<N>>> for [T; K] {{
    fn to_nm(&self) -> Arc<Vec<N>> {{
        Arc::new(self.iter().map(ToNm::to_nm).collect())
    }}
}}
impl<T: OfNm<N>, N, const K: usize> OfNm<Arc<Vec<N>>> for [T; K] {{
    fn of_nm(n: &Arc<Vec<N>>) -> Self {{
        let v: Vec<T> = n.iter().map(T::of_nm).collect();
        v.try_into().unwrap_or_else(|_| panic!("a Noema array read back into a Rust array of its length"))
    }}
}}
impl<T: OfNm<N>, N> OfNm<Arc<Vec<N>>> for Vec<T> {{
    fn of_nm(n: &Arc<Vec<N>>) -> Self {{
        n.iter().map(T::of_nm).collect()
    }}
}}
impl<T: OfNm<N>, N> OfNm<Arc<Vec<N>>> for VecDeque<T> {{
    fn of_nm(n: &Arc<Vec<N>>) -> Self {{
        n.iter().map(T::of_nm).collect()
    }}
}}
impl<T: OfNm<N>, N> OfNm<Arc<Vec<N>>> for Box<[T]> {{
    fn of_nm(n: &Arc<Vec<N>>) -> Self {{
        n.iter().map(T::of_nm).collect()
    }}
}}
impl<T: OfNm<N>, N> OfNm<Arc<Vec<N>>> for Arc<[T]> {{
    fn of_nm(n: &Arc<Vec<N>>) -> Self {{
        n.iter().map(T::of_nm).collect()
    }}
}}
"#
    )
}

/// The Rust text of an emitted type: the code type of a program type.
fn code(pt: &Pt, table: &BTreeMap<String, String>, app: &str) -> Result<String, String> {
    Ok(match (pt.head.as_str(), pt.args.len()) {
        ("int", 0) => "Big".into(),
        ("str", 0) => "Arc<String>".into(),
        ("bool" | "unit", 0) => "u8".into(),
        ("char", 0) => "u32".into(),
        ("bytes", 0) => "Arc<Vec<u8>>".into(),
        (w @ ("u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128" | "f32" | "f64"), 0) => w.into(),
        ("array", 1) => format!("Arc<Vec<{}>>", code(&pt.args[0], table, app)?),
        _ => match table.get(&pt.text) {
            Some(c) => format!("{app}::{c}"),
            None => return Err(format!("no emitted type for {}", pt.text)),
        },
    })
}

/// One emitted crate set the bridge converts to.
pub struct Emission<'a> {
    /// Its `_app` and `_rt` crates.
    pub app: &'a str,
    pub rt: &'a str,
    /// The plan's exports it must hold.
    pub exports: &'a [Export],
    /// `interface.txt`.
    pub interface: &'a str,
    /// The emitted crates' `lib.rs` texts.
    pub emitted: &'a [String],
}

pub struct GenInput<'a> {
    /// The swapped crate's name in `noema/core` (`kernel`, `storage_api`): where its emission lives.
    pub label: &'a str,
    pub nl: &'a BTreeMap<String, NlDecl>,
    pub rust: &'a BTreeMap<String, RustDecl>,
    pub aliases: &'a BTreeMap<String, syn::Type>,
    /// The emission of the crate's translation.
    pub main: Emission<'a>,
    /// The planted emission (`noema/core/<crate>/planted`): the same translation with the planted
    /// definitions in place, compiled only with the feature `planted-bugs`.
    pub planted: Option<Emission<'a>>,
}

/// The bridge module's text, or what stops it.
pub fn generate(inp: &GenInput) -> Result<String, String> {
    let conv = convertible(inp.nl, inp.rust, inp.aliases);
    let mut out = String::new();
    out += "// @generated by noema/skeleton (--bridge-generate) from the Noema emission in\n";
    out += &format!("// noema/generated/rust/{0}. Do not edit; run `python3 noema/core/swap.py {0}`.\n", inp.label);
    out += "//! The bridge between the crate's Rust types and the types of its Noema-emitted code\n";
    out += "//! (`docs/design/noema-swap-in.md`): one conversion each way per emitted type instance.\n";
    out += "#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports)]\n\n";
    out += &prelude();
    out += "\n";
    out += &per_set(inp.main.app, inp.main.rt);
    out += &instances(inp, &conv, &inp.main)?;
    out += &crossing_part(inp, &conv);
    if let Some(p) = &inp.planted {
        out += "\n/// The conversions to the planted emission (`noema/core/<crate>/planted`): the same translation\n";
        out += "/// with the planted defects in place. A swapped function that reaches one calls it while its\n";
        out += "/// switch is on (feature `planted-bugs`), so the tests that must catch the defect keep their meaning.\n";
        out += "#[cfg(feature = \"planted-bugs\")]\npub(crate) mod planted {\n";
        out += "use super::{OfNm, ToNm};\nuse std::collections::{BTreeMap, BTreeSet};\nuse std::sync::Arc;\n\n";
        out += &per_set(p.app, p.rt);
        out += &instances(inp, &conv, p)?;
        out += "}\n";
    }
    Ok(out)
}

/// The part of the bridge for borrowed results and generic parameters (module `crossing`): the
/// resolution, and `NmPlaces` for every declared type the main emission converts into Noema (each
/// Rust type once: the trait has no emission parameter).
fn crossing_part(inp: &GenInput, conv: &Convertible) -> String {
    let mut out = crate::crossing::prelude();
    let mut done: BTreeSet<String> = BTreeSet::new();
    for line in inp.main.interface.lines() {
        let Some((_, pt)) = line.strip_prefix("type ").and_then(|r| r.split_once(" = ")) else { continue };
        let pt = parse_pt(pt);
        if !pt.args.is_empty() || !conv.to.contains(&pt.head) {
            continue;
        }
        let Some(rd) = inp.rust.get(&pt.head) else { continue };
        if done.insert(rd.path.clone()) {
            if let Some(i) = crate::crossing::places_impl(rd) {
                out += "\n";
                out += &i;
            }
        }
    }
    out
}

/// The conversions of one emission's type instances.
fn instances(inp: &GenInput, conv: &Convertible, em: &Emission) -> Result<String, String> {
    let app = em.app;
    let shapes = emitted_shapes(em.emitted);
    let mut table: BTreeMap<String, String> = BTreeMap::new();
    let mut instances: Vec<(String, Pt)> = vec![];
    let mut exports: BTreeSet<String> = BTreeSet::new();
    for line in em.interface.lines() {
        if let Some(rest) = line.strip_prefix("type ") {
            let (c, pt) = rest.split_once(" = ").ok_or_else(|| format!("interface line `{line}`"))?;
            let pt = parse_pt(pt);
            table.insert(pt.text.clone(), c.to_string());
            instances.push((c.to_string(), pt));
        } else if let Some(rest) = line.strip_prefix("export nm_export_") {
            exports.insert(rest.split_once(" = ").map(|x| x.0.to_string()).unwrap_or_default());
        }
    }
    for e in em.exports {
        if !exports.contains(&e.name) {
            return Err(format!("the emission {app} does not export {} (nm_export_{})", e.id, e.name));
        }
    }
    let mut out = String::new();
    let g = |c: &str| format!("{app}::{c}");
    for (c, pt) in &instances {
        let cg = g(c);
        let codes: Result<Vec<String>, String> = pt.args.iter().map(|a| code(a, &table, app)).collect();
        let Ok(codes) = codes else { continue };
        let shape = shapes.get(c);
        match (pt.head.as_str(), codes.len()) {
            ("std.Option", 1) => {
                let a = &codes[0];
                out += &format!(
                    "\nimpl<R: ToNm<{a}>> ToNm<{cg}> for Option<R> {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ v: Arc::new(match self {{ None => {app}::__nm_{c}::C0, Some(x) => {app}::__nm_{c}::C1(x.to_nm()) }}) }}\n    }}\n}}\nimpl<R: OfNm<{a}>> OfNm<{cg}> for Option<R> {{\n    fn of_nm(n: &{cg}) -> Self {{\n        match &*n.v {{ {app}::__nm_{c}::C0 => None, {app}::__nm_{c}::C1(x) => Some(R::of_nm(x)) }}\n    }}\n}}\n"
                );
            }
            ("strata.types.Result" | "std.Result", 2) => {
                let (a, e) = (&codes[0], &codes[1]);
                out += &format!(
                    "\nimpl<A: ToNm<{a}>, E: ToNm<{e}>> ToNm<{cg}> for Result<A, E> {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ v: Arc::new(match self {{ Ok(x) => {app}::__nm_{c}::C0(x.to_nm()), Err(x) => {app}::__nm_{c}::C1(x.to_nm()) }}) }}\n    }}\n}}\nimpl<A: OfNm<{a}>, E: OfNm<{e}>> OfNm<{cg}> for Result<A, E> {{\n    fn of_nm(n: &{cg}) -> Self {{\n        match &*n.v {{ {app}::__nm_{c}::C0(x) => Ok(A::of_nm(x)), {app}::__nm_{c}::C1(x) => Err(E::of_nm(x)) }}\n    }}\n}}\n"
                );
            }
            ("std.Map", 2) => {
                let (k, v) = (&codes[0], &codes[1]);
                let entry = table.get(&format!("std.Tuple2[{}, {}]", pt.args[0].text, pt.args[1].text)).ok_or_else(|| format!("no entry tuple for {}", pt.text))?;
                let eg = g(entry);
                // A Noema map is its entries in key order. Rust's `Ord` and Noema's derived `cmp` agree
                // (both lexicographic by field, then by constructor position; text bytewise), so a
                // `BTreeMap`'s order is the map's.
                out += &format!("\nimpl<K: ToNm<{k}>, V: ToNm<{v}>> ToNm<{cg}> for BTreeMap<K, V> {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ f_0: Arc::new(self.iter().map(|(k, v)| {eg} {{ f_0: k.to_nm(), f_1: v.to_nm() }}).collect()) }}\n    }}\n}}\n");
                out += &format!("\nimpl<K: OfNm<{k}> + Ord, V: OfNm<{v}>> OfNm<{cg}> for BTreeMap<K, V> {{\n    fn of_nm(n: &{cg}) -> Self {{\n        n.f_0.iter().map(|e| (K::of_nm(&e.f_0), V::of_nm(&e.f_1))).collect()\n    }}\n}}\n");
                if pt.args[0].text == "str" && pt.args[1].text == "strata.types.Json[]" {
                    out += &format!("\nimpl ToNm<{cg}> for serde_json::Map<String, serde_json::Value> {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ f_0: Arc::new(self.iter().map(|(k, v)| {eg} {{ f_0: k.to_nm(), f_1: v.to_nm() }}).collect()) }}\n    }}\n}}\nimpl OfNm<{cg}> for serde_json::Map<String, serde_json::Value> {{\n    fn of_nm(n: &{cg}) -> Self {{\n        n.f_0.iter().map(|e| (String::of_nm(&e.f_0), serde_json::Value::of_nm(&e.f_1))).collect()\n    }}\n}}\n");
                }
            }
            ("std.Set", 1) => {
                let a = &codes[0];
                out += &format!("\nimpl<T: ToNm<{a}>> ToNm<{cg}> for BTreeSet<T> {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ f_0: Arc::new(self.iter().map(ToNm::to_nm).collect()) }}\n    }}\n}}\n");
                out += &format!("\nimpl<T: OfNm<{a}> + Ord> OfNm<{cg}> for BTreeSet<T> {{\n    fn of_nm(n: &{cg}) -> Self {{\n        n.f_0.iter().map(T::of_nm).collect()\n    }}\n}}\n");
            }
            (h, k) if h.starts_with("std.Tuple") && h["std.Tuple".len()..].parse::<usize>() == Ok(k) => {
                let vars: Vec<String> = (0..k).map(|i| format!("R{i}")).collect();
                let to_b: Vec<String> = vars.iter().zip(&codes).map(|(v, c)| format!("{v}: ToNm<{c}>")).collect();
                let of_b: Vec<String> = vars.iter().zip(&codes).map(|(v, c)| format!("{v}: OfNm<{c}>")).collect();
                let fields: Vec<String> = (0..k).map(|i| format!("f_{i}: self.{i}.to_nm()")).collect();
                let back: Vec<String> = (0..k).map(|i| format!("R{i}::of_nm(&n.f_{i})")).collect();
                let tup = vars.join(", ");
                out += &format!("\nimpl<{}> ToNm<{cg}> for ({tup},) {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ {} }}\n    }}\n}}\nimpl<{}> OfNm<{cg}> for ({tup},) {{\n    fn of_nm(n: &{cg}) -> Self {{\n        ({},)\n    }}\n}}\n", to_b.join(", "), fields.join(", "), of_b.join(", "), back.join(", "));
            }
            ("std.Ordering", 0) => {
                out += &format!("\nimpl ToNm<{cg}> for std::cmp::Ordering {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ v: Arc::new(match self {{ std::cmp::Ordering::Less => {app}::__nm_{c}::C0, std::cmp::Ordering::Equal => {app}::__nm_{c}::C1, std::cmp::Ordering::Greater => {app}::__nm_{c}::C2 }}) }}\n    }}\n}}\nimpl OfNm<{cg}> for std::cmp::Ordering {{\n    fn of_nm(n: &{cg}) -> Self {{\n        match &*n.v {{ {app}::__nm_{c}::C0 => std::cmp::Ordering::Less, {app}::__nm_{c}::C1 => std::cmp::Ordering::Equal, {app}::__nm_{c}::C2 => std::cmp::Ordering::Greater }}\n    }}\n}}\n");
            }
            (SPECIAL_UUID, 0) => {
                out += &format!("\nimpl ToNm<{cg}> for uuid::Uuid {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ f_0: Arc::from(self.hyphenated().to_string()) }}\n    }}\n}}\nimpl OfNm<{cg}> for uuid::Uuid {{\n    fn of_nm(n: &{cg}) -> Self {{\n        uuid::Uuid::parse_str(&n.f_0).expect(\"a Noema Uuid holds a uuid's text\")\n    }}\n}}\n");
            }
            (SPECIAL_JSON, 0) => {
                let map = table.get("std.Map[str, strata.types.Json[]]").ok_or("no emitted map of Json")?;
                let mg = g(map);
                let e = format!("{app}::__nm_{c}");
                out += &format!(
                    "\nimpl ToNm<{cg}> for serde_json::Value {{\n    fn to_nm(&self) -> {cg} {{\n        {cg} {{ v: Arc::new(match self {{\n            serde_json::Value::Null => {e}::C0,\n            serde_json::Value::Bool(b) => {e}::C1(b.to_nm()),\n            serde_json::Value::Number(x) => {e}::C2(Arc::from(x.to_string())),\n            serde_json::Value::String(s) => {e}::C3(s.to_nm()),\n            serde_json::Value::Array(xs) => {e}::C4(xs.to_nm()),\n            serde_json::Value::Object(m) => {e}::C5(ToNm::<{mg}>::to_nm(m)),\n        }}) }}\n    }}\n}}\nimpl OfNm<{cg}> for serde_json::Value {{\n    fn of_nm(n: &{cg}) -> Self {{\n        match &*n.v {{\n            {e}::C0 => serde_json::Value::Null,\n            {e}::C1(b) => serde_json::Value::Bool(bool::of_nm(b)),\n            {e}::C2(x) => serde_json::Value::Number(serde_json::from_str(x).expect(\"a Noema JNum holds a number's text\")),\n            {e}::C3(s) => serde_json::Value::String(String::of_nm(s)),\n            {e}::C4(xs) => serde_json::Value::Array(OfNm::of_nm(xs)),\n            {e}::C5(m) => serde_json::Value::Object(OfNm::of_nm(m)),\n        }}\n    }}\n}}\n"
                );
            }
            (id, 0) if conv.to.contains(id) || conv.of.contains(id) => {
                let decl = &inp.nl[id];
                let rd = &inp.rust[id];
                let shape = shape.ok_or_else(|| format!("no emitted shape for {c}"))?;
                out += &declared(app, c, decl, rd, shape, conv.to.contains(id), conv.of.contains(id))?;
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The two impls of a declared (non-generic) type.
fn declared(app: &str, c: &str, decl: &NlDecl, rd: &RustDecl, shape: &Shape, to: bool, of: bool) -> Result<String, String> {
    let cg = format!("{app}::{c}");
    let e = format!("{app}::__nm_{c}");
    let path = &rd.path;
    let variants = rust_variants(&rd.item);
    let is_struct = matches!(rd.item, syn::Item::Struct(_));
    // The Rust pattern or constructor of a variant, its fields named by `vars` in Noema order.
    let rust_form = |vi: usize, vars: &[String], order: &[usize]| -> String {
        let (vname, rf) = &variants[vi];
        let head = if is_struct { path.clone() } else { format!("{path}::{vname}") };
        if rf.is_empty() {
            return match &rd.item {
                syn::Item::Struct(s) if matches!(s.fields, syn::Fields::Named(_)) => format!("{head} {{}}"),
                syn::Item::Enum(en) if matches!(en.variants[vi].fields, syn::Fields::Named(_)) => format!("{head} {{}}"),
                syn::Item::Enum(en) if matches!(en.variants[vi].fields, syn::Fields::Unnamed(_)) => format!("{head}()"),
                _ => head,
            };
        }
        let mut by_rust: Vec<String> = vec![String::new(); rf.len()];
        for (k, &ri) in order.iter().enumerate() {
            by_rust[ri] = vars[k].clone();
        }
        if rf[0].0.is_some() {
            let fs: Vec<String> = rf.iter().zip(&by_rust).map(|((n, _), v)| format!("{}: {v}", n.as_ref().unwrap())).collect();
            format!("{head} {{ {} }}", fs.join(", "))
        } else {
            format!("{head}({})", by_rust.join(", "))
        }
    };
    let mut to_arms = vec![];
    let mut of_arms = vec![];
    for (vi, (_, nfields)) in decl.ctors.iter().enumerate() {
        let order = field_order(nfields, &variants[vi].1)?;
        let vars: Vec<String> = (0..nfields.len()).map(|k| format!("x{k}")).collect();
        let pat = rust_form(vi, &vars, &order);
        let to_vals: Vec<String> = vars.iter().map(|v| format!("{v}.to_nm()")).collect();
        let of_vals: Vec<String> = vars.iter().map(|v| format!("OfNm::of_nm({v})")).collect();
        match shape {
            Shape::Record(n) => {
                if *n != nfields.len() || decl.ctors.len() != 1 {
                    return Err(format!("{c}: emitted record of {n} fields"));
                }
                let fs: Vec<String> = to_vals.iter().enumerate().map(|(k, v)| format!("f_{k}: {v}")).collect();
                to_arms.push(format!("{pat} => {cg} {{ {} }}", fs.join(", ")));
                let binds: Vec<String> = vars.iter().enumerate().map(|(k, v)| format!("let {v} = &n.f_{k};")).collect();
                let back = rust_form(vi, &of_vals, &order);
                of_arms.push(format!("{} {back}", binds.join(" ")));
            }
            Shape::Sum(ctors) => {
                if ctors.len() != decl.ctors.len() || ctors[vi] != nfields.len() {
                    return Err(format!("{c}: emitted sum of another shape"));
                }
                let val = if vars.is_empty() { format!("{e}::C{vi}") } else { format!("{e}::C{vi}({})", to_vals.join(", ")) };
                to_arms.push(format!("{pat} => {cg} {{ v: Arc::new({val}) }}"));
                let npat = if vars.is_empty() { format!("{e}::C{vi}") } else { format!("{e}::C{vi}({})", vars.join(", ")) };
                of_arms.push(format!("{npat} => {}", rust_form(vi, &of_vals, &order)));
            }
        }
    }
    let to_body = format!("match self {{ {} }}", to_arms.join(", "));
    let of_body = match shape {
        Shape::Record(_) => format!("{{ {} }}", of_arms[0]),
        Shape::Sum(_) => format!("match &*n.v {{ {} }}", of_arms.join(", ")),
    };
    // A type that borrows (a lifetime) is converted into Noema only.
    let borrows = match &rd.item {
        syn::Item::Struct(s) => !s.generics.params.is_empty(),
        syn::Item::Enum(e) => !e.generics.params.is_empty(),
        _ => false,
    };
    let self_ty = if borrows { format!("{path}<'_>") } else { path.clone() };
    let mut out = String::new();
    if to {
        out += &format!("\nimpl ToNm<{cg}> for {self_ty} {{\n    fn to_nm(&self) -> {cg} {{\n        {to_body}\n    }}\n}}\n");
    }
    if of && !borrows {
        out += &format!("impl OfNm<{cg}> for {path} {{\n    fn of_nm(n: &{cg}) -> Self {{\n        {of_body}\n    }}\n}}\n");
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------
// Rewriting the swapped bodies

/// The new body of a swapped function: convert the arguments, call the export, write the threaded
/// values back, convert the result.
pub fn body(d: &Def, name: &str, planted: Option<&str>, cross: Option<&crate::crossing::Cross>, names: &Names) -> String {
    let sig = d.sig.as_ref().unwrap();
    let mut args = vec![];
    let mut back = vec![];
    let mut pre = String::new();
    for (k, input) in sig.inputs.iter().enumerate() {
        match input {
            syn::FnArg::Receiver(r) => {
                if r.reference.is_some() {
                    args.push("crate::nm_bridge::to(self)".to_string());
                    if r.mutability.is_some() {
                        back.push("*self".to_string());
                    }
                } else {
                    args.push("crate::nm_bridge::to(&self)".to_string());
                }
            }
            syn::FnArg::Typed(pt) => {
                let syn::Pat::Ident(pi) = &*pt.pat else { unreachable!() };
                let n = pi.ident.to_string();
                if let Some(a) = cross.and_then(|c| c.args.get(&k)) {
                    pre += &crate::crossing::arg_pre(a, &n);
                    args.push(crate::crossing::arg_expr(a, &n));
                    continue;
                }
                match &*pt.ty {
                    syn::Type::Reference(r) => {
                        args.push(format!("crate::nm_bridge::to({n})"));
                        if r.mutability.is_some() {
                            back.push(format!("*{n}"));
                        }
                    }
                    _ => args.push(format!("crate::nm_bridge::to(&{n})")),
                }
            }
        }
    }
    // A function of no arguments takes `unit` in Noema (`$names(Unit) := ..`).
    if sig.inputs.is_empty() {
        args.push("crate::nm_bridge::to(&())".to_string());
    }
    let has_ret = !matches!(sig.output, syn::ReturnType::Default);
    // The statements that call one emission and hand its result back: the tail of the body, or,
    // for the planted emission, a block that returns.
    let calls = |module: &str, app: &str, ret: bool| -> String {
        let call = format!("{module}::call(|| {app}::nm_export_{name}({}))", args.join(", "));
        let mut s = String::new();
        if let Some(b) = cross.and_then(|c| c.result.as_ref()) {
            // A borrowed result, resolved against the arguments (module `crossing`).
            s += &format!("let r = {call};\n");
            let tail = crate::crossing::resolve_tail(b, "&r");
            if ret {
                s += &format!("return {{\n{tail}}};\n");
            } else {
                s += &tail;
            }
        } else if back.is_empty() {
            if has_ret && ret {
                s += &format!("return crate::nm_bridge::of(&{call});\n");
            } else if has_ret {
                s += &format!("crate::nm_bridge::of(&{call})\n");
            } else {
                s += &format!("{call};\n");
                if ret {
                    s += "return;\n";
                }
            }
        } else {
            s += &format!("let r = {call};\n");
            let parts = back.len() + usize::from(has_ret);
            let at = |k: usize| if parts == 1 { "&r".to_string() } else { format!("&r.f_{k}") };
            let first = usize::from(has_ret);
            for (k, b) in back.iter().enumerate() {
                s += &format!("{b} = crate::nm_bridge::of({});\n", at(first + k));
            }
            if has_ret {
                s += &format!("{}crate::nm_bridge::of({}){}\n", if ret { "return " } else { "" }, at(0), if ret { ";" } else { "" });
            } else if ret {
                s += "return;\n";
            }
        }
        s
    };
    let mut s = String::from("{\n");
    s += &pre;
    if let Some(switch) = planted {
        // A planted defect this function reaches (noema/core/<crate>/planted): while its switch is on,
        // the planted emission answers, as the Rust it replaces did.
        s += &format!("#[cfg(feature = \"planted-bugs\")]\nif {switch}() {{\n{}}}\n", calls("crate::nm_bridge::planted", &names.planted_app, true));
    }
    s += &calls("crate::nm_bridge", &names.app, false);
    s += "}";
    s
}

/// Byte offset of a (1-based line, 0-based char column) position.
fn offset(text: &str, lc: proc_macro2::LineColumn) -> usize {
    let mut line = 1;
    let mut start = 0;
    if lc.line > 1 {
        for (k, ch) in text.char_indices() {
            if ch == '\n' {
                line += 1;
                if line == lc.line {
                    start = k + 1;
                    break;
                }
            }
        }
    }
    text[start..].char_indices().nth(lc.column).map(|(k, _)| start + k).unwrap_or(text.len())
}

/// Rewrites the bodies of the exported functions of one file: `(ident line, name)` per export.
pub fn rewrite_file(text: &str, defs_by_line: &BTreeMap<usize, (&Def, String, Option<String>, Option<crate::crossing::Cross>)>, names: &Names) -> Result<String, String> {
    let parsed = syn::parse_file(text).map_err(|e| e.to_string())?;
    let mut spans: Vec<(usize, usize, String)> = vec![];
    let mut visit = |sig: &syn::Signature, block: &syn::Block| {
        if let Some((d, name, planted, cross)) = defs_by_line.get(&sig.ident.span().start().line) {
            let a = offset(text, block.brace_token.span.open().start());
            let b = offset(text, block.brace_token.span.close().end());
            spans.push((a, b, body(d, name, planted.as_deref(), cross.as_ref(), names)));
        }
    };
    for item in &parsed.items {
        match item {
            syn::Item::Fn(f) => visit(&f.sig, &f.block),
            // Inherent methods and the methods of an impl of one of the crate's traits.
            syn::Item::Impl(imp) => {
                for ii in &imp.items {
                    if let syn::ImplItem::Fn(f) = ii {
                        visit(&f.sig, &f.block);
                    }
                }
            }
            // A trait's default method (an extension trait is implemented once: its default body is
            // that impl's method).
            syn::Item::Trait(tr) => {
                for ti in &tr.items {
                    if let syn::TraitItem::Fn(f) = ti {
                        if let Some(b) = &f.default {
                            visit(&f.sig, b);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if spans.len() != defs_by_line.len() {
        return Err(format!("found {} of {} functions to rewrite", spans.len(), defs_by_line.len()));
    }
    spans.sort();
    let mut out = String::new();
    let mut at = 0;
    for (a, b, new) in spans {
        out += &text[at..a];
        out += &new;
        at = b;
    }
    out += &text[at..];
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_noema_type_reads_with_its_module() {
        let t = parse_nl("map(str, adt($Json, []))", "strata.types").unwrap();
        assert_eq!(t, Nl::Map(Box::new(Nl::Name("str".into())), Box::new(Nl::Adt("strata.types.Json".into(), vec![]))));
        assert_eq!(parse_nl("arrow(str, [], option(adt(strata.types.RecordId, [])))", "").unwrap(), Nl::Arrow);
        assert_eq!(parse_nl("tuple(int, option(u64))", "").unwrap(), Nl::Tuple(vec![Nl::Name("int".into()), Nl::Option(Box::new(Nl::Name("u64".into())))]));
    }

    #[test]
    fn a_program_type_and_its_code() {
        let mut table = BTreeMap::new();
        table.insert("strata.types.X[]".to_string(), "Tstrata_types_X".to_string());
        let pt = parse_pt("std.Map[str, array[strata.types.X[]]]");
        assert_eq!(pt.args.len(), 2);
        assert_eq!(code(&pt.args[1], &table, "nmk_app").unwrap(), "Arc<Vec<nmk_app::Tstrata_types_X>>");
        assert_eq!(code(&pt.args[0], &table, "nmk_app").unwrap(), "Arc<String>");
    }

    #[test]
    fn emitted_shapes_are_read() {
        let text = "#[derive(Clone)]\npub struct Tstd_Map_1 {\npub f_0: Arc<Vec<Tstd_Tuple2_2>>,\n}\n#[derive(Clone)]\npub enum __nm_Tx {\nC0,\nC1(u8),\nC2(Arc<dyn Fn(u8, u8) -> u8>, Big),\n}\n#[derive(Clone)]\npub struct Tx { pub v: Arc<__nm_Tx> }\n";
        let s = emitted_shapes(&[text.to_string()]);
        assert_eq!(s["Tstd_Map_1"], Shape::Record(1));
        assert_eq!(s["Tx"], Shape::Sum(vec![0, 1, 2]));
    }

    fn decls(nl: &str, rust: &[&str]) -> (BTreeMap<String, NlDecl>, BTreeMap<String, RustDecl>) {
        let nl = nl_decls(&[nl.to_string()]);
        let mut rs = BTreeMap::new();
        for src in rust {
            let item: syn::Item = syn::parse_str(src).unwrap();
            let name = match &item {
                syn::Item::Struct(s) => s.ident.to_string(),
                syn::Item::Enum(e) => e.ident.to_string(),
                _ => unreachable!(),
            };
            let open = openness(&item, false);
            rs.insert(format!("strata.types.{name}"), RustDecl { path: format!("t::{name}"), item, open });
        }
        (nl, rs)
    }

    #[test]
    fn records_pair_by_field_name_and_sums_by_position() {
        let (nl, rs) = decls(
            "module strata.types.\ntype $A :: A(b: str, a: option(int)).\ntype $V :: Null() | List(value: array(adt($V, []))) | Pair(x: adt($A, []), y: u64).\n",
            &["pub struct A { pub a: Option<usize>, pub b: String }", "pub enum V { Null, List(Vec<V>), Pair { y: u64, x: A } }"],
        );
        let c = convertible(&nl, &rs, &BTreeMap::new());
        assert!(c.of.contains("strata.types.A") && c.of.contains("strata.types.V"), "{:?}", c.why);
        let rec = declared("nmk_app", "Tstrata_types_A", &nl["strata.types.A"], &rs["strata.types.A"], &Shape::Record(2), true, true).unwrap();
        assert!(rec.contains("t::A { a: x1, b: x0 } => nmk_app::Tstrata_types_A { f_0: x0.to_nm(), f_1: x1.to_nm() }"), "{rec}");
        let sum = declared("nmk_app", "Tstrata_types_V", &nl["strata.types.V"], &rs["strata.types.V"], &Shape::Sum(vec![0, 1, 2]), true, true).unwrap();
        assert!(sum.contains("t::V::Pair { y: x1, x: x0 } => nmk_app::Tstrata_types_V { v: Arc::new(nmk_app::__nm_Tstrata_types_V::C2(x0.to_nm(), x1.to_nm())) }"), "{sum}");
    }

    #[test]
    fn a_byte_buffer_pairs_with_vec_u8() {
        let (nl, rs) = decls("module strata.types.\ntype $Secret :: Secret(v: bytes).\n", &["pub struct Secret(pub Vec<u8>);"]);
        let c = convertible(&nl, &rs, &BTreeMap::new());
        assert!(c.to.contains("strata.types.Secret") && c.of.contains("strata.types.Secret"), "{:?}", c.why);
    }

    #[test]
    fn a_private_field_or_a_float_mismatch_is_not_convertible_and_refuses_its_users() {
        let (nl, rs) = decls(
            "module strata.types.\ntype $A :: A(b: str).\ntype $B :: B(a: adt($A, [])).\ntype $C :: C(c: u64).\n",
            &["pub struct A { b: String }", "pub struct B { pub a: A }", "pub struct C { pub c: f64 }"],
        );
        let c = convertible(&nl, &rs, &BTreeMap::new());
        assert!(c.to.is_empty() && c.of.is_empty(), "{:?}", c.to);
        assert!(c.why["strata.types.A"].contains("private"));
        assert!(c.why["strata.types.B"].contains("strata.types.A"));
        assert!(c.why["strata.types.C"].contains("f64"));
    }

    fn def_of(src: &str, params: &[&str], ret: &str) -> Def {
        let f: syn::ItemFn = syn::parse_str(src).unwrap();
        Def {
            id: "strata.kernel.m.f".into(),
            module: "m".into(),
            file: "src/m.rs".into(),
            line: 1,
            end_line: 1,
            rust: "m::f".into(),
            kind: "fn",
            tvars: vec![],
            params: params.iter().map(|t| ("X".to_string(), t.to_string())).collect(),
            ret: ret.into(),
            rules: BTreeSet::new(),
            doc: String::new(),
            body: Some((*f.block).clone()),
            owner: None,
            rust_name: "f".into(),
            rust_params: vec![],
            rust_param_tys: vec![],
            sig: Some(f.sig.clone()),
            self_rust: None,
            public: true,
            trait_impl: false,
            trait_own: false,
        }
    }

    #[test]
    fn a_field_never_read_goes_with_its_initializers() {
        let text = "struct I {\n    user: u8,\n    tag: u8,\n}\nfn f() -> I {\n    I {\n        user: 1,\n        tag: 2,\n    }\n}\nfn g() -> I {\n    I { tag: 3, user: 4 }\n}\n";
        let out = remove_items(text, &BTreeSet::from([2])).unwrap();
        assert_eq!(out, "struct I {\n    tag: u8,\n}\nfn f() -> I {\n    I {\n        tag: 2,\n    }\n}\nfn g() -> I {\n    I { tag: 3,  }\n}\n"); // rustfmt tidies the space
    }

    /// A dependency crate's function never calls the crate's own (rule dependency-crate): an edge the
    /// graph matched by method name out of it does not keep the crate's function in Rust, and the
    /// holes of the dependency's translation that a definition reaches do.
    #[test]
    fn a_dependency_does_not_call_the_crate_and_its_holes_count() {
        let f = def_of("pub fn f(x: u8) -> u8 { x }", &["u8"], "u8");
        let mut g = def_of("pub fn admits(x: u8) -> u8 { x }", &["u8"], "u8");
        g.id = "strata.kernel.m.g".into();
        g.rust = "m::g".into();
        let mut k = def_of("pub fn admits(x: u8) -> u8 { x }", &["u8"], "u8");
        k.id = "strata.dep.k".into();
        k.rust = "strata_dep::k".into();
        k.file = "../dep/src/lib.rs".into();
        let defs = vec![f, g, k];
        // k (the dependency) "calls" f by a method name; g calls the dependency's k.
        let edges = vec![vec![], vec![2], vec![0]];
        let texts = vec!["module strata.kernel.m.\ndef $f :: arrow(u8, [], u8).\n$f(X) := X.\ndef $g :: arrow(u8, [], u8).\n$g(X) := app(ref(strata.dep.k), X).\n".to_string()];
        let dep = vec!["module strata.dep.\ndef $k :: arrow(u8, [], u8).\n$k(X) := hole(u8, \"x\").\n".to_string()];
        let empty = BTreeMap::new();
        let inp = |dep_texts: &'_ [String]| -> Plan {
            plan(&PlanInput { defs: &defs, edges: &edges, rust_callers: &[], prefix: "strata.kernel", nl: &BTreeMap::new(), rust: &BTreeMap::new(), aliases: &empty, nl_texts: &texts, dep_texts, planted: &[], held: &BTreeMap::new() }).unwrap()
        };
        let p = inp(&dep);
        assert_eq!(p.exports.iter().map(|e| e.rust.as_str()).collect::<Vec<_>>(), ["m::f"], "{:?}", p.kept);
        assert_eq!(p.kept.iter().map(|k| (k.rust.as_str(), k.class.as_str())).collect::<Vec<_>>(), [("m::g", "reaches-hole")]);
        assert!(p.kept[0].reason.contains("strata.dep.k"), "{}", p.kept[0].reason);
        // Without the dependency's translation the hole is not seen.
        assert_eq!(inp(&[]).exports.len(), 2);
    }

    /// Rust that is no definition (a function the translation refused) stays Rust: what it calls
    /// stays Rust too (rule boundary-at-the-edge), and so does what that calls. Found by the
    /// projections swap: the refused `ProjectionDb::build_step` called the swapped `Shape::row` once a
    /// row, converting the whole shape at each call.
    #[test]
    fn what_refused_rust_calls_stays_rust() {
        let f = def_of("pub fn f(x: u8) -> u8 { x }", &["u8"], "u8");
        let mut g = def_of("pub fn g(x: u8) -> u8 { x }", &["u8"], "u8");
        g.id = "strata.kernel.m.g".into();
        g.rust = "m::g".into();
        let mut h = def_of("pub fn h(x: u8) -> u8 { x }", &["u8"], "u8");
        h.id = "strata.kernel.m.h".into();
        h.rust = "m::h".into();
        h.public = false;
        let defs = vec![f, g, h];
        // g calls the private h; the refused Rust calls g.
        let edges = vec![vec![], vec![2], vec![]];
        let texts = vec!["module strata.kernel.m.\ndef $f :: arrow(u8, [], u8).\n$f(X) := X.\ndef $g :: arrow(u8, [], u8).\n$g(X) := X.\ndef $h :: arrow(u8, [], u8).\n$h(X) := X.\n".to_string()];
        let empty = BTreeMap::new();
        let callers = vec![("m::Db::step".to_string(), vec![1])];
        let p = |rust_callers: &[(String, Vec<usize>)]| -> Plan {
            plan(&PlanInput { defs: &defs, edges: &edges, rust_callers, prefix: "strata.kernel", nl: &BTreeMap::new(), rust: &BTreeMap::new(), aliases: &empty, nl_texts: &texts, dep_texts: &[], planted: &[], held: &BTreeMap::new() }).unwrap()
        };
        assert_eq!(p(&[]).exports.len(), 2, "without the refused caller f and g swap");
        let with = p(&callers);
        assert_eq!(with.exports.iter().map(|e| e.rust.as_str()).collect::<Vec<_>>(), ["m::f"]);
        assert_eq!(with.kept.iter().map(|k| (k.rust.as_str(), k.class.as_str())).collect::<Vec<_>>(), [("m::g", "called-by-rust")]);
        assert!(with.kept[0].reason.contains("m::Db::step"), "{}", with.kept[0].reason);
        // Holding g is then stale: it would stay Rust without the hold.
        let held = BTreeMap::from([("m::g".to_string(), "slow".to_string())]);
        let e = plan(&PlanInput { defs: &defs, edges: &edges, rust_callers: &callers, prefix: "strata.kernel", nl: &BTreeMap::new(), rust: &BTreeMap::new(), aliases: &empty, nl_texts: &texts, dep_texts: &[], planted: &[], held: &held }).err().expect("a stale hold is refused");
        assert!(e.contains("m::g (m::Db::step stays Rust") && e.contains("would stay Rust anyway"), "{e}");
        // Without the refused caller the hold is what keeps g in Rust.
        let p = plan(&PlanInput { defs: &defs, edges: &edges, rust_callers: &[], prefix: "strata.kernel", nl: &BTreeMap::new(), rust: &BTreeMap::new(), aliases: &empty, nl_texts: &texts, dep_texts: &[], planted: &[], held: &held }).unwrap();
        assert_eq!(p.kept.iter().map(|k| (k.rust.as_str(), k.class.as_str())).collect::<Vec<_>>(), [("m::g", "held")]);
    }

    /// A hold is stale only when Rust staying for a reason of its own calls it. Two public functions
    /// that call each other (the kernel's `World::step` and `operations::invoke`): holding one keeps
    /// the other in Rust by rule boundary-at-the-edge, and that derived Rust must not make the hold
    /// itself look stale. Before the fix the check refused the hold, while removing it swapped both.
    #[test]
    fn a_hold_in_a_cycle_is_not_stale() {
        let f = def_of("pub fn f(x: u8) -> u8 { x }", &["u8"], "u8");
        let mut g = def_of("pub fn g(x: u8) -> u8 { x }", &["u8"], "u8");
        g.id = "strata.kernel.m.g".into();
        g.rust = "m::g".into();
        let defs = vec![f, g];
        // f calls g and g calls f.
        let edges = vec![vec![1], vec![0]];
        let texts = vec!["module strata.kernel.m.\ndef $f :: arrow(u8, [], u8).\n$f(X) := X.\ndef $g :: arrow(u8, [], u8).\n$g(X) := X.\n".to_string()];
        let empty = BTreeMap::new();
        let run = |held: &BTreeMap<String, String>| plan(&PlanInput { defs: &defs, edges: &edges, rust_callers: &[], prefix: "strata.kernel", nl: &BTreeMap::new(), rust: &BTreeMap::new(), aliases: &empty, nl_texts: &texts, dep_texts: &[], planted: &[], held });
        assert_eq!(run(&BTreeMap::new()).unwrap().exports.len(), 2, "without a hold both swap");
        let held = BTreeMap::from([("m::g".to_string(), "slow".to_string())]);
        let p = run(&held).expect("holding one function of the cycle is not stale");
        assert!(p.exports.is_empty());
        let mut kept: Vec<(&str, &str)> = p.kept.iter().map(|k| (k.rust.as_str(), k.class.as_str())).collect();
        kept.sort();
        assert_eq!(kept, [("m::f", "called-by-rust"), ("m::g", "held")]);
        // Holding both is accepted: neither is reached from Rust that stays for a reason of its own.
        // (One would do; the check does not ask which.)
        let both = BTreeMap::from([("m::g".to_string(), "slow".to_string()), ("m::f".to_string(), "slow".to_string())]);
        assert_eq!(run(&both).unwrap().kept.iter().filter(|k| k.class == "held").count(), 2);
    }

    /// A dependency crate's type is named by its own crate's path, a module it reads by the crate it
    /// comes from, and converts only when it and its fields are `pub`.
    #[test]
    fn a_dependency_type_is_named_by_its_crate() {
        let module = |rust_path: &str, file: &str, src: &str| crate::Module { rust_path: rust_path.into(), file: file.into(), items: vec![syn::parse_str(src).unwrap()] };
        let modules = vec![
            module("world", "src/world.rs", "pub struct Own { pub a: u8 }"),
            module("strata_kernel::world", "../kernel/src/world.rs", "pub struct World { pub a: u8 }"),
            module("strata_kernel::model_core::tenant_rule_language", "../model-core/src/tenant_rule_language.rs", "pub enum Expr { A }"),
            module("strata_kernel::ops", "../kernel/src/ops.rs", "pub struct Budget { pub(crate) left: u8 }"),
        ];
        let id = |m: &str| format!("p.{}", m.replace("::", "."));
        let r = rust_decls(Path::new("/nonexistent"), &modules, &id, &BTreeSet::from(["strata_kernel".to_string()]));
        assert_eq!(r["p.world.Own"].path, "crate::world::Own");
        assert_eq!(r["p.strata_kernel.world.World"].path, "strata_kernel::world::World");
        assert_eq!(r["p.strata_kernel.model_core.tenant_rule_language.Expr"].path, "strata_model_core::tenant_rule_language::Expr");
        assert!(r["p.strata_kernel.ops.Budget"].open.is_err(), "a pub(crate) field of another crate does not convert");
    }

    #[test]
    fn a_function_of_no_arguments_passes_unit() {
        let d = def_of("pub fn names() -> String { String::new() }", &["unit"], "str");
        assert!(body(&d, "names", None, None, &Names::of("nmk")).contains("nm_export_names(crate::nm_bridge::to(&()))"));
    }

    #[test]
    fn a_trait_impl_method_and_a_default_method_are_rewritten() {
        let text = "pub trait Ext {\n    fn a(&self) -> u8 {\n        1\n    }\n}\nimpl Ext for X {\n    fn b(&self) -> u8 {\n        2\n    }\n}\n";
        let a = def_of("pub fn a(x: &X) -> u8 { 1 }", &["adt(strata.types.X, [])"], "u8");
        let b = def_of("pub fn b(x: &X) -> u8 { 2 }", &["adt(strata.types.X, [])"], "u8");
        let mut by_line = BTreeMap::new();
        by_line.insert(2, (&a, "a".to_string(), None, None));
        by_line.insert(7, (&b, "b".to_string(), None, None));
        let out = rewrite_file(text, &by_line, &Names::of("nmk")).unwrap();
        assert!(out.contains("nm_export_a(") && out.contains("nm_export_b("), "{out}");
        assert!(out.contains("pub trait Ext") && out.contains("impl Ext for X"));
    }

    #[test]
    fn a_swapped_body_converts_calls_and_writes_the_threaded_values_back() {
        let d = def_of("pub fn f(a: &A, n: usize, m: &mut B) -> bool { true }", &["adt(strata.types.A, [])", "int", "adt(strata.types.B, [])"], "tuple(bool, adt(strata.types.B, []))");
        let b = body(&d, "m__f", None, None, &Names::of("nmk"));
        assert!(b.contains("nmk_app::nm_export_m__f(crate::nm_bridge::to(a), crate::nm_bridge::to(&n), crate::nm_bridge::to(m))"), "{b}");
        assert!(b.contains("*m = crate::nm_bridge::of(&r.f_1);") && b.contains("crate::nm_bridge::of(&r.f_0)"), "{b}");
        let d = def_of("pub fn f(m: &mut B) { }", &["adt(strata.types.B, [])"], "adt(strata.types.B, [])");
        assert!(body(&d, "m__f", None, None, &Names::of("nmk")).contains("*m = crate::nm_bridge::of(&r);"));
    }

    #[test]
    fn a_borrowed_result_is_resolved_and_a_generic_without_its_rust_parameter_stays_rust() {
        let (nl, rs) = decls("module strata.types.\ntype $A :: A(b: str).\n", &["pub struct A { pub b: String }"]);
        let c = convertible(&nl, &rs, &BTreeMap::new());
        let p = Pairing { nl: &nl, rust: &rs, aliases: &BTreeMap::new(), assume_to: c.to, assume_of: c.of };
        let cx = crate::crossing::Ctx { texts: &[], prefix: "strata.kernel", statics: vec![] };
        let ok = def_of("pub fn f(a: &A, xs: &[Option<A>]) -> Vec<A> { vec![] }", &["adt(strata.types.A, [])", "array(option(adt(strata.types.A, [])))"], "array(adt(strata.types.A, []))");
        assert!(sig_problem(&p, &ok, &cx, "m__f").is_ok_and(|c| c.is_empty()));
        // A text borrowed from the argument: resolved in its texts (module crossing).
        let borrowed = def_of("pub fn f(a: &A) -> &str { &a.b }", &["adt(strata.types.A, [])"], "str");
        let r = sig_problem(&p, &borrowed, &cx, "m__f").unwrap().result.unwrap();
        assert!(r.text && r.roots == vec![crate::crossing::Root::Ref("a".into())], "{r:?}");
        let mut generic = def_of("pub fn f(a: &A) -> bool { true }", &["adt(strata.types.A, [])"], "bool");
        generic.tvars = vec!["T".into()];
        assert_eq!(sig_problem(&p, &generic, &cx, "m__f").unwrap_err().0, "generic");
    }

    #[test]
    fn an_unused_item_is_removed_with_its_docs() {
        let text = "use x;\n\n/// Doc.\n#[inline]\nfn dead() -> u8 {\n    1\n}\n\npub fn live() {}\n";
        let out = remove_items(text, &BTreeSet::from([5])).unwrap();
        assert_eq!(out, "use x;\n\npub fn live() {}\n");
        let text = "struct S<'a> {\n    a: &'a u8,\n}\n\nimpl<'a> S<'a> {\n    fn f(&self) {}\n}\n\nfn g() {}\n";
        assert_eq!(remove_items(text, &BTreeSet::from([1])).unwrap(), "\nfn g() {}\n", "rustfmt drops the leading blank line");
    }

    #[test]
    fn a_planted_definition_must_replace_one_of_the_same_type_and_name_its_switch() {
        let crate_texts = vec!["module m.\ndef $a :: arrow(i64, [], i64).\n$a(T) := T.\ndef $b :: int.\n".to_string()];
        let sw = BTreeMap::from([("m.a".to_string(), "crate::m::on".to_string())]);
        let ok = "module m.\ndef $a :: arrow(i64, [], i64).\n$a(T) := lit(i64(0)).\nnote $a :: doc(\"the bug\").\n";
        let p = planted_defs(&crate_texts, &[("p.nl".into(), ok.into())], &sw).unwrap();
        assert_eq!(p, vec![PlantedDef { id: "m.a".into(), switch: "crate::m::on".into(), file: "p.nl".into() }]);
        let nothing = "module m.\ndef $c :: int.\n$c(X) := X.\n";
        let e = planted_defs(&crate_texts, &[("p.nl".into(), nothing.into())], &BTreeMap::from([("m.c".to_string(), "crate::m::on".to_string())])).unwrap_err();
        assert!(e.contains("m.c replaces nothing"), "{e}");
        let retyped = "module m.\ndef $a :: arrow(i64, [], int).\n$a(T) := lit(int(0)).\n";
        let e = planted_defs(&crate_texts, &[("p.nl".into(), retyped.into())], &sw).unwrap_err();
        assert!(e.contains("m.a has type arrow(i64, [], int), but the definition it replaces has type arrow(i64, [], i64)"), "{e}");
        assert!(planted_defs(&crate_texts, &[("p.nl".into(), ok.into())], &BTreeMap::new()).unwrap_err().contains("m.a names no switch"));
        let stray = BTreeMap::from([("m.a".to_string(), "crate::m::on".to_string()), ("m.z".to_string(), "crate::m::on".to_string())]);
        assert!(planted_defs(&crate_texts, &[("p.nl".into(), ok.into())], &stray).unwrap_err().contains("names m.z, which no planted file defines"));
        let twice = planted_defs(&crate_texts, &[("p.nl".into(), ok.into()), ("q.nl".into(), ok.into())], &sw).unwrap_err();
        assert!(twice.contains("planted twice"), "{twice}");
    }

    #[test]
    fn a_function_reaching_a_planted_definition_answers_from_the_planted_emission_while_its_switch_is_on() {
        let d = def_of("pub fn f(a: &A, m: &mut B) -> bool { true }", &["adt(strata.types.A, [])", "adt(strata.types.B, [])"], "tuple(bool, adt(strata.types.B, []))");
        let b = body(&d, "m__f", Some("crate::m::on"), None, &Names::of("nmk"));
        let planted = b.find("#[cfg(feature = \"planted-bugs\")]\nif crate::m::on() {").expect(&b);
        let main = b.find("crate::nm_bridge::call(|| nmk_app::nm_export_m__f(").expect(&b);
        assert!(planted < main, "{b}");
        assert!(b.contains("crate::nm_bridge::planted::call(|| nmkp_app::nm_export_m__f(crate::nm_bridge::to(a), crate::nm_bridge::to(m)))"), "{b}");
        assert!(b.contains("*m = crate::nm_bridge::of(&r.f_1);\nreturn crate::nm_bridge::of(&r.f_0);\n}"), "{b}");
        let d = def_of("pub fn f(a: &A) { }", &["adt(strata.types.A, [])"], "unit");
        let b = body(&d, "m__f", Some("crate::m::on"), None, &Names::of("nmk"));
        assert!(b.contains("nmkp_app::nm_export_m__f(crate::nm_bridge::to(a)));\nreturn;\n}"), "{b}");
        assert!(!body(&d, "m__f", None, None, &Names::of("nmk")).contains("planted"));
    }

    #[test]
    fn holes_reach_their_callers() {
        let text = "module m.\ndef $a :: int.\n$a(X) := app(ref($b), X).\n$b(X) := hole(int, \"r\").\n$c(X) := X.\n$d(X) := refused(int, \"float-d2\").\n$e(X) := app(ref(m.refused), X).\n".to_string();
        let (refs, holes) = nl_defs(&[text]);
        let r = reaching_holes(&refs, &holes);
        assert!(r.contains("m.a") && r.contains("m.b") && !r.contains("m.c"));
        assert!(r.contains("m.d") && !r.contains("m.e"), "a scan refusal is held like a hole");
    }
}

// ------------------------------------------------------------------------------------------------
// Removing what the swap left unused

/// Removes the items whose name is at one of `lines` (the compiler's `dead_code` positions): a free
/// item or an inherent method, with its attributes and doc comments, and the blank line before it.
pub fn remove_items(text: &str, lines: &BTreeSet<usize>) -> Result<String, String> {
    use syn::spanned::Spanned;
    let parsed = syn::parse_file(text).map_err(|e| e.to_string())?;
    let mut spans: Vec<(usize, usize)> = vec![];
    let mut found: BTreeSet<usize> = BTreeSet::new();
    let mut take = |ident_line: usize, whole: proc_macro2::Span| {
        if lines.contains(&ident_line) {
            found.insert(ident_line);
            spans.push((offset(text, whole.start()), offset(text, whole.end())));
        }
    };
    fn ident_of(item: &syn::Item) -> Option<&syn::Ident> {
        match item {
            syn::Item::Fn(f) => Some(&f.sig.ident),
            syn::Item::Const(c) => Some(&c.ident),
            syn::Item::Static(s) => Some(&s.ident),
            syn::Item::Struct(s) => Some(&s.ident),
            syn::Item::Enum(e) => Some(&e.ident),
            syn::Item::Type(t) => Some(&t.ident),
            _ => None,
        }
    }
    for item in &parsed.items {
        if let Some(id) = ident_of(item) {
            take(id.span().start().line, item.span());
        }
        if let syn::Item::Impl(imp) = item {
            if imp.trait_.is_none() {
                for ii in &imp.items {
                    match ii {
                        syn::ImplItem::Fn(f) => take(f.sig.ident.span().start().line, ii.span()),
                        syn::ImplItem::Const(c) => take(c.ident.span().start().line, ii.span()),
                        _ => {}
                    }
                }
            }
        }
    }
    // A removed type's impls go with it.
    let removed_types: BTreeSet<String> = parsed
        .items
        .iter()
        .filter_map(|it| match it {
            syn::Item::Struct(x) if lines.contains(&x.ident.span().start().line) => Some(x.ident.to_string()),
            syn::Item::Enum(x) if lines.contains(&x.ident.span().start().line) => Some(x.ident.to_string()),
            _ => None,
        })
        .collect();
    for item in &parsed.items {
        if let syn::Item::Impl(imp) = item {
            if let syn::Type::Path(tp) = &*imp.self_ty {
                if tp.path.segments.last().is_some_and(|s| removed_types.contains(&s.ident.to_string())) {
                    spans.push((offset(text, item.span().start()), offset(text, item.span().end())));
                }
            }
        }
    }
    // A named field never read (what only swapped code read): the field, and its initializer in every
    // struct literal of the file (a private struct's literals are in its own module).
    let mut parts: Vec<(usize, usize)> = vec![];
    let mut dead_fields: BTreeSet<(String, String)> = BTreeSet::new();
    for item in &parsed.items {
        if let syn::Item::Struct(s) = item {
            if let syn::Fields::Named(named) = &s.fields {
                for f in &named.named {
                    let id = f.ident.as_ref().unwrap();
                    if lines.contains(&id.span().start().line) {
                        found.insert(id.span().start().line);
                        parts.push((offset(text, f.span().start()), offset(text, f.span().end())));
                        dead_fields.insert((s.ident.to_string(), id.to_string()));
                    }
                }
            }
        }
    }
    if !dead_fields.is_empty() {
        struct Inits<'a> {
            dead: &'a BTreeSet<(String, String)>,
            text: &'a str,
            out: Vec<(usize, usize)>,
        }
        impl<'ast> syn::visit::Visit<'ast> for Inits<'_> {
            fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
                let name = e.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
                for fv in &e.fields {
                    if let syn::Member::Named(m) = &fv.member {
                        if self.dead.contains(&(name.clone(), m.to_string())) {
                            self.out.push((offset(self.text, fv.span().start()), offset(self.text, fv.span().end())));
                        }
                    }
                }
                syn::visit::visit_expr_struct(self, e);
            }
        }
        let mut v = Inits { dead: &dead_fields, text, out: vec![] };
        syn::visit::Visit::visit_file(&mut v, &parsed);
        parts.extend(v.out);
    }
    if found.len() != lines.len() {
        let missing: Vec<&usize> = lines.difference(&found).collect();
        return Err(format!("no removable item at lines {missing:?}"));
    }
    // A part (a field, an initializer) with its trailing comma; its whole line when nothing else is on it.
    let mut cuts: Vec<(usize, usize)> = vec![];
    for (a, b) in parts {
        let mut b = b;
        let rest = &text[b..];
        if let Some(k) = rest.find(|c: char| !c.is_whitespace()) {
            if rest[k..].starts_with(',') {
                b += k + 1;
            }
        }
        let ls = text[..a].rfind('\n').map(|k| k + 1).unwrap_or(0);
        let le = text[b..].find('\n').map(|k| b + k + 1).unwrap_or(text.len());
        if text[ls..a].trim().is_empty() && text[b..le].trim().is_empty() {
            cuts.push((ls, le));
        } else {
            cuts.push((a, b));
        }
    }
    for (a, b) in spans {
        // From the start of the item's first line to the end of its last, and one blank line before.
        let mut a = text[..a].rfind('\n').map(|k| k + 1).unwrap_or(0);
        if text[..a].ends_with("\n\n") {
            a -= 1;
        }
        let b = text[b..].find('\n').map(|k| b + k + 1).unwrap_or(text.len());
        cuts.push((a, b));
    }
    cuts.sort();
    let mut out = String::new();
    let mut at = 0;
    for (a, b) in cuts {
        if a < at {
            continue;
        }
        out += &text[at..a];
        at = b;
    }
    out += &text[at..];
    Ok(out)
}
