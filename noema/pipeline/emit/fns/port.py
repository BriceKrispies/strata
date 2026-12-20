"""Port of specc's `function/mod.rs` (WG-4934): the functions of a specification compiled into the
`functions` module of the pure crate, as `compile(spec, false)` (no examples: the model crate keeps
its tests apart) and `emit.rs` write it.

Pipeline, as in specc: the specification's functions are named and signed, parsed, checked for
cycles, typed (`typing_`), checked for structural recursion (`recursion`), generated once to find
which can fault, and then generated for good (`rustgen`) and assembled with the `support` module.
`regenerate.py` runs rustfmt over the text, as `emit::rust_file` does after prettyplease.
"""

import re

from ..web_e2e import codetext
from . import recursion, rustgen, syntax, typing_
from .rustgen import Gen, bridge_name, separate_items, type_path
from .rustlit import lit_str
from .typing_ import Checker, Refusal, Sig, Ty, invalid, ty_of_text

MODULE = "functions"

SUMMARY = " The functions of the specification of %s: pure functions of their arguments."
OVERFLOW = (" Integer arithmetic is checked: an overflow or a division by zero is a `Fault`, never a panic or a "
            "wrapped value. A function that can fault returns `Result<R, Fault>`, or `Result<R, Failure<E>>` "
            "when it also declares the errors `E`.")

ALLOWED_LINTS = """#![allow(
clippy::ptr_arg,
clippy::bool_comparison,
clippy::collapsible_else_if,
clippy::if_same_then_else,
clippy::match_like_matches_macro,
clippy::needless_bool,
clippy::nonminimal_bool,
clippy::redundant_clone,
clippy::single_match,
clippy::unnecessary_fold,
clippy::float_cmp,
clippy::unit_arg,
clippy::unit_cmp,
clippy::let_unit_value,
clippy::unused_unit
)]"""

FAULT_ITEMS = """/// An integer overflow or a division by zero, which Exegra's evaluation reports as an
/// evaluation error; or a value the generated types cannot hold where Exegra passes
/// it on: an integer out of the range of the type it is converted to, a value that
/// breaks the constraints of the id it is built as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
/// The operator: `+`, `-`, `*`, `/` or `%`; `as` for an integer conversion,
/// `new` for a constrained id built from a value.
pub op: &'static str,
}

impl std::fmt::Display for Fault {
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
match self.op {
"as" => write!(f, "an integer out of the range of the type it is converted to"),
"new" => write!(f, "a value that breaks the constraints of the id it is built as"),
op => write!(f, "integer overflow or division by zero in {op}"),
}
}
}"""

FAILURE_ITEM = """/// A failure of a function that declares errors and can fault.
#[derive(Debug, Clone, PartialEq)]
pub enum Failure<E> {
/// One of the function's declared errors.
Error(E),
/// An integer overflow or a division by zero.
Fault(Fault),
}"""


def clean(text):
    return " ".join(text.split()).replace("```", "` ` `").replace("~~~", "~ ~ ~")


class Doc:
    """render::Doc: paragraphs of one line each, written as `///` lines."""

    def __init__(self, text):
        self.blocks = []
        self.paragraph(text)

    def paragraph(self, text):
        line = clean(text)
        if line:
            self.blocks.append([line])
        return self

    def text(self):
        lines = []
        for i, block in enumerate(self.blocks):
            if i > 0:
                lines.append("")
            lines.extend(" " + l for l in block)
        if not lines:
            lines.append(" Generated from the specification.")
        return "\n".join("///" + l for l in lines)


def diag(f, r):
    return (r.code, f, "function %s: %s." % (f, r.message))


def signature(spec, f):
    names = []
    params = []
    for pname, ptype in f.params:
        if not syntax.is_bindable_name(pname):
            raise invalid("the parameter %s is not a plain name" % _debug(pname))
        if pname in names:
            raise invalid("the parameter %s is named twice" % pname)
        names.append(pname)
        try:
            t = ty_of_text(spec, ptype)
        except Refusal as r:
            raise Refusal(r.code, "parameter %s: %s" % (pname, r.message))
        params.append((pname, t))
    for lname, _ in f.lets:
        if not syntax.is_bindable_name(lname) or lname in names:
            raise invalid("the let %s is not a plain name, or names a parameter or an earlier let" % _debug(lname))
        names.append(lname)
    if f.returns is None:
        raise invalid("it states no return type")
    try:
        returns = ty_of_text(spec, f.returns)
    except Refusal as r:
        raise Refusal(r.code, "the return type: %s" % r.message)
    errors = None
    if f.errors is not None:
        try:
            t = ty_of_text(spec, f.errors)
        except Refusal:
            t = None
        if t is None or t.k != "Union":
            raise invalid("its errors, %s, is not a union type" % f.errors)
        errors = t.a[0]
    return Sig(f.id, params, returns, errors, False)


def _debug(s):
    return lit_str(s)


def parse(f):
    lets = []
    for lname, expr in f.lets:
        try:
            e = syntax.parse(expr)
        except syntax.SyntaxError_ as err:
            raise invalid("let %s does not parse: %s (at %s)" % (lname, err.message, err.pos))
        lets.append([lname, e])
    if f.body is None:
        raise invalid("it has no body")
    try:
        body = syntax.parse(f.body)
    except syntax.SyntaxError_ as err:
        raise invalid("the body does not parse: %s (at %s)" % (err.message, err.pos))
    return lets, body


def cycles(calls, order):
    def reach(frm):
        seen = set()
        stack = list(calls.get(frm, []))
        while stack:
            n = stack.pop()
            if n not in seen:
                seen.add(n)
                stack.extend(calls.get(n, []))
        return seen

    reached = {i: reach(i) for i in order}
    done = set()
    out = []
    for i in order:
        if i in done or i not in reached[i]:
            continue
        for o in order:
            if i in reached[o] and o in reached[i]:
                done.add(o)
        out.append(i)
    return out


class Typed:
    def __init__(self, lets, body, called):
        self.lets = lets
        self.body = body
        self.arith = False
        self.calls = called


class Analysis:
    def __init__(self, reserved, sigs, typed, bridges):
        self.reserved = reserved
        self.sigs = sigs
        self.typed = typed
        self.bridges = bridges


class Refused(Exception):
    def __init__(self, diags):
        Exception.__init__(self, diags)
        self.diags = diags


def analyse(spec):
    diags = []
    if any(m == MODULE for m in spec.language_module_names()):
        diags.append(("specc.function-unsupported", spec.functions[0].id if spec.functions else "",
                      "a language becomes the module `%s`, which holds the functions." % MODULE))
    reserved = {}
    sigs = {}
    order = [f.id for f in spec.functions]
    for f in spec.functions:
        try:
            rust = codetext.snake(f.id)
        except ValueError as e:
            diags.append(("specc.name-invalid", f.id, "the function id cannot become a Rust name: %s." % e))
        else:
            if rust in reserved:
                diags.append(("specc.name-collision", f.id,
                              "the functions %s and %s both become the Rust function `%s`." % (reserved[rust], f.id, rust)))
            reserved[rust] = f.id
        try:
            sigs[f.id] = signature(spec, f)
        except Refusal as r:
            diags.append(diag(f.id, r))
    if diags:
        raise Refused(diags)
    typed = {}
    calls = {}
    for f in spec.functions:
        try:
            lets, body = parse(f)
        except Refusal as r:
            diags.append(diag(f.id, r))
            continue
        called = []
        for _, e in lets:
            syntax.called(e, called)
        syntax.called(body, called)
        calls[f.id] = list(called)
        typed[f.id] = Typed(lets, body, called)
    others = {i: [c for c in called if c != i] for i, called in calls.items()}
    for i in cycles(others, order):
        diags.append(diag(i, invalid(
            "it calls itself through other functions; the call graph must be acyclic, but for a function that "
            "calls itself on a strict sub-value of a union parameter, so that every function is total")))
    if diags:
        raise Refused(diags)
    bridges = []
    for f in spec.functions:
        t = typed[f.id]
        checker = Checker(spec, sigs, sigs[f.id])
        try:
            checker.function(t.lets, t.body)
        except Refusal as r:
            diags.append(diag(f.id, r))
            continue
        t.arith = checker.arith
        for b in checker.bridges:
            if b not in bridges:
                bridges.append(b)
    if diags:
        raise Refused(diags)
    for f in spec.functions:
        t = typed[f.id]
        if f.id not in t.calls:
            continue
        problem = recursion.self_recursion(sigs[f.id], t.lets, t.body)
        if problem is not None:
            diags.append(diag(f.id, invalid(
                "it calls itself; a function may call itself only on a strict sub-value of a union parameter "
                "(structural recursion), but %s" % problem)))
    if diags:
        raise Refused(diags)
    names = set(reserved.keys())
    converting = []
    for f in spec.functions:
        t = typed[f.id]
        gen = Gen(spec, sigs, sigs[f.id], set(names))
        try:
            gen.function("", t.lets, t.body)
        except Refusal:
            continue
        if gen.faults():
            converting.append(f.id)
    for i in converting:
        typed[i].arith = True
    while True:
        changed = False
        for i in order:
            t = typed[i]
            can = t.arith or any(c in sigs and sigs[c].faultable for c in t.calls)
            if can and not sigs[i].faultable:
                sigs[i].faultable = True
                changed = True
        if not changed:
            break
    return Analysis(reserved, sigs, typed, bridges)


def function_doc(f, sig):
    doc = Doc(f.description if f.description is not None else "")
    if f.description is None:
        doc.paragraph("Function `%s`." % f.id)
    origin = "Specification function `%s`" % f.id
    if sig.errors is None and not sig.faultable:
        origin += "."
    elif sig.errors is not None and not sig.faultable:
        origin += "; fails with `%s`." % sig.errors
    elif sig.errors is None:
        origin += "; an integer overflow, a division by zero or a failed conversion is a `Fault`."
    else:
        origin += ("; fails with `%s` (`Failure::Error`), and an integer overflow, a division by zero or a failed "
                   "conversion is `Failure::Fault`." % sig.errors)
    doc.paragraph(origin)
    return doc.text()


def compile_(spec):
    """The text of the module body (everything after the file header); raises `Refused`."""
    if not spec.functions:
        return ""
    a = analyse(spec)
    reserved = set(a.reserved.keys())
    items = []
    helpers = set()
    diags = []
    for f in spec.functions:
        t = a.typed[f.id]
        sig = a.sigs[f.id]
        gen = Gen(spec, a.sigs, sig, set(reserved))
        try:
            item = gen.function(function_doc(f, sig), t.lets, t.body)
        except Refusal as r:
            diags.append(diag(f.id, r))
            continue
        items.append(item)
        helpers |= gen.helpers
    if diags:
        raise Refused(diags)
    return assemble(spec, a.sigs, items, helpers, a.bridges)


def assemble(spec, sigs, items, helpers, bridges):
    faults = any(s.faultable for s in sigs.values())
    failures = any(s.faultable and s.errors is not None for s in sigs.values())
    fault_items = ""
    if faults:
        fault_items = FAULT_ITEMS + ("\n\n" + FAILURE_ITEM if failures else "")
    support_items = [rustgen.helper(h) for h in sorted(helpers)]
    records_done = set()
    for b in bridges:
        lang = next((l for l in spec.languages if l["id"] == b.language), None)
        if lang is None:
            continue
        bridge = spec.bridge(b.language)
        if not bridge:
            continue
        if b.language not in records_done:
            records_done.add(b.language)
            support_items.append(bridge.record_impl())
        name = bridge_name(b.eval, b.lookup, b.language, b.env)
        env = type_path(b.env)
        support_items.append(bridge.eval_fn(name, env, b.lookup) if b.eval else bridge.check_fn(name, env))
    out = []
    out.append("//!" + (SUMMARY % spec.system_name))
    out.append("//!")
    out.append("//!" + OVERFLOW)
    out.append(ALLOWED_LINTS)
    body = "\n".join(items)
    if re.search(r"\btypes::", body):
        out.append("use crate::types;")
    if fault_items:
        out.append(fault_items)
    out.append("\n\n".join(items))
    if support_items:
        uses = "use crate::types;\n\n" if bridges else ""
        out.append("/// What the functions share: list helpers and the bridges to the languages.\nmod support {\n"
                   + uses + "\n\n".join(support_items) + "\n}")
    return "\n\n".join(out) + "\n"


def emit(spec, header):
    """The whole file text (unformatted: rustfmt is run by the caller); `(text, refusals)`."""
    try:
        body = compile_(spec)
    except Refused as r:
        return "", {e: m for _c, e, m in r.diags}
    from .pp import rsparse, rsprint
    laid_out = rsprint.unparse(rsparse.parse_file(body))
    return header + "\n" + separate_items(laid_out), {}
