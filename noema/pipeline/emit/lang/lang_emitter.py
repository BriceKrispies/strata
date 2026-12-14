#!/usr/bin/env python3
"""WG-6924 prototype emitters: tenant rule language in BOTH targets, from the
native defs (35 `lang_*` + 2 `rule_*` in `15-functions.nl`, the `SpecLanguage`
instance in `12-boundarydata.nl`, language type decls in `01-types.nl`).

    python lang_emitter.py [--out-dir .]

Outputs (deterministic):
- `tenant_rule_language.rs.txt` — specc-shaped Rust module. Concrete `lang_*`
  helpers are lowered by the G1c renderer (`fns.functions_emitter`);
  the public surface (Shape/EvalError/traits/parser/eval/check/emoji) is
  generated per operator from the SpecLanguage instance (TEMPLATE sections,
  marked in the file; no oracle text is embedded — oracles are read only by
  the census functions in this file).
- `tenant-rule-language.js.txt` — JS twin, from `js_pass.py`.
- `census.txt` — native def census + oracle diff census.

No cargo and no lake in this round: Rust compile proof is deferred (see
REPORT.md); JavaScript is verified with `node --check` externally.
"""

import argparse
import collections
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
from ..fns import functions_emitter as fe  # noqa: E402
from . import js_pass  # noqa: E402

SPEC_DIR = None
FNS_NL = None
TYPES_NL = None
BOUNDARY_NL = None
TYPES_RS = None
RUST_ORACLE = None
JS_ORACLE = None

BRIDGED = ("lang_eval_inner", "lang_eval", "lang_eval_lookup", "lang_check")
JS_LOWERED_EXCLUDE = set(BRIDGED)


# ---------------------------------------------------------------------------
# SpecLanguage instance loader (12-boundarydata.nl, one def evaluated).
# ---------------------------------------------------------------------------

def _eval_term(n):
    k = n[0]
    if k == "lit":
        inner = n[1]
        if inner[0] == "call" and inner[1] == "str":
            return inner[2][0][1]
        if inner[0] == "call" and inner[1] in ("int", "i64"):
            return int(inner[2][0][1])
        return ("lit?", inner)
    if k == "str":
        return n[1]
    if k == "num":
        return int(n[1])
    if k == "con":
        ty = n[1][1] if n[1][0] == "var" else "?"
        ctor = n[3][1]
        args = [_eval_term(a) for a in n[4][1]] if n[4][0] == "list" else []
        return ("con", ty, ctor, args)
    if k == "prim":
        spec, _ = (n[1][1], None) if n[1][0] == "var" else (n[1][1], None)
        args = n[2]
        if spec == "arrEmpty":
            return []
        if spec == "arrPush":
            return _eval_term(args[0]) + [_eval_term(args[1])]
        return ("prim", spec, [_eval_term(a) for a in args])
    if k == "list":
        return [_eval_term(a) for a in n[1]]
    if k == "call" and n[1] == "app":
        head, args = fe.Programme.collect_spine(n)
        if head[0] == "ref" and head[1] == "std.array.range":
            return list(range(int(_eval_term(args[0])), int(_eval_term(args[1]))))
        return ("app", head, [_eval_term(a) for a in args])
    return (k, n)


def _con_args(v):
    return v[3] if isinstance(v, tuple) and v and v[0] == "con" else []


def _con_ctor(v):
    return v[2] if isinstance(v, tuple) and v and v[0] == "con" else None


def _opt(v):
    if _con_ctor(v) == "Some":
        return _con_args(v)[0]
    return None


def _shape_name(v):
    ctor = _con_ctor(v)
    return ctor[:1].lower() + ctor[1:] if ctor else None


_SCOPE_KIND = {"RecordScope": "record-scope", "Param": "param",
               "Constant": "constant", "RoleTest": "role-test"}
_FORM = {"Literal": "literal", "Scope": "scope", "KeywordInfix": "keyword-infix",
         "PrefixWord": "prefix-word", "Infix": "infix", "Call": "call"}
_ASSOC = {"Left": "left", "NAry": "n-ary", "None": "none"}
_NULLS = {"Total": "total", "Propagate": "propagate", "KleeneAnd": "kleene-and",
          "KleeneOr": "kleene-or", "KleeneNot": "kleene-not", "NullIsFalse": "null-is-false"}


def load_language(text):
    lines = text.splitlines()
    idx = next(i for i, l in enumerate(lines)
               if l.startswith("def $spec_language_tenant_rule_language"))
    slice_text = "\n".join(lines[idx:idx + 2]) + "\n"
    p = fe.Parser(fe.tokenize(slice_text))
    p.next()  # def
    p.expect_ident()
    p.expect_punct("::")
    p.parse_ty()
    p.expect_punct(".")
    p.expect_ident()
    p.expect_punct("(")
    if not p.at_punct(")"):
        while True:
            p.expect_ident()
            if p.at_punct(","):
                p.next()
                continue
            break
    p.expect_punct(")")
    p.expect_punct(":=")
    body = p.parse_seq()
    val = _eval_term(body)
    args = _con_args(val)
    lang = {"id": args[0], "name": args[1], "ast": args[2], "values": args[3],
            "shapes": [_shape_name(s) for s in args[4]],
            "any_shape": _shape_name(args[5]),
            "scopes": [], "operators": [], "description": args[8]}
    for s in args[6]:
        fa = _con_args(s)
        attrs = []
        attr_opt = _opt(fa[3])
        if attr_opt:
            for a in attr_opt:
                aa = _con_args(a)
                attrs.append((aa[0], _shape_name(aa[1])))
        lang["scopes"].append({
            "name": fa[0], "kind": _SCOPE_KIND[_con_ctor(fa[1])],
            "value": _opt(fa[2]), "attributes": attrs})
    for op in args[7]:
        fa = _con_args(op)
        case_v = _opt(fa[2])
        case = None
        if case_v is not None:
            ca = _con_args(case_v)
            case = (_con_ctor(ca[0]).lower(), ca[1])
        syn = _con_args(fa[3])
        operands = []
        for o in fa[4]:
            oa = _con_args(o)
            if _con_ctor(o) == "Shape":
                operands.append([_shape_name(oa[0])])
            else:
                operands.append([_shape_name(x) for x in oa[0]])
        lang["operators"].append({
            "name": fa[0], "variant": fa[1], "case": case,
            "syntax": {"form": _FORM[_con_ctor(syn[0])], "token": _opt(syn[1]),
                       "precedence": _opt(syn[2]), "assoc": _ASSOC.get(_con_ctor(_opt(syn[3])) or "") if _opt(syn[3]) else None},
            "operands": operands, "result": _opt(fa[5]),
            "nulls": _NULLS[_con_ctor(fa[6])], "primitive": fa[7]})
    return lang


# ---------------------------------------------------------------------------
# Native census + data maps extracted from specific defs.
# ---------------------------------------------------------------------------

def _lit_str(node):
    if isinstance(node, tuple) and node and node[0] == "lit":
        inner = node[1]
        if inner[0] == "call" and inner[1] == "str" and inner[2]:
            return inner[2][0][1]
    if isinstance(node, tuple) and node and node[0] == "str":
        return node[1]
    return None


def extract_maps(prog):
    maps = {}
    # lang_value_kind: case arms -> kind names, in Value variant order
    body = prog.defs["lang_value_kind"]["body"]
    value_ty = ("adt", "strata.types.Value", ())
    cases = prog.match_cases(value_ty)
    kind = {}
    for case, (_binders, arm) in zip(cases, body[2]):
        kind[case["native"]] = _lit_str(arm)
    maps["value_kind"] = kind
    # lang_shape_debug: ite chain shape -> debug name
    pairs = []
    node = prog.defs["lang_shape_debug"]["body"]
    while node[0] == "ite":
        cond, then = node[1][0]
        # cond: prim strEq [X, lit str shape]
        shape = None
        if cond[0] == "prim":
            for a in cond[2]:
                s = _lit_str(a)
                if s:
                    shape = s
        pairs.append((shape, _lit_str(then)))
        node = node[2]
    pairs.append((None, _lit_str(node)))
    debug = {}
    for shape, dbg in pairs[:-1]:
        if shape:
            debug[shape] = dbg
    debug.setdefault("any", pairs[-1][1] or "Any")
    maps["shape_debug"] = debug
    # lang_check Lit arm: Value variant -> shape
    check_body = prog.defs["lang_check"]["body"]
    lit_arm = check_body[2][0][1]
    inner_case = lit_arm[4][1][0] if lit_arm[0] == "con" else None
    shape_of = {}
    if inner_case and inner_case[0] == "case":
        for case, (_b, arm) in zip(cases, inner_case[2]):
            shape_of[case["native"]] = _lit_str(arm)
    maps["value_shape"] = shape_of
    return maps


def _walk_nodes(n, fn):
    if isinstance(n, tuple):
        fn(n)
        for x in n[1:]:
            _walk_nodes(x, fn)
    elif isinstance(n, list):
        for x in n:
            _walk_nodes(x, fn)


def census_native(prog):
    names = [n for n in prog.order if n.startswith("lang_") or n.startswith("rule_")]
    info = {}
    for name in names:
        d = prog.defs[name]
        constructs = collections.Counter()
        prims = collections.Counter()
        refs = set()
        holes = 0

        def visit(n):
            nonlocal holes
            if isinstance(n[0], str):
                constructs[n[0]] += 1
            if n[0] == "prim":
                prims[prog.prim_spec(n)[0]] += 1
            if n[0] == "ref" and isinstance(n[1], str) and n[1].startswith("strata.fn."):
                refs.add(n[1].rsplit(".", 1)[-1])
            if n[0] == "call" and n[1] == "hole":
                holes += 1
        _walk_nodes(d["body"], visit)
        info[name] = {
            "params": [fe.ty_text(p) for p in d["params"]],
            "ret": fe.ty_text(d["ret"]),
            "binders": d["binders"],
            "errors": prog.errors.get(name),
            "constructs": constructs, "prims": prims,
            "lang_refs": sorted(r for r in refs if r.startswith("lang_")),
            "holes": holes,
        }
    # faultability (G1c style, fixpoint over the 37): checked arith prims and
    # narrowing conversions are fault constructs; helpers returning
    # Result<_, str> keep them as manual checks / casts (no Fault channel in
    # this module — see REPORT).
    fault_constructs = {}
    for name in names:
        found = set()
        def visit2(n, found=found):
            if n[0] == "prim":
                spec, sargs = prog.prim_spec(n)
                if spec in ("intAdd", "intSub", "intMul", "intDiv", "intMod"):
                    found.add(spec)
                if spec == "u64ToInt":
                    found.add("u64ToInt")
                if spec in ("iOfInt", "iToInt") and sargs:
                    a0 = sargs[0]
                    kind = a0[1] if a0[0] == "var" else None
                    if kind and kind not in ("i64", "u8", "u16", "u32", "i8", "i16", "i32"):
                        found.add(f"{spec}({kind})")
                    if spec == "iToInt" and kind in ("u64", "u128", "i128"):
                        found.add(f"{spec}({kind})")
        _walk_nodes(prog.defs[name]["body"], visit2)
        fault_constructs[name] = found
    faultable = set()
    changed = True
    while changed:
        changed = False
        for name in names:
            if name in faultable:
                continue
            if fault_constructs[name] or any(r in faultable for r in info[name]["lang_refs"]):
                faultable.add(name)
                changed = True
    return info, fault_constructs, faultable


# ---------------------------------------------------------------------------
# Rust generation.
# ---------------------------------------------------------------------------

# WG-6937 (EMIT-HDR-1): specc contract header (spec-compiler emit.rs
# HEADER_MARKERS / main.rs header_source()). spec_hash is the explicit
# semantic-hash input, mirroring specc's --spec-hash (regenerate.mjs passes
# Exegra's checkoutHash); the default is the current platform semantic hash.
# Emitter provenance stays in this file's docstring/comments, not in the
# emitted file's first line.
DEFAULT_SPEC_HASH = "03cb6e2626266d"


def specc_header(marker="//", spec_hash=DEFAULT_SPEC_HASH, include_hash=True):
    src = f"specifications/spec.jsonc (semantic hash {spec_hash})" if include_hash else "specifications/spec.jsonc"
    return f"{marker} @generated by specc from {src}. Do not edit; change the specification and regenerate."


def contract_header(spec_hash=DEFAULT_SPEC_HASH):
    return specc_header("//", spec_hash, True)


def contract_header_no_hash():
    return specc_header("//", DEFAULT_SPEC_HASH, False)


def _rs_header_text(spec_hash=DEFAULT_SPEC_HASH):
    return contract_header(spec_hash) + """
//! Tenant rule language (`tenant-rule-language`): its parser, printer, static
//! checker and evaluator.
//!
//! TEMPLATE sections are specc's fixed text, written from their contracts and
//! generated per operator from the SpecLanguage data; the concrete `lang_*`
//! helpers at the end of the file are lowered from the native defs by the G1c
//! conventions. See REPORT.md for the census and the template list.
#![allow(
    dead_code,
    unused_parens,
    unused_variables,
    unused_mut,
    unused_assignments,
    clippy::ptr_arg,
    clippy::bool_comparison,
    clippy::collapsible_else_if
)]

use std::fmt;

use crate::types;
"""

RS_HEADER = _rs_header_text()  # default-hash header (compat for importers)

RS_TRAITS = """
/// The statically known shape of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
__SHAPE_VARIANTS__
}

/// An evaluation error: a type error, or a read the environment refused. Never a silent `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalError(pub String);

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EvalError {}

/// A record an expression reads.
pub trait Record {
    /// A system attribute the scope declares (only those are asked for).
    fn system_attribute(&self, name: &str) -> types::Value;

    /// A field's value, null when unset; an error, with the reason, when the name is not a valid field id.
    fn field(&self, name: &str) -> Result<types::Value, String>;
}

/// Everything an expression may observe.
pub trait Env {
    /// The record a record scope reads, or `None` when the scope has none (such as the old record on a create).
    fn record(&self, scope: &types::Scope) -> Option<&dyn Record>;

    /// The record a reference field of the scope's record points at: `None` when it does not exist; an error when the field is not a single reference, or the reference cannot be followed here.
    fn follow(
        &self,
        scope: &types::Scope,
        field: &str,
        target: &types::RecordId,
    ) -> Result<Option<Box<dyn Record + '_>>, EvalError>;

    /// Whether `target` is `from` or one of its ancestors: the walk from `from` through `field` of the object type `object`, bounded. An error when the walk is longer than the limit, returns to a record it visited, or meets a record the snapshot does not cover.
    fn ancestor_of(
        &self,
        object: &str,
        field: &str,
        target: &types::RecordId,
        from: &types::RecordId,
    ) -> Result<bool, EvalError>;

    /// A named parameter, `None` when it is not supplied.
    fn param(&self, name: &str) -> Option<types::Value>;

    /// The context timestamp.
    fn now(&self) -> i64;

    /// The acting principal's id for a user, `None` for an anonymous or system principal.
    fn principal(&self) -> Option<String>;

    /// Whether the acting principal holds the role.
    fn has_role(&self, role: &str) -> bool;
}

/// What an expression may refer to at its definition site.
pub trait TypeEnv {
    /// The shape of a field that is not a system attribute: of the definition site's record, or, with `through`, of the record that reference field points at. An error when the name is not a field id or names no field.
    fn field_shape(&self, through: Option<&str>, name: &str) -> Result<Shape, String>;

    /// Checks that a field of the definition site's record is a single reference to an existing object type.
    fn follow(&self, field: &str) -> Result<(), String>;

    /// Checks that `field` of the object type `object` is a single reference to `object`, so that the walk can follow it.
    fn ancestor_of(&self, object: &str, field: &str) -> Result<(), String>;

    /// Whether the definition site declares the parameter.
    fn has_param(&self, name: &str) -> bool;

    /// Whether the role is declared at the definition site.
    fn has_role(&self, role: &str) -> bool;
}
""".strip("\n")


def _rs_str(s):
    return json.dumps(s, ensure_ascii=False)


class RsGen:
    def __init__(self, prog, lang, maps):
        self.prog = prog
        self.lang = lang
        self.maps = maps
        self.ops_by_variant = {}
        for op in lang["operators"]:
            self.ops_by_variant.setdefault(js_pass.pascal(op["variant"]), []).append(op)
        self.expr_fields = {}
        for vname, fields in prog.decls["Expr"]["variants"]:
            self.expr_fields[vname] = [ft for _fn, ft in fields]
        self.record_scopes = [s for s in lang["scopes"] if s["kind"] == "record-scope"]

    def _field_kind(self, ty):
        return js_pass.JsGen._field_kind(self, ty) if False else _field_kind(ty)

    def build_expr(self, variant, case_value, operand_codes):
        fields = self.expr_fields[variant]
        codes = iter(operand_codes)
        out = []
        for ty in fields:
            kind = _field_kind(ty)
            if kind == "exprs":
                out.append(next(codes))
            elif kind == "expr":
                out.append(f"Box::new({next(codes)})")
            elif kind.startswith("enum:"):
                short = kind.split(":", 1)[1]
                out.append(f"types::{short}::{js_pass.pascal(case_value) if case_value else ''}")
            elif kind == "roleid":
                out.append(f"types::RoleId::new({next(codes)}).map_err(|e| e.to_string())?")
            else:
                out.append(next(codes))
        if not out:
            return f"types::Expr::{variant}"
        if len(out) == 1:
            return f"types::Expr::{variant}({out[0]})"
        return f"types::Expr::{variant}({', '.join(out)})"

    def precedence_levels(self):
        by_prec = {}
        for op in self.lang["operators"]:
            syn = op["syntax"]
            if syn["form"] in ("infix", "keyword-infix", "prefix-word") and syn["precedence"]:
                by_prec.setdefault(syn["precedence"], []).append(op)
        return [(i, p, by_prec[p]) for i, p in enumerate(sorted(by_prec))]

    def gen_parser(self):
        syms = []
        for op in self.lang["operators"]:
            if op["syntax"]["form"] == "infix" and op["syntax"]["token"]:
                if op["syntax"]["token"] not in syms:
                    syms.append(op["syntax"]["token"])
        for extra in ["(", ")", "[", "]", ",", "."]:
            if extra not in syms:
                syms.append(extra)
        syms.sort(key=lambda s: -len(s))
        words = []
        for op in self.lang["operators"]:
            if op["syntax"]["form"] in ("keyword-infix", "prefix-word") and op["syntax"]["token"]:
                if op["syntax"]["token"] not in words:
                    words.append(op["syntax"]["token"])
        levels = self.precedence_levels()
        L = []
        L.append("// --- Parser (TEMPLATE, generated from the SpecLanguage operators and scopes) ---")
        L.append("#[derive(Clone, Debug, PartialEq)]")
        L.append("enum Token {")
        L.append("    Ident(String),")
        L.append("    Int(i64),")
        L.append("    Str(String),")
        L.append("    Sym(&'static str),")
        L.append("}")
        L.append("")
        L.append("/// Whether a token ends an operand, so that a `-` after it is the binary operator rather than the sign of a literal.")
        L.append("fn ends_operand(token: Option<&Token>) -> bool {")
        L.append(f"    const WORD_OPERATORS: [&str; {len(words)}] = [{', '.join(_rs_str(w) for w in words)}];")
        L.append("""    match token {
        Some(Token::Int(_) | Token::Str(_)) => true,
        Some(Token::Sym(s)) => *s == ")" || *s == "]",
        Some(Token::Ident(w)) => !WORD_OPERATORS.contains(&w.as_str()),
        None => false,
    }
}""")
        L.append("")
        L.append("fn tokenize(source: &str) -> Result<Vec<Token>, String> {")
        L.append(f"    const SYMBOLS: [&str; {len(syms)}] = [{', '.join(_rs_str(s) for s in syms)}];")
        L.append("""    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            tokens.push(Token::Ident(chars[start..i].iter().collect()));
        } else if c.is_ascii_digit()
            || (c == '-'
                && chars.get(i + 1).is_some_and(char::is_ascii_digit)
                && !ends_operand(tokens.last()))
        {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Int(
                text.parse()
                    .map_err(|_| format!("number out of range: {text}"))?,
            ));
        } else if c == '\\'' {
            let mut text = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    None => return Err("unterminated string".into()),
                    Some('\\'') => break,
                    Some('\\\\') => {
                        i += 1;
                        match chars.get(i) {
                            Some('n') => text.push('\\n'),
                            Some(c @ ('\\'' | '\\\\')) => text.push(*c),
                            other => return Err(format!("bad escape: {other:?}")),
                        }
                    }
                    Some(c) => text.push(*c),
                }
                i += 1;
            }
            i += 1;
            tokens.push(Token::Str(text));
        } else {
            let rest: String = chars[i..chars.len().min(i + 2)].iter().collect();
            let symbol = SYMBOLS
                .iter()
                .find(|s| rest.starts_with(**s))
                .ok_or_else(|| format!("unexpected character {c:?}"))?;
            tokens.push(Token::Sym(symbol));
            i += symbol.chars().count();
        }
    }
    Ok(tokens)
}""")
        L.append("")
        L.append("struct Parser {")
        L.append("    tokens: Vec<Token>,")
        L.append("    at: usize,")
        L.append("}")
        L.append("")
        L.append("impl Parser {")
        L.append(RS_PARSER_HEAD.replace("@TOP@", f"level_{levels[0][0]}"))
        for idx, prec, ops in levels:
            L.append(self.gen_level(idx, prec, ops, levels))
        L.append(self.gen_primary())
        L.append("}")
        L.append("")
        L.append("/// Parses an expression from its authoring syntax.")
        L.append("pub fn parse(source: &str) -> Result<types::Expr, String> {")
        L.append("    let mut parser = Parser {")
        L.append("        tokens: tokenize(source)?,")
        L.append("        at: 0,")
        L.append("    };")
        L.append(f"    let expr = parser.level_{levels[0][0]}().map_err(|e| format!(\"{{e}} in {{source:?}}\"))?;")
        L.append("""    match parser.peek() {
        None => Ok(expr),
        Some(extra) => Err(format!(
            "unexpected {extra:?} after the expression in {source:?}"
        )),
    }
}""")
        return "\n".join(L)

    def _next_level(self, idx, levels):
        if idx + 1 < len(levels):
            return f"self.level_{levels[idx + 1][0]}()"
        return "self.primary()"

    def _is_test(self, op, kind):
        tok = op["syntax"]["token"]
        return f"self.word({_rs_str(tok)})" if kind == "word" else f"self.sym({_rs_str(tok)})"

    def gen_level(self, idx, prec, ops, levels):
        nxt = self._next_level(idx, levels)
        name = f"level_{idx}"
        prefix_ops = [o for o in ops if o["syntax"]["form"] == "prefix-word"]
        nary_ops = [o for o in ops if o["syntax"]["assoc"] == "n-ary"]
        left_ops = [o for o in ops if o["syntax"]["assoc"] == "left" and o not in nary_ops]
        none_ops = [o for o in ops if o["syntax"]["assoc"] not in ("left", "n-ary") and o not in prefix_ops]
        L = [f"    /// Precedence {prec}.", f"    fn {name}(&mut self) -> Result<types::Expr, String> {{"]
        if prefix_ops:
            op = prefix_ops[0]
            built = self.build_expr(js_pass.pascal(op["variant"]), op["case"][1] if op["case"] else None,
                                    [f"self.{name}()?"])
            L.append(f"        if {self._is_test(op, 'word')} {{")
            L.append(f"            return Ok({built});")
            L.append("        }")
            L.append(f"        {nxt}")
        elif nary_ops:
            op = nary_ops[0]
            built = self.build_expr(js_pass.pascal(op["variant"]), op["case"][1] if op["case"] else None,
                                    ["items"])
            tok_kind = "word" if op["syntax"]["form"] == "keyword-infix" else "sym"
            L.append(f"        let mut items = vec![{nxt}?];")
            L.append(f"        while {self._is_test(op, tok_kind)} {{")
            L.append(f"            items.push({nxt}?);")
            L.append("        }")
            L.append(f"        Ok(if items.len() == 1 {{ items.remove(0) }} else {{ {built} }})")
        elif left_ops:
            L.append(f"        let mut left = {nxt}?;")
            L.append("        loop {")
            for op in left_ops:
                built = self.build_expr(js_pass.pascal(op["variant"]), op["case"][1] if op["case"] else None,
                                        ["left", f"{nxt}?"])
                tok_kind = "sym" if op["syntax"]["form"] == "infix" else "word"
                L.append(f"            if {self._is_test(op, tok_kind)} {{")
                L.append(f"                left = {built};")
                L.append("                continue;")
                L.append("            }")
            L.append("            return Ok(left);")
            L.append("        }")
        elif none_ops:
            L.append(f"        let left = {nxt}?;")
            for op in none_ops:
                built = self.build_expr(js_pass.pascal(op["variant"]), op["case"][1] if op["case"] else None,
                                        ["left", f"{nxt}?"])
                tok_kind = "word" if op["syntax"]["form"] == "keyword-infix" else "sym"
                L.append(f"        if {self._is_test(op, tok_kind)} {{")
                L.append(f"            return Ok({built});")
                L.append("        }")
            L.append("        Ok(left)")
        else:
            L.append(f"        {nxt}")
        L.append("    }")
        return "\n".join(L)

    def gen_primary(self):
        L = ["    fn primary(&mut self) -> Result<types::Expr, String> {"]
        L.append("        match self.next() {")
        L.append("            Some(Token::Int(i)) => Ok(types::Expr::Lit(types::Value::Int(i))),")
        L.append("            Some(Token::Str(s)) => Ok(types::Expr::Lit(types::Value::Str(s))),")
        L.append('            Some(Token::Sym("(")) => {')
        L.append("                let inner = self.level_0()?;")
        L.append('                self.expect(")")?;')
        L.append("                Ok(inner)")
        L.append("            }")
        L.append('            Some(Token::Sym("[")) => {')
        L.append("                let mut items = Vec::new();")
        L.append('                while !self.sym("]") {')
        L.append("                    if !items.is_empty() {")
        L.append('                        self.expect(",")?;')
        L.append("                    }")
        L.append("                    match self.primary()? {")
        L.append("                        types::Expr::Lit(v0) => items.push(v0),")
        L.append("                        other => {")
        L.append('                            return Err(format!("a list holds literals only, found {other}"));')
        L.append("                        }")
        L.append("                    }")
        L.append("                }")
        L.append("                Ok(types::Expr::Lit(types::Value::List(items)))")
        L.append("            }")
        L.append("            Some(Token::Ident(name)) => match name.as_str() {")
        for op in self.lang["operators"]:
            # bool/null literal words first (handled explicitly below)
            pass
        lit_ops = {op["case"][1]: op for op in self.lang["operators"]
                   if op["primitive"] == "literal" and op["case"]}
        if "null" in lit_ops:
            L.append(f'                "null" => Ok(types::Expr::Lit(types::Value::Null)),')
        if "bool" in lit_ops:
            L.append('                "true" => Ok(types::Expr::Lit(types::Value::Bool(true))),')
            L.append('                "false" => Ok(types::Expr::Lit(types::Value::Bool(false))),')
        scope_words = [s["name"] for s in self.record_scopes]
        if scope_words:
            alts = " | ".join(_rs_str(w) for w in scope_words)
            L.append(f"                {alts} => {{")
            L.append('                    self.expect(".")?;')
            L.append("                    let which = match name.as_str() {")
            for s in self.record_scopes:
                L.append(f"                        {_rs_str(s['name'])} => types::Scope::{js_pass.pascal(s['value'])},")
            L.append('                        _ => unreachable!("the arm matched a record scope"),')
            L.append("                    };")
            L.append("                    let attribute = self.ident()?;")
            L.append('                    if self.sym(".") {')
            L.append("                        Ok(types::Expr::Through(which, attribute, self.ident()?))")
            L.append("                    } else {")
            L.append("                        Ok(types::Expr::Var(which, attribute))")
            L.append("                    }")
            L.append("                }")
        for op in self.lang["operators"]:
            prim = op["primitive"]
            tok = op["syntax"]["token"]
            if prim == "param":
                L.append(f"                {_rs_str(tok)} => {{")
                L.append('                    self.expect(".")?;')
                L.append("                    Ok(types::Expr::Param(self.ident()?))")
                L.append("                }")
            elif prim == "has-role":
                L.append(f"                {_rs_str(tok)} => {{")
                L.append('                    self.expect("(")?;')
                L.append("                    let argument = self.ident()?;")
                L.append("                    let argument = types::RoleId::new(argument).map_err(|e| e.to_string())?;")
                L.append('                    self.expect(")")?;')
                L.append("                    Ok(types::Expr::HasRole(argument))")
                L.append("                }")
            elif prim in ("now", "principal"):
                L.append(f"                {_rs_str(tok)} => Ok(types::Expr::{js_pass.pascal(op['variant'])}),")
            elif prim == "literal" and op["case"] and op["case"][1] in ("time", "ref"):
                L.append(f"                {_rs_str(tok)} => {{")
                if op["case"][1] == "time":
                    L.append("                    Ok(types::Expr::Lit(types::Value::Time(self.int_arg()?)))")
                else:
                    L.append("                    Ok(types::Expr::Lit(types::Value::Ref(types::RecordId(")
                    L.append('                        u64::try_from(self.int_arg()?).map_err(|_| "a record id is not negative")?,')
                    L.append("                    ))))")
                L.append("                }")
            elif op["syntax"]["form"] == "call":
                arity = js_pass.call_arity(self, op)
                names = [f"a{i}" for i in range(arity)]
                L.append(f"                {_rs_str(tok)} => {{")
                if arity == 1:
                    L.append(f"                    let [{names[0]}] = self.args::<1>()?;")
                elif arity > 1:
                    L.append(f"                    let [{', '.join(names)}] = self.args::<{arity}>()?;")
                built = self.build_expr(js_pass.pascal(op["variant"]), op["case"][1] if op["case"] else None, names)
                L.append(f"                    Ok({built})")
                L.append("                }")
        L.append("                other => Err(format!(\"unknown name {other:?}\")),")
        L.append("            },")
        L.append('            other => Err(format!("unexpected {other:?}")),')
        L.append("        }")
        L.append("    }")
        return "\n".join(L)

    # -- evaluator / checker ----------------------------------------------------
    def gen_eval(self):
        L = []
        L.append("/// Evaluates an expression. Total and deterministic; a type error is an error, never a silent `false`.")
        L.append("pub fn eval(expr: &types::Expr, env: &dyn Env) -> Result<types::Value, EvalError> {")
        L.append("    Ok(match expr {")
        for variant in self.expr_fields:
            ops = self.ops_by_variant[variant]
            fields = self.expr_fields[variant]
            pat_names = [f"v{i}" for i in range(len(fields))]
            pat = f"types::Expr::{variant}({', '.join(pat_names)})" if pat_names else f"types::Expr::{variant}"
            L.append(f"        {pat} => {self._eval_arm(variant, ops, pat_names)},")
        L.append("    })")
        L.append("}")
        return "\n".join(L)

    def _eval_arm(self, variant, ops, names):
        prims = {o["primitive"] for o in ops}
        if prims <= {"literal", "list-literal"}:
            return "v0.clone()"
        if len(ops) == 1 and ops[0]["case"] is None:
            return eval_prim_rs(ops[0], names)
        lines = ["{", "            match v0 {"]
        for op in ops:
            cv = js_pass.pascal(op["case"][1])
            enum_short = _field_kind(self.expr_fields[variant][0]).split(":", 1)[1]
            lines.append(f"                types::{enum_short}::{cv} => {eval_prim_rs(op, names)},")
        lines.append("            }")
        lines.append("        }")
        return "\n".join(lines)

    def gen_check(self):
        L = []
        L.append("/// Checks an expression against its definition site and returns its shape.")
        L.append("pub fn check(expr: &types::Expr, env: &dyn TypeEnv) -> Result<Shape, String> {")
        L.append("    Ok(match expr {")
        for variant in self.expr_fields:
            ops = self.ops_by_variant[variant]
            fields = self.expr_fields[variant]
            pat_names = [f"v{i}" for i in range(len(fields))]
            pat = f"types::Expr::{variant}({', '.join(pat_names)})" if pat_names else f"types::Expr::{variant}"
            L.append(f"        {pat} => {self._check_arm(variant, ops, pat_names)},")
        L.append("    })")
        L.append("}")
        return "\n".join(L)

    def _check_arm(self, variant, ops, names):
        prims = {o["primitive"] for o in ops}
        if prims <= {"literal", "list-literal"}:
            return "shape_of_value(v0)"
        if len(ops) == 1 and ops[0]["case"] is None:
            return check_prim_rs(ops[0], names)
        lines = ["{", "            match v0 {"]
        for op in ops:
            cv = js_pass.pascal(op["case"][1])
            enum_short = _field_kind(self.expr_fields[variant][0]).split(":", 1)[1]
            lines.append(f"                types::{enum_short}::{cv} => {check_prim_rs(op, names)},")
        lines.append("            }")
        lines.append("        }")
        return "\n".join(lines)


def _field_kind(ty):
    if ty[0] == "array":
        return "exprs"
    if ty[0] == "adt":
        short = fe.adt_short(ty[1])
        if short == "Expr":
            return "expr"
        if short == "Value":
            return "value"
        if short in ("CmpOp", "ArithOp", "DurationUnit", "Scope"):
            return "enum:" + short
        if short == "RoleId":
            return "roleid"
    if ty == fe.STR:
        return "str"
    return "other"


def _rs_shapes(op, idx, fallback):
    shapes = op["operands"][idx] if idx < len(op["operands"]) else fallback
    return "&[" + ", ".join(f"Shape::{js_pass.pascal(s)}" for s in shapes) + "]"


def eval_prim_rs(op, names):
    prim = op["primitive"]
    v = names
    def EV(i):
        return f"eval({v[i]}, env)?"
    if prim in ("literal", "list-literal"):
        return "v0.clone()"
    if prim == "var":
        return "attribute(env.record(v0), v0, v1)?"
    if prim == "through":
        return """{ match env.record(v0) {
            None => types::Value::Null,
            Some(record) => match record.field(v1).map_err(EvalError)? {
                types::Value::Null => types::Value::Null,
                types::Value::Ref(id) => match env.follow(v0, v1, &id)? {
                    Some(found) => attribute(Some(&*found), v0, v2)?,
                    None => types::Value::Null,
                },
                other => return Err(type_error("following a reference", &other)),
            },
        } }"""
    if prim == "param":
        return "env.param(v0).unwrap_or(types::Value::Null)"
    if prim == "now":
        return "types::Value::Time(env.now())"
    if prim == "principal":
        return "{ match env.principal() { Some(id) => types::Value::Str(id), None => types::Value::Null } }"
    if prim == "has-role":
        return "types::Value::Bool(env.has_role(v0.as_str()))"
    if prim == "not3":
        return """{ match eval(v0, env)? {
            types::Value::Bool(x) => types::Value::Bool(!x),
            types::Value::Null => types::Value::Null,
            other => return Err(type_error("not", &other)),
        } }"""
    if prim == "and3":
        return 'kleene(v0.iter().map(|item| eval(item, env)), false, "and")?'
    if prim == "or3":
        return 'kleene(v0.iter().map(|item| eval(item, env)), true, "or")?'
    if prim in ("eq", "ne"):
        eq = "true" if prim == "eq" else "false"
        return f"equality({EV(1)}, {EV(2)}, {eq})?"
    if prim in ("lt", "le", "gt", "ge"):
        fn = {"lt": "is_lt", "le": "is_le", "gt": "is_gt", "ge": "is_ge"}[prim]
        return f"order({EV(1)}, {EV(2)}, std::cmp::Ordering::{fn})?"
    if prim == "in-list":
        return """{ match (eval(v0, env)?, eval(v1, env)?) {
            (types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (item, types::Value::List(items)) => types::Value::Bool(items.contains(&item)),
            (_, other) => return Err(type_error("in", &other)),
        } }"""
    if prim == "is-null":
        return "types::Value::Bool(matches!(eval(v0, env)?, types::Value::Null))"
    if prim == "len":
        return """{ match eval(v0, env)? {
            types::Value::Null => types::Value::Null,
            types::Value::Str(s) => types::Value::Int(s.chars().count() as i64),
            types::Value::List(items) => types::Value::Int(items.len() as i64),
            other => return Err(type_error("len", &other)),
        } }"""
    if prim == "lower":
        return """{ match eval(v0, env)? {
            types::Value::Null => types::Value::Null,
            types::Value::Str(s) => types::Value::Str(s.to_lowercase()),
            other => return Err(type_error("lower", &other)),
        } }"""
    if prim == "contains":
        return """{ match (eval(v0, env)?, eval(v1, env)?) {
            (types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Str(h), types::Value::Str(n)) => types::Value::Bool(h.contains(n.as_str())),
            (types::Value::List(items), needle) => types::Value::Bool(items.contains(&needle)),
            (other, _) => return Err(type_error("contains", &other)),
        } }"""
    if prim == "starts-with":
        return """{ match (eval(v0, env)?, eval(v1, env)?) {
            (types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Str(t), types::Value::Str(p)) => types::Value::Bool(t.starts_with(p.as_str())),
            (other, _) => return Err(type_error("starts_with", &other)),
        } }"""
    if prim == "is-slug":
        return """{ match eval(v0, env)? {
            types::Value::Null => types::Value::Null,
            types::Value::Str(s) => types::Value::Bool(is_slug(&s)),
            other => return Err(type_error("is_slug", &other)),
        } }"""
    if prim == "graphemes":
        return """{ match eval(v0, env)? {
            types::Value::Null => types::Value::Null,
            types::Value::Str(s) => types::Value::Int(graphemes(&s)),
            other => return Err(type_error("graphemes", &other)),
        } }"""
    if prim == "is-emoji":
        return """{ match eval(v0, env)? {
            types::Value::Null => types::Value::Null,
            types::Value::Str(s) => types::Value::Bool(is_emoji(&s)),
            other => return Err(type_error("is_emoji", &other)),
        } }"""
    if prim == "ancestor-of":
        return """{ let (x, y) = (eval(v0, env)?, eval(v1, env)?);
        let object = literal_text(v2).map_err(EvalError)?;
        let via = literal_text(v3).map_err(EvalError)?;
        match (x, y) {
            (types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Ref(x), types::Value::Ref(y)) => types::Value::Bool(env.ancestor_of(&object, &via, &x, &y)?),
            (other, _) => return Err(type_error("ancestor_of", &other)),
        } }"""
    if prim == "if":
        return """{ match eval(v0, env)? {
            types::Value::Bool(true) => eval(v1, env)?,
            types::Value::Bool(false) | types::Value::Null => eval(v2, env)?,
            other => return Err(type_error("if", &other)),
        } }"""
    if prim in ("add-checked", "sub-checked", "mul-checked"):
        sym, meth = {"add-checked": ("+", "checked_add"), "sub-checked": ("-", "checked_sub"),
                     "mul-checked": ("*", "checked_mul")}[prim]
        body = f"checked(safe(a)?.{meth}(safe(b)?))?"
        if prim == "mul-checked":
            arms = f"""(types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Int(a), types::Value::Int(b)) => types::Value::Int({body}),
            (types::Value::Int(_), other) => return Err(type_error("{sym}", &other)),
            (other, _) => return Err(type_error("{sym}", &other)),"""
        else:
            arms = f"""(types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Int(a), types::Value::Int(b)) => types::Value::Int({body}),
            (types::Value::Time(a), types::Value::Int(b)) => types::Value::Time({body}),
            (types::Value::Int(_) | types::Value::Time(_), other) => return Err(type_error("{sym}", &other)),
            (other, _) => return Err(type_error("{sym}", &other)),"""
        return "{ match (eval(v1, env)?, eval(v2, env)?) {\n            " + arms + "\n        } }"
    if prim == "time-difference":
        return """{ match (eval(v0, env)?, eval(v1, env)?) {
            (types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Time(a), types::Value::Time(b)) => types::Value::Int(checked(safe(b)?.checked_sub(safe(a)?))?),
            (types::Value::Time(_), other) => return Err(type_error("ms_between", &other)),
            (other, _) => return Err(type_error("ms_between", &other)),
        } }"""
    if prim in ("days-ms", "hours-ms", "minutes-ms"):
        label, factor = {"days-ms": ("days", 86400000), "hours-ms": ("hours", 3600000),
                         "minutes-ms": ("minutes", 60000)}[prim]
        return f"""{{ match eval(v1, env)? {{
            types::Value::Null => types::Value::Null,
            types::Value::Int(n) => types::Value::Int(checked(safe(n)?.checked_mul({factor}))?),
            other => return Err(type_error("{label}", &other)),
        }} }}"""
    if prim == "concat-checked":
        return """{ match (eval(v0, env)?, eval(v1, env)?) {
            (types::Value::Null, _) | (_, types::Value::Null) => types::Value::Null,
            (types::Value::Str(a), types::Value::Str(b)) => {
                let joined = a + b.as_str();
                if joined.len() > MAX_TEXT_BYTES {
                    return Err(EvalError("string-too-long".to_string()));
                }
                types::Value::Str(joined)
            }
            (types::Value::Str(_), other) => return Err(type_error("concat", &other)),
            (other, _) => return Err(type_error("concat", &other)),
        } }"""
    if prim == "to-text":
        return """{ match eval(v0, env)? {
            types::Value::Null => types::Value::Null,
            types::Value::Str(s) => types::Value::Str(s),
            types::Value::Bool(x) => types::Value::Str(x.to_string()),
            types::Value::Int(x) => types::Value::Str(x.to_string()),
            types::Value::Time(x) => types::Value::Str(x.to_string()),
            types::Value::Ref(x) => types::Value::Str(x.to_string()),
            other => return Err(type_error("text", &other)),
        } }"""
    raise fe.Refuse(f"no Rust eval template for primitive {prim}")


def check_prim_rs(op, names):
    prim = op["primitive"]
    if prim in ("literal", "list-literal"):
        return "shape_of_value(v0)"
    if prim == "var":
        return "attribute_shape(env, None, v0, v1)?"
    if prim == "through":
        return "{ env.follow(v1)?; attribute_shape(env, Some(v1.as_str()), v0, v2)? }"
    if prim == "param":
        return '{ if !env.has_param(v0) { return Err(format!("undeclared parameter {v0}")); } Shape::Any }'
    if prim == "now":
        return "Shape::Time"
    if prim == "principal":
        return "Shape::Str"
    if prim == "has-role":
        return '{ if !env.has_role(v0.as_str()) { return Err(format!("unknown role {v0}")); } Shape::Bool }'
    if prim == "not3":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["bool"])}, "not")?; Shape::Bool }}'
    if prim in ("and3", "or3"):
        return f'{{ for item in v0 {{ expect(check(item, env)?, {_rs_shapes(op, 0, ["bool"])}, "and/or")?; }} Shape::Bool }}'
    if prim in ("eq", "ne"):
        return """{ let (left, right) = (check(v1, env)?, check(v2, env)?);
        if left != Shape::Any && right != Shape::Any && left != right {
            return Err(format!("cannot compare {left:?} with {right:?}"));
        }
        Shape::Bool }"""
    if prim in ("lt", "le", "gt", "ge"):
        return f"""{{ let (left, right) = (check(v1, env)?, check(v2, env)?);
        if left != Shape::Any && right != Shape::Any && left != right {{
            return Err(format!("cannot compare {{left:?}} with {{right:?}}"));
        }}
        expect(left, {_rs_shapes(op, 0, ["int", "time", "str"])}, "ordering")?;
        expect(right, {_rs_shapes(op, 1, ["int", "time", "str"])}, "ordering")?;
        Shape::Bool }}"""
    if prim == "in-list":
        return f'{{ let _first = check(v0, env)?; let second = check(v1, env)?; expect(second, {_rs_shapes(op, 1, ["list"])}, "in")?; Shape::Bool }}'
    if prim == "is-null":
        return "{ let _ = check(v0, env)?; Shape::Bool }"
    if prim == "len":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str", "list"])}, "len")?; Shape::Int }}'
    if prim == "lower":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str"])}, "lower")?; Shape::Str }}'
    if prim == "contains":
        return f"""{{ let first = check(v0, env)?;
        let second = check(v1, env)?;
        expect(first, {_rs_shapes(op, 0, ["str", "list"])}, "contains")?;
        if first == Shape::Str {{ expect(second, &[Shape::Str], "contains")?; }}
        Shape::Bool }}"""
    if prim == "starts-with":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str"])}, "starts_with")?; expect(check(v1, env)?, {_rs_shapes(op, 1, ["str"])}, "starts_with")?; Shape::Bool }}'
    if prim == "is-slug":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str"])}, "is_slug")?; Shape::Bool }}'
    if prim == "graphemes":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str"])}, "graphemes")?; Shape::Int }}'
    if prim == "is-emoji":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str"])}, "is_emoji")?; Shape::Bool }}'
    if prim == "ancestor-of":
        return """{ expect(check(v0, env)?, &[Shape::Ref], "ancestor_of")?;
        expect(check(v1, env)?, &[Shape::Ref], "ancestor_of")?;
        let object = literal_text(v2)?;
        let via = literal_text(v3)?;
        env.ancestor_of(&object, &via)?;
        Shape::Bool }"""
    if prim == "if":
        return """{ expect(check(v0, env)?, &[Shape::Bool], "if")?;
        let (then, otherwise) = (check(v1, env)?, check(v2, env)?);
        if then != Shape::Any && otherwise != Shape::Any && then != otherwise {
            return Err(format!("if branches differ: {then:?} and {otherwise:?}"));
        }
        if then == Shape::Any { otherwise } else { then } }"""
    if prim in ("add-checked", "sub-checked"):
        sym = "+" if prim == "add-checked" else "-"
        return f"""{{ let s0 = check(v1, env)?;
        expect(s0, {_rs_shapes(op, 0, ["int", "time"])}, "{sym}")?;
        let s1 = check(v2, env)?;
        expect(s1, {_rs_shapes(op, 1, ["int"])}, "{sym}")?;
        s0 }}"""
    if prim == "mul-checked":
        return f'{{ expect(check(v1, env)?, {_rs_shapes(op, 0, ["int"])}, "*")?; expect(check(v2, env)?, {_rs_shapes(op, 1, ["int"])}, "*")?; Shape::Int }}'
    if prim == "time-difference":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["time"])}, "ms_between")?; expect(check(v1, env)?, {_rs_shapes(op, 1, ["time"])}, "ms_between")?; Shape::Int }}'
    if prim in ("days-ms", "hours-ms", "minutes-ms"):
        label = {"days-ms": "days", "hours-ms": "hours", "minutes-ms": "minutes"}[prim]
        return f'{{ expect(check(v1, env)?, {_rs_shapes(op, 0, ["int"])}, "{label}")?; Shape::Int }}'
    if prim == "concat-checked":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["str"])}, "concat")?; expect(check(v1, env)?, {_rs_shapes(op, 1, ["str"])}, "concat")?; Shape::Str }}'
    if prim == "to-text":
        return f'{{ expect(check(v0, env)?, {_rs_shapes(op, 0, ["int", "time", "ref", "bool", "str"])}, "text")?; Shape::Str }}'
    raise fe.Refuse(f"no Rust check template for primitive {prim}")


RS_PARSER_HEAD = r"""
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn word(&mut self, word: &str) -> bool {
        if matches!(self.peek(), Some(Token::Ident(w)) if w == word) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn sym(&mut self, symbol: &str) -> bool {
        if matches!(self.peek(), Some(Token::Sym(s)) if *s == symbol) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, symbol: &str) -> Result<(), String> {
        if self.sym(symbol) {
            Ok(())
        } else {
            Err(format!("expected {symbol:?}, found {:?}", self.peek()))
        }
    }

    fn ident(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Token::Ident(name)) => Ok(name),
            other => Err(format!("expected a name, found {other:?}")),
        }
    }

    fn int_arg(&mut self) -> Result<i64, String> {
        self.expect("(")?;
        let value = match self.next() {
            Some(Token::Int(i)) => i,
            other => return Err(format!("expected a number, found {other:?}")),
        };
        self.expect(")")?;
        Ok(value)
    }

    fn args<const N: usize>(&mut self) -> Result<[types::Expr; N], String> {
        self.expect("(")?;
        let mut args = Vec::new();
        for i in 0..N {
            if i > 0 {
                self.expect(",")?;
            }
            args.push(self.@TOP@()?);
        }
        self.expect(")")?;
        args.try_into()
            .map_err(|_| "an argument list of the wrong length".to_string())
    }
""".strip("\n")

RS_HELPERS = r"""
/// The authoring syntax: what `parse` reads back.
impl fmt::Display for types::Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&lang_print(self))
    }
}

fn write_value(value: &types::Value, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(&lang_value_print(value))
}

fn write_joined(
    items: &[types::Expr],
    word: &str,
    identity: &str,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    if items.is_empty() {
        return f.write_str(identity);
    }
    f.write_str("(")?;
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            write!(f, " {word} ")?;
        }
        write!(f, "{item}")?;
    }
    f.write_str(")")
}

fn scope_word(scope: &types::Scope) -> &'static str {
    match scope {
__SCOPE_WORDS__
    }
}

fn type_error(op: &str, value: &types::Value) -> EvalError {
    EvalError(format!("{op} does not apply to a {}", kind(value)))
}

/// A field or system attribute of a record; null when there is no record.
fn attribute(
    record: Option<&dyn Record>,
    scope: &types::Scope,
    name: &str,
) -> Result<types::Value, EvalError> {
    let Some(record) = record else {
        return Ok(types::Value::Null);
    };
    if system_attribute_shape(scope, name).is_some() {
        return Ok(record.system_attribute(name));
    }
    record
        .field(name)
        .map_err(|_| EvalError(format!("unknown attribute {name}")))
}

/// Kleene logic over operands evaluated left to right: `decisive` (false for and, true for or) ends the run.
fn kleene(
    values: impl Iterator<Item = Result<types::Value, EvalError>>,
    decisive: bool,
    op: &str,
) -> Result<types::Value, EvalError> {
    let mut saw_null = false;
    for value in values {
        match value? {
            types::Value::Bool(b) if b == decisive => {
                return Ok(types::Value::Bool(decisive));
            }
            types::Value::Bool(_) => {}
            types::Value::Null => saw_null = true,
            other => return Err(type_error(op, &other)),
        }
    }
    Ok(if saw_null {
        types::Value::Null
    } else {
        types::Value::Bool(!decisive)
    })
}

/// Null when either side is null; an error when the two are of different kinds.
fn comparable(left: &types::Value, right: &types::Value) -> Result<bool, EvalError> {
    if matches!(left, types::Value::Null) || matches!(right, types::Value::Null) {
        return Ok(false);
    }
    if kind(left) != kind(right) {
        return Err(EvalError(format!(
            "cannot compare a {} with a {}",
            kind(left),
            kind(right)
        )));
    }
    Ok(true)
}

fn equality(
    left: types::Value,
    right: types::Value,
    equal: bool,
) -> Result<types::Value, EvalError> {
    if !comparable(&left, &right)? {
        return Ok(types::Value::Null);
    }
    Ok(types::Value::Bool((left == right) == equal))
}

fn order(
    left: types::Value,
    right: types::Value,
    test: fn(std::cmp::Ordering) -> bool,
) -> Result<types::Value, EvalError> {
    if !comparable(&left, &right)? {
        return Ok(types::Value::Null);
    }
    let ordering = match (&left, &right) {
        (types::Value::Int(a), types::Value::Int(b)) => a.cmp(b),
        (types::Value::Time(a), types::Value::Time(b)) => a.cmp(b),
        (types::Value::Str(a), types::Value::Str(b)) => a.cmp(b),
        _ => return Err(type_error("ordering", &left)),
    };
    Ok(types::Value::Bool(test(ordering)))
}

/// Whether a string is a slug: `[a-z0-9]+(-[a-z0-9]+)*`. (Wrapper over the lowered `lang_is_slug`.)
pub fn is_slug(s: &str) -> bool {
    lang_is_slug(&s.to_string())
}

/// The number of extended grapheme clusters of a string (UAX #29): the characters a reader sees.
/// (TEMPLATE platform primitive: the native `lang_graphemes_ascii` covers ASCII only.)
pub fn graphemes(s: &str) -> i64 {
    use unicode_segmentation::UnicodeSegmentation;
    s.graphemes(true).count() as i64
}

/// The text of a string literal operand of ancestor_of: the object type or the field it names. Any other operand is an error.
/// (Wrapper over the lowered `lang_literal_text`.)
pub fn literal_text(expr: &types::Expr) -> Result<String, String> {
    lang_literal_text(expr)
}

/// Whether a string is exactly one emoji grapheme: a keycap, a flag, a subdivision tag sequence, or ZWJ-joined parts.
/// (TEMPLATE platform primitive: no native def exists for is_emoji.)
pub fn is_emoji(s: &str) -> bool {
    use unicode_segmentation::UnicodeSegmentation;
    let mut segments = s.graphemes(true);
    match (segments.next(), segments.next()) {
        (Some(grapheme), None) => is_emoji_grapheme(grapheme),
        _ => false,
    }
}

fn is_emoji_grapheme(grapheme: &str) -> bool {
    let chars: Vec<char> = grapheme.chars().collect();
    let regional = |c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c);
    let keycap_base = |c: char| matches!(c, '0'..='9' | '#' | '*');
    let keycap = match chars.as_slice() {
        [k, '\u{20E3}'] | [k, '\u{FE0F}', '\u{20E3}'] => keycap_base(*k),
        _ => false,
    };
    if keycap || (chars.len() == 2 && regional(chars[0]) && regional(chars[1])) {
        return true;
    }
    if chars.len() >= 3
        && chars[0] == '\u{1F3F4}'
        && chars[chars.len() - 1] == '\u{E007F}'
        && chars[1..chars.len() - 1]
            .iter()
            .all(|c| ('\u{E0020}'..='\u{E007E}').contains(c))
    {
        return true;
    }
    grapheme.split('\u{200D}').all(|part| {
        let p: Vec<char> = part.chars().collect();
        let Some((&base, rest)) = p.split_first() else {
            return false;
        };
        if !emoji_char(base) || regional(base) || keycap_base(base) {
            return false;
        }
        let modifier = matches!(
            rest.first(), Some(&m) if emoji_modifier(m) && emoji_modifier_base(base)
        );
        let tail = if modifier { &rest[1..] } else { rest };
        let vs16 = matches!(tail, ['\u{FE0F}']);
        (tail.is_empty() || vs16) && (emoji_presentation(base) || modifier || vs16)
    })
}

/// Whether a scalar has Emoji=Yes.
fn emoji_char(c: char) -> bool {
    use unicode_properties::emoji::{EmojiStatus, UnicodeEmoji};
    !matches!(
        c.emoji_status(),
        EmojiStatus::NonEmoji | EmojiStatus::NonEmojiButEmojiComponent
    )
}

/// Whether a scalar has Emoji_Presentation=Yes.
fn emoji_presentation(c: char) -> bool {
    use unicode_properties::emoji::{EmojiStatus, UnicodeEmoji};
    matches!(
        c.emoji_status(),
        EmojiStatus::EmojiPresentation
            | EmojiStatus::EmojiPresentationAndModifierBase
            | EmojiStatus::EmojiPresentationAndEmojiComponent
            | EmojiStatus::EmojiPresentationAndModifierAndEmojiComponent
    )
}

/// Whether a scalar has Emoji_Modifier=Yes (the skin tones).
fn emoji_modifier(c: char) -> bool {
    use unicode_properties::emoji::{EmojiStatus, UnicodeEmoji};
    matches!(
        c.emoji_status(),
        EmojiStatus::EmojiPresentationAndModifierAndEmojiComponent
    )
}

/// Whether a scalar has Emoji_Modifier_Base=Yes.
fn emoji_modifier_base(c: char) -> bool {
    use unicode_properties::emoji::{EmojiStatus, UnicodeEmoji};
    matches!(
        c.emoji_status(),
        EmojiStatus::EmojiModifierBase | EmojiStatus::EmojiPresentationAndModifierBase
    )
}

/// The largest magnitude of an integer of checked arithmetic, 2^53-1: what Rust and JavaScript both hold exactly.
const SAFE_INT: i64 = 9007199254740991;

/// An operand of checked arithmetic: within ±(2^53-1), or the error `integer-overflow`.
fn safe(value: i64) -> Result<i64, EvalError> {
    if (-SAFE_INT..=SAFE_INT).contains(&value) {
        Ok(value)
    } else {
        Err(EvalError("integer-overflow".to_string()))
    }
}

/// The result of checked arithmetic: an `i64` operation that did not overflow and lies within ±(2^53-1), or the error `integer-overflow`. Never wrapped or saturated.
fn checked(value: Option<i64>) -> Result<i64, EvalError> {
    match value {
        Some(value) => safe(value),
        None => Err(EvalError("integer-overflow".to_string())),
    }
}

/// The longest string `concat` builds, in bytes of UTF-8.
const MAX_TEXT_BYTES: usize = 4096;

fn expect(shape: Shape, allowed: &[Shape], what: &str) -> Result<(), String> {
    if shape == Shape::Any || allowed.contains(&shape) {
        Ok(())
    } else {
        Err(format!("{what} does not accept a {shape:?} operand"))
    }
}

fn attribute_shape(
    env: &dyn TypeEnv,
    through: Option<&str>,
    scope: &types::Scope,
    name: &str,
) -> Result<Shape, String> {
    match system_attribute_shape(scope, name) {
        Some(shape) => Ok(shape),
        None => env.field_shape(through, name),
    }
}
""".strip("\n")


def gen_rust(prog, lang, maps, concrete_texts, refusals, spec_hash=DEFAULT_SPEC_HASH):
    gen = RsGen(prog, lang, maps)
    out = [_rs_header_text(spec_hash)]
    shape_variants = []
    for s in lang["shapes"]:
        doc = f"The shape `{s}`."
        if s == lang["any_shape"]:
            doc += " Null, and what the check cannot pin down."
        shape_variants.append(f"    /// {doc}\n    {js_pass.pascal(s)},")
    traits = RS_TRAITS.replace("__SHAPE_VARIANTS__", "\n".join(shape_variants))
    out.append(traits)
    out.append(gen.gen_parser())
    # kind generated from lang_value_kind arms
    kind_lines = ["/// The kind of a value, as evaluation errors name it. (Generated from the native `lang_value_kind` arms.)",
                  "fn kind(value: &types::Value) -> &'static str {",
                  "    match value {"]
    # WG-6926 fix (generic): pattern payload suffix only for variants that
    # carry fields (Value::Null is a unit variant in the declared types).
    _value_cases = {c["native"]: c for c in prog.match_cases(("adt", "strata.types.Value", ()))}
    def _value_pat(variant):
        return "(_)" if _value_cases.get(variant, {}).get("fields") else ""
    for variant, kname in maps["value_kind"].items():
        kind_lines.append(f"        types::Value::{variant}{_value_pat(variant)} => {_rs_str(kname)},")
    kind_lines.append("    }\n}")
    out.append("\n".join(kind_lines))
    helpers = RS_HELPERS
    scope_words = "\n".join(
        f"        types::Scope::{js_pass.pascal(s['value'])} => {_rs_str(s['name'])},"
        for s in gen.record_scopes)
    helpers = helpers.replace("__SCOPE_WORDS__", scope_words)
    out.append(helpers)
    out.append(gen.gen_eval())
    out.append("""/// Evaluates to a definite truth value: only `true` passes.
pub fn holds(expr: &types::Expr, env: &dyn Env) -> Result<bool, EvalError> {
    Ok(eval(expr, env)? == types::Value::Bool(true))
}""")
    # shape_of_value generated from lang_check Lit arm
    sov = ["fn shape_of_value(value: &types::Value) -> Shape {",
           "    match value {"]
    for variant, shape in maps["value_shape"].items():
        sov.append(f"        types::Value::{variant}{_value_pat(variant)} => Shape::{js_pass.pascal(shape)},")
    sov.append("    }\n}")
    out.append("\n".join(sov))
    out.append(gen_system_attribute_shape_rs(gen))
    out.append(gen.gen_check())
    out.append("// --- Concrete helpers lowered from the native lang_* defs (G1c conventions) ---")
    for name in prog.order:
        if not name.startswith("lang_"):
            continue
        if name in concrete_texts:
            out.append(concrete_texts[name])
        else:
            out.append(fe._stub(prog, name, refusals.get(name, "refused"), pub=False))
    return "\n\n".join(x.strip("\n") for x in out if x.strip()) + "\n"


def gen_system_attribute_shape_rs(gen):
    groups = []
    for s in gen.record_scopes:
        key = tuple(s["attributes"])
        for g in groups:
            if g[0] == key:
                g[1].append(s["value"])
                break
        else:
            groups.append((key, [s["value"]]))
    L = ["/// The shape of a system attribute the scope declares, `None` for any other name.",
         "/// (Generated from the SpecLanguage record scopes.)",
         "fn system_attribute_shape(scope: &types::Scope, name: &str) -> Option<Shape> {",
         "    match scope {"]
    for attrs, values in groups:
        # WG-6926 fix (generic): scopes sharing one attribute set are one
        # or-pattern arm; emitting one `=> match name {` per scope value
        # nested the matches and left delimiters unclosed.
        pattern = " | ".join(f"types::Scope::{js_pass.pascal(v)}" for v in values)
        L.append(f"        {pattern} => match name {{")
        for aname, shape in attrs:
            L.append(f"            {_rs_str(aname)} => Some(Shape::{js_pass.pascal(shape)}),")
        L.append("            _ => None,")
        L.append("        },")
    L.append("    }")
    L.append("}")
    return "\n".join(L)


# ---------------------------------------------------------------------------
# Oracle census (the only place oracle files are read).
# ---------------------------------------------------------------------------

def _pub_items(text):
    return [(m.group(1), m.group(2)) for m in
            re.finditer(r"(?m)^pub (fn|enum|struct|trait|const) (\w+)", text)]


def _private_items(text):
    fns = re.findall(r"(?m)^fn (\w+)", text)
    types_ = [m.group(2) for m in re.finditer(r"(?m)^(struct|enum) (\w+)", text)]
    return fns, types_


def _trait_methods(text):
    out = {}
    for m in re.finditer(r"(?m)^pub trait (\w+) \{", text):
        start = m.end()
        depth = 1
        i = start
        while i < len(text) and depth:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
            i += 1
        body = text[start:i - 1]
        methods = {}
        for mm in re.finditer(r"fn (\w+)\s*\((.*?)\)\s*(?:->\s*([^{;]+?))?\s*(?:;|\{)", body, re.S):
            params = " ".join(mm.group(2).split())
            ret = " ".join((mm.group(3) or "").split())
            methods[mm.group(1)] = f"({params}) -> {ret}"
        out[m.group(1)] = methods
    return out


def _norm_ws(s):
    return " ".join(str(s).split()).replace(" ,", ",").replace("( ", "(").replace(" )", ")")


def census_oracles(rust_text, js_text, rust_oracle_text=None, js_oracle_text=None):
    """Verification-only census vs the specc oracle texts (never an emission
    input). Oracle texts are supplied by the caller when wanted; without
    them the census is skipped (the driver never emits census files)."""
    lines = []
    if rust_oracle_text is None or js_oracle_text is None:
        return ["oracle census skipped: no oracle texts supplied"]
    rust_oracle = rust_oracle_text
    js_oracle = js_oracle_text
    # Rust public surface
    o_items = _pub_items(rust_oracle)
    n_items = _pub_items(rust_text)
    o_names = [n for _k, n in o_items]
    n_names = [n for _k, n in n_items]
    lines.append(f"Rust oracle pub items ({len(o_names)}): {', '.join(o_names)}")
    lines.append(f"Rust emitted pub items ({len(n_names)}): {', '.join(n_names)}")
    lines.append(f"Rust missing pub: {[n for n in o_names if n not in n_names] or 'none'}")
    lines.append(f"Rust extra pub: {[n for n in n_names if n not in o_names] or 'none'}")
    o_sigs, _ = fe.parse_oracle_signatures(rust_oracle)
    n_sigs, _ = fe.parse_oracle_signatures(rust_text)
    sig_match = sig_diff = 0
    for name in o_names:
        if name not in o_sigs:
            continue
        if name not in n_sigs:
            lines.append(f"Rust sig {name}: MISSING in emission")
            sig_diff += 1
            continue
        o_params = [(t, b) for _pn, t, b in o_sigs[name][1]]
        n_params = [(t, b) for _pn, t, b in n_sigs[name][1]]
        same = o_params == n_params and o_sigs[name][2] == n_sigs[name][2]
        lines.append(f"Rust sig {name}: {'MATCH' if same else 'DIFFER'} "
                     f"(oracle ret {o_sigs[name][2]} / ours {n_sigs[name][2]})")
        sig_match += same
        sig_diff += (not same)
    lines.append(f"Rust signatures: match {sig_match}, differ {sig_diff}")
    o_traits = _trait_methods(rust_oracle)
    n_traits = _trait_methods(rust_text)
    for tname, methods in o_traits.items():
        ours = n_traits.get(tname, {})
        for mname, msig in methods.items():
            same = _norm_ws(ours.get(mname, "")) == _norm_ws(msig)
            lines.append(f"Rust trait method {tname}::{mname}: {'MATCH' if same else 'DIFFER'}")
            if not same:
                lines.append(f"    oracle: {msig}")
                lines.append(f"    ours:   {ours.get(mname)}")
    o_fns, o_types = _private_items(rust_oracle)
    n_fns, n_types = _private_items(rust_text)
    lines.append(f"Rust oracle private fns ({len(o_fns)}): {', '.join(o_fns)}")
    lines.append(f"Rust emitted private fns ({len(n_fns)}): {', '.join(n_fns)}")
    lines.append(f"Rust oracle private types: {o_types}; ours: {n_types}")
    lines.append(f"Rust private missing vs oracle: {[n for n in o_fns if n not in n_fns] or 'none'}")
    lines.append(f"Rust private extra vs oracle: {len([n for n in n_fns if n not in o_fns])} "
                 f"({', '.join(n for n in n_fns if n not in o_fns)})")
    # body categories (pub items)
    lines.append("Rust pub body categories:")
    cats = {
        "Shape": "GENERATED-FROM-SPECLANGUAGE (shapes list)",
        "EvalError": "TEMPLATE (fixed error type)",
        "Record": "TEMPLATE (trait surface)",
        "Env": "TEMPLATE (trait surface)",
        "TypeEnv": "TEMPLATE (trait surface)",
        "parse": "TEMPLATE generated from SpecLanguage operators/scopes (parser skeleton + per-level/per-primary generation)",
        "is_slug": "LOWERED-WRAPPER over concrete lang_is_slug",
        "graphemes": "TEMPLATE platform primitive (unicode_segmentation; native lang_graphemes_ascii is ASCII-scoped)",
        "literal_text": "LOWERED-WRAPPER over concrete lang_literal_text",
        "is_emoji": "TEMPLATE platform primitive (no native def)",
        "eval": "TEMPLATE generated per operator from SpecLanguage + native lang_eval_inner arm semantics (trait env)",
        "holds": "TEMPLATE (2-line composition over eval)",
        "check": "TEMPLATE generated per operator from SpecLanguage + native lang_check arm semantics (trait env)",
    }
    for n in o_names:
        lines.append(f"  {n}: {cats.get(n, '?')}")
    lines.append("Rust Display for types::Expr: TEMPLATE glue over lowered lang_print")
    # JS surface
    def js_exports(t):
        return [m.group(2) for m in re.finditer(r"(?m)^export (function|class|const) (\w+)", t)]

    def js_params(t, name):
        m = re.search(r"(?m)^export function " + re.escape(name) + r"\(([^)]*)\)", t)
        return m.group(1).strip() if m else None

    jo = js_exports(js_oracle)
    jn = js_exports(js_text)
    lines.append(f"\nJS oracle exports ({len(jo)}): {', '.join(jo)}")
    lines.append(f"JS emitted exports ({len(jn)}): {', '.join(jn)}")
    lines.append(f"JS missing exports: {[n for n in jo if n not in jn] or 'none'}")
    lines.append(f"JS extra exports: {[n for n in jn if n not in jo] or 'none'}")
    for name in jo:
        if name.startswith("class") or name in ("ParseError", "EvalError", "CheckError", "FieldError", "SHAPES"):
            continue
        op_, np_ = js_params(js_oracle, name), js_params(js_text, name)
        lines.append(f"JS params {name}: oracle ({op_}) / ours ({np_}) {'MATCH' if op_ == np_ else 'DIFFER'}")
    jo_priv = re.findall(r"(?m)^function (\w+)", js_oracle)
    jn_priv = re.findall(r"(?m)^function (\w+)", js_text)
    lines.append(f"JS oracle private functions ({len(jo_priv)}): {', '.join(jo_priv)}")
    lines.append(f"JS emitted private functions ({len(jn_priv)}): {', '.join(jn_priv)}")
    lines.append(f"JS private missing vs oracle: {[n for n in jo_priv if n not in jn_priv] or 'none'}")
    lines.append("JS pub body categories:")
    jcats = {
        "ParseError": "TEMPLATE (error class)", "EvalError": "TEMPLATE (error class)",
        "CheckError": "TEMPLATE (error class)", "FieldError": "TEMPLATE (error class)",
        "SHAPES": "GENERATED-FROM-SPECLANGUAGE (shapes list)",
        "parse": "TEMPLATE generated from SpecLanguage operators/scopes",
        "print": "LOWERED-WRAPPER over concrete langPrint (lowered lang_print)",
        "isSlug": "LOWERED-WRAPPER over concrete langIsSlug",
        "isEmoji": "TEMPLATE platform primitive (Intl.Segmenter + Unicode regex properties; no native def)",
        "evaluate": "TEMPLATE generated per operator (trait env)",
        "holds": "TEMPLATE (composition over evaluate)",
        "check": "TEMPLATE generated per operator (trait env)",
    }
    for n in jo:
        lines.append(f"  {n}: {jcats.get(n, '?')}")
    return lines


# ---------------------------------------------------------------------------
# Main.
# ---------------------------------------------------------------------------

def generate(spec_dir, types_rs_text, spec_hash=DEFAULT_SPEC_HASH):
    """-> (rust_text, js_text, rust_refusals, js_refused).

    `types_rs_text` is the generated types.rs text (the driver passes the
    types area's in-memory output; the prototype read a sibling
    types.rs.txt file). The oracle census (census_oracles) is
    verification-only and is not run here.
    """
    spec_dir = Path(spec_dir)
    prog = fe.Programme((spec_dir / "15-functions.nl").read_text(encoding="utf-8"),
                        (spec_dir / "01-types.nl").read_text(encoding="utf-8"),
                        types_rs_text, None)
    lang = load_language((spec_dir / "12-boundarydata.nl").read_text(encoding="utf-8"))
    maps = extract_maps(prog)
    lang_names = [n for n in prog.order if n.startswith("lang_")]
    rule_names = [n for n in prog.order if n.startswith("rule_")]

    # Rust concrete lowering (bridges cleared so recursive lang_* calls stay local)
    saved_bridges = fe.BRIDGES
    fe.BRIDGES = {}
    renderer = fe.Renderer(prog)
    concrete_texts, refusals = {}, {}
    for name in lang_names:
        try:
            concrete_texts[name] = fe.render_function(prog, renderer, name, pub=False)
        except Exception as ex:
            refusals[name] = f"{type(ex).__name__}: {ex}"
    fe.BRIDGES = saved_bridges

    # JS concrete lowering
    js_renderer = js_pass.JsRenderer(prog)
    js_results = {}
    for name in lang_names:
        if name in JS_LOWERED_EXCLUDE:
            continue
        try:
            js_results[name] = js_renderer.render_function(name, prog.defs[name])
        except Exception as ex:
            js_results[name] = ex
    js_lowered_ok = [n for n in lang_names if n not in JS_LOWERED_EXCLUDE
                     and not isinstance(js_results.get(n), Exception)]

    rust_text = gen_rust(prog, lang, maps, concrete_texts, refusals, spec_hash=spec_hash)
    js_text = js_pass.gen_js(prog, lang, maps, js_lowered_ok, js_results, spec_hash=spec_hash)
    return rust_text, js_text, refusals, {n: str(v) for n, v in js_results.items() if isinstance(v, Exception)}


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--spec-hash", default=DEFAULT_SPEC_HASH)
    ap.add_argument("--spec-dir", default=None)
    ap.add_argument("--types-rs", default=None, help="path to a generated types.rs text")
    ap.add_argument("--out-dir", default=".")
    args = ap.parse_args(argv)
    if args.spec_dir is None:
        args.spec_dir = str(Path(__file__).resolve().parents[3] / "spec")
    if not args.types_rs:
        ap.error("--types-rs is required (or use regenerate.py)")
    out_dir = Path(args.out_dir)
    rust_text, js_text, refusals, js_refused = generate(
        args.spec_dir, Path(args.types_rs).read_text(encoding="utf-8"), spec_hash=spec_hash)
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "tenant_rule_language.rs.txt").write_text(rust_text, encoding="utf-8", newline="\n")
    (out_dir / "tenant-rule-language.js.txt").write_text(js_text, encoding="utf-8", newline="\n")
    print(f"wrote tenant_rule_language.rs.txt ({len(rust_text)} bytes), "
          f"tenant-rule-language.js.txt ({len(js_text)} bytes)")
    print(f"Rust refusals: {refusals or 'none'}; JS refusals: {js_refused or 'none'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
