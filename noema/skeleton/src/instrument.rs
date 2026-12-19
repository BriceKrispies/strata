//! `--instrument DIR`: a copy of the crate whose functions record their calls (WG-7256).
//!
//! Every function the skeleton turned into a hole is rewritten, in the copy only, to
//!
//! ```text
//! fn f(a: A, b: &mut B) -> R {
//!     let __rec_on = crate::__strata_rec::on("<noema id>");
//!     let __rec_args = if __rec_on { vec![show!(a), show!(*b)] } else { vec![] };
//!     let __rec_ret: R = (|| -> R { <the original body> })();
//!     if __rec_on { crate::__strata_rec::record("<noema id>", __rec_args, vec![show!(*b)], show!(__rec_ret)); }
//!     __rec_ret
//! }
//! ```
//!
//! `show!` prints a value with `Debug` when its type has it and as an opaque marker otherwise (autoref
//! specialisation), so a call whose arguments cannot be read back is recorded as such and dropped by
//! the corpus builder instead of failing the build. The `&mut` parameters are printed again after the
//! call: the skeleton threads them (`mut-threading`), so their final values are part of the result.
//!
//! Not instrumented (listed in `instrument.json`): `const fn`, a result type that holds a reference or
//! a lifetime (a closure cannot name it the same way) or `impl Trait`, a parameter that is not a plain
//! name, and trait default methods.
//!
//! The copy records only when `STRATA_RECORD_DIR` is set, at most `STRATA_RECORD_CAP` (default 64)
//! distinct calls per function and none above `STRATA_RECORD_BYTES` (default 65536) bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::visit_mut::VisitMut;

pub const REC_MODULE: &str = r#"//! Call recorder of the instrumented copy (noema/skeleton --instrument). Not part of Strata.
#![allow(missing_docs, dead_code, clippy::all)]
use std::collections::{HashMap, HashSet};
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};

pub struct W<'a, T: ?Sized>(pub &'a T);
pub trait ViaDebug {
    fn show(&self) -> String;
}
impl<'a, T: ?Sized + std::fmt::Debug> ViaDebug for W<'a, T> {
    fn show(&self) -> String {
        format!("{:?}", self.0)
    }
}
pub trait ViaOpaque {
    fn show(&self) -> String;
}
impl<'a, T: ?Sized> ViaOpaque for &W<'a, T> {
    fn show(&self) -> String {
        String::from("\u{1}opaque")
    }
}

#[macro_export]
macro_rules! __rec_show {
    ($e:expr) => {{
        #[allow(unused_imports)]
        use $crate::__strata_rec::{ViaDebug as _, ViaOpaque as _};
        (&$crate::__strata_rec::W(&$e)).show()
    }};
}

struct State {
    dir: Option<std::path::PathBuf>,
    cap: usize,
    bytes: usize,
    counts: HashMap<&'static str, usize>,
    seen: HashSet<u64>,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        let env = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        Mutex::new(State {
            dir: std::env::var_os("STRATA_RECORD_DIR").map(Into::into),
            cap: env("STRATA_RECORD_CAP", 64),
            bytes: env("STRATA_RECORD_BYTES", 65536),
            counts: HashMap::new(),
            seen: HashSet::new(),
        })
    })
}

pub fn on(id: &'static str) -> bool {
    let s = state().lock().unwrap_or_else(|e| e.into_inner());
    s.dir.is_some() && s.counts.get(id).copied().unwrap_or(0) < s.cap
}

pub fn record(id: &'static str, args: Vec<String>, post: Vec<String>, ret: String) {
    use std::hash::{Hash, Hasher};
    let line = serde_json::json!({ "id": id, "args": args, "post": post, "ret": ret }).to_string();
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if line.len() > s.bytes {
        return;
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    line.hash(&mut h);
    if !s.seen.insert(h.finish()) {
        return;
    }
    let cap = s.cap;
    let n = s.counts.entry(id).or_insert(0);
    if *n >= cap {
        return;
    }
    *n += 1;
    if let Some(dir) = s.dir.clone() {
        let path = dir.join(format!("calls-{}-{}.jsonl", module_path!().replace("::", "-"), std::process::id()));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{line}");
        }
    }
}
"#;

/// Why a function was not instrumented, by id.
pub type Skipped = BTreeMap<String, String>;

struct Rewriter<'a> {
    /// (file, line of the ident) -> noema id.
    ids: &'a BTreeMap<(String, usize), String>,
    file: String,
    skipped: &'a mut Skipped,
    done: usize,
}

fn has_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && {
            let s = a.meta.to_token_stream().to_string();
            s.contains("test") || s.contains("testkit") || s.contains("planted")
        }
    })
}

/// Whether a result type can be named by a closure as written.
fn ret_problem(ty: &syn::Type) -> Option<&'static str> {
    let s = ty.to_token_stream().to_string();
    if s.contains("impl ") {
        return Some("result is impl Trait");
    }
    if s.contains('&') || s.contains('\'') {
        return Some("result holds a reference or lifetime");
    }
    None
}

impl Rewriter<'_> {
    fn rewrite(&mut self, sig: &mut syn::Signature, block: &mut syn::Block) {
        let key = (self.file.clone(), sig.ident.span().start().line);
        let Some(id) = self.ids.get(&key).cloned() else { return };
        if sig.constness.is_some() {
            self.skipped.insert(id, "const fn".into());
            return;
        }
        let ret: TokenStream = match &sig.output {
            syn::ReturnType::Default => quote!(()),
            syn::ReturnType::Type(_, t) => {
                if let Some(p) = ret_problem(t) {
                    self.skipped.insert(id, p.into());
                    return;
                }
                t.to_token_stream()
            }
        };
        let mut pre = Vec::new();
        let mut post = Vec::new();
        for input in &sig.inputs {
            match input {
                syn::FnArg::Receiver(r) => {
                    pre.push(quote!(crate::__rec_show!(self)));
                    if r.reference.is_some() && r.mutability.is_some() {
                        post.push(quote!(crate::__rec_show!(self)));
                    }
                }
                syn::FnArg::Typed(pt) => {
                    let syn::Pat::Ident(pi) = &*pt.pat else {
                        self.skipped.insert(id.clone(), "a parameter is a pattern".into());
                        return;
                    };
                    if pi.subpat.is_some() || pi.by_ref.is_some() {
                        self.skipped.insert(id.clone(), "a parameter is a pattern".into());
                        return;
                    }
                    let name = &pi.ident;
                    pre.push(quote!(crate::__rec_show!(#name)));
                    if let syn::Type::Reference(r) = &*pt.ty {
                        if r.mutability.is_some() {
                            post.push(quote!(crate::__rec_show!(#name)));
                        }
                    }
                }
            }
        }
        let body = &*block;
        let new: syn::Block = syn::parse_quote!({
            let __rec_on = crate::__strata_rec::on(#id);
            let __rec_args: ::std::vec::Vec<::std::string::String> =
                if __rec_on { ::std::vec![#(#pre),*] } else { ::std::vec::Vec::new() };
            #[allow(clippy::redundant_closure_call, unused_mut)]
            let __rec_ret: #ret = (|| -> #ret #body)();
            if __rec_on {
                crate::__strata_rec::record(#id, __rec_args, ::std::vec![#(#post),*], crate::__rec_show!(__rec_ret));
            }
            __rec_ret
        });
        *block = new;
        self.done += 1;
    }
}

impl VisitMut for Rewriter<'_> {
    fn visit_item_mod_mut(&mut self, m: &mut syn::ItemMod) {
        if !has_cfg_test(&m.attrs) {
            syn::visit_mut::visit_item_mod_mut(self, m);
        }
    }
    fn visit_item_fn_mut(&mut self, f: &mut syn::ItemFn) {
        if has_cfg_test(&f.attrs) {
            return;
        }
        self.rewrite(&mut f.sig, &mut f.block);
    }
    fn visit_item_impl_mut(&mut self, i: &mut syn::ItemImpl) {
        if has_cfg_test(&i.attrs) {
            return;
        }
        for item in &mut i.items {
            if let syn::ImplItem::Fn(f) = item {
                if !has_cfg_test(&f.attrs) {
                    self.rewrite(&mut f.sig, &mut f.block);
                }
            }
        }
    }
    // Trait declarations (default methods) and nested fns inside bodies are left alone.
    fn visit_item_trait_mut(&mut self, _: &mut syn::ItemTrait) {}
    fn visit_block_mut(&mut self, _: &mut syn::Block) {}
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let p = e.path();
        let name = e.file_name();
        if name == "target" {
            continue;
        }
        if p.is_dir() {
            copy_dir(&p, &to.join(&name))?;
        } else {
            fs::copy(&p, to.join(&name))?;
        }
    }
    Ok(())
}

/// Writes the instrumented copy of `crate_dir` over `out` (which must be a copy target: its `src`
/// is replaced). `ids` maps (source file relative to the crate, ident line) to the Noema id.
/// A definition's file, relative to the crate: a file of the crate as is, and a file of another
/// crate (read with `--with-module`, given relative to the working directory) as `../<crate>/..`.
fn beside(crate_dir: &Path, rel: &str) -> String {
    if crate_dir.join(rel).exists() {
        return rel.to_string();
    }
    let (Ok(file), Ok(krate)) = (fs::canonicalize(rel), fs::canonicalize(crate_dir)) else { return rel.to_string() };
    match (file.strip_prefix(krate.parent().unwrap_or(&krate)), krate.file_name()) {
        (Ok(inner), Some(_)) => format!("../{}", inner.display()),
        _ => rel.to_string(),
    }
}

pub fn instrument(crate_dir: &Path, out: &Path, ids: &BTreeMap<(String, usize), String>) -> (usize, Skipped) {
    copy_dir(crate_dir, out).unwrap_or_else(|e| crate::die(&format!("cannot copy the crate: {e}")));
    let mut skipped = Skipped::new();
    let mut done = 0;
    let mut files: Vec<String> = ids.keys().map(|k| k.0.clone()).collect();
    files.sort();
    files.dedup();
    for rel in files {
        let path = out.join(beside(crate_dir, &rel));
        let text = fs::read_to_string(&path).unwrap_or_else(|e| crate::die(&format!("cannot read {}: {e}", path.display())));
        let mut file = syn::parse_file(&text).unwrap_or_else(|e| crate::die(&format!("cannot parse {}: {e}", path.display())));
        let mut rw = Rewriter { ids, file: rel.clone(), skipped: &mut skipped, done: 0 };
        rw.visit_file_mut(&mut file);
        done += rw.done;
        fs::write(&path, file.to_token_stream().to_string()).unwrap();
    }
    // Each crate a function was instrumented in gets the recorder: the crate read and any crate a
    // module was read from (`--with-module`, a file `../<crate>/src/..` beside it).
    let mut roots: BTreeSet<PathBuf> = BTreeSet::from([out.to_path_buf()]);
    for rel in ids.keys().map(|k| beside(crate_dir, &k.0)) {
        if let Some(rest) = rel.strip_prefix("../") {
            if let Some((krate, _)) = rest.split_once('/') {
                roots.insert(out.join("..").join(krate));
            }
        }
    }
    for root in roots {
        let lib = root.join("src/lib.rs");
        let lib_text = fs::read_to_string(&lib).unwrap();
        if !lib_text.contains("mod __strata_rec") {
            let file = syn::parse_file(&lib_text).unwrap();
            fs::write(&lib, file.to_token_stream().to_string() + "\n#[doc(hidden)] pub mod __strata_rec;\n").unwrap();
        }
        fs::write(root.join("src/__strata_rec.rs"), REC_MODULE).unwrap();
    }
    (done, skipped)
}
