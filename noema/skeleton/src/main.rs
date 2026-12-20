//! WG-7251: the Noema-language skeleton of a pure Strata crate.
//!
//! Reads one crate's Rust source with syn (no build, no type checking) and writes, with no agent
//! judgement in it:
//!
//! - every struct and enum as a Noema `type`, reusing the specification's native types where the
//!   Rust type is one specc generated into `strata-model-core`;
//! - every function, method and constant as a `def` with its real signature and a `hole`;
//! - `holes.json`: every hole in call-graph dependency order (layers of strongly connected
//!   components), grouped by module, so they can be handed out as waves;
//! - `refusals.json`: everything it cannot map, as a named refusal (file, item, construct, class,
//!   reason). Each class is one translation-rule task.
//!
//! The translation rules are listed in `noema/skeleton/README.md`. Running the generator twice gives
//! the same bytes: every collection is ordered and no time, path or environment value is written.
//!
//! Usage: `strata-nl-skeleton --crate DIR --spec DIR --module-prefix strata.kernel --out DIR`

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use quote::ToTokens;
use serde::Serialize;
use syn::visit::Visit;

mod instrument;
mod model;
mod de;
mod text;
mod debug;
mod bridge;
mod crossing;
mod json;

// ------------------------------------------------------------------------------------------------
// arguments

struct Args {
    crate_dir: PathBuf,
    spec_dir: PathBuf,
    prefix: String,
    out: PathBuf,
    crate_label: String,
    instrument: Option<PathBuf>,
    /// Modules of other crates read with this one (`--with-module strata_model_core::x=FILE`), and the
    /// dependency crate that reads them (`=FILE@strata_kernel`), if it is not this one.
    with_modules: Vec<(String, PathBuf, Option<String>)>,
    /// Dependency crates (rule `dependency-crate`): `--with-crate NAME=DIR=PREFIX=NLDIR`. Their types and
    /// functions are resolved as the dependency's own translation names them (`PREFIX.<module>.<item>`),
    /// and nothing of theirs is written. NLDIR holds the dependency's generated `.nl` files (its
    /// Debug and JSON printers are called, not written again).
    with_crates: Vec<WithCrate>,
    /// `--bridge-plan FILE`: write the swap plan (bridge.rs) instead of only the skeleton.
    bridge_plan: Option<PathBuf>,
    /// `--bridge-generate PLAN`: with `--emitted DIR`, write `--bridge-rs FILE` and the rewritten
    /// sources of the crate's files into `--rewrite-into DIR`.
    bridge_generate: Option<PathBuf>,
    emitted: Option<PathBuf>,
    bridge_rs: Option<PathBuf>,
    rewrite_into: Option<PathBuf>,
    /// The crate's `.nl` files (which definitions are filled and reach no hole).
    nl_dir: Option<PathBuf>,
    /// `--pre-swap-rev REV`: the revision whose source of the crate is read, for a crate the swap
    /// has rewritten (see `swapped_crate`).
    pre_swap_rev: Option<String>,
    /// `--emit-prefix nmk`: the prefix of the crate's emitted crates (`nmk_app`, `nmk_rt`; the
    /// planted emission's `nmkp_app`, ..), one per swapped crate (`noema/core/swap.py`'s table).
    emit_prefix: Option<String>,
}

/// `strata-nl-skeleton --remove-items FILE LINE..`: removes from FILE, in place, the items whose name
/// is on one of the lines (what a swap left unused, as the compiler's `dead_code` lint names it).
fn remove_items_main(mut words: impl Iterator<Item = String>) -> ! {
    let file = PathBuf::from(words.next().unwrap_or_else(|| die("--remove-items FILE LINE..")));
    let lines: BTreeSet<usize> = words.map(|w| w.parse().unwrap_or_else(|_| die("a line number"))).collect();
    let text = fs::read_to_string(&file).unwrap_or_else(|e| die(&format!("cannot read {}: {e}", file.display())));
    let new = bridge::remove_items(&text, &lines).unwrap_or_else(|e| die(&format!("{}: {e}", file.display())));
    fs::write(&file, new).unwrap();
    std::process::exit(0)
}

#[derive(Clone)]
struct WithCrate {
    name: String,
    dir: PathBuf,
    prefix: String,
    nl_dir: PathBuf,
}

fn parse_args() -> Args {
    let mut crate_dir = None;
    let mut spec_dir = None;
    let mut prefix = None;
    let mut out = None;
    let mut label = None;
    let mut instrument = None;
    let mut with_modules = Vec::new();
    let mut with_crates = Vec::new();
    let (mut bridge_plan, mut bridge_generate, mut emitted, mut bridge_rs, mut rewrite_into, mut nl_dir) = (None, None, None, None, None, None);
    let mut pre_swap_rev = None;
    let mut emit_prefix = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut val = || it.next().unwrap_or_else(|| die(&format!("{a} needs a value")));
        match a.as_str() {
            "--crate" => crate_dir = Some(PathBuf::from(val())),
            "--spec" => spec_dir = Some(PathBuf::from(val())),
            "--module-prefix" => prefix = Some(val()),
            "--out" => out = Some(PathBuf::from(val())),
            "--crate-label" => label = Some(val()),
            "--instrument" => instrument = Some(PathBuf::from(val())),
            "--bridge-plan" => bridge_plan = Some(PathBuf::from(val())),
            "--bridge-generate" => bridge_generate = Some(PathBuf::from(val())),
            "--emitted" => emitted = Some(PathBuf::from(val())),
            "--bridge-rs" => bridge_rs = Some(PathBuf::from(val())),
            "--rewrite-into" => rewrite_into = Some(PathBuf::from(val())),
            "--nl-dir" => nl_dir = Some(PathBuf::from(val())),
            "--pre-swap-rev" => pre_swap_rev = Some(val()),
            "--emit-prefix" => emit_prefix = Some(val()),
            "--with-module" => {
                let v = val();
                let (path, file) = v.split_once('=').unwrap_or_else(|| die("--with-module takes CRATE::MODULE=FILE[@DEPENDENCY]"));
                let (file, owner) = match file.split_once('@') {
                    Some((f, o)) => (f, Some(o.to_string())),
                    None => (file, None),
                };
                with_modules.push((path.to_string(), PathBuf::from(file), owner));
            }
            "--with-crate" => {
                let v = val();
                let parts: Vec<&str> = v.split('=').collect();
                let [name, dir, prefix, nl_dir] = parts[..] else {
                    die("--with-crate takes NAME=DIR=PREFIX=NLDIR (e.g. strata_kernel=crates/kernel=strata.kernel=noema/core/kernel)")
                };
                with_crates.push(WithCrate { name: name.into(), dir: dir.into(), prefix: prefix.into(), nl_dir: nl_dir.into() });
            }
            "-h" | "--help" => {
                println!("strata-nl-skeleton --crate DIR --spec DIR --module-prefix PREFIX --out DIR [--crate-label NAME]");
                std::process::exit(0);
            }
            other => die(&format!("unknown argument {other}")),
        }
    }
    let crate_dir = crate_dir.unwrap_or_else(|| die("--crate is required"));
    let crate_label = label.unwrap_or_else(|| {
        crate_dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    });
    Args {
        crate_dir,
        spec_dir: spec_dir.unwrap_or_else(|| die("--spec is required")),
        prefix: prefix.unwrap_or_else(|| die("--module-prefix is required")),
        out: out.unwrap_or_else(|| die("--out is required")),
        crate_label,
        instrument,
        with_modules,
        with_crates,
        bridge_plan,
        bridge_generate,
        emitted,
        bridge_rs,
        rewrite_into,
        nl_dir,
        pre_swap_rev,
        emit_prefix,
    }
}

/// A crate the swap has rewritten (`noema/core/swap.py`: it holds `src/nm_bridge.rs`) is no longer
/// the source of its translation: the swapped functions' bodies call the Noema emission, and the
/// items only they used are deleted (`ledger::Reach` and its Debug printer went that way). Its `.nl`
/// files are the source of the swapped functions from then on. So the generator refuses, by name, to
/// read a swapped crate, except
///
/// - in the bridge modes (`--bridge-plan`, `--bridge-generate`), which `swap.py` runs on the swapped
///   crate by design (the swap reads its own output, so `--check` and a re-swap are idempotent), and
/// - with `--pre-swap-rev REV`: the crate's source at REV (a revision before the swap, read with
///   `git archive` into a temporary directory, its sibling crates linked beside it) is read instead.
///   Rust changed after REV is not seen; `noema/core/<crate>/pre-swap-rev` names the revision.
///
/// Returns the directory to read the crate from, and the temporary directory to remove.
fn swapped_crate(args: &mut Args) -> Result<Option<PathBuf>, String> {
    if !args.crate_dir.join("src/nm_bridge.rs").exists() {
        if args.pre_swap_rev.is_some() {
            return Err(format!("--pre-swap-rev: {} is not swapped (it has no src/nm_bridge.rs); read it as it is", args.crate_dir.display()));
        }
        return Ok(None);
    }
    if args.bridge_plan.is_some() || args.bridge_generate.is_some() {
        return Ok(None);
    }
    if args.instrument.is_some() {
        return Err(format!(
            "{} is swapped (it holds src/nm_bridge.rs): its swapped functions have no Rust body to record; their agreement evidence is what was recorded before the swap",
            args.crate_dir.display()
        ));
    }
    let Some(rev) = args.pre_swap_rev.clone() else {
        return Err(format!(
            "{} is swapped (it holds src/nm_bridge.rs): its Rust is partly the Noema emission and no longer the source of its translation, \
             so a skeleton read from it would be wrong (items the swap deleted would vanish). Change a swapped function in its .nl and re-run \
             noema/core/swap.py; to regenerate the skeleton's whole modules, read the source before the swap: --pre-swap-rev REV \
             (noema/core/<crate>/pre-swap-rev names it)",
            args.crate_dir.display()
        ));
    };
    let git = |dir: &Path, a: &[&str]| -> Vec<u8> {
        let out = std::process::Command::new("git").arg("-C").arg(dir).args(a).output().unwrap_or_else(|e| die(&format!("git: {e}")));
        if !out.status.success() {
            die(&format!("git {}: {}", a.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
        }
        out.stdout
    };
    let crate_abs = fs::canonicalize(&args.crate_dir).unwrap_or_else(|e| die(&format!("{}: {e}", args.crate_dir.display())));
    let top = PathBuf::from(String::from_utf8_lossy(&git(&crate_abs, &["rev-parse", "--show-toplevel"])).trim().to_string());
    let rel = crate_abs.strip_prefix(&top).unwrap_or_else(|_| die("the crate is outside its repository")).to_path_buf();
    let tmp = std::env::temp_dir().join(format!("strata-nl-skeleton-pre-swap-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let tar = git(&top, &["archive", "--format=tar", &rev, "--", &rel.to_string_lossy()]);
    let mut child = std::process::Command::new("tar")
        .arg("-x")
        .arg("-C")
        .arg(&tmp)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| die(&format!("tar: {e}")));
    {
        use std::io::Write as _;
        child.stdin.take().unwrap().write_all(&tar).unwrap();
    }
    if !child.wait().map(|s| s.success()).unwrap_or(false) {
        die("tar could not unpack the pre-swap source");
    }
    let pre = tmp.join(&rel);
    if pre.join("src/nm_bridge.rs").exists() {
        die(&format!("--pre-swap-rev {rev}: the crate is already swapped at that revision (it holds src/nm_bridge.rs); name a revision before the swap"));
    }
    // The crate's siblings (`../model-core`), as they are now, beside the pre-swap copy.
    let (parent, pre_parent) = (crate_abs.parent().unwrap().to_path_buf(), pre.parent().unwrap().to_path_buf());
    for e in fs::read_dir(&parent).unwrap().flatten() {
        if e.path() != crate_abs {
            #[cfg(unix)]
            std::os::unix::fs::symlink(e.path(), pre_parent.join(e.file_name())).unwrap();
        }
    }
    // A module read from a sibling (`--with-module ..=crates/model-core/..`) is read through the copy's parent,
    // so its label stays the same.
    let given_parent = args.crate_dir.parent().map(Path::to_path_buf).unwrap_or_default();
    for (_, file, _) in args.with_modules.iter_mut() {
        if let Ok(r) = file.strip_prefix(&given_parent).map(Path::to_path_buf).or_else(|_| fs::canonicalize(&*file).map_err(|_| ()).and_then(|f| f.strip_prefix(&parent).map(Path::to_path_buf).map_err(|_| ()))) {
            *file = pre_parent.join(r);
        }
    }
    args.crate_dir = pre;
    Ok(Some(tmp))
}

pub(crate) fn die(msg: &str) -> ! {
    eprintln!("strata-nl-skeleton: {msg}");
    std::process::exit(2)
}

// ------------------------------------------------------------------------------------------------
// the specification's native names

/// Types and functions the native specification declares: Rust name -> Noema id.
#[derive(Default)]
struct SpecIndex {
    types: BTreeMap<String, String>,
    /// Number of type parameters of each spec type.
    arity: BTreeMap<String, usize>,
    /// Constructors of each spec type, by Noema id: name and field names (None when positional).
    ctors: BTreeMap<String, Vec<(String, Vec<Option<String>>)>>,
}

/// Split at `sep` outside brackets and quotes.
fn split_top_level(s: &str, sep: char) -> Vec<String> {
    let (mut depth, mut quote, mut cur, mut out) = (0i32, false, String::new(), Vec::new());
    let mut prev = ' ';
    for c in s.chars() {
        if quote {
            if c == '"' && prev != '\\' {
                quote = false;
            }
        } else if c == '"' {
            quote = true;
        } else if c == '(' || c == '[' {
            depth += 1;
        } else if c == ')' || c == ']' {
            depth -= 1;
        } else if c == sep && depth == 0 {
            out.push(std::mem::take(&mut cur));
            prev = c;
            continue;
        }
        cur.push(c);
        prev = c;
    }
    out.push(cur);
    out
}

/// The constructors of a `type $X :: A(f: T) | B() .` line's right-hand side.
fn parse_ctors(rhs: &str) -> Vec<(String, Vec<Option<String>>)> {
    let rhs = rhs.trim().trim_end_matches('.').trim();
    if rhs.is_empty() {
        return vec![];
    }
    split_top_level(rhs, '|')
        .iter()
        .filter_map(|alt| {
            let alt = alt.trim();
            let Some(open) = alt.find('(') else {
                // A constructor with no fields may be written without parentheses (`JNull`).
                return (!alt.is_empty()).then(|| (alt.to_string(), vec![]));
            };
            let name = alt[..open].trim().to_string();
            let inner = &alt[open + 1..alt.rfind(')')?];
            let fields = split_top_level(inner, ',')
                .iter()
                .filter(|f| !f.trim().is_empty())
                .map(|f| {
                    let f = f.trim();
                    let n: String = f.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if !n.is_empty() && f[n.len()..].trim_start().starts_with(':') { Some(n) } else { None }
                })
                .collect();
            Some((name, fields))
        })
        .collect()
}

fn load_spec(dir: &Path) -> SpecIndex {
    let mut idx = SpecIndex::default();
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| die(&format!("cannot read {}: {e}", dir.display())))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "nl"))
        .collect();
    files.sort();
    for f in files {
        let text = fs::read_to_string(&f).unwrap_or_default();
        let mut module = String::new();
        for line in text.lines() {
            if let Some(m) = line.strip_prefix("module ") {
                module = m.trim_end_matches('.').trim().to_string();
            } else if let Some(rest) = line.strip_prefix("type $") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                let after = &rest[name.len()..];
                let arity = if after.starts_with('(') {
                    after[1..after.find(')').unwrap_or(1)].split(',').filter(|s| !s.trim().is_empty()).count()
                } else {
                    0
                };
                let full = format!("{module}.{name}");
                if let Some(rhs) = after.split_once("::").map(|x| x.1) {
                    idx.ctors.entry(full.clone()).or_insert_with(|| parse_ctors(rhs));
                }
                idx.types.entry(name.clone()).or_insert_with(|| full);
                idx.arity.entry(name).or_insert(arity);
            }
        }
    }
    idx
}

// ------------------------------------------------------------------------------------------------
// crate source

struct Module {
    /// Rust path below the crate root, e.g. `ledger` or `expr::eval`.
    rust_path: String,
    /// Source file relative to the crate directory.
    file: String,
    items: Vec<syn::Item>,
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && {
            let s = a.meta.to_token_stream().to_string();
            s.contains("test") || s.contains("testkit") || s.contains("planted")
        }
    })
}

fn load_crate(crate_dir: &Path) -> Vec<Module> {
    let mut out = Vec::new();
    let root = crate_dir.join("src/lib.rs");
    load_file(crate_dir, &root, "", &mut out);
    out.sort_by(|a, b| a.rust_path.cmp(&b.rust_path));
    out
}

/// A trait read as a record of functions (rule dyn-trait-as-record): no generics, no associated items,
/// and every method takes `&self` and has no generics of its own.
fn record_trait(tr: &syn::ItemTrait) -> bool {
    tr.generics.params.iter().all(|p| matches!(p, syn::GenericParam::Lifetime(_)))
        && !tr.items.is_empty()
        && tr.items.iter().all(|i| match i {
            syn::TraitItem::Fn(f) => {
                f.sig.generics.params.iter().all(|p| matches!(p, syn::GenericParam::Lifetime(_)))
                    && matches!(f.sig.inputs.first(), Some(syn::FnArg::Receiver(r)) if r.reference.is_some() && r.mutability.is_none())
            }
            _ => false,
        })
}

/// A source file's label: the crate label and the file below the crate, `x/../` folded away (a module
/// of another crate is `../model-core/src/..` below this one).
fn lbl(prefix: &str, file: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let joined = format!("{prefix}{file}");
    for seg in joined.split('/') {
        if seg == ".." && out.last().is_some_and(|l| *l != "..") {
            out.pop();
        } else {
            out.push(seg);
        }
    }
    out.join("/")
}

fn load_file(crate_dir: &Path, file: &Path, rust_path: &str, out: &mut Vec<Module>) {
    let text = fs::read_to_string(file).unwrap_or_else(|e| die(&format!("cannot read {}: {e}", file.display())));
    let parsed = syn::parse_file(&text).unwrap_or_else(|e| die(&format!("cannot parse {}: {e}", file.display())));
    let rel = file.strip_prefix(crate_dir).unwrap_or(file).to_string_lossy().replace('\\', "/");
    let dir = if file.file_name().is_some_and(|n| n == "lib.rs" || n == "mod.rs") {
        file.parent().unwrap().to_path_buf()
    } else {
        file.with_extension("")
    };
    collect_items(crate_dir, &dir, &rel, rust_path, parsed.items, out);
}

fn collect_items(
    crate_dir: &Path,
    dir: &Path,
    rel: &str,
    rust_path: &str,
    items: Vec<syn::Item>,
    out: &mut Vec<Module>,
) {
    let mut own = Vec::new();
    for item in items {
        match item {
            syn::Item::Mod(m) if is_cfg_test(&m.attrs) => {}
            // The generated bridge to the crate's Noema emission (--bridge-generate) is not the crate's logic.
            syn::Item::Mod(m) if m.ident == "nm_bridge" => {}
            syn::Item::Mod(m) => {
                let name = m.ident.to_string();
                let child = if rust_path.is_empty() { name.clone() } else { format!("{rust_path}::{name}") };
                if let Some((_, inner)) = m.content {
                    collect_items(crate_dir, &dir.join(&name), rel, &child, inner, out);
                } else {
                    let a = dir.join(format!("{name}.rs"));
                    let b = dir.join(&name).join("mod.rs");
                    let f = if a.exists() { a } else { b };
                    load_file(crate_dir, &f, &child, out);
                }
            }
            other => {
                if !item_is_test(&other) {
                    own.push(other)
                }
            }
        }
    }
    out.push(Module { rust_path: rust_path.to_string(), file: rel.to_string(), items: own });
}

fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Fn(x) => &x.attrs,
        syn::Item::Struct(x) => &x.attrs,
        syn::Item::Enum(x) => &x.attrs,
        syn::Item::Impl(x) => &x.attrs,
        syn::Item::Trait(x) => &x.attrs,
        syn::Item::Const(x) => &x.attrs,
        syn::Item::Static(x) => &x.attrs,
        syn::Item::Type(x) => &x.attrs,
        syn::Item::Use(x) => &x.attrs,
        _ => &[],
    }
}

fn item_is_test(item: &syn::Item) -> bool {
    is_cfg_test(item_attrs(item))
}

// ------------------------------------------------------------------------------------------------
// output records

#[derive(Serialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Refusal {
    file: String,
    line: usize,
    item: String,
    construct: String,
    class: String,
    reason: String,
}

#[derive(Serialize, Clone)]
struct Hole {
    id: String,
    module: String,
    file: String,
    line: usize,
    end_line: usize,
    rust: String,
    kind: String,
    layer: usize,
    scc: usize,
    deps: Vec<String>,
    /// Refused items this definition reaches through its calls: it waits for their translation.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    blocked_by: Vec<String>,
    /// Loops in the Rust body (rule `loop-as-recursion`): each becomes a self-recursive `fn` whose
    /// argument is the loop's carried state.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    loops: Vec<LoopInfo>,
    rules: Vec<String>,
}

// ------------------------------------------------------------------------------------------------
// names

fn snake(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// A Rust identifier as a Noema variable: capitalised, never `_`-only.
fn var_name(s: &str, used: &mut BTreeSet<String>) -> String {
    let s = s.trim_start_matches("r#");
    let mut base: String = s
        .split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect();
    if base.is_empty() || !base.chars().next().unwrap().is_alphabetic() {
        base = format!("P{base}");
    }
    let mut name = base.clone();
    let mut n = 1;
    while used.contains(&name) {
        n += 1;
        name = format!("{base}{n}");
    }
    used.insert(name.clone());
    name
}

fn nl_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{{{:x}}}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn doc_of(attrs: &[syn::Attribute]) -> String {
    let mut lines = Vec::new();
    for a in attrs {
        if a.path().is_ident("doc") {
            if let syn::Meta::NameValue(nv) = &a.meta {
                if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) = &nv.value {
                    lines.push(s.value().trim().to_string());
                }
            }
        }
    }
    lines.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn line_of<T: syn::spanned::Spanned>(t: &T) -> usize {
    t.span().start().line
}

fn end_line_of<T: syn::spanned::Spanned>(t: &T) -> usize {
    t.span().end().line
}

// ------------------------------------------------------------------------------------------------
// the local name table

#[derive(Clone)]
struct LocalType {
    module: String,
    id: String,
    generics: Vec<String>,
}

struct Ctx<'a> {
    spec: &'a SpecIndex,
    /// Local struct/enum name -> the modules that declare it.
    local_types: BTreeMap<String, Vec<LocalType>>,
    /// Local type alias name -> (module, generics, aliased type).
    aliases: BTreeMap<String, Vec<(String, Vec<String>, syn::Type)>>,
    /// Types that are refused (by id), with the reason.
    refused_types: BTreeMap<String, String>,
    prefix: String,
    /// Per module: imported name -> absolute path (`crate::..` or an external crate path).
    imports: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    /// Per module: glob import paths.
    globs: BTreeMap<String, Vec<Vec<String>>>,
    /// Types declared per module: (module, name).
    declared: BTreeSet<(String, String)>,
    /// Set while `map_ty_owned` maps a type: a `&mut T` at any depth reads as `T`.
    mut_ok: std::cell::Cell<bool>,
    /// Modules of other crates read with this one: external path (`strata_model_core::tenant_rule_language`)
    /// -> the local module it is read as (`model_core::tenant_rule_language`).
    extern_mods: BTreeMap<String, String>,
    /// Traits read as records of functions (rule dyn-trait-as-record): id -> method names, in order.
    record_traits: BTreeMap<String, Vec<(String, usize)>>,
    /// Per trait name: its impls in the crate (module, self type, associated types), for rule
    /// single-impl-bound.
    trait_impls: BTreeMap<String, Vec<(String, syn::Type, Vec<(String, syn::Type)>)>>,
    /// Dependency crates (rule dependency-crate): the local root their modules are read under (the
    /// crate's name, `strata_kernel`) -> the prefix of their own translation (`strata.kernel`).
    foreign: BTreeMap<String, String>,
}

impl Ctx<'_> {
    /// The dependency crate a module of this run belongs to, if any: (local root, its prefix).
    fn foreign_of(&self, module: &str) -> Option<(&String, &String)> {
        self.foreign.iter().find(|(root, _)| module == root.as_str() || module.starts_with(&format!("{root}::")))
    }
}

/// What a type name resolves to.
enum Target {
    Local(String, String),
    Alias(String, String),
    Spec(String),
    External(Vec<String>),
}

/// The scope a type is read in.
struct Scope<'s> {
    module: &'s str,
    /// Type parameters in scope: Rust name -> Noema variable.
    generics: BTreeMap<String, String>,
    /// Generic parameters bound by `Fn` traits: name -> the arrow they stand for.
    fn_bounds: BTreeMap<String, String>,
    self_ty: Option<String>,
}

#[derive(Debug)]
struct Refuse {
    class: &'static str,
    reason: String,
}

fn refuse(class: &'static str, reason: impl Into<String>) -> Refuse {
    Refuse { class, reason: reason.into() }
}

impl<'a> Ctx<'a> {
    fn module_id(&self, module: &str) -> String {
        if let Some((root, prefix)) = self.foreign_of(module) {
            let rest = &module[root.len()..];
            return format!("{prefix}{}", rest.replace("::", "."));
        }
        if module.is_empty() {
            self.prefix.clone()
        } else {
            format!("{}.{}", self.prefix, module.replace("::", "."))
        }
    }

    /// The absolute form of a `use` path written in `module`, with paths into another crate's module
    /// read here (rule `extern-module`) turned into local ones, and that module's own `crate::` paths
    /// into its crate's.
    fn absolute(&self, module: &str, segs: &[String]) -> Vec<String> {
        let mut p = self.absolute_raw(module, segs);
        // Only a `crate::` the source wrote names the other crate's root; a relative path
        // (`self::x`, `state::Record`) is already resolved below the module's local path.
        if segs.first().map(String::as_str) == Some("crate") {
            // The innermost module read from another crate that holds `module` (a dependency crate
            // holds the modules it reads in turn: `strata_kernel::model_core::tenant_rule_language`).
            let owner = self
                .extern_mods
                .iter()
                .filter(|(_, local)| module == local.as_str() || module.starts_with(&format!("{local}::")))
                .max_by_key(|(_, local)| local.len());
            if let Some((ext, _)) = owner {
                p[0] = ext.split("::").next().unwrap().to_string();
            }
        }
        let hit = self
            .extern_mods
            .iter()
            .filter(|(ext, _)| {
                let e: Vec<&str> = ext.split("::").collect();
                p.len() >= e.len() && p.iter().zip(&e).all(|(a, b)| a == b)
            })
            .max_by_key(|(ext, _)| ext.len());
        if let Some((ext, local)) = hit {
            let n = ext.split("::").count();
            let mut out = vec!["crate".to_string()];
            out.extend(local.split("::").map(String::from));
            out.extend(p[n..].iter().cloned());
            return out;
        }
        p
    }

    fn absolute_raw(&self, module: &str, segs: &[String]) -> Vec<String> {
        let mut base: Vec<String> = if module.is_empty() { vec![] } else { module.split("::").map(String::from).collect() };
        // A path through an imported name (`use x::y as language; language::Shape`).
        if segs.len() > 1 {
            if let Some(base_path) = self.imports.get(module).and_then(|m| m.get(&segs[0])) {
                let mut out = base_path.clone();
                out.extend(segs[1..].iter().cloned());
                return out;
            }
        }
        match segs.first().map(String::as_str) {
            Some("crate") => segs.to_vec(),
            Some("self") => {
                let mut out = vec!["crate".to_string()];
                out.extend(base);
                out.extend(segs[1..].iter().cloned());
                out
            }
            Some("super") => {
                let mut rest = segs;
                while rest.first().map(String::as_str) == Some("super") {
                    base.pop();
                    rest = &rest[1..];
                }
                let mut out = vec!["crate".to_string()];
                out.extend(base);
                out.extend(rest.iter().cloned());
                out
            }
            Some(first) if self.is_module(&if module.is_empty() { first.to_string() } else { format!("{module}::{first}") }) => {
                let mut out = vec!["crate".to_string()];
                out.extend(base);
                out.extend(segs.iter().cloned());
                out
            }
            Some(first) if self.is_module(first) => {
                let mut out = vec!["crate".to_string()];
                out.extend(segs.iter().cloned());
                out
            }
            _ => segs.to_vec(),
        }
    }

    fn is_module(&self, m: &str) -> bool {
        self.imports.contains_key(m)
    }

    /// Resolves the type name `name` as seen from `module`, following imports and re-exports.
    fn resolve_name(&self, module: &str, name: &str, depth: usize) -> Option<Target> {
        if depth > 16 {
            return None;
        }
        if self.declared.contains(&(module.to_string(), name.to_string())) {
            return Some(Target::Local(module.to_string(), name.to_string()));
        }
        if self.aliases.get(name).is_some_and(|c| c.iter().any(|a| a.0 == module)) {
            return Some(Target::Alias(module.to_string(), name.to_string()));
        }
        if let Some(path) = self.imports.get(module).and_then(|m| m.get(name)) {
            return self.resolve_path(path, depth + 1);
        }
        for g in self.globs.get(module).into_iter().flatten() {
            if g.first().map(String::as_str) == Some("crate") {
                let gm = g[1..].join("::");
                if let Some(t) = self.resolve_name(&gm, name, depth + 1) {
                    return Some(t);
                }
            } else if g.first().map(String::as_str) == Some("strata_model_core") && self.spec.types.contains_key(name) {
                return Some(Target::Spec(name.to_string()));
            }
        }
        None
    }

    fn resolve_path(&self, path: &[String], depth: usize) -> Option<Target> {
        let last = path.last()?.clone();
        match path.first().map(String::as_str) {
            Some("crate") => self.resolve_name(&path[1..path.len() - 1].join("::"), &last, depth),
            Some("strata_model_core") => Some(if self.spec.types.contains_key(&last) {
                Target::Spec(last)
            } else {
                Target::External(path.to_vec())
            }),
            _ => Some(Target::External(path.to_vec())),
        }
    }

    fn map_ty(&self, ty: &syn::Type, sc: &Scope, rules: &mut BTreeSet<String>) -> Result<String, Refuse> {
        self.map_ty_in(ty, sc, rules, false)
    }

    /// As `map_ty`, with a `&mut T` anywhere in the type read as `T` (rule mut-ref-as-value).
    fn map_ty_owned(&self, ty: &syn::Type, sc: &Scope, rules: &mut BTreeSet<String>) -> Result<String, Refuse> {
        let was = self.mut_ok.replace(true);
        let r = self.map_ty_in(ty, sc, rules, true);
        self.mut_ok.set(was);
        r
    }

    fn map_ty_in(&self, ty: &syn::Type, sc: &Scope, rules: &mut BTreeSet<String>, mut_ok: bool) -> Result<String, Refuse> {
        use syn::Type as T;
        match ty {
            T::Reference(r) => {
                if r.mutability.is_some() {
                    if !mut_ok && !self.mut_ok.get() {
                        return Err(refuse("mut-ref-nested", "a `&mut` inside a type (only a parameter's outer `&mut` is threaded)"));
                    }
                    // Where a `&mut` is held (a struct field) or returned (an accessor), the value
                    // itself is carried: rule mut-ref-as-value.
                    rules.insert("mut-ref-as-value".into());
                }
                if let T::Slice(s) = &*r.elem {
                    return Ok(format!("array({})", self.map_ty_in(&s.elem, sc, rules, mut_ok)?));
                }
                self.map_ty_in(&r.elem, sc, rules, mut_ok)
            }
            T::Paren(p) => self.map_ty_in(&p.elem, sc, rules, mut_ok),
            T::Group(g) => self.map_ty_in(&g.elem, sc, rules, mut_ok),
            T::Slice(s) => Ok(format!("array({})", self.map_ty_in(&s.elem, sc, rules, mut_ok)?)),
            T::Array(a) => Ok(format!("array({})", self.map_ty_in(&a.elem, sc, rules, mut_ok)?)),
            T::Tuple(t) => {
                if t.elems.is_empty() {
                    return Ok("unit".into());
                }
                if t.elems.len() > 8 {
                    return Err(refuse("tuple-arity", format!("a tuple of {} elements (Noema tuples take 2 to 8)", t.elems.len())));
                }
                let parts: Result<Vec<_>, _> = t.elems.iter().map(|e| self.map_ty_in(e, sc, rules, mut_ok)).collect();
                Ok(format!("tuple({})", parts?.join(", ")))
            }
            T::Never(_) => Err(refuse("never-type", "the never type `!`")),
            T::ImplTrait(it) => self.map_bounds(&it.bounds, sc, rules, "impl-trait"),
            T::TraitObject(to) => self.map_bounds(&to.bounds, sc, rules, "dyn-trait"),
            T::BareFn(f) => {
                let mut dom = Vec::new();
                for i in &f.inputs {
                    dom.push(self.map_ty_in(&i.ty, sc, rules, mut_ok)?);
                }
                let cod = match &f.output {
                    syn::ReturnType::Default => "unit".to_string(),
                    syn::ReturnType::Type(_, t) => self.map_ty_in(t, sc, rules, mut_ok)?,
                };
                Ok(curry(&dom, &cod))
            }
            T::Path(p) => {
                if p.qself.is_some() {
                    return Err(refuse("associated-type", format!("the qualified path `{}`", ty.to_token_stream())));
                }
                self.map_path(&p.path, sc, rules)
            }
            other => Err(refuse("type-form", format!("the type `{}`", other.to_token_stream()))),
        }
    }

    fn map_bounds(
        &self,
        bounds: &syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>,
        sc: &Scope,
        rules: &mut BTreeSet<String>,
        what: &str,
    ) -> Result<String, Refuse> {
        for b in bounds {
            if let syn::TypeParamBound::Trait(t) = b {
                let last = t.path.segments.last().unwrap();
                let name = last.ident.to_string();
                // A trait of the crate read as a record of functions (rule dyn-trait-as-record).
                let as_ty = syn::Type::Path(syn::TypePath { qself: None, path: t.path.clone() });
                if let Ok(mapped) = self.map_ty(&as_ty, sc, &mut BTreeSet::new()) {
                    if let Some(id) = mapped.strip_prefix("adt(").and_then(|x| x.split(',').next()) {
                        if self.record_traits.contains_key(id) {
                            rules.insert("dyn-trait-as-record".into());
                            return Ok(mapped);
                        }
                    }
                }
                match name.as_str() {
                    "Fn" | "FnOnce" => {
                        rules.insert("fn-trait-as-arrow".into());
                        return self.fn_arrow(last, sc, rules);
                    }
                    "FnMut" => return Err(refuse("fnmut", format!("an `{what}` FnMut closure (mutable captured state)"))),
                    "ToString" | "Display" => {
                        rules.insert("into-string-as-str".into());
                        return Ok("str".into());
                    }
                    "Into" | "AsRef"
                        if matches!(&last.arguments, syn::PathArguments::AngleBracketed(a)
                            if a.to_token_stream().to_string().replace(' ', "") == "<String>" || a.to_token_stream().to_string().replace(' ', "") == "<str>") =>
                    {
                        rules.insert("into-string-as-str".into());
                        return Ok("str".into());
                    }
                    "Iterator" | "IntoIterator" | "DoubleEndedIterator" | "ExactSizeIterator" => {
                        rules.insert("iterator-as-array".into());
                        let item = assoc_arg(last, "Item")
                            .ok_or_else(|| refuse("iterator-item", format!("an `{what}` {name} without `Item = ..`")))?;
                        return Ok(format!("array({})", self.map_ty(item, sc, rules)?));
                    }
                    _ => {}
                }
            }
        }
        Err(refuse(
            if what == "dyn-trait" { "trait-object" } else { "impl-trait" },
            format!("the {what} `{}`", bounds.to_token_stream()),
        ))
    }

    /// The argument types and the result type of a `Fn*(A..) -> R` bound.
    /// A closure type's arguments and result. An `&mut A` argument is threaded, as a function's
    /// `&mut` parameter is (rule mut-threading): the closure takes `A` and returns its new value
    /// after its own result, `Fn(&mut A, B) -> R` being `arrow(A, [], arrow(B, [], tuple(R, A)))`
    /// (`A` alone when `R` is unit).
    fn fn_parts(&self, seg: &syn::PathSegment, sc: &Scope, rules: &mut BTreeSet<String>) -> Result<(Vec<String>, String), Refuse> {
        if let syn::PathArguments::Parenthesized(p) = &seg.arguments {
            let mut dom = Vec::new();
            let mut threaded = Vec::new();
            for i in &p.inputs {
                match i {
                    syn::Type::Reference(r) if r.mutability.is_some() => {
                        let a = self.map_ty_owned(&r.elem, sc, rules)?;
                        rules.insert("mut-threading".into());
                        threaded.push(a.clone());
                        dom.push(a);
                    }
                    _ => dom.push(self.map_ty(i, sc, rules)?),
                }
            }
            let cod = match &p.output {
                syn::ReturnType::Default => "unit".to_string(),
                syn::ReturnType::Type(_, t) => self.map_ty(t, sc, rules)?,
            };
            if threaded.is_empty() {
                return Ok((dom, cod));
            }
            let mut parts = Vec::new();
            if cod != "unit" {
                parts.push(cod);
            }
            parts.extend(threaded);
            let cod = if parts.len() == 1 { parts.pop().unwrap() } else { format!("tuple({})", parts.join(", ")) };
            return Ok((dom, cod));
        }
        Err(refuse("fn-trait", "a Fn bound without its signature"))
    }

    fn fn_arrow(&self, seg: &syn::PathSegment, sc: &Scope, rules: &mut BTreeSet<String>) -> Result<String, Refuse> {
        let (dom, cod) = self.fn_parts(seg, sc, rules)?;
        Ok(curry(&dom, &cod))
    }

    fn map_path(&self, path: &syn::Path, sc: &Scope, rules: &mut BTreeSet<String>) -> Result<String, Refuse> {
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = path.segments.last().unwrap();
        let name = last.ident.to_string();
        let args: Vec<&syn::Type> = match &last.arguments {
            syn::PathArguments::AngleBracketed(a) => a
                .args
                .iter()
                .filter_map(|g| if let syn::GenericArgument::Type(t) = g { Some(t) } else { None })
                .collect(),
            _ => vec![],
        };
        let arg = |i: usize, rules: &mut BTreeSet<String>| -> Result<String, Refuse> {
            let t = args.get(i).ok_or_else(|| refuse("type-args", format!("`{name}` without its type arguments")))?;
            self.map_ty(t, sc, rules)
        };
        if segs.len() == 1 {
            if let Some(v) = sc.generics.get(&name) {
                return Ok(v.clone());
            }
            if let Some(a) = sc.fn_bounds.get(&name) {
                return Ok(a.clone());
            }
        }
        if name == "Self" && segs.len() == 1 {
            return sc.self_ty.clone().ok_or_else(|| refuse("self-type", "`Self` outside an impl"));
        }
        if segs.len() == 2 {
            if let Some(a) = sc.fn_bounds.get(&format!("{}::{}", segs[0], segs[1])) {
                return Ok(a.clone());
            }
        }
        if segs.first().is_some_and(|s| s == "Self") && segs.len() > 1 {
            return Err(refuse("associated-type", format!("the associated type `{}`", path.to_token_stream())));
        }
        let prim = match name.as_str() {
            "bool" | "char" | "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128" | "f32" | "f64" => {
                Some(name.clone())
            }
            "usize" | "isize" => {
                rules.insert("usize-as-int".into());
                Some("int".into())
            }
            "String" | "str" => Some("str".into()),
            _ => None,
        };
        if let Some(p) = prim {
            return Ok(p);
        }
        match name.as_str() {
            "Box" | "Arc" | "Rc" => {
                // Box<str>, Arc<str>, Arc<[T]> fall out of the inner mapping.
                if let Some(syn::Type::Slice(s)) = args.first() {
                    return Ok(format!("array({})", self.map_ty(&s.elem, sc, rules)?));
                }
                return arg(0, rules);
            }
            "Cow" => {
                if let Some(syn::Type::Slice(s)) = args.first() {
                    return Ok(format!("array({})", self.map_ty(&s.elem, sc, rules)?));
                }
                return arg(0, rules);
            }
            "Vec" | "VecDeque" => return Ok(format!("array({})", arg(0, rules)?)),
            "Option" => return Ok(format!("option({})", arg(0, rules)?)),
            "BTreeMap" | "HashMap" => {
                if name == "HashMap" {
                    rules.insert("hashmap-as-ordered-map".into());
                }
                return Ok(format!("map({}, {})", arg(0, rules)?, arg(1, rules)?));
            }
            "BTreeSet" | "HashSet" => {
                if name == "HashSet" {
                    rules.insert("hashmap-as-ordered-map".into());
                }
                return Ok(format!("set({})", arg(0, rules)?));
            }
            "Ordering" if segs.len() == 1 || segs.iter().any(|s| s == "cmp") => return Ok("ordering".into()),
            "Result" if segs.len() == 1 || segs.iter().any(|s| s == "result") => {
                if args.len() == 2 {
                    let id = self.spec.types.get("Result").cloned().unwrap_or_else(|| "strata.types.Result".into());
                    return Ok(format!("adt({id}, [{}, {}])", arg(0, rules)?, arg(1, rules)?));
                }
                return Err(refuse("result-alias", format!("the one-argument result alias `{}`", path.to_token_stream())));
            }
            "Value" if segs.iter().any(|s| s == "serde_json") => {
                let id = self.spec.types.get("Json").cloned().unwrap_or_else(|| "strata.types.Json".into());
                return Ok(format!("adt({id}, [])"));
            }
            "Map" if segs.iter().any(|s| s == "serde_json") => {
                let id = self.spec.types.get("Json").cloned().unwrap_or_else(|| "strata.types.Json".into());
                return Ok(format!("map(str, adt({id}, []))"));
            }
            _ => {}
        }
        // A formatter is the text written so far (threaded as `&mut String` is), and formatting into
        // text cannot fail, so `fmt::Result` is `unit` (rule formatter-as-str).
        if name == "Formatter" {
            rules.insert("formatter-as-str".into());
            return Ok("str".into());
        }
        if name == "Result" && segs.len() == 2 && segs[0] == "fmt" {
            rules.insert("formatter-as-str".into());
            return Ok("unit".into());
        }
        if segs.iter().any(|s| s == "fmt") || matches!(name.as_str(), "Formatter") {
            return Err(refuse("formatter", format!("the formatting type `{}`", path.to_token_stream())));
        }
        if segs.iter().any(|s| s == "sha2" || s == "digest") || matches!(name.as_str(), "Sha256" | "Digest") {
            return Err(refuse("foreign-crate", format!("the sha2 type `{}`", path.to_token_stream())));
        }
        // Resolve the name through the module's imports and the crate's re-exports.
        let target = if segs.len() == 1 {
            self.resolve_name(sc.module, &name, 0)
        } else {
            let abs = self.absolute(sc.module, &segs);
            self.resolve_path(&abs, 0)
        };
        let local_or_spec = match target {
            Some(Target::Alias(m, n)) => {
                let (_, gen, aliased) = self.aliases[&n].iter().find(|a| a.0 == m).unwrap();
                if !gen.is_empty() {
                    return Err(refuse("generic-alias", format!("the generic type alias `{name}`")));
                }
                rules.insert("alias-expanded".into());
                let inner = Scope { module: &m, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                return self.map_ty(aliased, &inner, rules);
            }
            Some(Target::Local(m, n)) => {
                let lt = self.local_types[&n].iter().find(|c| c.module == m).unwrap().clone();
                if let Some(r) = self.refused_types.get(&lt.id) {
                    return Err(refuse("refused-dependency", format!("uses the refused type `{}` ({r})", lt.id)));
                }
                let mut targs = Vec::new();
                for i in 0..lt.generics.len() {
                    targs.push(arg(i, rules)?);
                }
                return Ok(format!("adt({}, [{}])", lt.id, targs.join(", ")));
            }
            Some(Target::Spec(n)) => Some(n),
            Some(Target::External(p)) => {
                let last = p.last().cloned().unwrap_or_default();
                if p.first().map(String::as_str) == Some("serde_json") && (last == "Map" || last == "Value") {
                    let id = self.spec.types.get("Json").cloned().unwrap_or_else(|| "strata.types.Json".into());
                    return Ok(if last == "Map" { format!("map(str, adt({id}, []))") } else { format!("adt({id}, [])") });
                }
                if p.first().map(String::as_str) == Some("strata_model_core") {
                    return Err(refuse(
                        "non-native-model-type",
                        format!("`{}` is a model-core type the native specification does not declare", p.join("::")),
                    ));
                }
                if p.first().map(String::as_str) == Some("std") && (last == "Ordering") {
                    return Ok("ordering".into());
                }
                None
            }
            None => None,
        };
        if let Some(n) = local_or_spec.or_else(|| if segs.len() == 1 && self.spec.types.contains_key(&name) && !self.local_types.contains_key(&name) { Some(name.clone()) } else { None }) {
            let id = self.spec.types[&n].clone();
            let k = self.spec.arity.get(&n).copied().unwrap_or(0);
            let mut targs = Vec::new();
            for i in 0..k {
                targs.push(arg(i, rules)?);
            }
            return Ok(format!("adt({id}, [{}])", targs.join(", ")));
        }
        if self.local_types.contains_key(&name) {
            return Err(refuse("ambiguous-name", format!("the type `{name}` is declared in several modules and no import picks one")));
        }
        Err(refuse("unknown-type", format!("the type `{}` is neither local, native nor mapped", path.to_token_stream())))
    }
}

/// The leaves of a `use` tree: (path, rename), where the rename `*` marks a glob.
fn use_leaves(tree: &syn::UseTree, prefix: &mut Vec<String>, out: &mut Vec<(Vec<String>, Option<String>)>) {
    match tree {
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            use_leaves(&p.tree, prefix, out);
            prefix.pop();
        }
        syn::UseTree::Name(n) => {
            let mut path = prefix.clone();
            path.push(n.ident.to_string());
            out.push((path, None));
        }
        syn::UseTree::Rename(r) => {
            let mut path = prefix.clone();
            path.push(r.ident.to_string());
            out.push((path, Some(r.rename.to_string())));
        }
        syn::UseTree::Glob(_) => out.push((prefix.clone(), Some("*".into()))),
        syn::UseTree::Group(g) => {
            for t in &g.items {
                use_leaves(t, prefix, out);
            }
        }
    }
}

fn assoc_arg<'p>(seg: &'p syn::PathSegment, want: &str) -> Option<&'p syn::Type> {
    if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
        for g in &a.args {
            if let syn::GenericArgument::AssocType(at) = g {
                if at.ident == want {
                    return Some(&at.ty);
                }
            }
        }
    }
    None
}

fn curry(dom: &[String], cod: &str) -> String {
    if dom.is_empty() {
        return format!("arrow(unit, [], {cod})");
    }
    let mut out = cod.to_string();
    for d in dom.iter().rev() {
        out = format!("arrow({d}, [], {out})");
    }
    out
}

// ------------------------------------------------------------------------------------------------
// generics of a function or impl

/// Method names the standard library uses on the types the kernel's code calls them on most.
const STD_METHOD_NAMES: &[&str] = &[
    "add", "all", "any", "as_str", "check", "clone", "cmp", "contains", "count", "delete", "entry", "eq", "extend", "filter",
    "find", "first", "fmt", "get", "hash", "insert", "into_iter", "is_empty", "iter", "key", "keys", "kind", "last", "len",
    "map", "merge", "name", "new", "parse", "push", "read", "remove", "reverse", "take", "text", "to_string", "update",
    "value", "values", "with",
];

const MARKER_BOUNDS: &[&str] = &["Clone", "Copy", "Debug", "Send", "Sync", "Sized", "Serialize"];

/// Whether a bound is `AsRef<str>`.
fn assoc_or_generic_is_str(seg: &syn::PathSegment) -> bool {
    let syn::PathArguments::AngleBracketed(a) = &seg.arguments else { return false };
    matches!(a.args.first(), Some(syn::GenericArgument::Type(syn::Type::Path(p))) if a.args.len() == 1 && p.path.is_ident("str"))
}

/// The generic parameters of `g`: plain ones become Noema type variables, `Fn` bounded ones become
/// arrows. A bound that needs a trait is refused, and so is one that needs a dictionary, unless
/// `dicts` is given (a function's own generics): then `K: Ord` (or `PartialOrd`), `K: Eq` (or
/// `PartialEq`, without an ordering), `K: Display` and `V: Deserialize`/`DeserializeOwned` each add a
/// dictionary parameter, pushed to `dicts` as (name, type): the compare function
/// `arrow(TK, [], arrow(TK, [], ordering))`, the equality `arrow(TK, [], arrow(TK, [], bool))`, the
/// text `arrow(TK, [], str)`, the decoder `arrow(Json, [], Result(TV, str))` (rule
/// bound-as-dictionary). The caller passes the concrete type's: `cmp(T)`, `eq(T)`, its `Display`
/// definition, its generated decoder.
fn read_generics(
    ctx: &Ctx,
    g: &syn::Generics,
    sc: &mut Scope,
    rules: &mut BTreeSet<String>,
    mut dicts: Option<&mut Vec<(String, String)>>,
) -> Result<Vec<String>, Refuse> {
    let mut bounds: BTreeMap<String, Vec<syn::TypeParamBound>> = BTreeMap::new();
    let mut order = Vec::new();
    for p in &g.params {
        match p {
            syn::GenericParam::Lifetime(_) => {}
            syn::GenericParam::Const(c) => return Err(refuse("const-generic", format!("the const generic `{}`", c.ident))),
            syn::GenericParam::Type(t) => {
                order.push(t.ident.to_string());
                bounds.entry(t.ident.to_string()).or_default().extend(t.bounds.iter().cloned());
            }
        }
    }
    if let Some(w) = &g.where_clause {
        for pred in &w.predicates {
            if let syn::WherePredicate::Type(pt) = pred {
                let key = pt.bounded_ty.to_token_stream().to_string();
                if !bounds.contains_key(&key) {
                    return Err(refuse("where-clause", format!("the where-clause bound on `{key}`")));
                }
                bounds.get_mut(&key).unwrap().extend(pt.bounds.iter().cloned());
            }
        }
    }
    let mut vars = Vec::new();
    for name in order {
        let bs = &bounds[&name];
        let mut fn_arrow = None;
        let named = |n: &str| bs.iter().any(|b| matches!(b, syn::TypeParamBound::Trait(t) if t.path.segments.last().is_some_and(|s| s.ident == n)));
        // A value the function only serialises is its JSON tree (rule serialize-as-json).
        let as_json = named("Serialize") && !named("Deserialize") && !named("DeserializeOwned");
        let tv = format!("T{}", name);
        let snake = name.to_lowercase();
        let mut mine: Vec<(String, String)> = vec![];
        let ordered = named("Ord") || named("PartialOrd");
        for b in bs {
            if let syn::TypeParamBound::Trait(t) = b {
                let last = t.path.segments.last().unwrap();
                let bn = last.ident.to_string();
                if MARKER_BOUNDS.contains(&bn.as_str()) {
                    continue;
                }
                if bn == "Fn" || bn == "FnOnce" {
                    rules.insert("fn-trait-as-arrow".into());
                    fn_arrow = Some(ctx.fn_arrow(last, sc, rules)?);
                    continue;
                }
                if bn == "FnMut" {
                    return Err(refuse("fnmut", format!("the FnMut parameter `{name}` (mutable captured state)")));
                }
                let dict = match bn.as_str() {
                    "Ord" | "PartialOrd" => Some((format!("cmp_{snake}"), format!("arrow({tv}, [], arrow({tv}, [], ordering))"))),
                    "Eq" | "PartialEq" if ordered => None,
                    "Eq" | "PartialEq" => Some((format!("eq_{snake}"), format!("arrow({tv}, [], arrow({tv}, [], bool))"))),
                    "Display" => Some((format!("show_{snake}"), format!("arrow({tv}, [], str)"))),
                    "Deserialize" | "DeserializeOwned" => Some((format!("de_{snake}"), format!("arrow(adt(strata.types.Json, []), [], adt(strata.types.Result, [{tv}, str]))"))),
                    _ => None,
                };
                if matches!(bn.as_str(), "Ord" | "PartialOrd" | "Eq" | "PartialEq" | "Display" | "Deserialize" | "DeserializeOwned") {
                    if dicts.is_none() {
                        return Err(refuse("generic-structural-bound", format!("`{name}: {bn}` needs a dictionary argument")));
                    }
                    if let Some(d) = dict {
                        if !mine.iter().any(|m| m.0 == d.0) {
                            mine.push(d);
                        }
                    }
                    continue;
                }
                if bn == "Hash" {
                    return Err(refuse("generic-structural-bound", format!("`{name}: Hash` (a hash dictionary)")));
                }
                // `S: AsRef<str>` (a `&str`, `String` or the like, read only as text): the parameter is
                // `str`, as every Rust string type is (rule asref-str-as-str).
                if bn == "AsRef" && assoc_or_generic_is_str(last) {
                    rules.insert("asref-str-as-str".into());
                    fn_arrow = Some("str".into());
                    continue;
                }
                if matches!(bn.as_str(), "Iterator" | "IntoIterator") {
                    rules.insert("iterator-as-array".into());
                    let item = assoc_arg(last, "Item")
                        .ok_or_else(|| refuse("iterator-item", format!("`{name}: {bn}` without `Item = ..`")))?;
                    fn_arrow = Some(format!("array({})", ctx.map_ty(item, sc, rules)?));
                    continue;
                }
                // A trait with exactly one impl in the crate: the parameter is that type, and its
                // associated types are the impl's (rule single-impl-bound).
                if let Some([(module, self_ty, assoc)]) = ctx.trait_impls.get(&bn).map(|v| v.as_slice()) {
                    if fn_arrow.is_none() {
                        let isc = Scope { module, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                        let mapped = ctx.map_ty(self_ty, &isc, rules)?;
                        for (an, at) in assoc {
                            let a = ctx.map_ty(at, &isc, rules)?;
                            sc.fn_bounds.insert(format!("{name}::{an}"), a);
                        }
                        rules.insert("single-impl-bound".into());
                        fn_arrow = Some(mapped);
                        continue;
                    }
                }
                return Err(refuse("generic-trait-bound", format!("`{name}: {}` (a trait dictionary)", t.to_token_stream())));
            }
        }
        if !mine.is_empty() {
            if fn_arrow.is_some() || as_json {
                return Err(refuse("generic-structural-bound", format!("`{name}` both a dictionary and a function or JSON bound")));
            }
            rules.insert("bound-as-dictionary".into());
            if let Some(d) = dicts.as_deref_mut() {
                d.extend(mine);
            }
        }
        if let Some(a) = fn_arrow {
            sc.fn_bounds.insert(name, a);
        } else if as_json {
            rules.insert("serialize-as-json".into());
            sc.fn_bounds.insert(name, "adt(strata.types.Json, [])".into());
        } else {
            let v = format!("T{}", name);
            sc.generics.insert(name, v.clone());
            vars.push(v);
        }
    }
    Ok(vars)
}

// ------------------------------------------------------------------------------------------------
// definitions

/// An impl of a trait read as a record: written as `$Self.as_<trait>`, the record of its methods.
struct RecordImpl {
    module: String,
    self_name: String,
    self_ty: String,
    generic: bool,
    trait_id: String,
    tag: String,
}

struct Def {
    id: String,
    module: String,
    file: String,
    line: usize,
    end_line: usize,
    rust: String,
    kind: &'static str,
    /// Type variables of the declaration.
    tvars: Vec<String>,
    params: Vec<(String, String)>,
    ret: String,
    rules: BTreeSet<String>,
    doc: String,
    body: Option<syn::Block>,
    /// The Rust receiver type name when a method, for call resolution.
    owner: Option<String>,
    rust_name: String,
    /// The Rust parameter names, `self` for a receiver, in the order of `params`.
    rust_params: Vec<String>,
    /// The last path segment of each Rust parameter's type (references stripped), for resolving
    /// method calls on parameters; empty when not a plain path.
    rust_param_tys: Vec<String>,
    /// The Rust signature (a function or method; none for a constant or a generated definition).
    sig: Option<syn::Signature>,
    /// A method's impl type, as Rust writes it.
    self_rust: Option<syn::Type>,
    /// `pub` (a free function, or an inherent method; a trait's method is public with its trait).
    public: bool,
    /// A method of a trait impl.
    trait_impl: bool,
    /// A method of an impl of a trait the crate itself declares (an extension trait: implemented
    /// once, called through the trait only by the crate's own Rust and by callers outside the crate).
    /// A trait declared elsewhere (`Ord`, `Display`, the rule language's `Env`) is called by Rust the
    /// call graph does not read: std's collections and formatting, another crate's evaluator.
    trait_own: bool,
}

/// What the call graph reads of a caller: a definition, or Rust that is none (a refused function).
struct Caller {
    id: String,
    module: String,
    owner: Option<String>,
    rust_name: String,
    rust_params: Vec<String>,
    rust_param_tys: Vec<String>,
}

impl Caller {
    fn of(d: &Def) -> Caller {
        Caller {
            id: d.id.clone(),
            module: d.module.clone(),
            owner: d.owner.clone(),
            rust_name: d.rust_name.clone(),
            rust_params: d.rust_params.clone(),
            rust_param_tys: d.rust_param_tys.clone(),
        }
    }
}

fn rust_param_tys(sig: &syn::Signature) -> Vec<String> {
    fn name(t: &syn::Type) -> String {
        match t {
            syn::Type::Reference(r) => name(&r.elem),
            syn::Type::Paren(p) => name(&p.elem),
            syn::Type::Path(p) if p.qself.is_none() => p.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default(),
            _ => String::new(),
        }
    }
    sig.inputs
        .iter()
        .map(|i| match i {
            syn::FnArg::Receiver(_) => "Self".to_string(),
            syn::FnArg::Typed(pt) => name(&pt.ty),
        })
        .collect()
}

type Ctors = Vec<(String, Vec<Option<String>>)>;

/// The Noema id of an `adt(id, ..)` or `option(..)` type.
fn adt_id(ty: &str) -> Option<String> {
    if ty.starts_with("option(") {
        return Some("std.Option".into());
    }
    let rest = ty.strip_prefix("adt(")?;
    Some(rest[..rest.find(',')?].trim().to_string())
}

/// The parameter a body matches on, possibly behind `*`, `&` or parentheses.
fn scrutinee_param(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => Some(p.path.segments[0].ident.to_string()),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => scrutinee_param(&u.expr),
        syn::Expr::Reference(r) => scrutinee_param(&r.expr),
        syn::Expr::Paren(p) => scrutinee_param(&p.expr),
        _ => None,
    }
}

/// Adds the constructors a pattern covers to `out`; false when it covers every constructor
/// (`_`, a binding) or cannot be read.
fn pat_ctors(p: &syn::Pat, ctors: &Ctors, out: &mut BTreeSet<String>) -> bool {
    let known = |path: &syn::Path, out: &mut BTreeSet<String>| match path.segments.last() {
        Some(s) if ctors.iter().any(|c| s.ident == c.0) => {
            out.insert(s.ident.to_string());
            true
        }
        _ => false,
    };
    match p {
        syn::Pat::Ident(i) if i.subpat.is_none() && ctors.iter().any(|c| i.ident == c.0) => {
            out.insert(i.ident.to_string());
            true
        }
        syn::Pat::Path(pp) => known(&pp.path, out),
        syn::Pat::TupleStruct(ts) => known(&ts.path, out),
        syn::Pat::Struct(s) => known(&s.path, out),
        syn::Pat::Reference(r) => pat_ctors(&r.pat, ctors, out),
        syn::Pat::Paren(pp) => pat_ctors(&pp.pat, ctors, out),
        syn::Pat::Or(o) => o.cases.iter().all(|c| pat_ctors(c, ctors, out)),
        _ => false,
    }
}

/// Rule match-as-equations. A body that is one guard-free `match` or `matches!` on a parameter of
/// enum type becomes one equation per constructor, in declaration order, with the constructor named
/// and its fields bound. `matches!` is translated whole; a `match` keeps one hole per constructor,
/// whose reason points at the Rust arm that handles it.
fn match_equations(d: &Def, local: &str, file: &str, ctors_of: &dyn Fn(&str) -> Option<Ctors>) -> Option<Vec<String>> {
    enum Arms {
        Match(Vec<(syn::Pat, usize)>),
        Matches(syn::Pat),
    }
    let body = d.body.as_ref()?;
    if body.stmts.len() != 1 || d.rust_params.len() != d.params.len() {
        return None;
    }
    let syn::Stmt::Expr(expr, None) = &body.stmts[0] else { return None };
    let (scrut, arms) = match expr {
        syn::Expr::Match(m) if m.arms.iter().all(|a| a.guard.is_none()) => {
            (scrutinee_param(&m.expr)?, Arms::Match(m.arms.iter().map(|a| (a.pat.clone(), line_of(&a.body))).collect()))
        }
        syn::Expr::Macro(mm) if mm.mac.path.is_ident("matches") => {
            let parser = |input: syn::parse::ParseStream| -> syn::Result<(syn::Expr, syn::Pat, bool)> {
                let e: syn::Expr = input.parse()?;
                let _: syn::Token![,] = input.parse()?;
                let p = syn::Pat::parse_multi_with_leading_vert(input)?;
                Ok((e, p, !input.is_empty()))
            };
            let (e, p, guard) = syn::parse::Parser::parse2(parser, mm.mac.tokens.clone()).ok()?;
            if guard {
                return None;
            }
            (scrutinee_param(&e)?, Arms::Matches(p))
        }
        _ => return None,
    };
    let idx = d.rust_params.iter().position(|r| *r == scrut)?;
    let ctors = ctors_of(&d.params[idx].1)?;
    if ctors.len() < 2 {
        return None;
    }
    // Per arm: the constructors it covers (None: all that are left) and the line of its body.
    let covered: Vec<(Option<BTreeSet<String>>, usize)> = match &arms {
        Arms::Matches(p) => {
            let mut set = BTreeSet::new();
            if !pat_ctors(p, &ctors, &mut set) {
                return None;
            }
            vec![(Some(set), 0)]
        }
        Arms::Match(list) => list
            .iter()
            .map(|(p, l)| {
                let mut set = BTreeSet::new();
                (pat_ctors(p, &ctors, &mut set).then_some(set), *l)
            })
            .collect(),
    };
    let mut out = Vec::new();
    for (c, fields) in &ctors {
        let mut used: BTreeSet<String> = d.params.iter().map(|p| p.0.clone()).collect();
        let fvars: Vec<String> =
            fields.iter().enumerate().map(|(i, f)| var_name(f.as_deref().unwrap_or(&format!("f{}", i + 1)), &mut used)).collect();
        let pat = format!("{c}({})", fvars.join(", "));
        let args: Vec<String> =
            d.params.iter().enumerate().map(|(i, p)| if i == idx { pat.clone() } else { p.0.clone() }).collect();
        let rhs = match &arms {
            Arms::Matches(_) => format!("lit(bool({}))", covered[0].0.as_ref().is_some_and(|s| s.contains(c))),
            Arms::Match(_) => {
                let line = covered.iter().find(|(s, _)| s.as_ref().map_or(true, |s| s.contains(c)))?.1;
                format!("hole({}, {})", d.ret, nl_str(&format!("{file}:{line} {c}")))
            }
        };
        out.push(format!("${local}({}) := {rhs}.", args.join(", ")));
    }
    Some(out)
}

fn rust_param_names(sig: &syn::Signature) -> Vec<String> {
    sig.inputs
        .iter()
        .map(|i| match i {
            syn::FnArg::Receiver(_) => "self".to_string(),
            syn::FnArg::Typed(pt) => match &*pt.pat {
                syn::Pat::Ident(i) => i.ident.to_string(),
                _ => "arg".to_string(),
            },
        })
        .collect()
}

struct Ty {
    id: String,
    module: String,
    file: String,
    line: usize,
    rust: String,
    tvars: Vec<String>,
    ctors: Vec<(String, Vec<(Option<String>, String)>)>,
    derives: Vec<&'static str>,
    doc: String,
}

/// Reads a function signature into parameters and a result, threading `&mut` parameters.
#[allow(clippy::too_many_arguments)]
fn read_sig(
    ctx: &Ctx,
    sig: &syn::Signature,
    sc: &mut Scope,
    rules: &mut BTreeSet<String>,
    self_ty: Option<&str>,
) -> Result<(Vec<String>, Vec<(String, String)>, String, Option<Lens>), Refuse> {
    if sig.asyncness.is_some() {
        return Err(refuse("async", "an async function"));
    }
    if sig.unsafety.is_some() {
        return Err(refuse("unsafe", "an unsafe function"));
    }
    if sig.variadic.is_some() {
        return Err(refuse("variadic", "a variadic function"));
    }
    let mut dicts = Vec::new();
    let mut tvars = read_generics(ctx, &sig.generics, sc, rules, Some(&mut dicts))?;
    let mut used = BTreeSet::new();
    let mut params = Vec::new();
    // The bounds' dictionaries come first (rule bound-as-dictionary).
    for (n, ty) in dicts {
        params.push((var_name(&n, &mut used), ty));
    }
    let mut threaded = Vec::new();
    for input in &sig.inputs {
        match input {
            syn::FnArg::Receiver(r) => {
                let st = self_ty.ok_or_else(|| refuse("self-type", "a receiver outside an impl"))?;
                let name = var_name("self", &mut used);
                if r.reference.is_some() && r.mutability.is_some() {
                    rules.insert("mut-threading".into());
                    threaded.push(st.to_string());
                }
                params.push((name, st.to_string()));
            }
            syn::FnArg::Typed(pt) => {
                let pname = match &*pt.pat {
                    syn::Pat::Ident(i) => i.ident.to_string(),
                    _ => "arg".to_string(),
                };
                let name = var_name(&pname, &mut used);
                // A closure that mutates what it captures (`impl FnMut(A..)`, by value or `&mut`) is
                // a fold step over a state the caller chooses: `arrow(S, [], arrow(A.., [], S))`, the
                // state is passed after it and its final value returned (rule fnmut-as-state).
                if let Some(seg) = fnmut_arg(&pt.ty) {
                    let st = format!("T{}St", pascal(&pname));
                    let (dom, cod) = ctx.fn_parts(seg, sc, rules)?;
                    let step_cod = if cod == "unit" { st.clone() } else { format!("tuple({cod}, {st})") };
                    let mut step_dom = vec![st.clone()];
                    step_dom.extend(dom);
                    rules.insert("fnmut-as-state".into());
                    tvars.push(st.clone());
                    params.push((name, curry(&step_dom, &step_cod)));
                    params.push((var_name(&format!("{pname}_state"), &mut used), st.clone()));
                    threaded.push(st);
                    continue;
                }
                let (ty, is_mut) = match &*pt.ty {
                    syn::Type::Reference(r) if r.mutability.is_some() => (&*r.elem, true),
                    t => (t, option_of_mut(t)),
                };
                // `Option<&mut T>` is threaded as `option(T)`, like a `&mut T`.
                let mapped = if is_mut { ctx.map_ty_owned(ty, sc, rules)? } else { ctx.map_ty(ty, sc, rules)? };
                if is_mut {
                    rules.insert("mut-threading".into());
                    threaded.push(mapped.clone());
                }
                params.push((name, mapped));
            }
        }
    }
    let lens = match &sig.output {
        syn::ReturnType::Type(_, t) => mut_ref_in(t),
        syn::ReturnType::Default => None,
    };
    let ret = match &sig.output {
        syn::ReturnType::Default => "unit".to_string(),
        syn::ReturnType::Type(_, t) if lens.is_some() => ctx.map_ty_owned(t, sc, rules)?,
        syn::ReturnType::Type(_, t) => ctx.map_ty(t, sc, rules)?,
    };
    // An accessor returning a `&mut T` into a `&mut` parameter is a lens (rule mut-return-as-lens):
    // this definition reads the part (it threads nothing), and `<id>.put` writes a changed part back.
    if let Some(inner) = lens {
        if threaded.len() != 1 {
            return Err(refuse("mut-return", "a returned `&mut` with other than one `&mut` parameter to borrow from"));
        }
        rules.remove("mut-threading");
        rules.insert("mut-return-as-lens".into());
        let part = ctx.map_ty(inner, sc, rules)?;
        let whole = threaded[0].clone();
        let at = params.iter().position(|p| p.1 == whole).unwrap_or(0);
        return Ok((tvars, params, ret, Some(Lens { at, part, whole })));
    }
    // `&mut` parameters are threaded: the result carries their final values after the Rust result.
    let ret = if threaded.is_empty() {
        ret
    } else {
        let mut parts = Vec::new();
        if ret != "unit" {
            parts.push(ret);
        }
        parts.extend(threaded);
        if parts.len() == 1 {
            parts.pop().unwrap()
        } else if parts.len() <= 8 {
            format!("tuple({})", parts.join(", "))
        } else {
            return Err(refuse("tuple-arity", "more than 8 threaded results"));
        }
    };
    Ok((tvars, params, ret, None))
}

/// A lens accessor's write-back: the parameter it borrows from (by position), the part's type and
/// the whole's type.
#[derive(Clone)]
struct Lens {
    at: usize,
    part: String,
    whole: String,
}

/// `Option<&mut T>`.
fn option_of_mut(t: &syn::Type) -> bool {
    let syn::Type::Path(p) = t else { return false };
    let Some(last) = p.path.segments.last() else { return false };
    if last.ident != "Option" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(a) = &last.arguments else { return false };
    matches!(a.args.first(), Some(syn::GenericArgument::Type(syn::Type::Reference(r))) if r.mutability.is_some())
}

/// The referent of the first `&mut` in a type (`&mut T`, `Option<&mut T>`, `Result<&mut T, E>`).
fn mut_ref_in(t: &syn::Type) -> Option<&syn::Type> {
    match t {
        syn::Type::Reference(r) if r.mutability.is_some() => Some(&r.elem),
        syn::Type::Reference(r) => mut_ref_in(&r.elem),
        syn::Type::Paren(p) => mut_ref_in(&p.elem),
        syn::Type::Path(p) => p.path.segments.iter().find_map(|s| match &s.arguments {
            syn::PathArguments::AngleBracketed(a) => a.args.iter().find_map(|g| match g {
                syn::GenericArgument::Type(t) => mut_ref_in(t),
                _ => None,
            }),
            _ => None,
        }),
        syn::Type::Tuple(tu) => tu.elems.iter().find_map(mut_ref_in),
        _ => None,
    }
}

/// The write-back of a lens accessor `d`: `$<id>.put` takes the accessor's parameters with the
/// whole by value, then the changed part, and gives the whole with the part written back. It has no
/// Rust body of its own: it is what a caller's assignment through the returned `&mut` does.
fn lens_put(d: &Def, l: &Lens) -> Def {
    let mut used: BTreeSet<String> = d.params.iter().map(|p| p.0.clone()).collect();
    let mut params = d.params.clone();
    params.push((var_name("part", &mut used), l.part.clone()));
    let mut rules = BTreeSet::new();
    rules.insert("mut-return-as-lens".to_string());
    Def {
        id: format!("{}.put", d.id),
        module: d.module.clone(),
        file: d.file.clone(),
        line: d.line,
        end_line: d.end_line,
        rust: format!("{} (write-back)", d.rust),
        kind: "lens-put",
        tvars: d.tvars.clone(),
        params,
        ret: l.whole.clone(),
        rules,
        doc: format!("Writes the part `{}` reads back into parameter {} (the whole); a caller's assignment through the returned `&mut` is this call.", d.rust_name, l.at + 1),
        body: None,
        owner: d.owner.clone(),
        rust_name: format!("{}__put", d.rust_name),
        rust_params: vec![],
        rust_param_tys: vec![],
        sig: None,
        self_rust: None,
        public: false,
        trait_impl: false,
        trait_own: false,
    }
}

/// An integer constant expression of literals (`+ - *`, unary `-`, parentheses), folded exactly.
fn const_int(e: &syn::Expr) -> Option<i128> {
    match e {
        syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(i), .. }) => i.base10_parse::<i128>().ok(),
        syn::Expr::Paren(p) => const_int(&p.expr),
        syn::Expr::Group(g) => const_int(&g.expr),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => const_int(&u.expr)?.checked_neg(),
        syn::Expr::Binary(b) => {
            let (l, r) = (const_int(&b.left)?, const_int(&b.right)?);
            match b.op {
                syn::BinOp::Add(_) => l.checked_add(r),
                syn::BinOp::Sub(_) => l.checked_sub(r),
                syn::BinOp::Mul(_) => l.checked_mul(r),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Rule const-literal: the Noema term of a constant whose initializer is a literal of its mapped
/// type (an integer expression of literals, a string, a bool, a char), or an array of such.
/// The `FnMut(..)` bound of a parameter typed `impl FnMut(..)` or `&mut impl FnMut(..)`.
fn fnmut_arg(ty: &syn::Type) -> Option<&syn::PathSegment> {
    let ty = match ty {
        syn::Type::Reference(r) if r.mutability.is_some() => &*r.elem,
        t => t,
    };
    // `impl FnMut(..)` or `dyn FnMut(..)` (behind the `&mut`): a closure the callee calls in turn.
    let bounds = match ty {
        syn::Type::ImplTrait(it) => &it.bounds,
        syn::Type::TraitObject(to) => &to.bounds,
        _ => return None,
    };
    bounds.iter().find_map(|b| match b {
        syn::TypeParamBound::Trait(t) => t.path.segments.last().filter(|s| s.ident == "FnMut"),
        _ => None,
    })
}

/// `visit_node` -> `VisitNode`.
fn pascal(s: &str) -> String {
    s.split('_').filter(|w| !w.is_empty()).map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).collect()
}

fn const_term(e: &syn::Expr, ty: &str) -> Option<String> {
    let e = match e {
        syn::Expr::Paren(p) => &*p.expr,
        syn::Expr::Group(g) => &*g.expr,
        syn::Expr::Reference(r) if r.mutability.is_none() => &*r.expr,
        e => e,
    };
    let bits = |k: &str| -> Option<u32> {
        Some(match k {
            "u8" | "i8" => 8,
            "u16" | "i16" => 16,
            "u32" | "i32" => 32,
            "u64" | "i64" => 64,
            "u128" | "i128" => 128,
            _ => return None,
        })
    };
    if let Some(inner) = ty.strip_prefix("array(").and_then(|s| s.strip_suffix(')')) {
        let syn::Expr::Array(a) = e else { return None };
        let mut acc = format!("prim(arrEmpty({inner}), [])");
        for el in &a.elems {
            acc = format!("prim(arrPush({inner}), [{acc}, {}])", const_term(el, inner)?);
        }
        return Some(acc);
    }
    if let Some(inner) = ty.strip_prefix("tuple(").and_then(|s| s.strip_suffix(')')) {
        let syn::Expr::Tuple(tu) = e else { return None };
        let tys: Vec<String> = debug::split_top(inner, ',').into_iter().map(|s| s.trim().to_string()).collect();
        if tys.len() != tu.elems.len() || !(2..=8).contains(&tys.len()) {
            return None;
        }
        let parts = tu.elems.iter().zip(&tys).map(|(el, t)| const_term(el, t)).collect::<Option<Vec<_>>>()?;
        return Some(format!("con(std.Tuple{}, [{}], 'Mk', [{}])", tys.len(), tys.join(", "), parts.join(", ")));
    }
    match ty {
        "str" => match e {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(format!("lit(str({}))", nl_str(&s.value()))),
            _ => None,
        },
        "bool" => match e {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(b), .. }) => Some(format!("lit(bool({}))", b.value)),
            _ => None,
        },
        "char" => match e {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Char(c), .. }) => Some(format!("lit(char({}))", c.value() as u32)),
            _ => None,
        },
        "int" => Some(format!("lit(int({}))", const_int(e)?)),
        k => {
            let w = bits(k)?;
            let n = const_int(e)?;
            let signed = k.starts_with('i');
            let in_range = match (signed, w) {
                (true, 128) => true,
                (true, w) => n >= -(1i128 << (w - 1)) && n < (1i128 << (w - 1)),
                (false, 128) => n >= 0,
                (false, w) => n >= 0 && n < (1i128 << w),
            };
            if !in_range {
                return None;
            }
            let u: u128 = if n < 0 { (n as u128) & if w == 128 { u128::MAX } else { (1u128 << w) - 1 } } else { n as u128 };
            Some(if w == 128 {
                format!("lit({k}({}, {}))", u & u64::MAX as u128, u >> 64)
            } else {
                format!("lit({k}({u}))")
            })
        }
    }
}

fn ty_render(params: &[(String, String)], ret: &str) -> String {
    let dom: Vec<String> = params.iter().map(|p| p.1.clone()).collect();
    curry(&dom, ret)
}

/// Names of traits that are only extension traits: declared here and implemented exactly once.
fn extension_traits(modules: &[Module]) -> BTreeMap<String, (String, Vec<syn::TraitItem>)> {
    let mut decls: BTreeMap<String, (String, Vec<syn::TraitItem>)> = BTreeMap::new();
    let mut impls: BTreeMap<String, usize> = BTreeMap::new();
    for m in modules {
        for it in &m.items {
            match it {
                syn::Item::Trait(t) => {
                    decls.insert(t.ident.to_string(), (m.rust_path.clone(), t.items.clone()));
                }
                syn::Item::Impl(i) => {
                    if let Some((_, p, _)) = &i.trait_ {
                        *impls.entry(p.segments.last().unwrap().ident.to_string()).or_default() += 1;
                    }
                }
                _ => {}
            }
        }
    }
    decls.into_iter().filter(|(n, _)| impls.get(n) == Some(&1)).collect()
}

// ------------------------------------------------------------------------------------------------
// loops (rule loop-as-recursion)
//
// Noema has no loop statement, but a function value names itself (`fn(Self, X, ..)`), so a Rust
// loop is a self-recursive function whose argument is the state the loop carries. The generator
// does not translate bodies; it finds each loop and works out that state, so the filler's
// translation is mechanical: the variables a loop assigns that were declared before it, with their
// Noema types where the Rust says them, and how the loop is left.

#[derive(Serialize, Clone, Debug, PartialEq)]
struct Carried {
    name: String,
    /// The Noema type, or `?` where the Rust leaves it to inference.
    ty: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
struct LoopInfo {
    line: usize,
    /// `loop`, `while` or `for`.
    kind: String,
    /// How many loops enclose this one in the same function.
    depth: usize,
    carried: Vec<Carried>,
    /// `return`, `break`, `break-value`, `continue`, `?`: the ways out of or around an iteration.
    exits: Vec<String>,
}

const MUTATORS: &[&str] = &[
    "push", "push_str", "insert", "remove", "pop", "extend", "clear", "truncate", "retain", "sort",
    "sort_by", "sort_by_key", "dedup", "append", "drain", "entry", "get_mut", "push_back", "push_front",
    "pop_front", "pop_back", "swap", "reverse", "or_insert", "or_default", "and_modify",
];

/// The local a place expression names at its root: `x`, `x.f`, `x[i]`, `*x`.
fn place_root(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => Some(p.path.segments[0].ident.to_string()),
        syn::Expr::Field(f) => place_root(&f.base),
        syn::Expr::Index(i) => place_root(&i.expr),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => place_root(&u.expr),
        syn::Expr::Paren(p) => place_root(&p.expr),
        syn::Expr::MethodCall(m) if m.method == "entry" || m.method == "get_mut" => place_root(&m.receiver),
        _ => None,
    }
}

fn pat_idents(p: &syn::Pat, out: &mut BTreeSet<String>) {
    match p {
        syn::Pat::Ident(i) => {
            out.insert(i.ident.to_string());
        }
        syn::Pat::Type(t) => pat_idents(&t.pat, out),
        syn::Pat::Tuple(t) => t.elems.iter().for_each(|p| pat_idents(p, out)),
        syn::Pat::TupleStruct(t) => t.elems.iter().for_each(|p| pat_idents(p, out)),
        syn::Pat::Struct(s) => s.fields.iter().for_each(|f| pat_idents(&f.pat, out)),
        syn::Pat::Reference(r) => pat_idents(&r.pat, out),
        syn::Pat::Slice(s) => s.elems.iter().for_each(|p| pat_idents(p, out)),
        _ => {}
    }
}

/// What one loop body assigns, declares and exits by. Nested loops are walked too (their writes
/// are the outer loop's state as well) but closures are not (a closure's writes are its own).
#[derive(Default)]
struct LoopBody {
    written: Vec<String>,
    declared: BTreeSet<String>,
    exits: BTreeSet<String>,
    nested: usize,
}

impl<'ast> Visit<'ast> for LoopBody {
    fn visit_expr_assign(&mut self, e: &'ast syn::ExprAssign) {
        if let Some(r) = place_root(&e.left) {
            self.written.push(r);
        }
        syn::visit::visit_expr_assign(self, e);
    }
    fn visit_expr_binary(&mut self, e: &'ast syn::ExprBinary) {
        use syn::BinOp::*;
        if matches!(e.op, AddAssign(_) | SubAssign(_) | MulAssign(_) | DivAssign(_) | RemAssign(_) | BitXorAssign(_) | BitAndAssign(_) | BitOrAssign(_) | ShlAssign(_) | ShrAssign(_)) {
            if let Some(r) = place_root(&e.left) {
                self.written.push(r);
            }
        }
        syn::visit::visit_expr_binary(self, e);
    }
    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        if MUTATORS.contains(&e.method.to_string().as_str()) {
            if let Some(r) = place_root(&e.receiver) {
                self.written.push(r);
            }
        }
        syn::visit::visit_expr_method_call(self, e);
    }
    fn visit_local(&mut self, l: &'ast syn::Local) {
        pat_idents(&l.pat, &mut self.declared);
        syn::visit::visit_local(self, l);
    }
    fn visit_expr_return(&mut self, e: &'ast syn::ExprReturn) {
        self.exits.insert("return".into());
        syn::visit::visit_expr_return(self, e);
    }
    fn visit_expr_try(&mut self, e: &'ast syn::ExprTry) {
        self.exits.insert("?".into());
        syn::visit::visit_expr_try(self, e);
    }
    fn visit_expr_break(&mut self, e: &'ast syn::ExprBreak) {
        if self.nested == 0 || e.label.is_some() {
            self.exits.insert(if e.expr.is_some() { "break-value" } else { "break" }.into());
        }
        syn::visit::visit_expr_break(self, e);
    }
    fn visit_expr_continue(&mut self, e: &'ast syn::ExprContinue) {
        if self.nested == 0 || e.label.is_some() {
            self.exits.insert("continue".into());
        }
        syn::visit::visit_expr_continue(self, e);
    }
    fn visit_expr_loop(&mut self, e: &'ast syn::ExprLoop) {
        self.nested += 1;
        syn::visit::visit_expr_loop(self, e);
        self.nested -= 1;
    }
    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        self.nested += 1;
        syn::visit::visit_expr_while(self, e);
        self.nested -= 1;
    }
    fn visit_expr_for_loop(&mut self, e: &'ast syn::ExprForLoop) {
        pat_idents(&e.pat, &mut self.declared);
        self.nested += 1;
        syn::visit::visit_expr_for_loop(self, e);
        self.nested -= 1;
    }
    fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {}
    fn visit_item(&mut self, _: &'ast syn::Item) {}
}

/// The function's locals in source order, with the type the Rust states or implies.
struct Locals<'a> {
    /// None in unit tests: typed `let`s then read as `?`.
    ctx: Option<&'a Ctx<'a>>,
    d: &'a Def,
    /// name -> Noema type or `?`; later `let`s shadow earlier ones.
    known: BTreeMap<String, String>,
    /// Locals the function returns as its tail (`out`, `Ok(out)`, `Some(out)`): their type is the
    /// return type's.
    tail: BTreeMap<String, String>,
    loops: Vec<LoopInfo>,
    depth: usize,
}

/// The first type argument of `adt(strata.types.Result, [A, E])` or `option(A)`.
fn wrapped(ty: &str) -> Option<String> {
    if let Some(inner) = ty.strip_prefix("option(").and_then(|s| s.strip_suffix(')')) {
        return Some(inner.to_string());
    }
    let rest = ty.strip_prefix("adt(strata.types.Result, [")?.strip_suffix("])")?;
    split_top_level(rest, ',').first().map(|s| s.trim().to_string())
}

/// The locals a block returns as its value, with the type each then has.
fn tail_locals(body: &syn::Block, ret: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(syn::Stmt::Expr(e, None)) = body.stmts.last() else { return out };
    let single = |e: &syn::Expr| match e {
        syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => Some(p.path.segments[0].ident.to_string()),
        _ => None,
    };
    if let Some(n) = single(e) {
        out.insert(n, ret.to_string());
    } else if let syn::Expr::Call(c) = e {
        if let (syn::Expr::Path(f), 1) = (&*c.func, c.args.len()) {
            let w = f.path.segments.last().map(|s| s.ident.to_string());
            if matches!(w.as_deref(), Some("Ok" | "Some")) {
                if let (Some(n), Some(t)) = (single(&c.args[0]), wrapped(ret)) {
                    out.insert(n, t);
                }
            }
        }
    }
    out
}

impl<'a> Locals<'a> {
    fn param_ty(&self, name: &str) -> Option<String> {
        let i = self.d.rust_params.iter().position(|p| p == name)?;
        self.d.params.get(i).map(|p| p.1.clone())
    }
    fn ty_of_name(&self, name: &str) -> Option<String> {
        self.known.get(name).cloned().or_else(|| self.param_ty(name))
    }
    /// The type an initialiser implies, where it is plain: a typed variable, arithmetic on one,
    /// a suffixed literal, a string, a `bool`.
    fn infer(&self, e: &syn::Expr) -> String {
        match e {
            syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
                self.ty_of_name(&p.path.segments[0].ident.to_string()).unwrap_or_else(|| "?".into())
            }
            syn::Expr::Paren(p) => self.infer(&p.expr),
            syn::Expr::Reference(r) => self.infer(&r.expr),
            syn::Expr::Lit(l) => match &l.lit {
                syn::Lit::Int(i) if !i.suffix().is_empty() => i.suffix().to_string(),
                syn::Lit::Str(_) => "str".into(),
                syn::Lit::Bool(_) => "bool".into(),
                syn::Lit::Char(_) => "char".into(),
                _ => "?".into(),
            },
            syn::Expr::Binary(b) => {
                use syn::BinOp::*;
                match b.op {
                    Eq(_) | Ne(_) | Lt(_) | Le(_) | Gt(_) | Ge(_) | And(_) | Or(_) => "bool".into(),
                    _ => {
                        let l = self.infer(&b.left);
                        if l != "?" { l } else { self.infer(&b.right) }
                    }
                }
            }
            syn::Expr::MethodCall(m) => match m.method.to_string().as_str() {
                "to_string" | "to_owned" | "to_lowercase" | "to_uppercase" | "trim" if matches!(&*m.receiver, syn::Expr::Lit(_)) => "str".into(),
                "to_string" => "str".into(),
                "len" | "count" => "int".into(),
                "clone" | "div_euclid" | "rem_euclid" | "abs" | "saturating_add" | "saturating_sub" | "wrapping_add" | "min" | "max" => self.infer(&m.receiver),
                _ => "?".into(),
            },
            syn::Expr::Call(c) => match &*c.func {
                syn::Expr::Path(p) => {
                    let segs: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                    match segs.iter().map(|s| s.as_str()).collect::<Vec<_>>().as_slice() {
                        ["String", "new"] => "str".into(),
                        _ => "?".into(),
                    }
                }
                _ => "?".into(),
            },
            syn::Expr::Macro(m) if m.mac.path.is_ident("format") => "str".into(),
            _ => "?".into(),
        }
    }
    fn record(&mut self, line: usize, kind: &str, body: &syn::Block, cond: Option<&syn::Expr>, pat: Option<&syn::Pat>) {
        let mut lb = LoopBody::default();
        if let Some(p) = pat {
            pat_idents(p, &mut lb.declared);
        }
        if let Some(c) = cond {
            lb.visit_expr(c);
        }
        lb.visit_block(body);
        let mut seen = BTreeSet::new();
        let carried: Vec<Carried> = lb
            .written
            .iter()
            .filter(|n| !lb.declared.contains(*n) && n.as_str() != "self" && seen.insert((*n).clone()))
            .filter(|n| self.known.contains_key(*n) || self.param_ty(n).is_some())
            .map(|n| Carried { name: n.clone(), ty: self.ty_of_name(n).unwrap_or_else(|| "?".into()) })
            .collect();
        let mut exits: Vec<String> = lb.exits.into_iter().collect();
        if kind == "while" {
            exits.insert(0, "condition".into());
        } else if kind == "for" {
            exits.insert(0, "exhausted".into());
        }
        self.loops.push(LoopInfo { line, kind: kind.into(), depth: self.depth, carried, exits });
    }
}

impl<'a, 'ast> Visit<'ast> for Locals<'a> {
    fn visit_local(&mut self, l: &'ast syn::Local) {
        if let Some(init) = &l.init {
            self.visit_expr(&init.expr);
        }
        let ty = match &l.pat {
            syn::Pat::Type(t) => {
                let sc = Scope { module: &self.d.module, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                let mut rules = BTreeSet::new();
                self.ctx.and_then(|c| c.map_ty_owned(&t.ty, &sc, &mut rules).ok()).unwrap_or_else(|| "?".into())
            }
            _ => l.init.as_ref().map(|i| self.infer(&i.expr)).unwrap_or_else(|| "?".into()),
        };
        let ty = if ty != "?" {
            ty
        } else {
            match &l.pat {
                syn::Pat::Ident(i) => self.tail.get(&i.ident.to_string()).cloned().unwrap_or(ty),
                _ => ty,
            }
        };
        let mut names = BTreeSet::new();
        pat_idents(&l.pat, &mut names);
        let single = names.len() == 1;
        for n in names {
            self.known.insert(n, if single { ty.clone() } else { "?".into() });
        }
    }
    fn visit_expr_loop(&mut self, e: &'ast syn::ExprLoop) {
        self.record(line_of(&e.loop_token), "loop", &e.body, None, None);
        self.depth += 1;
        syn::visit::visit_expr_loop(self, e);
        self.depth -= 1;
    }
    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        self.record(line_of(&e.while_token), "while", &e.body, Some(&e.cond), None);
        self.depth += 1;
        syn::visit::visit_expr_while(self, e);
        self.depth -= 1;
    }
    fn visit_expr_for_loop(&mut self, e: &'ast syn::ExprForLoop) {
        self.record(line_of(&e.for_token), "for", &e.body, None, Some(&e.pat));
        self.depth += 1;
        syn::visit::visit_expr_for_loop(self, e);
        self.depth -= 1;
    }
    fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
        // A loop inside a closure is still a loop of this definition; the closure's own
        // parameters shadow nothing the analysis tracks by type, so walk it.
        syn::visit::visit_expr_closure(self, c);
    }
    fn visit_item(&mut self, _: &'ast syn::Item) {}
}

fn loops_of<'a>(ctx: Option<&'a Ctx<'a>>, d: &'a Def) -> Vec<LoopInfo> {
    let Some(body) = &d.body else { return vec![] };
    let mut l = Locals { ctx, d, known: BTreeMap::new(), tail: tail_locals(body, &d.ret), loops: vec![], depth: 0 };
    l.visit_block(body);
    l.loops
}

/// The loops as one line for the definition's note.
fn loops_note(ls: &[LoopInfo]) -> String {
    ls.iter()
        .map(|l| {
            let c = if l.carried.is_empty() {
                "carries nothing".to_string()
            } else {
                format!("carries {}", l.carried.iter().map(|c| format!("{}: {}", c.name, c.ty)).collect::<Vec<_>>().join(", "))
            };
            let x = if l.exits.is_empty() { String::new() } else { format!("; exits {}", l.exits.join(", ")) };
            format!("L{} {}{} {c}{x}", l.line, l.kind, if l.depth > 0 { format!(" (nested {})", l.depth) } else { String::new() })
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

// ------------------------------------------------------------------------------------------------
// call graph

#[derive(Default)]
struct Calls {
    paths: BTreeSet<Vec<String>>,
    /// The paths in callee position (`f(..)`).
    callees: BTreeSet<Vec<String>>,
    /// The names the body binds (`let`, `match`, closure and `for` patterns): a one-segment path of
    /// such a name, other than a callee, reads the local, not a function or constant of that name.
    /// (Scope is ignored: a name bound anywhere in the body counts as a local throughout.)
    locals: BTreeSet<String>,
    /// Method calls: the receiver when it is a plain variable or `self`, and the method name.
    methods: BTreeSet<(Option<String>, String)>,
}

/// The identifiers a format string captures inline: `{NAME}`, `{NAME:..}`.
fn format_captures(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if c == '{' {
            if it.peek().map(|x| x.1) == Some('{') {
                it.next();
                continue;
            }
            let rest = &s[i + 1..];
            let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if !name.is_empty() && !name.chars().next().unwrap().is_ascii_digit() {
                out.push(name);
            }
        }
    }
    out
}

impl<'ast> Visit<'ast> for Calls {
    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            let path: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
            self.paths.insert(path.clone());
            self.callees.insert(path);
        }
        syn::visit::visit_expr_call(self, e);
    }
    fn visit_pat_ident(&mut self, p: &'ast syn::PatIdent) {
        self.locals.insert(p.ident.to_string());
        syn::visit::visit_pat_ident(self, p);
    }
    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        let mut recv = &*e.receiver;
        while let syn::Expr::Reference(r) = recv {
            recv = &r.expr;
        }
        let recv = match recv {
            syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => Some(p.path.segments[0].ident.to_string()),
            _ => None,
        };
        self.methods.insert((recv, e.method.to_string()));
        syn::visit::visit_expr_method_call(self, e);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        // Macro arguments are tokens to syn. Read them as comma-separated expressions where they
        // parse (`format!`, `vec!`, `assert!`, `write!`, ..), and take a format string's inline
        // captures as reads: a call or constant used only inside a macro is still an edge.
        use syn::punctuated::Punctuated;
        if let Ok(args) = syn::parse::Parser::parse2(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated, m.tokens.clone()) {
            for a in &args {
                if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) = a {
                    for n in format_captures(&s.value()) {
                        self.paths.insert(vec![n]);
                    }
                }
                self.visit_expr(a);
            }
        }
    }
    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        // A function passed as a value, or a constant read.
        self.paths.insert(e.path.segments.iter().map(|s| s.ident.to_string()).collect());
        syn::visit::visit_expr_path(self, e);
    }
}

fn tarjan(n: usize, edges: &[Vec<usize>]) -> Vec<usize> {
    struct St<'e> {
        edges: &'e [Vec<usize>],
        index: Vec<Option<usize>>,
        low: Vec<usize>,
        on: Vec<bool>,
        stack: Vec<usize>,
        next: usize,
        comp: Vec<usize>,
        ncomp: usize,
    }
    fn go(s: &mut St, v: usize) {
        // Iterative to survive deep graphs.
        let mut work: Vec<(usize, usize)> = vec![(v, 0)];
        s.index[v] = Some(s.next);
        s.low[v] = s.next;
        s.next += 1;
        s.stack.push(v);
        s.on[v] = true;
        while let Some(&mut (u, ref mut i)) = work.last_mut() {
            if *i < s.edges[u].len() {
                let w = s.edges[u][*i];
                *i += 1;
                if s.index[w].is_none() {
                    s.index[w] = Some(s.next);
                    s.low[w] = s.next;
                    s.next += 1;
                    s.stack.push(w);
                    s.on[w] = true;
                    work.push((w, 0));
                } else if s.on[w] {
                    s.low[u] = s.low[u].min(s.index[w].unwrap());
                }
            } else {
                work.pop();
                if let Some(&(p, _)) = work.last() {
                    s.low[p] = s.low[p].min(s.low[u]);
                }
                if s.low[u] == s.index[u].unwrap() {
                    loop {
                        let w = s.stack.pop().unwrap();
                        s.on[w] = false;
                        s.comp[w] = s.ncomp;
                        if w == u {
                            break;
                        }
                    }
                    s.ncomp += 1;
                }
            }
        }
    }
    let mut s = St {
        edges,
        index: vec![None; n],
        low: vec![0; n],
        on: vec![false; n],
        stack: vec![],
        next: 0,
        comp: vec![0; n],
        ncomp: 0,
    };
    for v in 0..n {
        if s.index[v].is_none() {
            go(&mut s, v);
        }
    }
    s.comp
}

// ------------------------------------------------------------------------------------------------
// main

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--remove-items") {
        remove_items_main(std::env::args().skip(2));
    }
    let mut args = parse_args();
    // The pre-swap copy is removed when main returns.
    struct Remove(Option<PathBuf>);
    impl Drop for Remove {
        fn drop(&mut self) {
            if let Some(d) = &self.0 {
                let _ = fs::remove_dir_all(d);
            }
        }
    }
    let _pre_swap = Remove(swapped_crate(&mut args).unwrap_or_else(|e| die(&e)));
    let spec = load_spec(&args.spec_dir);
    let mut modules = load_crate(&args.crate_dir);
    // Modules of other crates the crate calls into, read as local modules (rule extern-module). A type
    // the specification declares is the specification's: the module's own declaration is set aside
    // (its shape still feeds debug.nl and json.nl).
    let mut extern_mods: BTreeMap<String, String> = BTreeMap::new();
    let mut set_aside: Vec<syn::Item> = Vec::new();
    // Dependency crates (rule dependency-crate): read whole under their name, so that their types and
    // functions resolve; `module_id` gives them their own translation's prefix, and nothing of theirs
    // is written.
    let mut foreign: BTreeMap<String, String> = BTreeMap::new();
    for w in &args.with_crates {
        extern_mods.insert(w.name.clone(), w.name.clone());
        foreign.insert(w.name.clone(), w.prefix.clone());
        let mut loaded = Vec::new();
        let root = w.dir.join("src/lib.rs");
        load_file(&w.dir, &root, &w.name, &mut loaded);
        for mut m in loaded {
            m.file = format!("../{}/{}", w.dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), m.file);
            modules.push(m);
        }
    }
    for (path, file, owner) in &args.with_modules {
        // `strata_model_core::tenant_rule_language` is read as `model_core::tenant_rule_language`, or,
        // for a dependency crate that reads it, below that crate (`strata_kernel::model_core::..`).
        let own = path.strip_prefix("strata_").unwrap_or(path).to_string();
        let local = match owner {
            Some(o) => format!("{o}::{own}"),
            None => own,
        };
        extern_mods.insert(path.clone(), local.clone());
        // Below the crate directory through `..`, so its label is the file's own path.
        let file = match args.crate_dir.parent().and_then(|par| file.strip_prefix(par).ok()) {
            Some(r) if !file.starts_with(&args.crate_dir) => args.crate_dir.join("..").join(r),
            _ => file.clone(),
        };
        let mut loaded = Vec::new();
        load_file(&args.crate_dir, &file, &local, &mut loaded);
        for mut m in loaded {
            let (keep, aside): (Vec<_>, Vec<_>) = m.items.into_iter().partition(|it| match it {
                syn::Item::Struct(s) => !spec.types.contains_key(&s.ident.to_string()),
                syn::Item::Enum(e) => !spec.types.contains_key(&e.ident.to_string()),
                _ => true,
            });
            m.items = keep;
            set_aside.extend(aside);
            modules.push(m);
        }
    }
    let crate_prefix = format!("{}/", args.crate_label);
    let mut refusals: Vec<Refusal> = Vec::new();

    let mut ctx = Ctx {
        spec: &spec,
        local_types: BTreeMap::new(),
        aliases: BTreeMap::new(),
        refused_types: BTreeMap::new(),
        prefix: args.prefix.clone(),
        imports: BTreeMap::new(),
        globs: BTreeMap::new(),
        declared: BTreeSet::new(),
        mut_ok: std::cell::Cell::new(false),
        extern_mods: extern_mods.clone(),
        record_traits: BTreeMap::new(),
        trait_impls: BTreeMap::new(),
        foreign: foreign.clone(),
    };
    for m in &modules {
        ctx.imports.entry(m.rust_path.clone()).or_default();
        ctx.globs.entry(m.rust_path.clone()).or_default();
    }
    for m in &modules {
        for it in &m.items {
            if let syn::Item::Use(u) = it {
                let mut leaves = Vec::new();
                use_leaves(&u.tree, &mut vec![], &mut leaves);
                for (path, alias) in leaves {
                    let abs = ctx.absolute(&m.rust_path, &path);
                    match alias {
                        Some(a) if a == "*" => ctx.globs.get_mut(&m.rust_path).unwrap().push(abs),
                        Some(a) => {
                            ctx.imports.get_mut(&m.rust_path).unwrap().insert(a, abs);
                        }
                        None => {
                            let last = abs.last().cloned().unwrap_or_default();
                            if last != "self" {
                                ctx.imports.get_mut(&m.rust_path).unwrap().insert(last, abs);
                            }
                        }
                    }
                }
            }
            match it {
                syn::Item::Struct(s) => {
                    ctx.declared.insert((m.rust_path.clone(), s.ident.to_string()));
                }
                syn::Item::Enum(e) => {
                    ctx.declared.insert((m.rust_path.clone(), e.ident.to_string()));
                }
                syn::Item::Trait(tr) if record_trait(tr) => {
                    ctx.declared.insert((m.rust_path.clone(), tr.ident.to_string()));
                }
                syn::Item::Impl(imp) if imp.generics.params.is_empty() => {
                    if let Some((_, tp, _)) = &imp.trait_ {
                        let assoc = imp
                            .items
                            .iter()
                            .filter_map(|i| match i {
                                syn::ImplItem::Type(t) => Some((t.ident.to_string(), t.ty.clone())),
                                _ => None,
                            })
                            .collect();
                        let tn = tp.segments.last().unwrap().ident.to_string();
                        ctx.trait_impls.entry(tn).or_default().push((m.rust_path.clone(), (*imp.self_ty).clone(), assoc));
                    }
                }
                _ => {}
            }
        }
    }

    // Pass 1: the local name table.
    for m in &modules {
        for it in &m.items {
            let (name, generics) = match it {
                syn::Item::Struct(s) => (s.ident.to_string(), &s.generics),
                syn::Item::Enum(e) => (e.ident.to_string(), &e.generics),
                syn::Item::Type(t) => {
                    let gen = t.generics.type_params().map(|p| p.ident.to_string()).collect();
                    ctx.aliases.entry(t.ident.to_string()).or_default().push((m.rust_path.clone(), gen, (*t.ty).clone()));
                    continue;
                }
                syn::Item::Trait(tr) if record_trait(tr) => {
                    let id = format!("{}.{}", ctx.module_id(&m.rust_path), tr.ident);
                    let methods = tr.items.iter().filter_map(|i| if let syn::TraitItem::Fn(f) = i { Some((f.sig.ident.to_string(), f.sig.inputs.len() - 1)) } else { None }).collect();
                    ctx.record_traits.insert(id, methods);
                    (tr.ident.to_string(), &tr.generics)
                }
                _ => continue,
            };
            let gen: Vec<String> = generics.type_params().map(|p| p.ident.to_string()).collect();
            let id = format!("{}.{}", ctx.module_id(&m.rust_path), name);
            ctx.local_types.entry(name).or_default().push(LocalType { module: m.rust_path.clone(), id, generics: gen });
        }
    }

    // Pass 2: types, to a fixed point of refusals.
    let mut types: Vec<Ty>;
    loop {
        types = Vec::new();
        let mut newly = BTreeMap::new();
        for m in &modules {
            for it in &m.items {
                let (ident, generics, attrs) = match it {
                    syn::Item::Struct(s) => (&s.ident, &s.generics, &s.attrs),
                    syn::Item::Enum(e) => (&e.ident, &e.generics, &e.attrs),
                    syn::Item::Trait(tr) if record_trait(tr) => (&tr.ident, &tr.generics, &tr.attrs),
                    _ => continue,
                };
                let name = ident.to_string();
                let id = format!("{}.{}", ctx.module_id(&m.rust_path), name);
                if ctx.refused_types.contains_key(&id) {
                    continue;
                }
                let mut sc = Scope { module: &m.rust_path, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                let mut tvars = Vec::new();
                for p in generics.type_params() {
                    let v = format!("T{}", p.ident);
                    sc.generics.insert(p.ident.to_string(), v.clone());
                    tvars.push(v);
                }
                let mut rules = BTreeSet::new();
                let mut fields_of = |fields: &syn::Fields| -> Result<Vec<(Option<String>, String)>, Refuse> {
                    let mut out = Vec::new();
                    for f in fields {
                        let t = ctx.map_ty_owned(&f.ty, &sc, &mut rules)?;
                        out.push((f.ident.as_ref().map(|i| i.to_string().trim_start_matches("r#").to_string()), t));
                    }
                    Ok(out)
                };
                let ctors: Result<Vec<_>, Refuse> = match it {
                    syn::Item::Struct(s) => fields_of(&s.fields).map(|f| vec![(name.clone(), f)]),
                    syn::Item::Enum(e) => e.variants.iter().map(|v| Ok((v.ident.to_string(), fields_of(&v.fields)?))).collect(),
                    // One field per method: its arrow without the receiver (a method of no other
                    // argument takes `unit`, so the record stays lazy as the trait object is).
                    syn::Item::Trait(tr) => {
                        rules.insert("dyn-trait-as-record".into());
                        let mut fs = Vec::new();
                        let mut err = None;
                        for i in &tr.items {
                            if let syn::TraitItem::Fn(f) = i {
                                let mut args = Vec::new();
                                for a in f.sig.inputs.iter().skip(1) {
                                    if let syn::FnArg::Typed(pt) = a {
                                        match ctx.map_ty(&pt.ty, &sc, &mut rules) {
                                            Ok(t) => args.push(t),
                                            Err(e) => err = err.or(Some(e)),
                                        }
                                    }
                                }
                                let ret = match &f.sig.output {
                                    syn::ReturnType::Default => Ok("unit".to_string()),
                                    syn::ReturnType::Type(_, ty) => ctx.map_ty(ty, &sc, &mut rules),
                                };
                                match ret {
                                    Ok(mut ty) => {
                                        if args.is_empty() {
                                            args.push("unit".into());
                                        }
                                        for a in args.iter().rev() {
                                            ty = format!("arrow({a}, [], {ty})");
                                        }
                                        fs.push((Some(f.sig.ident.to_string()), ty));
                                    }
                                    Err(e) => err = err.or(Some(e)),
                                }
                            }
                        }
                        match err {
                            Some(e) => Err(e),
                            None => Ok(vec![(name.clone(), fs)]),
                        }
                    }
                    _ => unreachable!(),
                };
                match ctors {
                    Err(r) => {
                        newly.insert(id.clone(), r.reason.clone());
                        refusals.push(Refusal {
                            file: lbl(&crate_prefix, &m.file),
                            line: line_of(ident),
                            item: id,
                            construct: "type".into(),
                            class: r.class.into(),
                            reason: r.reason,
                        });
                    }
                    Ok(ctors) => {
                        let derive_text: String = attrs
                            .iter()
                            .filter(|a| a.path().is_ident("derive"))
                            .map(|a| a.meta.to_token_stream().to_string())
                            .collect();
                        let has = |w: &str| derive_text.split(|c: char| !c.is_alphanumeric()).any(|t| t == w);
                        let mut derives = Vec::new();
                        if has("PartialEq") {
                            derives.push("eq");
                        }
                        if has("Ord") || has("PartialOrd") {
                            derives.push("cmp");
                        }
                        types.push(Ty {
                            id,
                            module: m.rust_path.clone(),
                            file: m.file.clone(),
                            line: line_of(ident),
                            rust: format!("{}::{}", m.rust_path, name),
                            tvars,
                            ctors,
                            derives,
                            doc: doc_of(attrs),
                        });
                    }
                }
            }
        }
        if newly.is_empty() {
            break;
        }
        // A refused type refuses its dependants; drop the refusals recorded for this round's
        // survivors' dependants and go again.
        ctx.refused_types.extend(newly);
        refusals.retain(|r| r.construct != "type" || ctx.refused_types.contains_key(&r.item));
        refusals.sort();
        refusals.dedup_by(|a, b| a.item == b.item && a.construct == b.construct);
    }

    // Pass 3: functions, methods and constants.
    let ext = extension_traits(&modules);
    let mut record_impls: Vec<RecordImpl> = Vec::new();
    let mut defs: Vec<Def> = Vec::new();
    let mut push_refusal = |file: &str, line: usize, item: String, construct: &str, r: Refuse| {
        refusals.push(Refusal {
            file: lbl(&crate_prefix, file),
            line,
            item,
            construct: construct.into(),
            class: r.class.into(),
            reason: r.reason,
        });
    };
    for m in &modules {
        let mid = ctx.module_id(&m.rust_path);
        for it in &m.items {
            match it {
                syn::Item::Fn(f) => {
                    let id = format!("{mid}.{}", f.sig.ident);
                    let mut sc = Scope { module: &m.rust_path, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                    let mut rules = BTreeSet::new();
                    match read_sig(&ctx, &f.sig, &mut sc, &mut rules, None) {
                        Ok((tvars, params, ret, lens)) => {
                          defs.push(Def {
                            id,
                            module: m.rust_path.clone(),
                            file: m.file.clone(),
                            line: line_of(&f.sig.ident),
                            end_line: end_line_of(&f.block),
                            rust: format!("{}::{}", m.rust_path, f.sig.ident),
                            kind: "fn",
                            tvars,
                            params,
                            ret,
                            rules,
                            doc: doc_of(&f.attrs),
                            body: Some((*f.block).clone()),
                            owner: None,
                            rust_name: f.sig.ident.to_string(),
                            rust_params: rust_param_names(&f.sig),
                            rust_param_tys: rust_param_tys(&f.sig),
                            sig: Some(f.sig.clone()),
                            self_rust: None,
                            public: matches!(f.vis, syn::Visibility::Public(_)),
                            trait_impl: false,
                            trait_own: false,
                          });
                          if let Some(l) = lens {
                              let put = lens_put(defs.last().unwrap(), &l);
                              defs.push(put);
                          }
                        }
                        Err(r) => push_refusal(&m.file, line_of(&f.sig.ident), id, "fn", r),
                    }
                }
                _ => {}
            }
            // constants and statics
            let konst = match it {
                syn::Item::Const(c) => Some((&c.ident, &*c.ty, &c.attrs, &*c.expr, "const")),
                syn::Item::Static(s) => {
                    if s.mutability != syn::StaticMutability::None {
                        push_refusal(&m.file, line_of(&s.ident), format!("{mid}.{}", s.ident), "static", refuse("mutable-static", "a mutable static (global state)"));
                        None
                    } else {
                        Some((&s.ident, &*s.ty, &s.attrs, &*s.expr, "static"))
                    }
                }
                _ => None,
            };
            if let Some((ident, ty, attrs, expr, kind)) = konst {
                let id = format!("{mid}.{ident}");
                let sc = Scope { module: &m.rust_path, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                let mut rules = BTreeSet::new();
                rules.insert("const-as-unit-arrow".into());
                match ctx.map_ty(ty, &sc, &mut rules) {
                    Ok(t) => {
                        let block: syn::Block = syn::parse_quote!({ #expr });
                        defs.push(Def {
                            id,
                            module: m.rust_path.clone(),
                            file: m.file.clone(),
                            line: line_of(ident),
                            end_line: end_line_of(expr),
                            rust: format!("{}::{}", m.rust_path, ident),
                            kind: if kind == "const" { "const" } else { "static" },
                            tvars: vec![],
                            params: vec![],
                            ret: t,
                            rules,
                            doc: doc_of(attrs),
                            body: Some(block),
                            owner: None,
                            rust_name: ident.to_string(),
                            rust_params: vec![],
                            rust_param_tys: vec![],
                            sig: None,
                            self_rust: None,
                            public: false,
                            trait_impl: false,
                            trait_own: false,
                        });
                    }
                    Err(r) => push_refusal(&m.file, line_of(ident), id, kind, r),
                }
            }
            // impls
            if let syn::Item::Impl(imp) = it {
                let self_name = match &*imp.self_ty {
                    syn::Type::Path(p) => p.path.segments.last().unwrap().ident.to_string(),
                    other => {
                        push_refusal(&m.file, line_of(&imp.impl_token), format!("{mid}.<impl {}>", other.to_token_stream()), "impl", refuse("impl-target", "an impl on a non-path type"));
                        continue;
                    }
                };
                let trait_name = imp.trait_.as_ref().map(|(_, p, _)| p.segments.last().unwrap().ident.to_string());
                let mut sc = Scope { module: &m.rust_path, generics: BTreeMap::new(), fn_bounds: BTreeMap::new(), self_ty: None };
                let mut base_rules = BTreeSet::new();
                let impl_tvars = match read_generics(&ctx, &imp.generics, &mut sc, &mut base_rules, None) {
                    Ok(v) => v,
                    Err(r) => {
                        push_refusal(&m.file, line_of(&imp.impl_token), format!("{mid}.{self_name}"), "impl", r);
                        continue;
                    }
                };
                let self_ty = match ctx.map_ty(&imp.self_ty, &sc, &mut base_rules) {
                    Ok(t) => t,
                    Err(r) => {
                        push_refusal(&m.file, line_of(&imp.impl_token), format!("{mid}.{self_name}"), "impl", r);
                        continue;
                    }
                };
                sc.self_ty = Some(self_ty.clone());
                // The impl of a trait read as a record (rule dyn-trait-as-record).
                let record_id = imp.trait_.as_ref().and_then(|(_, p, _)| {
                    let as_ty = syn::Type::Path(syn::TypePath { qself: None, path: p.clone() });
                    let mapped = ctx.map_ty(&as_ty, &sc, &mut BTreeSet::new()).ok()?;
                    let id = mapped.strip_prefix("adt(")?.split(',').next()?.to_string();
                    ctx.record_traits.contains_key(&id).then_some(id)
                });
                if let Some(rid) = &record_id {
                    record_impls.push(RecordImpl {
                        module: m.rust_path.clone(),
                        self_name: self_name.clone(),
                        self_ty: self_ty.clone(),
                        generic: !impl_tvars.is_empty(),
                        trait_id: rid.clone(),
                        tag: snake(trait_name.as_deref().unwrap_or_default()),
                    });
                }
                // Which trait impls are kept, and under which method names.
                let (kept, prefix_rule): (bool, Option<&str>) = match trait_name.as_deref() {
                    None => (true, None),
                    Some(_) if record_id.is_some() => (true, Some("dyn-trait-as-record")),
                    Some(t) if ext.contains_key(t) => (true, Some("extension-trait-as-functions")),
                    Some("Display") => (true, Some("display-as-str")),
                    Some("Default") | Some("From") | Some("TryFrom") | Some("FromStr") | Some("Ord") | Some("PartialOrd")
                    | Some("PartialEq") => (true, Some("std-trait-as-functions")),
                    Some("Error") | Some("Eq") | Some("Copy") | Some("Clone") => (false, None),
                    Some(t) => {
                        push_refusal(
                            &m.file,
                            line_of(&imp.impl_token),
                            format!("{mid}.{self_name}.<{t}>"),
                            "impl",
                            refuse("trait-impl", format!("the impl of the trait `{t}`: dispatch over a trait needs a dictionary or a closed sum")),
                        );
                        (false, None)
                    }
                };
                if !kept {
                    continue;
                }
                let trait_tag = match trait_name.as_deref() {
                    Some(t) if !ext.contains_key(t) => {
                        // `From<X>` gets the source type in its name.
                        let p = &imp.trait_.as_ref().unwrap().1;
                        let mut tag = snake(t);
                        if let syn::PathArguments::AngleBracketed(a) = &p.segments.last().unwrap().arguments {
                            for g in &a.args {
                                if let syn::GenericArgument::Type(syn::Type::Path(tp)) = g {
                                    tag = format!("{tag}_{}", snake(&tp.path.segments.last().unwrap().ident.to_string()));
                                }
                            }
                        }
                        Some(tag)
                    }
                    _ => None,
                };
                // Methods: the impl's own, plus an extension trait's default methods it does not override.
                // Whether the crate declares the trait (an extension trait of one of its own modules).
                let trait_own = trait_name.as_deref().and_then(|t| ext.get(t)).is_some_and(|(module, _)| {
                    modules.iter().any(|md| &md.rust_path == module && !md.file.starts_with("../") && !md.rust_path.starts_with("model_core"))
                });
                // The file a default method's body is written in: the trait's, not the impl's.
                let trait_file = trait_name
                    .as_deref()
                    .and_then(|t| ext.get(t))
                    .and_then(|(module, _)| modules.iter().find(|md| &md.rust_path == module))
                    .map(|md| md.file.clone());
                let mut methods: Vec<(syn::Signature, Option<syn::Block>, Vec<syn::Attribute>, Option<String>)> = Vec::new();
                let mut public_methods: BTreeSet<String> = BTreeSet::new();
                for ii in &imp.items {
                    match ii {
                        syn::ImplItem::Fn(f) => {
                            if matches!(f.vis, syn::Visibility::Public(_)) {
                                public_methods.insert(f.sig.ident.to_string());
                            }
                            methods.push((f.sig.clone(), Some(f.block.clone()), f.attrs.clone(), None))
                        }
                        syn::ImplItem::Const(c) => push_refusal(
                            &m.file,
                            line_of(&c.ident),
                            format!("{mid}.{self_name}.{}", c.ident),
                            "assoc-const",
                            refuse("associated-const", "an associated constant"),
                        ),
                        syn::ImplItem::Type(t) => {
                            if trait_name.as_deref() != Some("FromStr") && trait_name.as_deref() != Some("TryFrom") {
                                push_refusal(
                                    &m.file,
                                    line_of(&t.ident),
                                    format!("{mid}.{self_name}.{}", t.ident),
                                    "assoc-type",
                                    refuse("associated-type", "an associated type"),
                                )
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(t) = trait_name.as_deref() {
                    if let Some((_, titems)) = ext.get(t) {
                        let have: BTreeSet<String> = methods.iter().map(|m| m.0.ident.to_string()).collect();
                        for ti in titems {
                            if let syn::TraitItem::Fn(tf) = ti {
                                if let Some(b) = &tf.default {
                                    if !have.contains(&tf.sig.ident.to_string()) {
                                        methods.push((tf.sig.clone(), Some(b.clone()), tf.attrs.clone(), trait_file.clone()));
                                    }
                                }
                            }
                        }
                    }
                }
                for (sig, block, attrs, default_file) in methods {
                    let mname = sig.ident.to_string();
                    let id = match &trait_tag {
                        Some(tag) => format!("{mid}.{self_name}.{tag}.{mname}"),
                        None => format!("{mid}.{self_name}.{mname}"),
                    };
                    let mut msc = Scope {
                        module: &m.rust_path,
                        generics: sc.generics.clone(),
                        fn_bounds: sc.fn_bounds.clone(),
                        self_ty: sc.self_ty.clone(),
                    };
                    let mut rules = base_rules.clone();
                    if let Some(r) = prefix_rule {
                        rules.insert(r.into());
                    }
                    let sig_result = if trait_name.as_deref() == Some("Display") && mname == "fmt" {
                        Ok((vec![], vec![("Self_".to_string(), self_ty.clone())], "str".to_string(), None))
                    } else {
                        read_sig(&ctx, &sig, &mut msc, &mut rules, Some(&self_ty))
                    };
                    match sig_result {
                        Ok((tvars, params, ret, lens)) => {
                            let mut all_tvars = impl_tvars.clone();
                            all_tvars.extend(tvars);
                            defs.push(Def {
                                id,
                                module: m.rust_path.clone(),
                                file: default_file.unwrap_or_else(|| m.file.clone()),
                                line: line_of(&sig.ident),
                                end_line: block.as_ref().map(end_line_of).unwrap_or_else(|| line_of(&sig.ident)),
                                rust: format!("{}::{}::{}", m.rust_path, self_name, mname),
                                kind: "method",
                                tvars: all_tvars,
                                params,
                                ret,
                                rules,
                                doc: doc_of(&attrs),
                                body: block,
                                owner: Some(self_name.clone()),
                                rust_name: mname,
                                rust_params: rust_param_names(&sig),
                                rust_param_tys: rust_param_tys(&sig),
                                public: public_methods.contains(&sig.ident.to_string()) || trait_name.is_some(),
                                trait_impl: trait_name.is_some(),
                                trait_own: trait_own && record_id.is_none(),
                                sig: Some(sig.clone()),
                                self_rust: Some((*imp.self_ty).clone()),
                            });
                            if let Some(l) = lens {
                                let put = lens_put(defs.last().unwrap(), &l);
                                defs.push(put);
                            }
                        }
                        Err(r) => push_refusal(&m.file, line_of(&sig.ident), id, "method", r),
                    }
                }
            }
            if let syn::Item::Trait(t) = it {
                let tn = t.ident.to_string();
                if !ext.contains_key(&tn) {
                    push_refusal(
                        &m.file,
                        line_of(&t.ident),
                        format!("{mid}.{tn}"),
                        "trait",
                        refuse("trait-polymorphism", "a trait with zero or several impls (needs a dictionary or a closed sum)"),
                    );
                }
            }
            if let syn::Item::Macro(mac) = it {
                let name = mac.ident.as_ref().map(|i| i.to_string()).unwrap_or_else(|| mac.mac.path.to_token_stream().to_string());
                push_refusal(&m.file, line_of(&mac.mac.path), format!("{mid}.{name}!"), "macro", refuse("macro", "a macro definition or invocation at item level"));
            }
        }
    }

    defs.sort_by(|a, b| a.id.cmp(&b.id));
    // A refused type may still be named by a def that slipped through by alias; recheck ids.
    let dup: BTreeSet<String> = {
        let mut seen = BTreeSet::new();
        let mut dup = BTreeSet::new();
        for d in &defs {
            if !seen.insert(d.id.clone()) {
                dup.insert(d.id.clone());
            }
        }
        dup
    };
    if !dup.is_empty() {
        for d in defs.iter().filter(|d| dup.contains(&d.id)) {
            refusals.push(Refusal {
                file: lbl(&crate_prefix, &d.file),
                line: d.line,
                item: d.id.clone(),
                construct: d.kind.into(),
                class: "name-clash".into(),
                reason: "two items map to the same Noema id".into(),
            });
        }
        defs.retain(|d| !dup.contains(&d.id));
    }

    // Loops (rule loop-as-recursion).
    let loops: BTreeMap<String, Vec<LoopInfo>> =
        defs.iter().map(|d| (d.id.clone(), loops_of(Some(&ctx), d))).filter(|(_, l)| !l.is_empty()).collect();
    for d in defs.iter_mut() {
        if loops.contains_key(&d.id) {
            d.rules.insert("loop-as-recursion".into());
        }
    }

    // Call graph over defs.
    let index: BTreeMap<String, usize> = defs.iter().enumerate().map(|(i, d)| (d.id.clone(), i)).collect();
    let mut by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut by_owner_name: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    let mut methods_by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, d) in defs.iter().enumerate() {
        match &d.owner {
            None => by_name.entry(d.rust_name.clone()).or_default().push(i),
            Some(o) => {
                by_owner_name.entry((o.clone(), d.rust_name.clone())).or_default().push(i);
                methods_by_name.entry(d.rust_name.clone()).or_default().push(i);
            }
        }
    }
    let mut edges: Vec<Vec<usize>> = vec![vec![]; defs.len()];
    // Refused items a definition calls: it cannot be filled faithfully until they are translated.
    let refused_ids: BTreeSet<String> = refusals.iter().map(|r| r.item.clone()).collect();
    let mut blocked_by: Vec<BTreeSet<String>> = vec![BTreeSet::new(); defs.len()];
    // The definitions a body calls, and the refused items it calls (rule boundary-at-the-edge reads
    // the same resolution for Rust that is no definition: a refused function that stays Rust).
    let resolve = |d: &Caller, body: &syn::Block| -> (BTreeSet<usize>, BTreeSet<String>) {
        let dmod = d.id[..d.id.len() - d.rust_name.len() - 1].to_string();
        let dmod = match &d.owner {
            Some(o) => dmod.strip_suffix(&format!(".{o}")).unwrap_or(&dmod).to_string(),
            None => dmod,
        };
        let mut calls = Calls::default();
        calls.visit_block(body);
        let mut out = BTreeSet::new();
        let mut blocked = BTreeSet::new();
        for p in &calls.paths {
            let last = p.last().unwrap();
            // A local (or parameter) of that name read as a value: not an edge. Found by the
            // trait swap: `let mut needs = ..` in search::decide_loaded linked transition::needs,
            // and a `problems` binding in RenderError's Display linked every `problems` function.
            if p.len() == 1 && (calls.locals.contains(last) || d.rust_params.contains(last)) && !calls.callees.contains(p) {
                continue;
            }
            if p.len() >= 2 {
                let owner = &p[p.len() - 2];
                let owner = if owner == "Self" { d.owner.clone().unwrap_or_default() } else { owner.clone() };
                if let Some(v) = by_owner_name.get(&(owner.clone(), last.clone())) {
                    out.extend(v.iter().copied());
                    continue;
                }
                // module::function, resolved as a `use` path is (a dependency crate's module included).
                let abs = ctx.absolute(&d.module, &p[..p.len() - 1]);
                if abs.first().map(String::as_str) == Some("crate") {
                    let want = format!("{}.{}", ctx.module_id(&abs[1..].join("::")), last);
                    if let Some(&j) = index.get(&want) {
                        out.insert(j);
                        continue;
                    }
                }
                let modpath = p[..p.len() - 1].iter().filter(|s| *s != "crate" && *s != "self" && *s != "super").cloned().collect::<Vec<_>>().join(".");
                let want = format!("{}.{}.{}", args.prefix, modpath, last);
                if let Some(&j) = index.get(&want) {
                    out.insert(j);
                    continue;
                }
                if refused_ids.contains(&want) {
                    blocked.insert(want);
                    continue;
                }
                let owned = format!("{dmod}.{owner}.{last}");
                if refused_ids.contains(&owned) {
                    blocked.insert(owned);
                    continue;
                }
            } else if let Some(j) = ctx
                .imports
                .get(&d.module)
                .and_then(|m| m.get(last))
                .filter(|path| path.first().map(String::as_str) == Some("crate") && path.len() >= 2)
                .and_then(|path| index.get(&format!("{}.{}", ctx.module_id(&path[1..path.len() - 1].join("::")), last)))
            {
                // A function imported by name (`use strata_kernel::transition::transition;`).
                out.insert(*j);
                continue;
            } else if !by_name.contains_key(last) && refused_ids.contains(&format!("{dmod}.{last}")) {
                blocked.insert(format!("{dmod}.{last}"));
                continue;
            }
            if let Some(v) = by_name.get(last) {
                let same: Vec<usize> = v.iter().copied().filter(|&j| defs[j].module == d.module).collect();
                if !same.is_empty() {
                    out.extend(same);
                } else {
                    out.extend(v.iter().copied());
                }
            }
        }
        for (recv, mname) in &calls.methods {
            // A receiver that is a parameter of a known type resolves exactly, std names included.
            let recv_ty = recv.as_ref().and_then(|r| {
                let k = d.rust_params.iter().position(|p| p == r)?;
                let ty = d.rust_param_tys.get(k)?;
                Some(if ty == "Self" { d.owner.clone().unwrap_or_default() } else { ty.clone() })
            });
            if let Some(ty) = &recv_ty {
                if let Some(v) = by_owner_name.get(&(ty.clone(), mname.clone())) {
                    out.extend(v.iter().copied());
                    continue;
                }
                let owned = format!("{dmod}.{ty}.{mname}");
                if refused_ids.contains(&owned) {
                    blocked.insert(owned);
                    continue;
                }
            }
            // Without types the receiver of `x.get()` is unknown. A name the standard library also
            // uses on its collections, options, results, strings and iterators is not linked: those
            // calls are mostly std ones, and linking them to every local `get` fuses unrelated
            // functions into one component. An edge missed here is found by the per-hole check,
            // which refuses to emit a fill that still reaches a hole.
            if STD_METHOD_NAMES.contains(&mname.as_str()) {
                continue;
            }
            if let Some(v) = methods_by_name.get(mname) {
                out.extend(v.iter().copied());
            }
        }
        (out, blocked)
    };
    for (i, d) in defs.iter().enumerate() {
        let Some(body) = &d.body else { continue };
        let (mut out, blocked) = resolve(&Caller::of(d), body);
        blocked_by[i] = blocked;
        out.remove(&i);
        edges[i] = out.into_iter().collect();
    }
    // Rust that is no definition (a function or method the translation refused: a `dyn` store, a
    // connection, a result alias) stays Rust, and rule boundary-at-the-edge must see what it calls.
    // Found by the projections swap: `ProjectionDb::build_step` (refused: it holds a `Connection`)
    // calls `Shape::row` once a row, and the swap converted the whole shape at every call.
    let as_def: BTreeSet<(String, Option<String>, String)> = defs.iter().map(|d| (d.module.clone(), d.owner.clone(), d.rust_name.clone())).collect();
    let mut rust_callers: Vec<(String, Vec<usize>)> = vec![];
    for m in modules.iter().filter(|m| ctx.foreign_of(&m.rust_path).is_none() && !m.file.starts_with("../")) {
        let mid = ctx.module_id(&m.rust_path);
        let mut fns: Vec<(Option<String>, &syn::Signature, &syn::Block)> = vec![];
        for it in &m.items {
            match it {
                syn::Item::Fn(f) => fns.push((None, &f.sig, &f.block)),
                syn::Item::Impl(im) => {
                    let syn::Type::Path(tp) = &*im.self_ty else { continue };
                    let Some(owner) = tp.path.segments.last().map(|s| s.ident.to_string()) else { continue };
                    for ii in &im.items {
                        if let syn::ImplItem::Fn(f) = ii {
                            if !is_cfg_test(&f.attrs) {
                                fns.push((Some(owner.clone()), &f.sig, &f.block));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for (owner, sig, block) in fns {
            let name = sig.ident.to_string();
            if as_def.contains(&(m.rust_path.clone(), owner.clone(), name.clone())) {
                continue;
            }
            let id = match &owner {
                Some(o) => format!("{mid}.{o}.{name}"),
                None => format!("{mid}.{name}"),
            };
            let caller = Caller { id, module: m.rust_path.clone(), owner: owner.clone(), rust_name: name.clone(), rust_params: rust_param_names(sig), rust_param_tys: rust_param_tys(sig) };
            let (out, _) = resolve(&caller, block);
            if !out.is_empty() {
                let rust = match &owner {
                    Some(o) => format!("{}::{o}::{name}", m.rust_path),
                    None => format!("{}::{name}", m.rust_path),
                };
                rust_callers.push((rust, out.into_iter().collect()));
            }
        }
    }
    // A caller of a lens accessor also writes back through it: it depends on `<id>.put` too.
    for i in 0..defs.len() {
        let puts: Vec<usize> = edges[i].iter().filter_map(|&j| index.get(&format!("{}.put", defs[j].id)).copied()).filter(|&k| k != i).collect();
        for k in puts {
            if !edges[i].contains(&k) {
                edges[i].push(k);
            }
        }
        edges[i].sort();
    }
    // A dependency crate's definitions are its own translation's to fill (rule dependency-crate): what
    // blocks them there does not block this crate's callers through them. A direct call of an item the
    // dependency refused still blocks the caller.
    for (i, d) in defs.iter().enumerate() {
        if ctx.foreign_of(&d.module).is_some() {
            blocked_by[i].clear();
        }
    }
    // Blocked is transitive: calling a blocked definition blocks the caller (by the same items).
    loop {
        let mut changed = false;
        for i in 0..defs.len() {
            let inherited: BTreeSet<String> = edges[i].iter().flat_map(|&j| blocked_by[j].iter().cloned()).collect();
            let before = blocked_by[i].len();
            blocked_by[i].extend(inherited);
            changed |= blocked_by[i].len() != before;
        }
        if !changed {
            break;
        }
    }
    let comp = tarjan(defs.len(), &edges);
    // Layers: a component's layer is one more than the deepest component it calls.
    let ncomp = comp.iter().copied().max().map(|m| m + 1).unwrap_or(0);
    let mut comp_edges: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); ncomp];
    for (i, es) in edges.iter().enumerate() {
        for &j in es {
            if comp[i] != comp[j] {
                comp_edges[comp[i]].insert(comp[j]);
            }
        }
    }
    // Tarjan numbers components in reverse topological order: callees first.
    let mut layer = vec![0usize; ncomp];
    for c in 0..ncomp {
        layer[c] = comp_edges[c].iter().map(|&d| layer[d] + 1).max().unwrap_or(0);
    }

    // Write the module files.
    let out_dir = &args.out;
    fs::create_dir_all(out_dir).unwrap_or_else(|e| die(&format!("cannot create {}: {e}", out_dir.display())));
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut module_names: BTreeSet<String> = BTreeSet::new();
    // A dependency crate's modules are read, never written (rule dependency-crate).
    for t in &types {
        if ctx.foreign_of(&t.module).is_none() {
            module_names.insert(t.module.clone());
        }
    }
    for d in &defs {
        if ctx.foreign_of(&d.module).is_none() {
            module_names.insert(d.module.clone());
        }
    }
    // Defs the match-as-equations rule split into per-constructor holes, or translated whole.
    let mut split: BTreeSet<String> = BTreeSet::new();
    let mut translated: BTreeSet<String> = BTreeSet::new();
    for mname in &module_names {
        let mid = ctx.module_id(mname);
        let mut s = String::new();
        let _ = writeln!(s, "module {mid}.\n");
        for t in types.iter().filter(|t| &t.module == mname) {
            let local = &t.id[mid.len() + 1..];
            let head = if t.tvars.is_empty() { format!("${local}") } else { format!("${local}({})", t.tvars.join(", ")) };
            let ctors: Vec<String> = t
                .ctors
                .iter()
                .map(|(c, fs)| {
                    let fs: Vec<String> =
                        fs.iter().map(|(n, ty)| match n { Some(n) => format!("{n}: {ty}"), None => ty.clone() }).collect();
                    format!("{c}({})", fs.join(", "))
                })
                .collect();
            if ctors.is_empty() {
                let _ = writeln!(s, "type {head} :: .");
            } else {
                let _ = writeln!(s, "type {head} :: {}.", ctors.join(" | "));
            }
            if !t.derives.is_empty() {
                let _ = writeln!(s, "derive ${local} :: [{}].", t.derives.join(", "));
            }
            let doc = format!("rust {}{}:{} {}{}", "", lbl(&crate_prefix, &t.file), t.line, t.rust, if t.doc.is_empty() { String::new() } else { format!(" -- {}", t.doc) });
            let _ = writeln!(s, "note ${local} :: doc({}).", nl_str(&doc));
        }
        if types.iter().any(|t| &t.module == mname) {
            s.push('\n');
        }
        for d in defs.iter().filter(|d| &d.module == mname) {
            let local = &d.id[mid.len() + 1..];
            let ty = ty_render(&d.params, &d.ret);
            let dhead = if d.tvars.is_empty() { format!("${local}") } else { format!("${local}({})", d.tvars.join(", ")) };
            let _ = writeln!(s, "def {dhead} :: {ty}.");
            let reason = format!("{}:{}", lbl(&crate_prefix, &d.file), d.line);
            let head = if d.params.is_empty() {
                "(Unit)".to_string()
            } else {
                format!("({})", d.params.iter().map(|p| p.0.clone()).collect::<Vec<_>>().join(", "))
            };
            let ctors_of = |ty: &str| -> Option<Ctors> {
                let id = adt_id(ty)?;
                if id == "std.Option" {
                    return Some(vec![("None".into(), vec![]), ("Some".into(), vec![None])]);
                }
                if let Some(c) = ctx.spec.ctors.get(&id) {
                    return Some(c.clone());
                }
                types.iter().find(|t| t.id == id).map(|t| t.ctors.iter().map(|(c, fs)| (c.clone(), fs.iter().map(|f| f.0.clone()).collect())).collect())
            };
            let literal = match (&d.body, d.kind) {
                (Some(b), "const" | "static") => match b.stmts.as_slice() {
                    [syn::Stmt::Expr(e, None)] => const_term(e, &d.ret),
                    _ => None,
                },
                _ => None,
            };
            if let Some(term) = literal {
                let _ = writeln!(s, "${local}(Unit) := {term}.");
                translated.insert(d.id.clone());
            } else {
            match match_equations(d, local, &lbl(&crate_prefix, &d.file), &ctors_of) {
                Some(eqs) => {
                    for e in &eqs {
                        let _ = writeln!(s, "{e}");
                    }
                    if eqs.iter().any(|e| e.contains(":= hole(")) {
                        split.insert(d.id.clone());
                    } else {
                        translated.insert(d.id.clone());
                    }
                }
                None => {
                    let _ = writeln!(s, "${local}{head} := hole({}, {}).", d.ret, nl_str(&reason));
                }
            }
            }
            let rules = if d.rules.is_empty() { String::new() } else { format!(" [rules: {}]", d.rules.iter().cloned().collect::<Vec<_>>().join(", ")) };
            let lnote = loops.get(&d.id).map(|l| format!(" [loops: {}]", loops_note(l))).unwrap_or_default();
            let doc = format!("rust {}{}:{}-{} {}{}{}{}", "", lbl(&crate_prefix, &d.file), d.line, d.end_line, d.rust, rules, lnote, if d.doc.is_empty() { String::new() } else { format!(" -- {}", d.doc) });
            let _ = writeln!(s, "note ${local} :: doc({}).\n", nl_str(&doc));
        }
        for ri in record_impls.iter().filter(|r| &r.module == mname) {
            let Some(methods) = ctx.record_traits.get(&ri.trait_id) else { continue };
            let Some(tty) = types.iter().find(|t| t.id == ri.trait_id) else { continue };
            let tname = ri.trait_id.rsplit('.').next().unwrap();
            let local = format!("{}.as_{}", ri.self_name, ri.tag);
            let _ = writeln!(s, "def ${local} :: arrow({}, [], adt({}, [])).", ri.self_ty, ri.trait_id);
            // A method's id is `Self.m`, or `Self.<trait>.m` where the impl's methods are tagged.
            let ids: Vec<String> = methods
                .iter()
                .map(|(n, _)| {
                    let plain = format!("{mid}.{}.{n}", ri.self_name);
                    if defs.iter().any(|d| d.id == plain) { plain } else { format!("{mid}.{}.{}.{n}", ri.self_name, ri.tag) }
                })
                .collect();
            let missing: Vec<&String> = ids.iter().filter(|id| !defs.iter().any(|d| &d.id == *id)).collect();
            if ri.generic || !missing.is_empty() {
                let why = if ri.generic { "a generic impl".to_string() } else { format!("{} is not translated", missing[0]) };
                let _ = writeln!(s, "${local}(S) := hole(adt({}, []), {}).", ri.trait_id, nl_str(&format!("{}: {why}", ri.trait_id)));
            } else {
                let fields: Vec<String> = methods
                    .iter()
                    .zip(&ids)
                    .zip(&tty.ctors[0].1)
                    .map(|(((_, arity), id), (_, fty))| {
                        if *arity == 0 {
                            // `arrow(unit, [], R)`: a closure that calls the method when asked.
                            let cod = fty.strip_prefix("arrow(unit, [], ").and_then(|x| x.strip_suffix(')')).unwrap_or("unit");
                            format!("fn(_, U, unit, [], {cod}, app(ref({id}), S))")
                        } else {
                            format!("app(ref({id}), S)")
                        }
                    })
                    .collect();
                let _ = writeln!(s, "${local}(S) := con({}, [], '{tname}', [{}]).", ri.trait_id, fields.join(", "));
            }
            let doc = format!("rule dyn-trait-as-record: the impl of {} for {} as the record of its methods", ri.trait_id, ri.self_name);
            let _ = writeln!(s, "note ${local} :: doc({}).\n", nl_str(&doc));
        }
        let fname = if mname.is_empty() { "lib.nl".to_string() } else { format!("{}.nl", mname.replace("::", ".")) };
        files.insert(fname, s);
    }

    let spec_files_for_debug: Vec<(String, String)>;
    // The types with a model constructor (`X.new`), for JSON-string decoding.
    let validators: BTreeSet<String>;
    // The model-core constructors the kernel calls, from the specification's constraints
    // (rule constraint-as-validator).
    {
        let mut spec_files: Vec<(String, String)> = fs::read_dir(&args.spec_dir)
            .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "nl")).collect::<Vec<_>>())
            .unwrap_or_default()
            .into_iter()
            .map(|p| (p.display().to_string(), fs::read_to_string(&p).unwrap_or_default()))
            .collect();
        spec_files.sort();
        spec_files_for_debug = spec_files.clone();
        // A dependent crate calls its dependency's model constructors (rule dependency-crate).
        let dependency_model = args.with_crates.first().and_then(|w| fs::read_to_string(w.nl_dir.join("model.nl")).ok());
        let (text, refused) = match &dependency_model {
            Some(text) => (text.clone(), vec![]),
            None => model::module(&args.prefix, &model::constrained(&spec_files)),
        };
        for (name, reason) in refused {
            refusals.push(Refusal {
                file: "noema/spec".into(),
                line: 0,
                item: format!("{}.model.{name}.new", args.prefix),
                construct: "constraint".into(),
                class: "pattern-outside-subset".into(),
                reason,
            });
        }
        validators = text
            .lines()
            .filter_map(|l| l.strip_prefix("def $")?.split_once(".new ::").map(|(n, _)| n.to_string()))
            .collect();
        if dependency_model.is_none() {
            files.insert("model.nl".into(), text);
        }
    }

    // Rust `{:?}` text for every type that derives Debug (rule debug-as-generated).
    {
        let mut shapes: BTreeMap<String, debug::RustShape> = BTreeMap::new();
        let mut serde_shapes: BTreeMap<String, json::SerdeShape> = BTreeMap::new();
        serde_shapes.insert(
            "strata.types.Result".into(),
            json::SerdeShape {
                serialize: true,
                deserialize: false,
                try_from_string: false,
                unsupported: None,
                transparent: false,
                tag: None,
                untagged: false,
                is_enum: true,
                variants: vec![("Ok".into(), json::SFields::Tuple(1)), ("Err".into(), json::SFields::Tuple(1))],
                defaults: vec![vec![false], vec![false]],
                distinct: vec![],
                deny_unknown: false,
                de_unsupported: None,
            },
        );
        // The specification's `Result` is Rust's.
        shapes.insert(
            "strata.types.Result".into(),
            debug::RustShape { debug: true, variants: vec![("Ok".into(), debug::Fields::Tuple(1)), ("Err".into(), debug::Fields::Tuple(1))] },
        );
        let core = args.crate_dir.parent().map(|p| p.join("model-core/src")).unwrap_or_default();
        let mut core_files: Vec<PathBuf> = fs::read_dir(&core)
            .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect())
            .unwrap_or_default();
        core_files.sort();
        for f in core_files {
            let Ok(parsed) = syn::parse_file(&fs::read_to_string(&f).unwrap_or_default()) else { continue };
            for item in &parsed.items {
                if let Some((name, shape)) = debug::shape_of(item) {
                    shapes.entry(format!("strata.types.{name}")).or_insert(shape);
                }
                if let Some((name, shape)) = json::shape_of(item) {
                    serde_shapes.entry(format!("strata.types.{name}")).or_insert(shape);
                }
            }
        }
        for item in &set_aside {
            if let Some((name, shape)) = debug::shape_of(item) {
                shapes.entry(format!("strata.types.{name}")).or_insert(shape);
            }
            if let Some((name, shape)) = json::shape_of(item) {
                serde_shapes.entry(format!("strata.types.{name}")).or_insert(shape);
            }
        }
        for m in &modules {
            let mid = ctx.module_id(&m.rust_path);
            for item in &m.items {
                if let Some((name, shape)) = debug::shape_of(item) {
                    shapes.insert(format!("{mid}.{name}"), shape);
                }
                if let Some((name, shape)) = json::shape_of(item) {
                    serde_shapes.insert(format!("{mid}.{name}"), shape);
                }
            }
        }
        let mut types = vec![];
        for (_, text) in &spec_files_for_debug {
            types.extend(debug::nl_types(text));
        }
        // A dependent crate prints its own types under its prefix and calls the dependency's
        // functions for the dependency's and the specification's types (rule dependency-crate).
        if !args.with_crates.is_empty() {
            let read = |w: &WithCrate, n: &str| fs::read_to_string(w.nl_dir.join(n)).unwrap_or_else(|e| die(&format!("cannot read {}: {e}", w.nl_dir.join(n).display())));
            let texts = |n: &str| args.with_crates.iter().map(|w| (w.prefix.clone(), read(w, n))).collect::<Vec<_>>();
            debug::set_own(&args.prefix, &texts("debug.nl"));
            json::set_own(&args.prefix, &texts("json.nl"));
        }
        for w in &args.with_crates {
            let mut dep_files: Vec<PathBuf> = fs::read_dir(&w.nl_dir)
                .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "nl")).collect())
                .unwrap_or_default();
            dep_files.sort();
            for f in dep_files {
                if !matches!(f.file_name().and_then(|n| n.to_str()), Some("model.nl" | "debug.nl" | "json.nl")) {
                    types.extend(debug::nl_types(&fs::read_to_string(&f).unwrap_or_default()));
                }
            }
        }
        for (name, text) in &files {
            if name != "model.nl" {
                types.extend(debug::nl_types(text));
            }
        }
        let (text, refused) = debug::module(&types, &shapes);
        for (name, reason) in refused {
            refusals.push(Refusal {
                file: "noema/spec".into(),
                line: 0,
                item: name,
                construct: "Debug".into(),
                class: "no-debug".into(),
                reason,
            });
        }
        files.insert("debug.nl".into(), text);
        // serde's JSON tree for every type that derives Serialize (rule serialize-as-generated).
        let (text, refused, de_refused, str_refused, de_shapes) = json::module(&types, &serde_shapes, &validators);
        for (name, reason) in str_refused {
            refusals.push(Refusal {
                file: "noema/spec".into(),
                line: 0,
                item: name,
                construct: "Serialize (text)".into(),
                class: "no-text".into(),
                reason,
            });
        }
        for (name, reason) in refused {
            refusals.push(Refusal {
                file: "noema/spec".into(),
                line: 0,
                item: name,
                construct: "Serialize".into(),
                class: "no-json".into(),
                reason,
            });
        }
        for (name, reason) in de_refused {
            refusals.push(Refusal {
                file: "noema/spec".into(),
                line: 0,
                item: name,
                construct: "Deserialize".into(),
                class: "no-decoder".into(),
                reason,
            });
        }
        files.insert("json.nl".into(), text);
        fs::create_dir_all(&args.out).unwrap();
        fs::write(args.out.join("de_shapes.json"), serde_json::to_string_pretty(&de_shapes).unwrap() + "\n").unwrap();
    }

    let mut holes: Vec<Hole> = defs
        .iter()
        .enumerate()
        .map(|(i, d)| Hole {
            id: d.id.clone(),
            module: d.module.clone(),
            file: lbl(&crate_prefix, &d.file),
            line: d.line,
            end_line: d.end_line,
            rust: d.rust.clone(),
            kind: d.kind.into(),
            layer: layer[comp[i]],
            scc: comp[i],
            deps: edges[i].iter().map(|&j| defs[j].id.clone()).collect(),
            blocked_by: blocked_by[i].iter().cloned().collect(),
            loops: loops.get(&d.id).cloned().unwrap_or_default(),
            rules: {
                let mut r: Vec<String> = d.rules.iter().cloned().collect();
                if split.contains(&d.id) {
                    r.push("match-as-equations".into());
                    r.sort();
                }
                r
            },
        })
        .collect();
    // Renumber components by first appearance so the output does not depend on Tarjan's numbering.
    holes.sort_by(|a, b| (a.layer, &a.module, &a.id).cmp(&(b.layer, &b.module, &b.id)));
    let mut renum: BTreeMap<usize, usize> = BTreeMap::new();
    for h in &mut holes {
        let n = renum.len();
        h.scc = *renum.entry(h.scc).or_insert(n);
    }
    // A definition translated whole is not a hole; its dependents still list it in `deps`.
    holes.retain(|h| !translated.contains(&h.id));
    // A dependency crate's holes and refusals are its own translation's (rule dependency-crate).
    let foreign_prefixes: Vec<String> = ctx.foreign.values().map(|p| format!("{p}.")).collect();
    holes.retain(|h| ctx.foreign_of(&h.module).is_none());
    refusals.retain(|r| !foreign_prefixes.iter().any(|p| r.item.starts_with(p)));
    refusals.sort();
    refusals.dedup();

    // Summary.
    let mut by_class: BTreeMap<String, usize> = BTreeMap::new();
    for r in &refusals {
        *by_class.entry(r.class.clone()).or_default() += 1;
    }
    let mut by_rule: BTreeMap<String, usize> = BTreeMap::new();
    for h in &holes {
        for r in &h.rules {
            *by_rule.entry(r.clone()).or_default() += 1;
        }
    }
    let max_layer = holes.iter().map(|h| h.layer).max().unwrap_or(0);
    let summary = serde_json::json!({
        "translated": translated.len(),
        "crate": args.crate_label,
        "module_prefix": args.prefix,
        "modules": module_names.len(),
        "types": types.len(),
        "holes": holes.len(),
        "layers": if holes.is_empty() { 0 } else { max_layer + 1 },
        "refusals": refusals.len(),
        "refusals_by_class": by_class,
        "holes_by_rule": by_rule,
    });

    for (name, text) in &files {
        fs::write(out_dir.join(name), text).unwrap();
    }
    let pretty = |v: &serde_json::Value| serde_json::to_string_pretty(v).unwrap() + "\n";
    fs::write(out_dir.join("holes.json"), pretty(&serde_json::to_value(&holes).unwrap())).unwrap();
    fs::write(out_dir.join("refusals.json"), pretty(&serde_json::to_value(&refusals).unwrap())).unwrap();
    fs::write(out_dir.join("summary.json"), pretty(&summary)).unwrap();
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());


    if args.bridge_plan.is_some() || args.bridge_generate.is_some() {
        run_bridge(&args, &defs, &edges, &rust_callers, &modules, &ctx, &spec_files_for_debug);
    }
    if let Some(dir) = &args.instrument {
        let ids: BTreeMap<(String, usize), String> =
            defs.iter()
                .filter(|d| d.kind == "fn" || d.kind == "method")
                // A dependency crate's functions are recorded by that crate's own run.
                .filter(|d| ctx.foreign_of(&d.module).is_none())
                .map(|d| ((d.file.clone(), d.line), d.id.clone()))
                .collect();
        let (done, skipped) = instrument::instrument(&args.crate_dir, dir, &ids);
        let report = serde_json::json!({ "instrumented": done, "skipped": skipped });
        fs::write(out_dir.join("instrument.json"), pretty(&report)).unwrap();
        eprintln!("instrumented {done} functions into {}; {} skipped (instrument.json)", dir.display(), skipped.len());
    }
}

/// `--bridge-plan` and `--bridge-generate` (module bridge).
fn run_bridge(args: &Args, defs: &[Def], edges: &[Vec<usize>], rust_callers: &[(String, Vec<usize>)], modules: &[Module], ctx: &Ctx, spec_files: &[(String, String)]) {
    let nl_dir = args.nl_dir.clone().unwrap_or_else(|| die("--nl-dir is required with the bridge"));
    let mut nl_files: Vec<PathBuf> = fs::read_dir(&nl_dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "nl")).collect())
        .unwrap_or_default();
    nl_files.sort();
    let crate_texts: Vec<String> = nl_files.iter().map(|f| fs::read_to_string(f).unwrap_or_default()).collect();
    // The dependency crates' translations (rule dependency-crate): their types convert at this crate's
    // bridge (a kernel type the crate's functions take), and their definitions are emitted again with
    // the crate's, so a hole of theirs that the crate reaches keeps the crate's function in Rust.
    let mut dep_texts: Vec<String> = vec![];
    for w in &args.with_crates {
        let mut files: Vec<PathBuf> = fs::read_dir(&w.nl_dir)
            .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "nl")).collect())
            .unwrap_or_else(|e| die(&format!("cannot read the dependency's translation {}: {e}", w.nl_dir.display())));
        files.sort();
        dep_texts.extend(files.iter().map(|f| fs::read_to_string(f).unwrap_or_default()));
    }
    let mut all_texts: Vec<String> = spec_files.iter().map(|(_, t)| t.clone()).collect();
    all_texts.extend(dep_texts.iter().cloned());
    all_texts.extend(crate_texts.iter().cloned());
    let nl = bridge::nl_decls(&all_texts);
    let core = args.crate_dir.parent().map(|p| p.join("model-core/src")).unwrap_or_default();
    let foreign: BTreeSet<String> = args.with_crates.iter().map(|w| w.name.clone()).collect();
    let rust = bridge::rust_decls(&core, modules, &|m: &str| ctx.module_id(m), &foreign);
    let names = bridge::Names::of(args.emit_prefix.as_deref().unwrap_or_else(|| die("--emit-prefix is required with the bridge (the crate's emitted-crate prefix, e.g. nmk)")));
    let label = nl_dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    // The crate's non-generic type aliases (rule alias-expanded), by name.
    let aliases: BTreeMap<String, syn::Type> =
        ctx.aliases.iter().filter_map(|(n, v)| (v.len() == 1 && v[0].1.is_empty()).then(|| (n.clone(), v[0].2.clone()))).collect();
    // The planted definitions (`<nl-dir>/planted/*.nl`, feature planted-bugs), checked against the
    // translation: each replaces one of its definitions, at the same type, and names its switch.
    let mut planted_files: Vec<PathBuf> = fs::read_dir(nl_dir.join("planted"))
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "nl")).collect())
        .unwrap_or_default();
    planted_files.sort();
    let planted_texts: Vec<(String, String)> =
        planted_files.iter().map(|f| (f.display().to_string(), fs::read_to_string(f).unwrap_or_default())).collect();
    // Each planted definition's switch, as typed data (never a doc note, WG-7255).
    let switches: BTreeMap<String, String> = match fs::read_to_string(nl_dir.join("planted/switches.json")) {
        Ok(text) => {
            let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| die(&format!("planted/switches.json: {e}")));
            v["switches"].as_object().unwrap_or_else(|| die("planted/switches.json: no object `switches`")).iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).collect()
        }
        Err(_) => BTreeMap::new(),
    };
    let planted = bridge::planted_defs(&crate_texts, &planted_texts, &switches).unwrap_or_else(|e| die(&format!("planted definitions refused:\n{e}")));
    // STOPGAP: functions held in Rust though they could swap, each with the flaw it would expose
    // (`<nl-dir>/held.json`; docs/design/noema-swap-in.md).
    let held: BTreeMap<String, String> = match fs::read_to_string(nl_dir.join("held.json")) {
        Ok(text) => {
            let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| die(&format!("held.json: {e}")));
            v["held"].as_object().unwrap_or_else(|| die("held.json: no object `held`")).iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).collect()
        }
        Err(_) => BTreeMap::new(),
    };
    if let Some(out) = &args.bridge_plan {
        let plan = bridge::plan(&bridge::PlanInput { defs, edges, rust_callers, prefix: &args.prefix, nl: &nl, rust: &rust, aliases: &aliases, nl_texts: &crate_texts, dep_texts: &dep_texts, planted: &planted, held: &held })
            .unwrap_or_else(|e| die(&format!("bridge plan refused:\n{e}")));
        fs::write(out, serde_json::to_string_pretty(&plan).unwrap() + "\n").unwrap();
        eprintln!("bridge plan: {} exports, {} public functions stay Rust", plan.exports.len(), plan.kept.len());
    }
    if let Some(plan_path) = &args.bridge_generate {
        let plan: serde_json::Value = serde_json::from_str(&fs::read_to_string(plan_path).unwrap_or_else(|e| die(&format!("cannot read the plan: {e}")))).unwrap();
        let exports: Vec<bridge::Export> = plan["exports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| bridge::Export {
                id: e["id"].as_str().unwrap().into(),
                name: e["name"].as_str().unwrap().into(),
                rust: e["rust"].as_str().unwrap().into(),
                file: e["file"].as_str().unwrap().into(),
                planted: e["planted"].as_str().map(String::from),
                cross: e.get("cross").map(|c| serde_json::from_value(c.clone()).unwrap_or_else(|err| die(&format!("the plan's cross of {}: {err}", e["id"])))),
            })
            .collect();
        let dir = args.emitted.clone().unwrap_or_else(|| die("--emitted is required with --bridge-generate"));
        // An emission: its interface and its crates' sources.
        let read = |dir: &Path| -> (String, Vec<String>) {
            let interface = fs::read_to_string(dir.join("interface.txt")).unwrap_or_else(|e| die(&format!("cannot read {}/interface.txt: {e}", dir.display())));
            let mut crates: Vec<PathBuf> = fs::read_dir(dir).map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path().join("src/lib.rs"))).filter(|p| p.exists()).collect()).unwrap_or_default();
            crates.sort();
            (interface, crates.iter().map(|p| fs::read_to_string(p).unwrap()).collect())
        };
        let (interface, emitted) = read(&dir);
        // The planted emission (`<emitted>/planted`) exports the swapped functions that reach a planted definition.
        let planted_exports: Vec<bridge::Export> = exports.iter().filter(|e| e.planted.is_some()).cloned().collect();
        let planted_read = (!planted_exports.is_empty()).then(|| read(&dir.join("planted")));
        let main_em = bridge::Emission { app: &names.app, rt: &names.rt, exports: &exports, interface: &interface, emitted: &emitted };
        let planted_em = planted_read.as_ref().map(|(i, e)| bridge::Emission { app: &names.planted_app, rt: &names.planted_rt, exports: &planted_exports, interface: i, emitted: e });
        let text = bridge::generate(&bridge::GenInput { label: &label, nl: &nl, rust: &rust, aliases: &aliases, main: main_em, planted: planted_em })
            .unwrap_or_else(|e| die(&format!("bridge: {e}")));
        fs::write(args.bridge_rs.clone().unwrap_or_else(|| die("--bridge-rs is required")), text).unwrap();
        let into = args.rewrite_into.clone().unwrap_or_else(|| die("--rewrite-into is required"));
        let by_id: BTreeMap<&str, &Def> = defs.iter().map(|d| (d.id.as_str(), d)).collect();
        let mut by_file: BTreeMap<String, BTreeMap<usize, (&Def, String, Option<String>, Option<crate::crossing::Cross>)>> = BTreeMap::new();
        for e in &exports {
            let d = by_id.get(e.id.as_str()).copied().unwrap_or_else(|| die(&format!("the plan names {}, which the crate no longer has", e.id)));
            by_file.entry(d.file.clone()).or_default().insert(d.line, (d, e.name.clone(), e.planted.clone(), e.cross.clone()));
        }
        for (file, fns) in by_file {
            let text = fs::read_to_string(args.crate_dir.join(&file)).unwrap();
            let new = bridge::rewrite_file(&text, &fns, &names).unwrap_or_else(|e| die(&format!("{file}: {e}")));
            let target = into.join(&file);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, new).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asref_str_is_recognised_and_nothing_else() {
        let seg = |s: &str| syn::parse_str::<syn::Path>(s).unwrap().segments.last().unwrap().clone();
        assert!(assoc_or_generic_is_str(&seg("AsRef<str>")));
        assert!(!assoc_or_generic_is_str(&seg("AsRef<[u8]>")));
        assert!(!assoc_or_generic_is_str(&seg("AsRef<Path>")));
        assert!(!assoc_or_generic_is_str(&seg("AsRef")));
    }

    #[test]
    fn constructors_with_and_without_fields() {
        let c = parse_ctors(" JNull | JBool(v: bool) | JList(v: array(adt($Json, []))) | Pair(int, str).");
        let names: Vec<&str> = c.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(names, ["JNull", "JBool", "JList", "Pair"]);
        assert_eq!(c[1].1, vec![Some("v".to_string())]);
        assert_eq!(c[3].1, vec![None, None]);
    }

    fn def_of(src: &str, params: &[(&str, &str)]) -> Def {
        let f: syn::ItemFn = syn::parse_str(src).unwrap();
        Def {
            id: "m.f".into(),
            module: "m".into(),
            file: "a.rs".into(),
            line: 1,
            end_line: 1,
            rust: "m::f".into(),
            kind: "fn",
            tvars: vec![],
            params: params.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect(),
            ret: "bool".into(),
            rules: BTreeSet::new(),
            doc: String::new(),
            body: Some((*f.block).clone()),
            owner: None,
            rust_name: "f".into(),
            rust_params: rust_param_names(&f.sig),
            rust_param_tys: rust_param_tys(&f.sig),
            sig: Some(f.sig.clone()),
            self_rust: None,
            public: true,
            trait_impl: false,
            trait_own: false,
        }
    }

    fn three(_: &str) -> Option<Ctors> {
        Some(vec![("Str".into(), vec![]), ("Int".into(), vec![]), ("Ref".into(), vec![Some("target".into())])])
    }

    #[test]
    fn matches_is_translated_in_declaration_order() {
        // The Rust names Int before Str; the equations follow the type's order.
        let d = def_of("fn f(ty: &T) -> bool { matches!(ty, T::Int | T::Str) }", &[("Ty", "adt(m.T, [])")]);
        let eqs = match_equations(&d, "f", "a.rs", &three).unwrap();
        assert_eq!(
            eqs,
            [
                "$f(Str()) := lit(bool(true)).",
                "$f(Int()) := lit(bool(true)).",
                "$f(Ref(Target)) := lit(bool(false)).",
            ]
        );
    }

    #[test]
    fn match_keeps_one_hole_per_constructor_and_guards_are_left_alone() {
        let d = def_of("fn f(x: bool, ty: T) -> bool {\n match ty {\n T::Ref { .. } => x,\n _ => false,\n }\n}", &[("X", "bool"), ("Ty", "adt(m.T, [])")]);
        let eqs = match_equations(&d, "f", "a.rs", &three).unwrap();
        assert_eq!(eqs[0], "$f(X, Str()) := hole(bool, \"a.rs:4 Str\").");
        assert_eq!(eqs[2], "$f(X, Ref(Target)) := hole(bool, \"a.rs:3 Ref\").");
        let g = def_of("fn f(ty: T) -> bool { match ty { T::Int if true => true, _ => false } }", &[("Ty", "adt(m.T, [])")]);
        assert!(match_equations(&g, "f", "a.rs", &three).is_none());
        let h = def_of("fn f(ty: T) -> bool { matches!(ty, T::Int if true) }", &[("Ty", "adt(m.T, [])")]);
        assert!(match_equations(&h, "f", "a.rs", &three).is_none());
    }
}

#[cfg(test)]
mod mut_tests {
    use super::*;

    #[test]
    fn finds_mut_referents() {
        let t: syn::Type = syn::parse_str("Result<&'a mut ObjectTypeDef, String>").unwrap();
        assert_eq!(mut_ref_in(&t).unwrap().to_token_stream().to_string(), "ObjectTypeDef");
        let o: syn::Type = syn::parse_str("Option<&mut Collector>").unwrap();
        assert!(option_of_mut(&o));
        let s: syn::Type = syn::parse_str("Option<&Collector>").unwrap();
        assert!(!option_of_mut(&s));
        assert!(mut_ref_in(&s).is_none());
    }
}

#[cfg(test)]
mod const_tests {
    use super::*;

    fn term(src: &str, ty: &str) -> Option<String> {
        const_term(&syn::parse_str::<syn::Expr>(src).unwrap(), ty)
    }

    #[test]
    fn literal_constants() {
        assert_eq!(term("90 * 24 * 60 * 60 * 1000", "u64").unwrap(), "lit(u64(7776000000))");
        assert_eq!(term("-1", "i64").unwrap(), format!("lit(i64({}))", u64::MAX));
        assert_eq!(term("64", "int").unwrap(), "lit(int(64))");
        assert_eq!(term("\"automation:\"", "str").unwrap(), "lit(str(\"automation:\"))");
        assert_eq!(term("'\\u{FE0F}'", "char").unwrap(), "lit(char(65039))");
        assert_eq!(term("&[\"a\", \"b\"]", "array(str)").unwrap(), "prim(arrPush(str), [prim(arrPush(str), [prim(arrEmpty(str), []), lit(str(\"a\"))]), lit(str(\"b\"))])");
        assert!(term("256", "u8").is_none());
        assert!(term("MAX_PAGE_SIZE", "int").is_none());
        assert_eq!(term("-1", "i128").unwrap(), format!("lit(i128({}, {}))", u64::MAX, u64::MAX));
    }
}

#[cfg(test)]
mod loop_tests {
    use super::*;

    fn def(src: &str, params: &[(&str, &str)], ret: &str) -> Def {
        let f: syn::ItemFn = syn::parse_str(src).unwrap();
        let sig = Some(f.sig.clone());
        Def {
            sig,
            self_rust: None,
            public: true,
            trait_impl: false,
            trait_own: false,
            id: "m.f".into(),
            module: "m".into(),
            file: "m.rs".into(),
            line: 1,
            end_line: 1,
            rust: "m::f".into(),
            kind: "fn",
            tvars: vec![],
            params: params.iter().map(|(_, t)| ("X".to_string(), t.to_string())).collect(),
            ret: ret.into(),
            rules: BTreeSet::new(),
            doc: String::new(),
            body: Some(*f.block),
            owner: None,
            rust_name: "f".into(),
            rust_params: params.iter().map(|(n, _)| n.to_string()).collect(),
            rust_param_tys: vec![],
        }
    }

    #[test]
    fn a_loop_carries_what_it_assigns_and_was_declared_before_it() {
        // summary_check::month_start, cut down.
        let d = def(
            "fn f(day: i64) -> i64 { let mut year = 1970 + day.div_euclid(366); loop { let start = 365 * (year - 1970); \
             if day < start { year -= 1; } else { let mut first = start; for m in 0..12 { let len = g(year, m); \
             if day < first + len { return first; } first += len; } unreachable!() } } }",
            &[("day", "i64")],
            "i64",
        );
        let ls = loops_of(None, &d);
        assert_eq!(ls.len(), 2);
        assert_eq!((ls[0].kind.as_str(), ls[0].depth), ("loop", 0));
        assert_eq!(ls[0].carried, vec![Carried { name: "year".into(), ty: "i64".into() }]);
        assert_eq!(ls[0].exits, vec!["return".to_string()]);
        assert_eq!((ls[1].kind.as_str(), ls[1].depth), ("for", 1));
        assert_eq!(ls[1].carried, vec![Carried { name: "first".into(), ty: "i64".into() }]);
        assert_eq!(ls[1].exits, vec!["exhausted".to_string(), "return".to_string()]);
    }

    #[test]
    fn a_returned_accumulator_takes_the_return_type() {
        let d = def(
            "fn f(xs: &[u8]) -> Result<Vec<String>, E> { let mut out = Vec::new(); for x in xs { if *x == 0 { break; } out.push(x.to_string()); } Ok(out) }",
            &[("xs", "array(u8)")],
            "adt(strata.types.Result, [array(str), adt(strata.types.E, [])])",
        );
        let ls = loops_of(None, &d);
        assert_eq!(ls[0].carried, vec![Carried { name: "out".into(), ty: "array(str)".into() }]);
        assert_eq!(ls[0].exits, vec!["exhausted".to_string(), "break".to_string()]);
        assert_eq!(loops_note(&ls), "L1 for carries out: array(str); exits exhausted, break");
    }

    #[test]
    fn a_while_loop_exits_by_its_condition_and_closures_keep_their_writes() {
        let d = def(
            "fn f(n: u32) -> u32 { let mut i: u32 = 0; let mut acc = n; while i < n { i += 1; let g = |mut k: u32| { k += 1; k }; acc = g(acc); } acc }",
            &[("n", "u32")],
            "u32",
        );
        let ls = loops_of(None, &d);
        assert_eq!(ls[0].kind, "while");
        let names: Vec<&str> = ls[0].carried.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["i", "acc"]);
        assert_eq!(ls[0].carried[1].ty, "u32");
        assert_eq!(ls[0].exits, vec!["condition".to_string()]);
    }
}

#[cfg(test)]
mod const_tuple_tests {
    #[test]
    fn a_table_of_tuples_is_written_whole() {
        let e: syn::Expr = syn::parse_quote!(&[(0x41, 0x61), (0x42, 0x62)]);
        let t = super::const_term(&e, "array(tuple(u32, u32))").expect("translated");
        assert!(t.starts_with("prim(arrPush(tuple(u32, u32)), [prim(arrPush(tuple(u32, u32)), [prim(arrEmpty(tuple(u32, u32))"), "{t}");
        assert!(t.contains("con(std.Tuple2, [u32, u32], 'Mk', [lit(u32(65)), lit(u32(97))])"), "{t}");
    }
}

#[cfg(test)]
mod record_trait_tests {
    use super::*;

    #[test]
    fn an_object_safe_trait_is_a_record_and_others_are_not() {
        let env: syn::ItemTrait = syn::parse_str("pub trait Env { fn now(&self) -> i64; fn param(&self, name: &str) -> Option<Value>; }").unwrap();
        let generic: syn::ItemTrait = syn::parse_str("pub trait G { fn get<T>(&self) -> T; }").unwrap();
        let by_value: syn::ItemTrait = syn::parse_str("pub trait V { fn take(self) -> i64; }").unwrap();
        let mutating: syn::ItemTrait = syn::parse_str("pub trait M { fn set(&mut self, x: i64); }").unwrap();
        assert!(record_trait(&env));
        assert!(!record_trait(&generic));
        assert!(!record_trait(&by_value));
        assert!(!record_trait(&mutating));
    }

    #[test]
    fn labels_fold_a_path_into_another_crate() {
        assert_eq!(lbl("crates/kernel/", "../model-core/src/tenant_rule_language.rs"), "crates/model-core/src/tenant_rule_language.rs");
        assert_eq!(lbl("crates/kernel/", "src/expr.rs"), "crates/kernel/src/expr.rs");
    }
}

#[cfg(test)]
mod swap_tests {
    use super::*;

    fn args_for(dir: &Path) -> Args {
        Args {
            crate_dir: dir.to_path_buf(),
            spec_dir: PathBuf::new(),
            prefix: "strata.kernel".into(),
            out: PathBuf::new(),
            crate_label: "crates/kernel".into(),
            instrument: None,
            with_modules: vec![],
            with_crates: vec![],
            bridge_plan: None,
            bridge_generate: None,
            emitted: None,
            bridge_rs: None,
            rewrite_into: None,
            nl_dir: None,
            pre_swap_rev: None,
            emit_prefix: None,
        }
    }

    #[test]
    fn a_swapped_crate_is_refused_by_name_outside_the_bridge_modes() {
        let dir = std::env::temp_dir().join(format!("skel-swapped-{}", std::process::id()));
        fs::create_dir_all(dir.join("src")).unwrap();
        // Not swapped: read as it is; a pre-swap revision is refused (nothing to read around).
        let mut a = args_for(&dir);
        assert_eq!(swapped_crate(&mut a), Ok(None));
        a.pre_swap_rev = Some("HEAD".into());
        assert!(swapped_crate(&mut a).unwrap_err().contains("is not swapped"));
        fs::write(dir.join("src/nm_bridge.rs"), "").unwrap();
        let mut a = args_for(&dir);
        let e = swapped_crate(&mut a).unwrap_err();
        assert!(e.contains("is swapped") && e.contains("--pre-swap-rev"), "{e}");
        a.instrument = Some(PathBuf::from("x"));
        assert!(swapped_crate(&mut a).unwrap_err().contains("no Rust body to record"));
        // The bridge modes read the swapped crate by design.
        let mut a = args_for(&dir);
        a.bridge_plan = Some(PathBuf::from("plan.json"));
        assert_eq!(swapped_crate(&mut a), Ok(None));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_local_binding_is_not_a_function_read() {
        let block: syn::Block = syn::parse_str("{ let mut needs = vec![]; load(&needs); for problems in x { write!(f, \"{}\", problems.join(\";\")); } needs.push(1); helper(needs) }").unwrap();
        let mut c = Calls::default();
        c.visit_block(&block);
        assert!(c.locals.contains("needs") && c.locals.contains("problems"));
        assert!(c.paths.contains(&vec!["needs".to_string()]));
        assert!(!c.callees.contains(&vec!["needs".to_string()]));
        assert!(c.callees.contains(&vec!["load".to_string()]) && c.callees.contains(&vec!["helper".to_string()]));
    }
}
