"""The JavaScript twin of a language: a port of `emit_js` of
`crates/spec-compiler/src/language.rs` (with `resolve`, the `Plan` it emits from, and the fixed
texts of `language_js_text.rs`, kept in `web_language_text.py`).

Not ported: the cross-checks `resolve` makes of a language against its types (`LANGUAGE_INVALID`
and `LANGUAGE_UNSUPPORTED` refusals about the shape of the operators). They are `check`'s work and
fire only on a malformed language; a language that would trip one is refused here only where the
plan could not be built at all.
"""

import re

from . import codetext, web_language_text as jt
from .web_ir import key, member, parse_type, sq, wire_name
from .web_rules import Unsupported, pattern_fails, to_js as pattern_to_js

LANGUAGE_INVALID = "specc.language-invalid"
LANGUAGE_UNSUPPORTED = "specc.language-unsupported"
LANGUAGE_JS_UNSUPPORTED = "specc.language-js-unsupported"
LANGUAGE_JS_NAME = "specc.language-js-name"

SAFE_INT = 9007199254740991

# The primitive catalogue of `language.rs` (`PRIMITIVES`): name, Prim, arity (int or 'list'), forms, nulls, scope, kernel.
PRIMITIVES = [
    ('eq', 'Eq', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Cmp(CmpOp::Eq) -> compare'),
    ('ne', 'Ne', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Cmp(CmpOp::Ne) -> compare'),
    ('lt', 'Lt', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Cmp(CmpOp::Lt) -> compare'),
    ('le', 'Le', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Cmp(CmpOp::Le) -> compare'),
    ('gt', 'Gt', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Cmp(CmpOp::Gt) -> compare'),
    ('ge', 'Ge', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Cmp(CmpOp::Ge) -> compare'),
    ('and3', 'And3', 'list', ('keyword-infix',), 'kleene-and', None, 'crates/kernel/src/expr.rs: eval, Expr::And -> tri_and'),
    ('or3', 'Or3', 'list', ('keyword-infix',), 'kleene-or', None, 'crates/kernel/src/expr.rs: eval, Expr::Or -> tri_or'),
    ('not3', 'Not3', 1, ('prefix-word',), 'kleene-not', None, 'crates/kernel/src/expr.rs: eval, Expr::Not'),
    ('in-list', 'InList', 2, ('keyword-infix', 'infix'), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::In'),
    ('is-null', 'IsNull', 1, ('call',), 'total', None, 'crates/kernel/src/expr.rs: eval, Expr::IsNull'),
    ('len', 'Len', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Len'),
    ('lower', 'Lower', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Lower'),
    ('contains', 'Contains', 2, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Contains'),
    ('starts-with', 'StartsWith', 2, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::StartsWith'),
    ('is-slug', 'IsSlug', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::IsSlug -> is_slug'),
    ('graphemes', 'Graphemes', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Graphemes -> graphemes'),
    ('is-emoji', 'IsEmoji', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::IsEmoji -> is_emoji'),
    ('ancestor-of', 'AncestorOf', 4, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::AncestorOf'),
    ('if', 'If', 3, ('call',), 'null-is-false', None, 'crates/kernel/src/expr.rs: eval, Expr::If'),
    ('has-role', 'HasRole', 0, ('scope',), 'total', 'role-test', 'crates/kernel/src/expr.rs: eval, Expr::HasRole; crates/substrate/src/syntax.rs: primary, "has_role"'),
    ('now', 'Now', 0, ('scope',), 'total', 'constant', 'crates/kernel/src/expr.rs: eval, Expr::Now'),
    ('principal', 'Principal', 0, ('scope',), 'total', 'constant', 'crates/kernel/src/expr.rs: eval, Expr::Principal'),
    ('param', 'Param', 0, ('scope',), 'total', 'param', 'crates/kernel/src/expr.rs: eval, Expr::Param'),
    ('var', 'Var', 0, ('scope',), 'total', 'record-scope', 'crates/kernel/src/expr.rs: eval, Expr::Var -> attribute'),
    ('through', 'Through', 0, ('scope',), 'total', 'record-scope', 'crates/kernel/src/expr.rs: eval, Expr::Through'),
    ('literal', 'Literal', 0, ('literal',), 'total', None, 'crates/kernel/src/expr.rs: eval, Expr::Lit; write_value; crates/substrate/src/syntax.rs: tokenize, primary'),
    ('list-literal', 'ListLiteral', 0, ('literal',), 'total', None, 'crates/kernel/src/expr.rs: eval, Expr::Lit(Value::List); crates/substrate/src/syntax.rs: primary, "["'),
    ('add-checked', 'AddChecked', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Arith(ArithOp::Add) -> checked'),
    ('sub-checked', 'SubChecked', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Arith(ArithOp::Sub) -> checked'),
    ('mul-checked', 'MulChecked', 2, ('infix',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Arith(ArithOp::Mul) -> checked'),
    ('time-difference', 'TimeDifference', 2, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::MsBetween -> checked'),
    ('days-ms', 'DaysMs', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Duration(DurationUnit::Days) -> checked'),
    ('hours-ms', 'HoursMs', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Duration(DurationUnit::Hours) -> checked'),
    ('minutes-ms', 'MinutesMs', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Duration(DurationUnit::Minutes) -> checked'),
    ('concat-checked', 'ConcatChecked', 2, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Concat'),
    ('to-text', 'ToText', 1, ('call',), 'propagate', None, 'crates/kernel/src/expr.rs: eval, Expr::Text'),
]

PRIM_INFO = {p[0]: p for p in PRIMITIVES}
CHECKED_INT = {"AddChecked", "SubChecked", "MulChecked", "TimeDifference", "DaysMs", "HoursMs", "MinutesMs"}
CHECKED_IN_TURN = {"Not3", "IsNull", "Len", "Lower", "StartsWith", "IsSlug", "Graphemes", "IsEmoji",
                   "AddChecked", "SubChecked", "MulChecked", "TimeDifference", "DaysMs", "HoursMs",
                   "MinutesMs", "ConcatChecked", "ToText"}
# (form, the kind a value of it is called by evaluation errors)
LITERAL_FORMS = {"null": "null", "bool": "bool", "int": "int", "string": "string",
                 "time": "timestamp", "ref": "reference", "list": "list"}


class Info:
    def __init__(self, row):
        self.name, self.prim, self.arity, self.forms, self.nulls, self.scope, self.kernel = row


def variant_wire_name(name, case):
    """`ir::variant_wire_name`."""
    if not case:
        return name
    spaced = []
    for i, c in enumerate(name):
        if i > 0 and c.isascii() and c.isupper():
            prev = name[i - 1]
            nxt = name[i + 1] if i + 1 < len(name) else ""
            lower_to_upper = (prev.isascii() and prev.islower()) or (prev.isascii() and prev.isdigit())
            acronym_end = prev.isascii() and prev.isupper() and nxt.isascii() and nxt.islower()
            if lower_to_upper or acronym_end:
                spaced.append(" ")
        spaced.append(c)
    words = [w.lower() for w in re.split(r"[\s_-]+", "".join(spaced)) if w]
    if case == "snake_case":
        return "_".join(words)
    if case == "kebab-case":
        return "-".join(words)
    if case == "PascalCase":
        return "".join(w[:1].upper() + w[1:] for w in words)
    if case == "camelCase":
        return words[0] + "".join(w[:1].upper() + w[1:] for w in words[1:]) if words else ""
    return name


def type_meta(note):
    """The `encoding` and `constraints` a type's doc note states."""
    meta = {"encoding": {}, "constraints": {}}
    if not note:
        return meta
    head = note.split("; name:")[0]
    for seg in head.split("; "):
        for k in ("encoding", "constraints"):
            if seg.startswith(k + " "):
                for m in re.finditer(r"(\w+)=(.*?)(?= \w+=|$)", seg[len(k) + 1:]):
                    meta[k][m.group(1)] = m.group(2)
    return meta


class Decl:
    """A `TypeDecl`: the model's type with the encoding and constraints of its note."""

    def __init__(self, d, meta):
        self.d = d
        self.id = d["id"]
        self.kind = d["kind"]
        self.variants = [Variant(v) for v in d.get("variants", [])]
        self.values = d.get("values") or []
        self.tag = meta["encoding"].get("tag", "external")
        self.variant_case = meta["encoding"].get("variantCase")
        self.constraints = meta["constraints"]

    def unit_values(self):
        if self.kind == "enum":
            return list(self.values)
        if self.kind == "union" and all(not v.fields for v in self.variants):
            return [v.name for v in self.variants]
        return None


class Variant:
    def __init__(self, v):
        self.name = v["name"]
        self.newtype = bool(v.get("newtype"))
        self.tuple = bool(v.get("tuple"))
        self.fields = [Field(f) for f in v.get("fields", [])]


class Field:
    def __init__(self, f):
        self.name = f["name"]
        self.type_name = f["type"]
        self.optional = bool(f.get("optional"))


class Form:
    def __init__(self, kind, token=None, symbol=False, precedence=0, assoc=None, form=None):
        self.kind = kind  # binary | prefix | call | literal | scope
        self.token = token
        self.symbol = symbol
        self.precedence = precedence
        self.assoc = assoc
        self.form = form


class Op:
    def __init__(self, op, info, variant, case, exprs, form):
        self.op = op
        self.operands = [[x["shape"]] if "shape" in x else list(x["shapes"]) for x in op.get("operands", [])]
        self.info = info
        self.variant = variant
        self.case = case  # (index, value) or None
        self.exprs = exprs
        self.form = form

    def token(self):
        f = self.form
        if f.kind in ("binary", "prefix", "call"):
            return f.token
        if f.kind == "literal":
            return f.form
        return f.token or ""

    def others(self):
        n = len(self.variant.fields)
        return [i for i in range(n) if i not in self.exprs and not (self.case and self.case[0] == i)]


class Refused(Exception):
    def __init__(self, diagnostics):
        self.diagnostics = diagnostics


def js(s):
    return sq(s)


def tpl(s):
    return s.replace("\\", "\\\\").replace("`", "\\`").replace("${", "\\${")


def indent(lines, n):
    pad = "  " * n
    return [f"{pad}{l}" for l in lines]


def _is_word(token):
    return bool(token) and (token[0].isascii() and (token[0].isalpha() or token[0] == "_")) and all(
        c.isascii() and (c.isalnum() or c == "_") for c in token)


def _operand_ref(result):
    if result and result.startswith("operand:") and result[8:].isdigit():
        return int(result[8:])
    return None


class Plan:
    def __init__(self, spec, notes, lang):
        self.spec = spec
        self.notes = notes
        self.lang = lang
        self._decls = {}
        self.id = lang["id"]
        self.any_shape = lang.get("anyShape")
        self.shapes = lang.get("shapes", [])
        self.ast = self.decl(lang.get("ast"))
        self.values = self.decl(lang.get("values"))
        self.ops = []
        self.record_scopes = []
        self.scope_enum = None
        self.value_forms = []
        self.value_shapes = []
        self._field_case = None
        self.resolve()

    # -- types ---------------------------------------------------------------------
    def decl(self, id_):
        if id_ is None:
            return None
        if id_ not in self._decls:
            d = self.spec.type_decl(id_)
            if d is None:
                return None
            self._decls[id_] = Decl(d, type_meta(self.notes.get(codetext.pascal(id_))))
        return self._decls[id_]

    # -- resolve ---------------------------------------------------------------------
    def resolve(self):
        lang = self.lang
        out = []

        def err(code, message):
            out.append((code, self.id, message))
        for what, d, name in (("ast", self.ast, lang.get("ast")), ("values", self.values, lang.get("values"))):
            if d is None or d.kind != "union":
                err(LANGUAGE_INVALID, f"the {what} type {name} is not a declared union.")
        if out:
            raise Refused(out)
        ast_variants = self.ast.variants
        value_variants = self.values.variants
        for s in lang.get("scopes", []):
            if s["kind"] == "record-scope":
                if s.get("value") is not None:
                    self.record_scopes.append(Scope(s["name"], s["value"],
                                                    [(a["name"], a["shape"]) for a in s.get("attributes", [])]))
                else:
                    err(LANGUAGE_UNSUPPORTED, f"the record scope {s['name']} states no value of the AST's scope field; specc reads record scopes through that field.")
        for op in lang.get("operators", []):
            name = op["name"]
            row = PRIM_INFO.get(op.get("primitive"))
            if row is None:
                err(LANGUAGE_INVALID, f"operator {name} names no primitive of the catalogue ({op.get('primitive')!r}).")
                continue
            info = Info(row)
            variant = next((v for v in ast_variants if v.name == op.get("variant")), None)
            if variant is None:
                err(LANGUAGE_INVALID, f"operator {name} names no variant of {self.ast.id}.")
                continue
            syntax = op.get("syntax") or {}
            form_name = syntax.get("form")
            if form_name not in info.forms:
                err(LANGUAGE_INVALID, f"operator {name} is written in form {form_name!r}; its primitive takes {list(info.forms)!r}.")
                continue
            token = syntax.get("token")
            if form_name in ("infix", "keyword-infix"):
                assoc = {"left": "left", "right": "right", "none": "none", "n-ary": "nary", "nary": "nary"}.get(syntax.get("assoc"))
                form = Form("binary", token, form_name == "infix", syntax.get("precedence") or 0, assoc)
            elif form_name == "prefix-word":
                form = Form("prefix", token, precedence=syntax.get("precedence") or 0)
            elif form_name == "call":
                form = Form("call", token)
            elif form_name == "literal":
                form = Form("literal", form=token)
            else:
                form = Form("scope", token)
            ast_ref = ("declared", self.ast.id)
            case = None
            if op.get("case"):
                idx = next((i for i, f in enumerate(variant.fields) if f.name == op["case"]["field"]), None)
                if idx is None:
                    err(LANGUAGE_INVALID, f"operator {name} splits {variant.name} on {op['case']['field']}, which it does not have.")
                    continue
                case = (idx, op["case"]["value"])
            exprs, others = [], []
            for i, f in enumerate(variant.fields):
                if case and case[0] == i:
                    continue
                t = parse_type(f.type_name)
                if t == ast_ref or t == ("list", ast_ref):
                    exprs.append(i)
                else:
                    others.append(i)
            if info.prim in ("Var", "Through"):
                t = parse_type(variant.fields[others[0]].type_name) if others else None
                if t and t[0] == "declared":
                    d = self.decl(t[1])
                    if d is not None and d.unit_values() is not None:
                        self.scope_enum = d
            if form.kind == "literal":
                value_name = case[1] if case else ""
                form_token = token or ""
                self.value_forms.append((value_name, form_token))
                self.value_shapes.append((value_name, op.get("result") or ""))
            self.ops.append(Op(op, info, variant, case, exprs, form))
        if out:
            raise Refused(out)

    # -- names and values --------------------------------------------------------------
    def jfield_case(self):
        if self._field_case is None:
            self._field_case = self.spec.type_cases().get(self.ast.id, "kebab-case")
        return self._field_case

    def tag_of(self, variant):
        return variant_wire_name(variant.name, self.ast.variant_case)

    def vtag(self, form):
        name = next((v for v, f in self.value_forms if f == form), "")
        return variant_wire_name(name, self.values.variant_case)

    def jt(self, form):
        return js(self.vtag(form))

    def jval(self, form, payload):
        return f"{{ {key(self.vtag(form))}: {payload} }}"

    def subst(self, text):
        return (text.replace("@NULL@", self.jt("null")).replace("@BOOL@", self.jt("bool"))
                .replace("@LIST@", self.jt("list")).replace("@K_BOOL@", key(self.vtag("bool")))
                .replace("@M_BOOL@", member(self.vtag("bool"))))

    @staticmethod
    def enum_wire(decl, value):
        if decl is not None and decl.kind == "union":
            return variant_wire_name(value, decl.variant_case)
        return value

    def case_js(self, op):
        i, value = op.case
        t = parse_type(op.variant.fields[i].type_name)
        decl = self.decl(t[1]) if t[0] == "declared" else None
        return js(self.enum_wire(decl, value))

    def scope_js(self, value):
        return js(self.enum_wire(self.scope_enum, value))

    def bind_js(self, variant):
        if not variant.fields:
            return None
        if variant.newtype:
            return "const v0 = p;"
        if variant.tuple:
            return f"const [{', '.join(f'v{i}' for i in range(len(variant.fields)))}] = p;"
        case = self.jfield_case()
        parts = [f"v{i} = p{member(wire_name(case, f.name))}" for i, f in enumerate(variant.fields)]
        return f"const {', '.join(parts)};"

    def construct_js(self, variant, values):
        tag = key(self.tag_of(variant))
        if not variant.fields:
            return js(self.tag_of(variant))
        if variant.newtype:
            return f"{{ {tag}: {values[0]} }}"
        if variant.tuple:
            return f"{{ {tag}: [{', '.join(values)}] }}"
        case = self.jfield_case()
        fields = []
        for f, value in zip(variant.fields, values):
            name = wire_name(case, f.name)
            k = key(name)
            fields.append(k if (value == name and k == name) else f"{k}: {value}")
        return f"{{ {tag}: {{ {', '.join(fields)} }} }}"

    def construct_op_js(self, op, operands):
        it = iter(operands)
        values = []
        for i in range(len(op.variant.fields)):
            if op.case and op.case[0] == i:
                values.append(self.case_js(op))
            else:
                values.append(next(it, ""))
        return self.construct_js(op.variant, values)

    def literal_variant(self):
        return next((o.variant for o in self.ops if o.form.kind == "literal"), None)

    def literal_js(self, value):
        v = self.literal_variant()
        return self.construct_js(v, [value]) if v is not None else "undefined"

    def has_form(self, form):
        return any(f == form for _, f in self.value_forms)

    def payload_ref(self, form):
        name = next((n for n, f in self.value_forms if f == form), None)
        if name is None:
            return None
        vv = next((v for v in self.values.variants if v.name == name), None)
        if vv is None or not vv.fields:
            return None
        return parse_type(vv.fields[0].type_name)

    def payload(self, form):
        """The payload builtin of a literal form's value variant (an unconstrained id wraps one)."""
        t = self.payload_ref(form)
        if t is None:
            return None
        if t[0] == "builtin":
            return t[1]
        if t[0] == "declared":
            d = self.decl(t[1])
            if d is not None and d.kind == "id" and not d.constraints:
                return d.d.get("repr")
        return None

    def text_decl(self, variant, i):
        t = parse_type(variant.fields[i].type_name)
        return self.decl(t[1]) if t[0] == "declared" else None

    def uses(self, p):
        return any(o.info.prim == p for o in self.ops)

    def by_variant(self):
        return [(v, [o for o in self.ops if o.variant.name == v.name]) for v in self.ast.variants]

    def text_check_js(self, variant, i, name):
        decl = self.text_decl(variant, i)
        if decl is None:
            return []
        c = decl.constraints

        def violation(constraint):
            return f"throw new ParseError({js(f'a value of type {decl.id} breaks its {constraint} constraint')});"
        out = []
        if c.get("minLength", "").isdigit():
            out.append(f"if (codePointCount({name}) < {int(c['minLength'])}) {violation('minLength')}")
        if c.get("maxLength", "").isdigit():
            out.append(f"if (codePointCount({name}) > {int(c['maxLength'])}) {violation('maxLength')}")
        if c.get("pattern") is not None:
            try:
                fails = pattern_fails(c["pattern"], name)
                out.append(f"if ({fails}) {violation('pattern')}")
            except Unsupported:
                pass
        return out

    def js_problems(self):
        out = []
        unions = [self.ast, self.values]
        if self.scope_enum is not None:
            unions.append(self.scope_enum)
        for o in self.ops:
            if o.case:
                t = parse_type(o.variant.fields[o.case[0]].type_name)
                if t[0] == "declared" and self.decl(t[1]) is not None:
                    unions.append(self.decl(t[1]))
        seen = set()
        for d in unions:
            if d.id in seen:
                continue
            seen.add(d.id)
            if d.kind == "union" and d.tag != "external":
                out.append((LANGUAGE_JS_UNSUPPORTED, self.id,
                            f"the union {d.id} is not externally tagged; the JavaScript module reads externally tagged unions."))
        for o in self.ops:
            for i in range(len(o.variant.fields)):
                d = self.text_decl(o.variant, i)
                if d is None:
                    continue
                p = d.constraints.get("pattern")
                if p is not None:
                    try:
                        pattern_to_js(p)
                    except Unsupported as reason:
                        out.append((LANGUAGE_JS_UNSUPPORTED, self.id,
                                    f"the pattern of {d.id} uses {reason}, which JavaScript cannot read as the server does, so the JavaScript parser could not refuse what the server refuses."))
        dd = []
        for d in out:
            if not dd or dd[-1] != d:
                dd.append(d)
        return dd

    def reads_records_js(self):
        return bool(self.record_scopes) and (self.uses("Var") or self.uses("Through"))

    def has_minus(self):
        return any(o.form.kind == "binary" and o.form.symbol and o.form.token.startswith("-") for o in self.ops)

    # -- operator docs, symbols, levels ---------------------------------------------------------
    def operator_docs(self):
        out = []
        for o in self.ops:
            f = o.form
            if f.kind == "binary":
                assoc = {"left": "left", "right": "right", "none": "non-associative", "nary": "n-ary"}[f.assoc]
                form = f"{'infix' if f.symbol else 'keyword-infix'} `{f.token}`, precedence {f.precedence}, {assoc}"
            elif f.kind == "prefix":
                form = f"prefix `{f.token}`, precedence {f.precedence}"
            elif f.kind == "call":
                form = f"call `{f.token}(...)`"
            elif f.kind == "literal":
                form = f"{f.form} literal"
            elif f.token is not None:
                form = f"scope `{f.token}`"
            else:
                form = "record scope read"
            out.append(f"`{o.op['name']}`: {form}; primitive `{o.info.name}`, nulls `{o.info.nulls}`; pinned to `{o.info.kernel}`.")
        return out

    def symbol_table(self):
        symbols = []
        for o in self.ops:
            if o.form.kind == "binary" and o.form.symbol and o.form.token not in symbols:
                symbols.append(o.form.token)
        symbols.extend(["(", ")", "[", "]", ",", "."])
        return sorted(symbols, key=lambda s: -len(s))  # stable, like sort_by_key(Reverse)

    def levels(self):
        levels = {}
        for o in self.ops:
            if o.form.kind in ("binary", "prefix"):
                levels.setdefault(o.form.precedence, []).append(o)
        return sorted(levels.items())

    def top_level(self):
        return "primary" if not self.levels() else "level_0"


class Scope:
    def __init__(self, name, value, attributes):
        self.name = name
        self.value = value
        self.attributes = attributes


class Emitter(Plan):
    """`Plan::emit_js` and the walks it is made of."""

    # -- the parser ---------------------------------------------------------------------
    def level_fns_js(self):
        levels = self.levels()
        out = []
        for k, (precedence, ops) in enumerate(levels):
            this = f"level_{k}"
            nxt = f"level_{k + 1}" if k + 1 < len(levels) else "primary"

            def matcher(symbol, token):
                return f"this.sym({js(token)})" if symbol else f"this.word({js(token)})"
            lines = [f"  /** Precedence {precedence}. */", f"  {this}() {{"]
            for o in ops:
                if o.form.kind == "prefix":
                    built = self.construct_op_js(o, [f"this.{this}()"])
                    lines.append(f"    if ({matcher(False, o.form.token)}) {{")
                    lines.append(f"      return {built};")
                    lines.append("    }")
            binaries = [o for o in ops if o.form.kind == "binary"]
            assoc = binaries[0].form.assoc if binaries else None

            def binary(o, right):
                return (matcher(o.form.symbol, o.form.token),
                        self.construct_op_js(o, ["left", right]))
            if assoc is None:
                lines.append(f"    return this.{nxt}();")
            elif assoc == "nary":
                o = binaries[0]
                built = self.construct_op_js(o, ["items"])
                lines.append(f"    const items = [this.{nxt}()];")
                lines.append(f"    while ({matcher(o.form.symbol, o.form.token)}) {{")
                lines.append(f"      items.push(this.{nxt}());")
                lines.append("    }")
                lines.append(f"    return items.length === 1 ? items[0] : {built};")
            elif assoc in ("none", "right"):
                right = this if assoc == "right" else nxt
                lines.append(f"    const left = this.{nxt}();")
                for o in binaries:
                    m, built = binary(o, f"this.{right}()")
                    lines.append(f"    if ({m}) {{")
                    lines.append(f"      return {built};")
                    lines.append("    }")
                lines.append("    return left;")
            else:
                lines.append(f"    let left = this.{nxt}();")
                lines.append("    for (;;) {")
                for o in binaries:
                    m, built = binary(o, f"this.{nxt}()")
                    lines.append(f"      if ({m}) {{")
                    lines.append(f"        left = {built};")
                    lines.append("        continue;")
                    lines.append("      }")
                lines.append("      return left;")
                lines.append("    }")
            lines.append("  }")
            out.append("\n".join(lines))
        return out

    def primary_js(self):
        top = self.top_level()
        l = ["  primary() {", "    const token = this.next();"]
        if self.has_form("int"):
            l.append("    if (token !== undefined && token.kind === 'int') {")
            l.append(f"      return {self.literal_js(self.jval('int', 'token.value'))};")
            l.append("    }")
        if self.has_form("string"):
            l.append("    if (token !== undefined && token.kind === 'str') {")
            l.append(f"      return {self.literal_js(self.jval('string', 'token.value'))};")
            l.append("    }")
        l.append("    if (token !== undefined && token.kind === 'sym' && token.value === '(') {")
        l.append(f"      const inner = this.{top}();")
        l.append("      this.expect(')');")
        l.append("      return inner;")
        l.append("    }")
        variant = self.literal_variant()
        if self.has_form("list") and variant is not None:
            if variant.newtype:
                payload = "payload"
            else:
                payload = f"payload{member(wire_name(self.jfield_case(), variant.fields[0].name))}"
            l.append("    if (token !== undefined && token.kind === 'sym' && token.value === '[') {")
            l.append("      const items = [];")
            l.append("      while (!this.sym(']')) {")
            l.append("        if (items.length > 0) this.expect(',');")
            l.append("        const item = this.primary();")
            l.append("        const [tag, payload] = parts(item);")
            l.append(f"        if (tag === {js(self.tag_of(variant))}) items.push({payload});")
            l.append("        else throw new ParseError(`a list holds literals only, found ${print(item)}`);")
            l.append("      }")
            l.append(f"      return {self.literal_js(self.jval('list', 'items'))};")
            l.append("    }")
        arms = []
        if self.has_form("bool"):
            arms.append("case 'true':")
            arms.append(f"  return {self.literal_js(self.jval('bool', 'true'))};")
            arms.append("case 'false':")
            arms.append(f"  return {self.literal_js(self.jval('bool', 'false'))};")
        if self.has_form("null"):
            arms.append("case 'null':")
            arms.append(f"  return {self.literal_js(self.jt('null'))};")
        for o in self.ops:
            if o.form.kind != "scope":
                continue
            t = o.form.token
            p = o.info.prim
            if p in ("Now", "Principal") and t is not None:
                arms.append(f"case {js(t)}:")
                arms.append(f"  return {self.construct_op_js(o, [])};")
            elif p == "Param" and t is not None:
                arms.append(f"case {js(t)}: {{")
                arms.append("  this.expect('.');")
                checks = self.text_check_js(o.variant, 0, "argument")
                if not checks:
                    arms.append(f"  return {self.construct_op_js(o, ['this.ident()'])};")
                else:
                    arms.append("  const argument = this.ident();")
                    arms.extend(f"  {c}" for c in checks)
                    arms.append(f"  return {self.construct_op_js(o, ['argument'])};")
                arms.append("}")
            elif p == "HasRole" and t is not None:
                arms.append(f"case {js(t)}: {{")
                arms.append("  this.expect('(');")
                arms.append("  const argument = this.ident();")
                arms.extend(f"  {c}" for c in self.text_check_js(o.variant, 0, "argument"))
                arms.append("  this.expect(')');")
                arms.append(f"  return {self.construct_op_js(o, ['argument'])};")
                arms.append("}")
        var = next((o for o in self.ops if o.info.prim == "Var"), None)
        through = next((o for o in self.ops if o.info.prim == "Through"), None)
        if var is not None or through is not None:
            for i, s in enumerate(self.record_scopes):
                last = i + 1 == len(self.record_scopes)
                arms.append(f"case {js(s.name)}:{' {' if last else ''}")
            arms.append("  this.expect('.');")
            arms.append("  const which = RECORD_SCOPES[name];")
            arms.append("  const attribute = this.ident();")
            through_built = (self.construct_js(through.variant, ["which", "attribute", "this.ident()"])
                             if through is not None else None)
            var_built = (self.construct_js(var.variant, ["which", "attribute"]) if var is not None else None)
            if var_built is not None and through_built is not None:
                arms.append("  if (this.sym('.')) {")
                arms.append(f"    return {through_built};")
                arms.append("  }")
                arms.append(f"  return {var_built};")
            elif var_built is not None:
                arms.append(f"  return {var_built};")
            elif through_built is not None:
                arms.append("  this.expect('.');")
                arms.append(f"  return {through_built};")
            arms.append("}")
        if self.has_form("time"):
            def lit(v):
                return self.literal_js(self.jval("time", v))
            if self.payload("time") == "u64":
                arms.append("case 'time': {")
                arms.append("  const id = this.intArg();")
                arms.append("  if (id < 0) throw new ParseError('a time is not negative');")
                arms.append(f"  return {lit('id')};")
                arms.append("}")
            else:
                arms.append("case 'time':")
                arms.append(f"  return {lit('this.intArg()')};")
        if self.has_form("ref"):
            def lit(v):
                return self.literal_js(self.jval("ref", v))
            if self.payload("ref") == "i64":
                arms.append("case 'ref':")
                arms.append(f"  return {lit('this.intArg()')};")
            else:
                arms.append("case 'ref': {")
                arms.append("  const id = this.intArg();")
                arms.append("  if (id < 0) throw new ParseError('a record id is not negative');")
                arms.append(f"  return {lit('id')};")
                arms.append("}")
        for o in self.ops:
            if o.form.kind != "call":
                continue
            n = len(o.exprs)
            names = [f"a{i}" for i in range(n)]
            arms.append(f"case {js(o.form.token)}: {{")
            arms.append(f"  const [{', '.join(names)}] = this.args({n});")
            arms.append(f"  return {self.construct_op_js(o, names)};")
            arms.append("}")
        l.append("    if (token !== undefined && token.kind === 'ident') {")
        l.append("      const name = token.value;")
        l.append("      switch (name) {")
        l.extend(f"        {a}" for a in arms)
        l.append("        default:")
        l.append("          throw new ParseError(`unknown name ${debugText(name)}`);")
        l.append("      }")
        l.append("    }")
        l.append("    throw new ParseError(`unexpected ${debugOption(token)}`);")
        l.append("  }")
        return "\n".join(l)

    def parser_consts_js(self):
        symbols = self.symbol_table()
        longest = max((len(s) for s in symbols), default=1)
        lines = [f"const SYMBOLS = [{', '.join(js(s) for s in symbols)}];", f"const LONGEST_SYMBOL = {longest};"]
        if self.has_minus():
            words = [js(o.form.token) for o in self.ops
                     if (o.form.kind == "binary" and not o.form.symbol) or o.form.kind == "prefix"]
            lines.append("/** The words that are operators: a `-` after one is the sign of a literal. */")
            lines.append(f"const WORD_OPERATORS = [{', '.join(words)}];")
        if self.reads_records_js():
            scopes = [f"{js(s.name)}: {self.scope_js(s.value)}" for s in self.record_scopes]
            lines.append("/** The record scopes by the word that names them. */")
            lines.append(f"const RECORD_SCOPES = {{ {', '.join(scopes)} }};")
        return "\n".join(lines)

    # -- the walks -----------------------------------------------------------------------------
    def literal_text_js(self):
        v = self.literal_variant()
        lit = js(self.tag_of(v)) if v is not None else ""
        text = self.jt("string")
        return ("/**\n * The text of a string literal operand of ancestorOf: the object type or the field it names (WG-5510).\n"
                " * @param {any} node\n * @returns {string}\n */\nfunction literalText(node, Failure) {\n"
                "  const [tag, p] = parts(node);\n"
                f"  if (tag === {lit}) {{\n    const [kind, value] = parts(p);\n    if (kind === {text}) return value;\n  }}\n"
                "  throw new Failure('ancestor_of takes a string literal here');\n}")

    def walk_js(self, head, body):
        lines = list(head)
        lines.append("  const [tag, p] = parts(expr);")
        lines.append("  switch (tag) {")
        for variant, ops in self.by_variant():
            first = ops[0]
            lines.append(f"    case {js(self.tag_of(variant))}: {{")
            bind = self.bind_js(variant)
            if bind is not None:
                lines.append(f"      {bind}")
            if first.form.kind == "literal" or first.case is None:
                lines.extend(indent(body(first), 3))
            else:
                case = f"v{first.case[0]}"
                lines.append(f"      switch ({case}) {{")
                for o in ops:
                    inner = body(o)
                    if len(inner) == 1:
                        lines.append(f"        case {self.case_js(o)}:")
                        lines.extend(indent(inner, 5))
                    else:
                        lines.append(f"        case {self.case_js(o)}: {{")
                        lines.extend(indent(inner, 5))
                        lines.append("        }")
                lines.append("        default:")
                lines.append(f"          throw new TypeError(`unknown case ${{{case}}}`);")
                lines.append("      }")
            lines.append("    }")
        lines.append("    default:")
        lines.append("      throw new TypeError(`not an expression of the language: ${tag}`);")
        lines.append("  }")
        lines.append("}")
        return "\n".join(lines)

    def write_value_js(self):
        l = ["/**", " * A value in the authoring syntax.", " * @param {any} value", " * @returns {string}", " */",
             "function writeValue(value) {", "  const [tag, x] = parts(value);", "  switch (tag) {"]
        for name, form in self.value_forms:
            tag = js(variant_wire_name(name, self.values.variant_case))
            l.append(f"    case {tag}:")
            if form == "null":
                l.append("      return 'null';")
            elif form in ("bool", "int"):
                l.append("      return String(x);")
            elif form == "time":
                l.append("      return `time(${x})`;")
            elif form == "ref":
                l.append("      return `ref(${x})`;")
            elif form == "string":
                l.pop()
                l.append(f"    case {tag}: {{")
                l.append("      let out = \"'\";")
                l.append("      for (const c of x) {")
                l.append("        if (c === \"'\") out += \"\\\\'\";")
                l.append("        else if (c === '\\\\') out += '\\\\\\\\';")
                l.append("        else if (c === '\\n') out += '\\\\n';")
                l.append("        else out += c;")
                l.append("      }")
                l.append("      return `${out}'`;")
                l.append("    }")
            else:
                l.append("      return `[${x.map(writeValue).join(', ')}]`;")
        l.append("    default:")
        l.append("      throw new TypeError(`not a value of the language: ${tag}`);")
        l.append("  }")
        l.append("}")
        return "\n".join(l)

    def kind_js(self):
        l = ["/**", " * The kind of a value, as evaluation errors name it.", " * @param {any} value", " * @returns {string}", " */",
             "function kind(value) {", "  const tag = parts(value)[0];", "  switch (tag) {"]
        for name, form in self.value_forms:
            kind = LITERAL_FORMS.get(form, "")
            l.append(f"    case {js(variant_wire_name(name, self.values.variant_case))}:")
            l.append(f"      return {js(kind)};")
        l.append("    default:")
        l.append("      throw new TypeError(`not a value of the language: ${tag}`);")
        l.append("  }")
        l.append("}")
        return "\n".join(l)

    def order_js(self):
        l = ["/**", " * @param {any} left", " * @param {any} right", " * @param {(ordering: number) => boolean} test",
             " * @returns {any}", " */", "function order(left, right, test) {",
             f"  if (!comparable(left, right)) return {self.jt('null')};",
             "  const [tl, pl] = parts(left);", "  const [tr, pr] = parts(right);", "  let ordering;"]
        first = True
        for form in ("int", "time", "string"):
            if not self.has_form(form):
                continue
            tag = self.jt(form)
            compare = "compareText(pl, pr)" if form == "string" else "pl < pr ? -1 : pl > pr ? 1 : 0"
            l.append(f"  {'' if first else 'else '}if (tl === {tag} && tr === {tag}) ordering = {compare};")
            first = False
        l.append(f"  {'' if first else 'else '}throw typeError('ordering', left);")
        l.append(f"  return {self.jval('bool', 'test(ordering)')};")
        l.append("}")
        return "\n".join(l)

    def shape_of_value_js(self):
        l = ["/**", " * The shape of a literal value.", " * @param {any} value", " * @returns {string}", " */",
             "function shapeOfValue(value) {", "  const tag = parts(value)[0];", "  switch (tag) {"]
        for name, shape in self.value_shapes:
            l.append(f"    case {js(variant_wire_name(name, self.values.variant_case))}:")
            l.append(f"      return {js(shape)};")
        l.append("    default:")
        l.append("      throw new TypeError(`not a value of the language: ${tag}`);")
        l.append("  }")
        l.append("}")
        return "\n".join(l)

    def system_attribute_shape_js(self):
        l = ["/**", " * The shape of a system attribute the scope declares, null for any other name.", " * @param {string} scope",
             " * @param {string} name", " * @returns {string | null}", " */",
             "function systemAttributeShape(scope, name) {", "  switch (scope) {"]
        groups = []
        for s in self.record_scopes:
            for attrs, values in groups:
                if attrs == s.attributes:
                    values.append(s.value)
                    break
            else:
                groups.append((s.attributes, [s.value]))
        for attributes, values in groups:
            for v in values:
                l.append(f"    case {self.scope_js(v)}:")
            l.append("      switch (name) {")
            for name, shape in attributes:
                l.append(f"        case {js(name)}:")
                l.append(f"          return {js(shape)};")
            l.append("        default:")
            l.append("          return null;")
            l.append("      }")
        l.append("    default:")
        l.append("      return null;")
        l.append("  }")
        l.append("}")
        return "\n".join(l)

    # -- the operators ------------------------------------------------------------------------------
    def print_op_js(self, o):
        ex = [f"${{print(v{i})}}" for i in o.exprs]
        others = o.others()
        f = o.form
        if f.kind == "binary" and f.assoc == "nary":
            identity = js("true" if o.info.prim == "And3" else "false")
            return [f"return writeJoined(v{o.exprs[0]}, {js(f.token)}, {identity});"]
        if f.kind == "binary":
            text = f"`({ex[0]} {tpl(f.token)} {ex[1]})`"
        elif f.kind == "prefix":
            text = f"`{tpl(f.token)}({ex[0]})`"
        elif f.kind == "call":
            text = f"`{tpl(f.token)}({', '.join(ex)})`"
        elif f.kind == "literal":
            return ["return writeValue(v0);"]
        else:
            p = o.info.prim
            tok = f.token or ""
            if p == "Var":
                text = f"`${{SCOPE_WORDS[v{others[0]}]}}.${{v{others[1]}}}`"
            elif p == "Through":
                text = f"`${{SCOPE_WORDS[v{others[0]}]}}.${{v{others[1]}}}.${{v{others[2]}}}`"
            elif p == "Param":
                text = f"`{tpl(tok)}.${{v{others[0]}}}`"
            elif p == "HasRole":
                text = f"`{tpl(tok)}(${{v{others[0]}}})`"
            else:
                text = js(tok)
        return [f"return {text};"]

    def eval_op_js(self, o):
        def e(k):
            return f"v{o.exprs[k]}"
        others = [f"v{i}" for i in o.others()]
        label = js(o.token())
        null = self.jt("null")
        bool_, int_, str_, time, list_, ref = (self.jt("bool"), self.jt("int"), self.jt("string"),
                                              self.jt("time"), self.jt("list"), self.jt("ref"))

        def pair(l, r):
            return [f"const a = evaluate({l}, env);", f"const b = evaluate({r}, env);",
                    "const [ta, pa] = parts(a);", "const [tb, pb] = parts(b);"]

        def one(x):
            return [f"const a = evaluate({x}, env);", "const [t, x] = parts(a);"]
        p = o.info.prim
        if p in ("Literal", "ListLiteral"):
            return ["return v0;"]
        if p == "Var":
            return [f"return attribute(env.record({others[0]}), {others[0]}, {others[1]});"]
        if p == "Through":
            scope, field, target = others[0], others[1], others[2]
            return [f"const record = env.record({scope});",
                    f"if (record === null || record === undefined) return {null};",
                    f"const value = readField(record, {field});",
                    "const [t, x] = parts(value);",
                    f"if (t === {null}) return {null};",
                    f"if (t === {ref}) {{",
                    f"  const found = env.follow({scope}, {field}, x);",
                    f"  return found === null || found === undefined ? {null} : attribute(found, {scope}, {target});",
                    "}",
                    "throw typeError('following a reference', value);"]
        if p == "Param":
            return [f"const found = env.param({others[0]});",
                    f"return found === undefined || found === null ? {null} : found;"]
        if p == "Now":
            return [f"return {self.jval('time', 'env.now()')};"]
        if p == "Principal":
            return ["const id = env.principal();",
                    f"return id === null || id === undefined ? {null} : {self.jval('string', 'id')};"]
        if p == "HasRole":
            return [f"return {self.jval('bool', f'env.hasRole({others[0]})')};"]
        if p == "Not3":
            l = one(e(0))
            l.append(f"if (t === {bool_}) return {self.jval('bool', '!x')};")
            l.append(f"if (t === {null}) return {null};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p in ("And3", "Or3"):
            decisive = "true" if p == "Or3" else "false"
            return [f"return kleene({e(0)}, env, {decisive}, {label});"]
        if p in ("Eq", "Ne"):
            equal = "true" if p == "Eq" else "false"
            return [f"return equality(evaluate({e(0)}, env), evaluate({e(1)}, env), {equal});"]
        if p in ("Lt", "Le", "Gt", "Ge"):
            test = {"Lt": "o < 0", "Le": "o <= 0", "Gt": "o > 0"}.get(p, "o >= 0")
            return [f"return order(evaluate({e(0)}, env), evaluate({e(1)}, env), (o) => {test});"]
        if p == "InList":
            l = pair(e(0), e(1))
            l.append(f"if (ta === {null} || tb === {null}) return {null};")
            l.append(f"if (tb === {list_}) return {self.jval('bool', 'pb.some((/** @type {any} */ x) => valueEq(x, a))')};")
            l.append(f"throw typeError({label}, b);")
            return l
        if p == "IsNull":
            return [f"return {self.jval('bool', f'evaluate({e(0)}, env) === {null}')};"]
        if p == "Len":
            l = one(e(0))
            l.append(f"if (t === {null}) return {null};")
            l.append(f"if (t === {str_}) return {self.jval('int', 'codePointCount(x)')};")
            l.append(f"if (t === {list_}) return {self.jval('int', 'x.length')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "Lower":
            l = one(e(0))
            l.append(f"if (t === {null}) return {null};")
            l.append(f"if (t === {str_}) return {self.jval('string', 'x.toLowerCase()')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "Contains":
            l = pair(e(0), e(1))
            l.append(f"if (ta === {null} || tb === {null}) return {null};")
            l.append(f"if (ta === {str_} && tb === {str_}) return {self.jval('bool', 'pa.includes(pb)')};")
            l.append(f"if (ta === {list_}) return {self.jval('bool', 'pa.some((/** @type {any} */ x) => valueEq(x, b))')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "StartsWith":
            l = pair(e(0), e(1))
            l.append(f"if (ta === {null} || tb === {null}) return {null};")
            l.append(f"if (ta === {str_} && tb === {str_}) return {self.jval('bool', 'pa.startsWith(pb)')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "Graphemes":
            l = one(e(0))
            l.append(f"if (t === {null}) return {null};")
            l.append(f"if (t === {str_}) return {self.jval('int', 'graphemeCount(x)')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "AncestorOf":
            x, y, obj, via = e(0), e(1), e(2), e(3)
            return [f"const a = evaluate({x}, env);", f"const b = evaluate({y}, env);",
                    f"const object = literalText({obj}, EvalError);", f"const via = literalText({via}, EvalError);",
                    "const [ta, xa] = parts(a);", "const [tb, xb] = parts(b);",
                    f"if (ta === {null} || tb === {null}) return {null};",
                    f"if (ta !== {ref}) throw typeError({label}, a);",
                    f"if (tb !== {ref}) throw typeError({label}, b);",
                    f"return {self.jval('bool', 'env.ancestorOf(object, via, xa, xb)')};"]
        if p in ("IsEmoji", "IsSlug"):
            fn = "isEmoji" if p == "IsEmoji" else "isSlug"
            l = one(e(0))
            l.append(f"if (t === {null}) return {null};")
            l.append(f"if (t === {str_}) return {self.jval('bool', f'{fn}(x)')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "If":
            l = one(e(0))
            l.append(f"if (t === {bool_}) return x ? evaluate({e(1)}, env) : evaluate({e(2)}, env);")
            l.append(f"if (t === {null}) return evaluate({e(2)}, env);")
            l.append(f"throw typeError({label}, a);")
            return l
        if p in ("AddChecked", "SubChecked", "MulChecked"):
            op = {"AddChecked": "+", "SubChecked": "-"}.get(p, "*")
            l = pair(e(0), e(1))
            l.append(f"if (ta === {null} || tb === {null}) return {null};")
            l.append(f"if (ta === {int_} && tb === {int_}) return {self.jval('int', f'checked(safe(pa) {op} safe(pb))')};")
            if p != "MulChecked" and self.has_form("time"):
                l.append(f"if (ta === {time} && tb === {int_}) return {self.jval('time', f'checked(safe(pa) {op} safe(pb))')};")
                l.append(f"if (ta === {int_} || ta === {time}) throw typeError({label}, b);")
            else:
                l.append(f"if (ta === {int_}) throw typeError({label}, b);")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "TimeDifference":
            l = pair(e(0), e(1))
            l.append(f"if (ta === {null} || tb === {null}) return {null};")
            l.append(f"if (ta === {time} && tb === {time}) return {self.jval('int', 'checked(safe(pb) - safe(pa))')};")
            l.append(f"if (ta === {time}) throw typeError({label}, b);")
            l.append(f"throw typeError({label}, a);")
            return l
        if p in ("DaysMs", "HoursMs", "MinutesMs"):
            unit = {"DaysMs": 86400000, "HoursMs": 3600000}.get(p, 60000)
            l = one(e(0))
            l.append(f"if (t === {null}) return {null};")
            l.append(f"if (t === {int_}) return {self.jval('int', f'checked(safe(x) * {unit})')};")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "ConcatChecked":
            l = pair(e(0), e(1))
            l.append(f"if (ta === {null} || tb === {null}) return {null};")
            l.append(f"if (ta === {str_} && tb === {str_}) {{")
            l.append("  const joined = pa + pb;")
            l.append(f"  if (utf8Length(joined) > MAX_TEXT_BYTES) throw new EvalError({js('string-too-long')});")
            l.append(f"  return {self.jval('string', 'joined')};")
            l.append("}")
            l.append(f"if (ta === {str_}) throw typeError({label}, b);")
            l.append(f"throw typeError({label}, a);")
            return l
        if p == "ToText":
            l = one(e(0))
            l.append(f"if (t === {null}) return {null};")
            l.append(f"if (t === {str_}) return {self.jval('string', 'x')};")
            for form in ("bool", "int", "time", "ref"):
                if self.has_form(form):
                    l.append(f"if (t === {self.jt(form)}) return {self.jval('string', 'String(x)')};")
            covered = ("null", "string", "bool", "int", "time", "ref")
            if any(f not in covered for _, f in self.value_forms):
                l.append(f"throw typeError({label}, a);")
            else:
                l.append("throw new TypeError('not a value of the language');")
            return l
        raise AssertionError(p)

    def expect_js(self, shape, allowed, what, call):
        """`expectShape(...)` lines: a list of zero or one statement."""
        if self.any_shape in allowed:
            return [f"{shape};"] if call else []
        return [f"expectShape({shape}, [{', '.join(js(a) for a in allowed)}], {js(what)});"]

    def check_op_js(self, o):
        def e(k):
            return f"v{o.exprs[k]}"
        others = [f"v{i}" for i in o.others()]
        any_ = js(self.any_shape or "")
        token = o.token()
        operands = o.operands

        def result():
            return js(o.op.get("result") or "")
        p = o.info.prim
        if p in ("Literal", "ListLiteral"):
            return ["return shapeOfValue(v0);"]
        if p == "Var":
            return [f"return attributeShape(env, null, {others[0]}, {others[1]});"]
        if p == "Through":
            return [f"env.follow({others[1]});",
                    f"return attributeShape(env, {others[1]}, {others[0]}, {others[2]});"]
        if p == "Param":
            return [f"if (!env.hasParam({others[0]})) throw new CheckError(`undeclared parameter ${{{others[0]}}}`);",
                    f"return {result()};"]
        if p == "HasRole":
            return [f"if (!env.hasRole({others[0]})) throw new CheckError(`unknown role ${{{others[0]}}}`);",
                    f"return {result()};"]
        if p in ("Now", "Principal"):
            return [f"return {result()};"]
        if p in ("And3", "Or3"):
            l = [f"for (const item of {e(0)}) {{"]
            l.extend(f"  {x}" for x in self.expect_js("check(item, env)", operands[0], "and/or", True))
            l.append("}")
            l.append(f"return {result()};")
            return l
        if p in ("Eq", "Ne", "Lt", "Le", "Gt", "Ge"):
            l = [f"const left = check({e(0)}, env);", f"const right = check({e(1)}, env);",
                 f"if (left !== {any_} && right !== {any_} && left !== right) throw new CheckError(`cannot compare ${{shapeName(left)}} with ${{shapeName(right)}}`);"]
            l.extend(self.expect_js("left", operands[0], "ordering", False))
            l.extend(self.expect_js("right", operands[1], "ordering", False))
            l.append(f"return {result()};")
            return l
        if p == "AncestorOf":
            l = [f"const first = check({e(0)}, env);", f"const second = check({e(1)}, env);"]
            l.extend(self.expect_js("first", operands[0], token, False))
            l.extend(self.expect_js("second", operands[1], token, False))
            l.append(f"const object = literalText({e(2)}, CheckError);")
            l.append(f"const via = literalText({e(3)}, CheckError);")
            l.append("env.ancestorOf(object, via);")
            l.append(f"return {result()};")
            return l
        if p in ("InList", "Contains"):
            l = [f"const first = check({e(0)}, env);", f"const second = check({e(1)}, env);"]
            l.extend(self.expect_js("first", operands[0], token, False))
            l.extend(self.expect_js("second", operands[1], token, False))
            if p == "Contains":
                text = next((s for n, s in self.value_shapes
                             if any(w == n and f == "string" for w, f in self.value_forms)), "")
                l.append(f"if (first === {js(text)}) {{")
                l.extend(f"  {x}" for x in self.expect_js("second", [text], token, False))
                l.append("}")
            l.append(f"return {result()};")
            return l
        if p == "If":
            l = []
            l.extend(self.expect_js(f"check({e(0)}, env)", operands[0], token, True))
            l.append(f"const shapeThen = check({e(1)}, env);")
            l.append(f"const shapeOtherwise = check({e(2)}, env);")
            l.append(f"if (shapeThen !== {any_} && shapeOtherwise !== {any_} && shapeThen !== shapeOtherwise) throw new CheckError(`{tpl(token)} branches differ: ${{shapeName(shapeThen)}} and ${{shapeName(shapeOtherwise)}}`);")
            l.append(f"return shapeThen === {any_} ? shapeOtherwise : shapeThen;")
            return l
        ref = _operand_ref(o.op.get("result"))
        if ref is not None:
            l = []
            for k, operand in enumerate(operands[:len(o.exprs)]):
                l.append(f"const s{k} = check({e(k)}, env);")
                l.extend(self.expect_js(f"s{k}", operand, token, False))
            l.append(f"return s{ref - 1};")
            return l
        l = []
        for k, operand in enumerate(operands[:len(o.exprs)]):
            l.extend(self.expect_js(f"check({e(k)}, env)", operand, token, True))
        l.append(f"return {result()};")
        return l

    # -- the module ------------------------------------------------------------------------------------------
    def module_docs_js(self):
        note = codetext.js_comment_text
        lang = self.lang
        lines = ["// @ts-check",
                 f"// {note(lang['name'])} (`{note(lang['id'])}`): its parser, printer, static checker and evaluator, generated from the language entity and specc's primitive catalogue. This is the JavaScript twin of the Rust module `{codetext.snake(lang['id'])}`: the same operators, the same null handling, the same evaluation order and the same error words.",
                 "//"]
        if lang.get("description") is not None:
            lines.append(f"// {note(' '.join(lang['description'].split()))}")
            lines.append("//")
        lines.append(jt.J_DOCS)
        lines.append("//")
        lines.append("// Operators:")
        lines.append("//")
        lines.extend(f"// - {note(item)}" for item in self.operator_docs())
        return "\n".join(lines)

    def emit_js(self):
        b = [self.module_docs_js(), jt.J_CLASSES]
        b.append("/** The statically known shapes of expressions. */\nexport const SHAPES = [" + ", ".join(js(s) for s in self.shapes) + "];")
        names = [f"{js(s)}: {js(codetext.pascal(s))}" for s in self.shapes]
        b.append("/** The name of each shape as the checker's messages write it. */\nconst SHAPE_NAMES = { " + ", ".join(names) + " };")
        records = self.reads_records_js()
        if records:
            b.append(jt.J_RECORD_TYPEDEF)
        env = [jt.J_ENV_HEAD]
        type_env = [jt.J_TYPE_ENV_HEAD]
        if records:
            env.append(jt.J_ENV_RECORD)
            type_env.append(jt.J_TYPE_ENV_FIELD_SHAPE)
        if self.uses("Through"):
            env.append(jt.J_ENV_FOLLOW)
            type_env.append(jt.J_TYPE_ENV_FOLLOW)
        if self.uses("AncestorOf"):
            env.append(jt.J_ENV_ANCESTOR_OF)
            type_env.append(jt.J_TYPE_ENV_ANCESTOR_OF)
        if self.uses("Param"):
            env.append(jt.J_ENV_PARAM)
            type_env.append(jt.J_TYPE_ENV_HAS_PARAM)
        if self.uses("Now"):
            env.append(jt.J_ENV_NOW)
        if self.uses("Principal"):
            env.append(jt.J_ENV_PRINCIPAL)
        if self.uses("HasRole"):
            env.append(jt.J_ENV_HAS_ROLE)
            type_env.append(jt.J_TYPE_ENV_HAS_ROLE)
        env.append(" */")
        type_env.append(" */")
        b.append("\n".join(env))
        b.append("\n".join(type_env))
        b.append(jt.J_PARTS)
        b.append(jt.J_DEBUG)
        # Parser.
        b.append(jt.J_PARSER_DIVIDER)
        b.append(self.parser_consts_js())
        b.append(jt.J_CHAR_HELPERS)
        minus = self.has_minus()
        if minus:
            b.append(jt.J_ENDS_OPERAND)
        sign_test = " && !endsOperand(tokens[tokens.length - 1])" if minus else ""
        b.append(jt.J_TOKENIZE.replace("@SIGN_TEST@", sign_test))
        top = self.top_level()
        members = [jt.J_PARSER_HEAD, jt.J_PEEK, jt.J_NEXT]
        if any((o.form.kind == "binary" and not o.form.symbol) or o.form.kind == "prefix" for o in self.ops):
            members.append(jt.J_WORD)
        members.append(jt.J_SYM)
        members.append(jt.J_EXPECT)
        if any(o.info.prim in ("Var", "Through", "Param", "HasRole") for o in self.ops):
            members.append(jt.J_IDENT)
        if any(o.form.kind == "literal" and o.form.form in ("time", "ref") for o in self.ops):
            members.append(jt.J_INT_ARG)
        if any(o.form.kind == "call" for o in self.ops):
            members.append(jt.J_ARGS.replace("@TOP@", top))
        members.extend(self.level_fns_js())
        members.append(f"{self.primary_js()}\n}}")
        b.extend(members)
        b.append(jt.J_PARSE.replace("@TOP@", top))
        # Printer.
        b.append(jt.J_PRINTER_DIVIDER)
        if records:
            words = [f"{self.scope_js(s.value)}: {js(s.name)}" for s in self.record_scopes]
            b.append("/** The word of each record scope. */\nconst SCOPE_WORDS = { " + ", ".join(words) + " };")
        if self.literal_variant() is not None:
            b.append(self.write_value_js())
        if any(o.form.kind == "binary" and o.form.assoc == "nary" for o in self.ops):
            b.append(jt.J_WRITE_JOINED)
        b.append(self.walk_js(["/**", " * The authoring syntax: what `parse` reads back.", " * @param {any} expr",
                               " * @returns {string}", " */", "export function print(expr) {"], self.print_op_js))
        # Evaluator.
        b.append(jt.J_EVAL_DIVIDER)
        b.append(self.kind_js())
        b.append(jt.J_TYPE_ERROR)
        compares = ["Eq", "Ne", "Lt", "Le", "Gt", "Ge"]
        orders = ["Lt", "Le", "Gt", "Ge"]
        if any(self.uses(p) for p in compares + ["InList", "Contains"]):
            b.append(self.subst(jt.J_VALUE_EQ))
        if records:
            b.append(self.subst(jt.J_ATTRIBUTE))
        if self.uses("Through"):
            b.append(jt.J_READ_FIELD)
        if self.uses("And3") or self.uses("Or3"):
            b.append(self.subst(jt.J_KLEENE))
        if any(self.uses(p) for p in compares):
            b.append(self.subst(jt.J_COMPARABLE))
            b.append(self.subst(jt.J_EQUALITY))
        if any(self.uses(p) for p in orders):
            b.append(jt.J_COMPARE_TEXT)
            b.append(self.order_js())
        if self.uses("IsSlug"):
            b.append(jt.J_IS_SLUG)
        if self.uses("Graphemes") or self.uses("IsEmoji"):
            b.append(jt.J_GRAPHEMES)
        if self.uses("IsEmoji"):
            b.append(jt.J_IS_EMOJI)
        if self.uses("AncestorOf"):
            b.append(self.literal_text_js())
        if any(o.info.prim in CHECKED_INT for o in self.ops):
            b.append(jt.J_SAFE)
        if self.uses("ConcatChecked"):
            b.append(jt.J_CONCAT_HELPERS)
        b.append(jt.J_CODE_POINT_COUNT)
        b.append(self.walk_js(["/**", " * Evaluates an expression. Deterministic; a type error is an error, never a silent `false`.",
                               " * @param {any} expr", " * @param {Env} env", " * @returns {any}", " */",
                               "export function evaluate(expr, env) {"], self.eval_op_js))
        b.append(self.subst(jt.J_HOLDS))
        # Checker.
        b.append(jt.J_CHECKER_DIVIDER)
        b.append(jt.J_SHAPE_NAME)
        b.append(jt.J_EXPECT_SHAPE)
        if self.literal_variant() is not None:
            b.append(self.shape_of_value_js())
        if records:
            b.append(self.system_attribute_shape_js())
            b.append(jt.J_ATTRIBUTE_SHAPE)
        b.append(self.walk_js(["/**", " * Checks an expression against its definition site and returns its shape.",
                               " * @param {any} expr", " * @param {TypeEnv} env", " * @returns {string}", " */",
                               "export function check(expr, env) {"], self.check_op_js))
        return "\n\n".join(b) + "\n"


def generate_js(spec, notes, header):
    """`generate_js`: the file name and text of each language's module, and the diagnostics."""
    files, out = {}, []
    for lang in spec.model["languages"]:
        file = f"{lang['id']}.js"
        valid = bool(lang["id"]) and all(c.isascii() and (c.isalnum() or c in "-_") for c in lang["id"])
        if not valid:
            out.append((LANGUAGE_JS_NAME, lang["id"],
                        f"the language {lang['id']} cannot name the file `{file}`: use ASCII letters, digits, - and _, and not the name of another generated module."))
            continue
        try:
            plan = Emitter(spec, notes, lang)
        except Refused as r:
            out.extend(r.diagnostics)
            continue
        problems = plan.js_problems()
        if problems:
            out.extend(problems)
            continue
        files[file] = f"{header}\n{plan.emit_js()}"
    return files, out
