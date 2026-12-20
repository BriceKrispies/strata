"""prettyplease 0.2.37's layout of the AST `rsparse` builds (expr.rs, stmt.rs, item.rs, pat.rs,
ty.rs, path.rs, mac.rs, generics.rs, data.rs, attr.rs, token.rs): the text `emit::rust_file`
passes to `separate_items` and rustfmt.

Not ported: `fixup.rs` (the parentheses prettyplease adds where the tree would otherwise print as a
different one: the parser keeps the parentheses it reads, so they are not needed for text that came
from `quote!` tokens written with the parentheses they need) and the `verbatim` feature (specc does
not enable it, so macros print as token trees).
"""

from .algo import INDENT, Brk, Printer


def delimited(seq):
    n = len(seq)
    for i, x in enumerate(seq):
        yield x, i == 0, i == n - 1


def is_blocklike(e):
    return e.k in ("array", "block", "closure", "struct", "tuple", "unsafe")


def needs_newline_if_wrap(e):
    k = e.k
    if k in ("array", "block", "closure", "continue", "for", "if", "lit", "loop", "macro", "match", "path_e",
             "repeat", "struct", "tuple", "unsafe", "while"):
        return False
    if k == "break":
        return e.e is not None and needs_newline_if_wrap(e.e)
    if k == "range":
        return e.end is not None and needs_newline_if_wrap(e.end)
    if k == "return":
        return e.e is not None and needs_newline_if_wrap(e.e)
    if k in ("assign", "binary", "cast", "field", "index", "mcall"):
        return True
    if k == "call":
        return needs_newline_if_wrap(e.func)
    if k in ("paren", "ref", "try", "unary"):
        return needs_newline_if_wrap(e.e)
    if k == "let":
        return needs_newline_if_wrap(e.e)
    return False


def is_short_ident(e):
    if e.k == "path_e" and e.qself is None:
        segs = e.path.segs
        if len(segs) == 1 and not e.path.leading and segs[0][1] is None:
            return len(segs[0][0]) <= INDENT
    return False


def simple_array(elems):
    for e in elems:
        if e.k != "lit":
            return False
        t = e.text
        if t.startswith('"') or t.startswith("b\"") or t.startswith("r") or "." in t:
            return False
    return True


def requires_semi_to_be_stmt(e):
    if e.k == "macro":
        return e.delim != "{"
    return requires_comma_to_be_match_arm(e)


def requires_comma_to_be_match_arm(e):
    return e.k not in ("if", "match", "block", "unsafe", "while", "loop", "for")


def parseable_as_stmt(e):
    while True:
        k = e.k
        if k in ("array", "block", "break", "closure", "continue", "for", "if", "lit", "loop", "macro",
                 "match", "paren", "path_e", "ref", "repeat", "return", "struct", "tuple", "unary",
                 "unsafe", "while"):
            return True
        if k == "let":
            return False
        if k == "assign" or k == "binary":
            if not requires_semi_to_be_stmt(e.l):
                return False
            e = e.l
        elif k == "call":
            if not requires_semi_to_be_stmt(e.func):
                return False
            e = e.func
        elif k == "cast":
            if not requires_semi_to_be_stmt(e.e):
                return False
            e = e.e
        elif k == "field":
            e = e.e
        elif k == "index":
            if not requires_semi_to_be_stmt(e.e):
                return False
            e = e.e
        elif k == "mcall":
            e = e.recv
        elif k == "range":
            if e.start is None:
                return True
            if not requires_semi_to_be_stmt(e.start):
                return False
            e = e.start
        elif k == "try":
            e = e.e
        else:
            return False


def add_semi(e):
    k = e.k
    if k in ("assign", "break", "continue", "return"):
        return True
    if k == "binary":
        return e.op.endswith("=") and e.op not in ("==", "!=", "<=", ">=")
    return False


def remove_semi(e):
    k = e.k
    if k in ("for", "while"):
        return True
    if k == "if":
        return True if e.els is None else remove_semi(e.els)
    return False


_KEYWORDS = {"as", "async", "await", "box", "break", "const", "continue", "crate", "dyn", "else", "enum",
             "extern", "fn", "for", "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move",
             "mut", "pub", "ref", "return", "static", "struct", "trait", "type", "unsafe", "use", "where",
             "while", "yield"}


class PP(Printer):
    # ---- file and items -------------------------------------------------------------------------
    def file(self, f):
        self.cbox(0)
        self.inner_attrs(f.attrs)
        for item in f.items:
            self.item(item)
        self.end()

    def attrs_of(self, attrs, inner):
        for a in attrs:
            if a.inner == inner:
                self.attr(a)

    def outer_attrs(self, attrs):
        self.attrs_of(attrs, False)

    def inner_attrs(self, attrs):
        self.attrs_of(attrs, True)

    def attr(self, a):
        if a.k == "doc":
            doc = a.text.rstrip(" ")
            self.word("//!" if a.inner else "///")
            self.word(doc)
            self.hardbreak()
            return
        self.word("#!" if a.inner else "#")
        self.word("[")
        self.meta(a.tree)
        self.word("]")
        self.space()

    def meta(self, tree):
        i = 0
        path = []
        while i < len(tree) and (tree[i][0] == "id" or (tree[i][0] == "p" and tree[i][1] == ":")):
            path.append(tree[i][1])
            i += 1
        self.word("".join(path))
        rest = tree[i:]
        if not rest:
            return
        if rest[0][0] == "g":
            self.attr_tokens([rest[0]])
        else:
            # name = value
            self.word(" = ")
            self.word(_attr_text(rest[1:]))

    def attr_tokens(self, tokens):
        stack = [[iter(tokens), None, list(tokens), 0]]
        space = self.nbsp
        state = "Word"
        while stack:
            frame = stack[-1]
            toks, delim, lst = frame[0], frame[1], frame[2]
            tok = next(toks, None)
            if tok is not None:
                frame[3] += 1
            if tok is not None and tok[0] in ("id", "lt"):
                if state == "Word":
                    space()
                self.word(tok[1])
                state = "Word"
            elif tok is not None and tok[0] == "p":
                ch = tok[1]
                if state == "Word" and ch == "=":
                    self.nbsp()
                if ch == "," and frame[3] >= len(lst):
                    self.trailing_comma(True)
                    state = "TrailingComma"
                else:
                    self.word(ch)
                    if ch == "=":
                        self.nbsp()
                    elif ch == ",":
                        space()
                    state = "Punct"
            elif tok is not None and tok[0] == "lit":
                if state == "Word":
                    space()
                self.word(tok[1])
                state = "Word"
            elif tok is not None:
                d = tok[1]
                if d == "(":
                    self.word("(")
                    self.cbox(INDENT)
                    self.zerobreak()
                elif d == "{":
                    self.word("{")
                else:
                    self.word("[")
                state = "Punct"
                stack.append([iter(tok[2]), d, list(tok[2]), 0])
                space = self.space
            else:
                if delim == "(":
                    if state != "TrailingComma":
                        self.zerobreak()
                    self.offset(-INDENT)
                    self.end()
                    self.word(")")
                    state = "Punct"
                elif delim == "{":
                    self.word("}")
                    state = "Punct"
                elif delim == "[":
                    self.word("]")
                    state = "Punct"
                stack.pop()
                if not stack:
                    space = self.nbsp

    def item(self, it):
        k = it.k
        getattr(self, "item_" + k[:-5])(it)

    def visibility(self, v):
        if v is None:
            return
        if v[0] == "public":
            self.word("pub ")
            return
        p = v[1]
        self.word("pub(")
        name = p.segs[0][0]
        omit = len(p.segs) == 1 and name in ("self", "super", "crate")
        if not omit:
            self.word("in ")
        self.path(p, "simple")
        self.word(") ")

    def item_const(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(0)
        self.visibility(it.vis)
        self.word("const ")
        self.word(it.name)
        self.word(": ")
        self.ty(it.ty)
        self.word(" = ")
        self.neverbreak()
        self.expr(it.e)
        self.word(";")
        self.end()
        self.hardbreak()

    def item_type(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(INDENT)
        self.visibility(it.vis)
        self.word("type ")
        self.word(it.name)
        self.generics(it.generics)
        self.word(" = ")
        self.neverbreak()
        self.ibox(-INDENT)
        self.ty(it.ty)
        self.word(";")
        self.end()
        self.end()
        self.hardbreak()

    def item_use(self, it):
        self.outer_attrs(it.attrs)
        self.visibility(it.vis)
        self.word("use ")
        self.use_tree(it.tree)
        self.word(";")
        self.hardbreak()

    def use_tree(self, t):
        k = t.k
        if k == "use_path":
            self.word(t.name)
            self.word("::")
            self.use_tree(t.tree)
        elif k == "use_name":
            self.word(t.name)
        elif k == "use_rename":
            self.word(t.name)
            self.word(" as ")
            self.word(t.rename)
        elif k == "use_glob":
            self.word("*")
        else:
            items = t.items
            if not items:
                self.word("{}")
            elif len(items) == 1 and not (items[0].k in ("use_name", "use_rename") and items[0].name == "self"):
                self.use_tree(items[0])
            else:
                self.cbox(INDENT)
                self.word("{")
                self.zerobreak()
                self.ibox(0)
                for x, first, last in delimited(items):
                    self.use_tree(x)
                    if not last:
                        self.word(",")
                        y = x
                        while y.k == "use_path":
                            y = y.tree
                        if y.k == "use_group":
                            self.hardbreak()
                        else:
                            self.space()
                self.end()
                self.trailing_comma(True)
                self.offset(-INDENT)
                self.word("}")
                self.end()

    def item_mod(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(INDENT)
        self.visibility(it.vis)
        self.word("mod ")
        self.word(it.name)
        if it.items is not None:
            self.word(" {")
            self.hardbreak_if_nonempty()
            self.inner_attrs(it.attrs)
            for x in it.items:
                self.item(x)
            self.offset(-INDENT)
            self.end()
            self.word("}")
        else:
            self.word(";")
            self.end()
        self.hardbreak()

    def item_fn(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(INDENT)
        self.visibility(it.vis)
        self.signature(it)
        self.where_clause_for_body(it.where)
        self.word("{")
        self.hardbreak_if_nonempty()
        self.inner_attrs(it.attrs)
        for s, _f, last in delimited(it.body.stmts):
            self.stmt(s, last)
        self.offset(-INDENT)
        self.end()
        self.word("}")
        self.hardbreak()

    impl_item_fn = item_fn

    def signature(self, f):
        self.word("fn ")
        self.word(f.name)
        self.generics(f.generics)
        self.word("(")
        self.neverbreak()
        self.cbox(0)
        self.zerobreak()
        for a, _f, last in delimited(f.inputs):
            self.fn_arg(a)
            self.trailing_comma(last)
        self.offset(-INDENT)
        self.end()
        self.word(")")
        self.cbox(-INDENT)
        self.return_type(f.out)
        self.end()

    def fn_arg(self, a):
        if a.k == "receiver":
            if a.ref:
                self.word("&")
                if a.lifetime:
                    self.word(a.lifetime)
                    self.nbsp()
            if a.mut:
                self.word("mut ")
            self.word("self")
            if a.ty is not None:
                self.word(": ")
                self.ty(a.ty)
        else:
            self.pat(a.pat)
            self.word(": ")
            self.ty(a.ty)

    def return_type(self, t):
        if t is not None:
            self.word(" -> ")
            self.ty(t)

    def item_struct(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(INDENT)
        self.visibility(it.vis)
        self.word("struct ")
        self.word(it.name)
        self.generics(it.generics)
        kind, fields = it.fields
        if kind == "named":
            self.where_clause_for_body(it.where)
            self.word("{")
            self.hardbreak_if_nonempty()
            for f in fields:
                self.field(f)
                self.word(",")
                self.hardbreak()
            self.offset(-INDENT)
            self.end()
            self.word("}")
        elif kind == "unnamed":
            self.fields_unnamed(fields)
            self.where_clause_semi(it.where)
            self.end()
        else:
            self.where_clause_semi(it.where)
            self.end()
        self.hardbreak()

    def fields_unnamed(self, fields):
        self.word("(")
        self.zerobreak()
        for f, _f, last in delimited(fields):
            self.field(f)
            self.trailing_comma(last)
        self.offset(-INDENT)
        self.word(")")

    def field(self, f):
        self.outer_attrs(f.attrs)
        self.visibility(f.vis)
        if f.name is not None:
            self.word(f.name)
            self.word(": ")
        self.ty(f.ty)

    def item_enum(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(INDENT)
        self.visibility(it.vis)
        self.word("enum ")
        self.word(it.name)
        self.generics(it.generics)
        self.where_clause_for_body(it.where)
        self.word("{")
        self.hardbreak_if_nonempty()
        for v in it.variants:
            self.variant(v)
            self.word(",")
            self.hardbreak()
        self.offset(-INDENT)
        self.end()
        self.word("}")
        self.hardbreak()

    def variant(self, v):
        self.outer_attrs(v.attrs)
        self.word(v.name)
        kind, fields = v.fields
        if kind == "named":
            self.nbsp()
            self.word("{")
            self.cbox(INDENT)
            self.space()
            for f, _f, last in delimited(fields):
                self.field(f)
                self.trailing_comma_or_space(last)
            self.offset(-INDENT)
            self.end()
            self.word("}")
        elif kind == "unnamed":
            self.cbox(INDENT)
            self.fields_unnamed(fields)
            self.end()
        if v.disc is not None:
            self.word(" = ")
            self.expr(v.disc)

    def item_impl(self, it):
        self.outer_attrs(it.attrs)
        self.cbox(INDENT)
        self.ibox(-INDENT)
        self.cbox(INDENT)
        self.word("impl")
        self.generics(it.generics)
        self.end()
        self.nbsp()
        if it.trait is not None:
            self.path(it.trait, "type")
            self.space()
            self.word("for ")
        self.ty(it.ty)
        self.end()
        self.where_clause_for_body(it.where)
        self.word("{")
        self.hardbreak_if_nonempty()
        self.inner_attrs(it.attrs)
        for x in it.items:
            if x.k == "fn_item":
                self.impl_item_fn(x)
            elif x.k == "type_item":
                self.outer_attrs(x.attrs)
                self.cbox(INDENT)
                self.visibility(x.vis)
                self.word("type ")
                self.word(x.name)
                self.word(" = ")
                self.neverbreak()
                self.ibox(-INDENT)
                self.ty(x.ty)
                self.word(";")
                self.end()
                self.end()
                self.hardbreak()
            else:
                self.item_const(x)
        self.offset(-INDENT)
        self.end()
        self.word("}")
        self.hardbreak()

    # ---- generics ---------------------------------------------------------------------------------
    def generics(self, params):
        if not params:
            return
        self.word("<")
        self.cbox(0)
        self.zerobreak()
        firsts = [p for p in params if p.k == "lifetime_param"]
        seconds = [p for p in params if p.k != "lifetime_param"]
        last = (seconds or firsts)[-1]
        for group in (firsts, seconds):
            for p in group:
                self.generic_param(p)
                self.trailing_comma(p is last)
        self.offset(-INDENT)
        self.end()
        self.word(">")

    def generic_param(self, p):
        if p.k == "lifetime_param":
            self.word(p.name)
            for b, first, _l in delimited(p.bounds):
                self.word(": " if first else " + ")
                self.word(b)
        elif p.k == "type_param":
            self.word(p.name)
            self.ibox(INDENT)
            for b, first, _l in delimited(p.bounds):
                if first:
                    self.word(": ")
                else:
                    self.space()
                    self.word("+ ")
                self.type_param_bound(b)
            if p.default is not None:
                self.space()
                self.word("= ")
                self.ty(p.default)
            self.end()
        else:
            self.word("const ")
            self.word(p.name)
            self.word(": ")
            self.ty(p.ty)

    def type_param_bound(self, b):
        if b.k == "blifetime":
            self.word(b.name)
        else:
            if b.maybe:
                self.word("?")
            self.path(b.path, "type")

    def where_clause_for_body(self, preds):
        if not preds:
            self.nbsp()
            return
        self.hardbreak()
        self.offset(-INDENT)
        self.word("where")
        self.hardbreak()
        for p, _f, last in delimited(preds):
            self.where_predicate(p)
            self.word(",")
            self.hardbreak()
        self.offset(-INDENT)

    def where_clause_semi(self, preds):
        if not preds:
            self.word(";")
            return
        self.hardbreak()
        self.offset(-INDENT)
        self.word("where")
        self.hardbreak()
        for p, _f, last in delimited(preds):
            self.where_predicate(p)
            if last:
                self.word(";")
            else:
                self.word(",")
                self.hardbreak()

    def where_predicate(self, p):
        if p.k == "wtype":
            self.ty(p.ty)
            self.word(":")
            self.ibox(INDENT)
            for b, first, _l in delimited(p.bounds):
                if first:
                    self.nbsp()
                else:
                    self.space()
                    self.word("+ ")
                self.type_param_bound(b)
            self.end()
        else:
            self.word(p.name)
            self.word(":")
            for b, first, _l in delimited(p.bounds):
                self.word(" " if first else " + ")
                self.word(b)

    # ---- paths and types ----------------------------------------------------------------------------
    def path(self, p, kind):
        for (name, args), first, _l in delimited(p.segs):
            if not first or p.leading:
                self.word("::")
            self.path_segment(name, args, kind)

    def path_segment(self, name, args, kind):
        self.word(name)
        if args is None:
            return
        if isinstance(args, list):
            self.angle_args(args, kind)
        else:
            self.parenthesized_args(args)

    def angle_args(self, args, kind):
        if not args or kind == "simple":
            return
        if kind == "expr":
            self.word("::")
        self.word("<")
        self.cbox(INDENT)
        self.zerobreak()
        lifetimes = [a for a in args if a.k == "lifetime"]
        others = [a for a in args if a.k != "lifetime"]
        last = (others or lifetimes)[-1]
        for group in (lifetimes, others):
            for a in group:
                self.generic_argument(a)
                self.trailing_comma(a is last)
        self.offset(-INDENT)
        self.end()
        self.word(">")

    def generic_argument(self, a):
        if a.k == "lifetime":
            self.word(a.name)
        elif a.k == "assoc":
            self.word(a.name)
            self.word(" = ")
            self.ty(a.ty)
        elif a.k == "const":
            self.expr(a.e)
        else:
            self.ty(a)

    def parenthesized_args(self, a):
        self.cbox(INDENT)
        self.word("(")
        self.zerobreak()
        for t, _f, last in delimited(a.inputs):
            self.ty(t)
            self.trailing_comma(last)
        self.offset(-INDENT)
        self.word(")")
        self.return_type(a.out)
        self.end()

    def qpath(self, qself, path, kind):
        if qself is None:
            self.path(path, kind)
            return
        ty, position = qself
        self.word("<")
        self.ty(ty)
        segs = path.segs
        i = 0
        if position > 0:
            self.word(" as ")
            for (name, args), first, _l in delimited(segs[:position]):
                if not first or path.leading:
                    self.word("::")
                self.path_segment(name, args, "type")
            self.word(">")
            i = position
        else:
            self.word(">")
        for name, args in segs[i:]:
            self.word("::")
            self.path_segment(name, args, kind)

    def ty(self, t):
        k = t.k
        if k == "tpath":
            self.qpath(t.qself, t.path, "type")
        elif k == "tref":
            self.word("&")
            if t.lifetime:
                self.word(t.lifetime)
                self.nbsp()
            if t.mut:
                self.word("mut ")
            self.ty(t.elem)
        elif k == "tslice":
            self.word("[")
            self.ty(t.elem)
            self.word("]")
        elif k == "tarray":
            self.word("[")
            self.ty(t.elem)
            self.word("; ")
            self.expr(t.len)
            self.word("]")
        elif k == "ttuple":
            self.word("(")
            self.cbox(INDENT)
            self.zerobreak()
            for e, _f, last in delimited(t.elems):
                self.ty(e)
                if len(t.elems) == 1:
                    self.word(",")
                    self.zerobreak()
                else:
                    self.trailing_comma(last)
            self.offset(-INDENT)
            self.end()
            self.word(")")
        elif k == "tparen":
            self.word("(")
            self.ty(t.elem)
            self.word(")")
        elif k == "timpl" or k == "tdyn":
            self.word("impl " if k == "timpl" else "dyn ")
            for b, first, _l in delimited(t.bounds):
                if not first:
                    self.word(" + ")
                self.type_param_bound(b)
        elif k == "tfn":
            self.word("fn(")
            self.cbox(INDENT)
            self.zerobreak()
            for (name, ty), _f, last in delimited(t.inputs):
                if name is not None:
                    self.word(name)
                    self.word(": ")
                self.ty(ty)
                self.trailing_comma(last)
            self.offset(-INDENT)
            self.end()
            self.word(")")
            self.return_type(t.out)
        elif k == "tptr":
            self.word("*mut " if t.mut else "*const ")
            self.ty(t.elem)
        elif k == "tnever":
            self.word("!")
        elif k == "tinfer":
            self.word("_")
        else:
            raise AssertionError(k)

    # ---- patterns -----------------------------------------------------------------------------------
    def pat(self, p):
        k = p.k
        if k == "pident":
            if p.by_ref:
                self.word("ref ")
            if p.mut:
                self.word("mut ")
            self.word(p.name)
            if p.sub is not None:
                self.word(" @ ")
                self.pat(p.sub)
        elif k == "pwild":
            self.word("_")
        elif k == "plit":
            self.expr(p.e)
        elif k == "ppath":
            self.qpath(p.qself, p.path, "expr")
        elif k == "por":
            consistent = any(c.k not in ("plit", "pwild") for c in p.cases)
            if consistent:
                self.cbox(0)
            else:
                self.ibox(0)
            for c, first, _l in delimited(p.cases):
                if not first:
                    self.space()
                    self.word("| ")
                self.pat(c)
            self.end()
        elif k == "pparen":
            self.word("(")
            self.pat(p.pat)
            self.word(")")
        elif k == "pref":
            self.word("&")
            if p.mut:
                self.word("mut ")
            self.pat(p.pat)
        elif k == "prest":
            self.word("..")
        elif k == "pslice":
            self.word("[")
            for e, _f, last in delimited(p.elems):
                self.pat(e)
                self.trailing_comma(last)
            self.word("]")
        elif k == "pstruct":
            self.cbox(INDENT)
            self.path(p.path, "expr")
            self.word(" {")
            self.space_if_nonempty()
            for (name, sub, colon), _f, last in delimited(p.fields):
                if colon:
                    self.word(name)
                    self.word(": ")
                self.pat(sub)
                self.trailing_comma_or_space(last and not p.rest)
            if p.rest:
                self.word("..")
                self.space()
            self.offset(-INDENT)
            self.end()
            self.word("}")
        elif k == "ptuple":
            self.word("(")
            self.cbox(INDENT)
            self.zerobreak()
            for e, _f, last in delimited(p.elems):
                self.pat(e)
                if len(p.elems) == 1:
                    if p.trailing:
                        self.word(",")
                    self.zerobreak()
                else:
                    self.trailing_comma(last)
            self.offset(-INDENT)
            self.end()
            self.word(")")
        elif k == "ptstruct":
            self.path(p.path, "expr")
            self.word("(")
            self.cbox(INDENT)
            self.zerobreak()
            for e, _f, last in delimited(p.elems):
                self.pat(e)
                self.trailing_comma(last)
            self.offset(-INDENT)
            self.end()
            self.word(")")
        elif k == "ptype":
            self.pat(p.pat)
            self.word(": ")
            self.ty(p.ty)
        elif k == "prange":
            if p.start is not None:
                self.expr(p.start)
            self.word(p.limits)
            if p.end is not None:
                self.expr(p.end) if p.end.k != "path_e" else self.word(p.end.name)
        else:
            raise AssertionError(k)

    # ---- statements -----------------------------------------------------------------------------------
    def stmt(self, s, is_last):
        k = s.k
        if k == "local":
            self.outer_attrs(s.attrs)
            self.ibox(0)
            self.word("let ")
            self.pat(s.pat)
            if s.init is not None:
                self.word(" = ")
                self.neverbreak()
                self.expr(s.init)
                if s.diverge is not None:
                    self.space()
                    self.word("else ")
                    self.end()
                    self.neverbreak()
                    self.cbox(INDENT)
                    if s.diverge.k == "block" and s.diverge.label is None:
                        self.small_block(s.diverge.block)
                    else:
                        self.expr_as_small_block(s.diverge, INDENT)
            self.end()
            self.word(";")
            self.hardbreak()
        elif k == "item":
            self.item(s.item)
        elif k == "sexpr":
            if not s.semi:
                self.ibox(0)
                self.expr(s.e, bol=True)
                if add_semi(s.e):
                    self.word(";")
                self.end()
                self.hardbreak()
            else:
                self.ibox(0)
                self.expr(s.e, bol=True)
                if not remove_semi(s.e):
                    self.word(";")
                self.end()
                self.hardbreak()
        elif k == "smacro":
            self.outer_attrs(s.attrs)
            semicolon = s.semi or (not is_last and s.mac.delim != "{")
            self.mac(s.mac, semicolon)
            self.hardbreak()
        else:
            raise AssertionError(k)

    def small_block(self, block, inner_attrs=()):
        self.word("{")
        stmts = block.stmts
        if stmts:
            self.space()
            if len(stmts) == 1 and stmts[0].k == "sexpr" and not stmts[0].semi:
                self.ibox(0)
                self.expr(stmts[0].e, bol=True)
                self.end()
                self.space()
            else:
                for s, _f, last in delimited(stmts):
                    self.stmt(s, last)
            self.offset(-INDENT)
        self.word("}")

    def expr_as_small_block(self, e, indent):
        self.word("{")
        self.space()
        self.ibox(indent)
        self.expr(e, bol=True)
        self.end()
        self.space()
        self.offset(-INDENT)
        self.word("}")

    # ---- expressions ------------------------------------------------------------------------------------
    def expr(self, e, bol=False):
        getattr(self, "e_" + e.k)(e, bol)

    def subexpr(self, e):
        self.expr(e)

    def prefix_subexpr(self, e, bol):
        k = e.k
        if k == "call":
            self.prefix_subexpr_call(e)
        elif k == "field":
            self.prefix_subexpr_field(e, bol)
        elif k == "index":
            self.prefix_subexpr_index(e, bol)
        elif k == "mcall":
            self.prefix_subexpr_method_call(e, bol, False)
        elif k == "try":
            self.prefix_subexpr_try(e, bol)
        else:
            self.cbox(-INDENT)
            self.expr(e)
            self.end()

    def e_lit(self, e, bol):
        self.word(e.text)

    def e_path_e(self, e, bol):
        self.qpath(e.qself, e.path, "expr")

    def e_paren(self, e, bol):
        self.word("(")
        self.expr(e.e)
        self.word(")")

    def e_array(self, e, bol):
        elems = e.elems
        if not elems:
            self.word("[]")
        elif simple_array(elems):
            self.cbox(INDENT)
            self.word("[")
            self.zerobreak()
            self.ibox(0)
            for x, _f, last in delimited(elems):
                self.expr(x)
                if not last:
                    self.word(",")
                    self.space()
            self.end()
            self.trailing_comma(True)
            self.offset(-INDENT)
            self.word("]")
            self.end()
        else:
            self.word("[")
            self.cbox(INDENT)
            self.zerobreak()
            for x, _f, last in delimited(elems):
                self.expr(x)
                self.trailing_comma(last)
            self.offset(-INDENT)
            self.end()
            self.word("]")

    def e_repeat(self, e, bol):
        self.word("[")
        self.expr(e.e)
        self.word("; ")
        self.expr(e.len)
        self.word("]")

    def e_tuple(self, e, bol):
        self.word("(")
        self.cbox(INDENT)
        self.zerobreak()
        for x, _f, last in delimited(e.elems):
            self.expr(x)
            if len(e.elems) == 1:
                self.word(",")
                self.zerobreak()
            else:
                self.trailing_comma(last)
        self.offset(-INDENT)
        self.end()
        self.word(")")

    def e_assign(self, e, bol):
        self.ibox(0)
        self.subexpr(e.l)
        self.word(" = ")
        self.neverbreak()
        self.expr(e.r)
        self.end()

    def e_binary(self, e, bol):
        self.ibox(INDENT)
        self.ibox(-INDENT)
        self.subexpr(e.l)
        self.end()
        self.space()
        self.word(e.op)
        self.nbsp()
        self.subexpr(e.r)
        self.end()

    def e_cast(self, e, bol):
        self.ibox(INDENT)
        self.ibox(-INDENT)
        self.subexpr(e.e)
        self.end()
        self.space()
        self.word("as ")
        self.ty(e.ty)
        self.end()

    def e_unary(self, e, bol):
        self.word(e.op)
        self.subexpr(e.e)

    def e_ref(self, e, bol):
        self.word("&")
        if e.mut:
            self.word("mut ")
        self.subexpr(e.e)

    def e_block(self, e, bol):
        if e.label:
            self.word(e.label)
            self.word(": ")
        self.cbox(INDENT)
        self.small_block(e.block)
        self.end()

    def e_unsafe(self, e, bol):
        self.word("unsafe ")
        self.cbox(INDENT)
        self.small_block(e.block)
        self.end()

    def e_break(self, e, bol):
        self.word("break")
        if e.label:
            self.nbsp()
            self.word(e.label)
        if e.e is not None:
            self.nbsp()
            self.subexpr(e.e)

    def e_continue(self, e, bol):
        self.word("continue")

    def e_return(self, e, bol):
        self.word("return")
        if e.e is not None:
            self.nbsp()
            self.expr(e.e)

    def e_call(self, e, bol):
        self.expr(e.func, bol=bol)
        self.word("(")
        self.call_args(e.args)
        self.word(")")

    def prefix_subexpr_call(self, e):
        self.prefix_subexpr(e.func, False)
        self.word("(")
        self.call_args(e.args)
        self.word(")")

    def call_args(self, args):
        if len(args) == 1 and is_blocklike(args[0]):
            self.expr(args[0])
        else:
            self.cbox(INDENT)
            self.zerobreak()
            for a, _f, last in delimited(args):
                self.expr(a)
                self.trailing_comma(last)
            self.offset(-INDENT)
            self.end()

    def e_mcall(self, e, bol):
        self.cbox(INDENT)
        unindent = bol and is_short_ident(e.recv)
        self.prefix_subexpr_method_call(e, bol, unindent)
        self.end()

    def prefix_subexpr_method_call(self, e, bol, unindent):
        self.prefix_subexpr(e.recv, bol)
        if not (bol and is_short_ident(e.recv)):
            self.scan_break(Brk(no_break=" " if self.ends_with(".") else None))
        self.word(".")
        self.word(e.method)
        if e.turbofish is not None:
            self.angle_args(e.turbofish, "expr")
        self.cbox(-INDENT if unindent else 0)
        self.word("(")
        self.call_args(e.args)
        self.word(")")
        self.end()

    def e_field(self, e, bol):
        self.cbox(INDENT)
        self.prefix_subexpr_field(e, bol)
        self.end()

    def prefix_subexpr_field(self, e, bol):
        self.prefix_subexpr(e.e, bol)
        if not (bol and is_short_ident(e.e)):
            self.scan_break(Brk(no_break=" " if self.ends_with(".") else None))
        self.word(".")
        self.word(e.member)

    def e_index(self, e, bol):
        self.expr(e.e, bol=bol)
        self.word("[")
        self.expr(e.idx)
        self.word("]")

    def prefix_subexpr_index(self, e, bol):
        self.prefix_subexpr(e.e, bol)
        self.word("[")
        self.expr(e.idx)
        self.word("]")

    def e_try(self, e, bol):
        self.expr(e.e, bol=bol)
        self.word("?")

    def prefix_subexpr_try(self, e, bol):
        self.prefix_subexpr(e.e, bol)
        self.word("?")

    def e_range(self, e, bol):
        if e.start is not None:
            self.subexpr(e.start)
        elif self.ends_with("."):
            self.nbsp()
        self.word(e.limits)
        if e.end is not None:
            self.subexpr(e.end)

    def e_let(self, e, bol):
        self.ibox(0)
        self.word("let ")
        self.ibox(0)
        self.pat(e.pat)
        self.end()
        self.word(" = ")
        self.neverbreak()
        self.ibox(0)
        self.subexpr(e.e)
        self.end()
        self.end()

    def expr_condition(self, e):
        self.cbox(0)
        self.expr(e)
        if needs_newline_if_wrap(e):
            self.space()
        else:
            self.nbsp()
        self.end()

    def e_if(self, e, bol):
        self.cbox(INDENT)
        self.word("if ")
        self.cbox(-INDENT)
        self.expr_condition(e.cond)
        self.end()
        if e.els is not None:
            els = e.els
            self.small_block(e.then)
            while True:
                self.word(" else ")
                if els.k == "if":
                    self.word("if ")
                    self.cbox(-INDENT)
                    self.expr_condition(els.cond)
                    self.end()
                    self.small_block(els.then)
                    if els.els is not None:
                        els = els.els
                        continue
                elif els.k == "block":
                    self.small_block(els.block)
                else:
                    self.expr_as_small_block(els, INDENT)
                break
        elif not e.then.stmts:
            self.word("{}")
        else:
            self.word("{")
            self.hardbreak()
            for s, _f, last in delimited(e.then.stmts):
                self.stmt(s, last)
            self.offset(-INDENT)
            self.word("}")
        self.end()

    def e_match(self, e, bol):
        self.ibox(0)
        self.word("match ")
        self.expr_condition(e.e)
        self.word("{")
        self.neverbreak()
        self.cbox(INDENT)
        self.hardbreak_if_nonempty()
        for arm in e.arms:
            self.arm(arm)
            self.hardbreak()
        self.offset(-INDENT)
        self.end()
        self.word("}")
        self.end()

    def arm(self, arm):
        self.ibox(0)
        self.pat(arm.pat)
        if arm.guard is not None:
            self.word(" if ")
            self.expr(arm.guard)
        self.word(" => ")
        body = arm.body
        while body.k == "block" and body.label is None:
            st = body.block.stmts
            if len(st) == 1 and st[0].k == "sexpr" and not st[0].semi:
                body = st[0].e
                continue
            break
        if body.k == "tuple" and not body.elems:
            body = N_block_empty()
        if body.k == "block":
            if body.label:
                self.word(body.label)
                self.word(": ")
            self.word("{")
            self.neverbreak()
            self.cbox(INDENT)
            self.hardbreak_if_nonempty()
            for s, _f, last in delimited(body.block.stmts):
                self.stmt(s, last)
            self.offset(-INDENT)
            self.end()
            self.word("}")
        else:
            self.neverbreak()
            self.cbox(INDENT)
            okay = parseable_as_stmt(body)
            self.scan_break(Brk(pre_break="{" if okay else "("))
            self.expr(body, bol=False)
            self.scan_break(Brk(offset=-INDENT, pre_break=";" if (okay and add_semi(body)) else None,
                                post_break="}" if okay else "),",
                                no_break="," if requires_comma_to_be_match_arm(body) else None))
            self.end()
        self.end()

    def e_closure(self, e, bol):
        self.ibox(0)
        if e.move:
            self.word("move ")
        self.cbox(INDENT)
        self.word("|")
        for p, first, last in delimited(e.inputs):
            if first:
                self.zerobreak()
            self.pat(p)
            if not last:
                self.word(",")
                self.space()
        if e.output is None:
            self.word("|")
            self.space()
            self.offset(-INDENT)
            self.end()
            self.neverbreak()
            body = e.body
            if body.k in ("match", "call"):
                wrap = False
            else:
                wrap = not is_blocklike(body)
            if wrap:
                self.cbox(INDENT)
                okay = parseable_as_stmt(body)
                self.scan_break(Brk(pre_break="{" if okay else "("))
                self.expr(body)
                self.scan_break(Brk(offset=-INDENT, pre_break=";" if (okay and add_semi(body)) else None,
                                    post_break="}" if okay else ")"))
                self.end()
            else:
                self.expr(body)
        else:
            if e.inputs:
                self.trailing_comma(True)
                self.offset(-INDENT)
            self.word("|")
            self.end()
            self.word(" -> ")
            self.ty(e.output)
            self.nbsp()
            self.neverbreak()
            if e.body.k == "block" and e.body.label is None:
                self.expr(e.body)
            else:
                self.cbox(INDENT)
                self.expr_as_small_block(e.body, 0)
                self.end()
        self.end()

    def e_loop(self, e, bol):
        if e.label:
            self.word(e.label)
            self.word(": ")
        self.word("loop {")
        self.cbox(INDENT)
        self.hardbreak_if_nonempty()
        for s, _f, last in delimited(e.body.stmts):
            self.stmt(s, last)
        self.offset(-INDENT)
        self.end()
        self.word("}")

    def e_while(self, e, bol):
        if e.label:
            self.word(e.label)
            self.word(": ")
        self.word("while ")
        self.expr_condition(e.cond)
        self.word("{")
        self.neverbreak()
        self.cbox(INDENT)
        self.hardbreak_if_nonempty()
        for s, _f, last in delimited(e.body.stmts):
            self.stmt(s, last)
        self.offset(-INDENT)
        self.end()
        self.word("}")

    def e_for(self, e, bol):
        self.ibox(0)
        if e.label:
            self.word(e.label)
            self.word(": ")
        self.word("for ")
        self.pat(e.pat)
        self.word(" in ")
        self.neverbreak()
        self.expr_condition(e.iter)
        self.word("{")
        self.neverbreak()
        self.cbox(INDENT)
        self.hardbreak_if_nonempty()
        for s, _f, last in delimited(e.body.stmts):
            self.stmt(s, last)
        self.offset(-INDENT)
        self.end()
        self.word("}")
        self.end()

    def e_struct(self, e, bol):
        self.cbox(INDENT)
        self.ibox(-INDENT)
        self.qpath(e.qself, e.path, "expr")
        self.end()
        self.word(" {")
        self.space_if_nonempty()
        for (name, val, colon), _f, last in delimited(e.fields):
            self.word(name)
            if colon:
                self.word(": ")
                self.ibox(0)
                self.expr(val)
                self.end()
            self.trailing_comma_or_space(last and e.rest is None)
        if e.rest is not None:
            self.word("..")
            self.expr(e.rest)
            self.space()
        self.offset(-INDENT)
        self.end_with_max_width(34)
        self.word("}")

    def e_macro(self, e, bol):
        self.mac(e, False)

    # ---- macros --------------------------------------------------------------------------------------------
    def mac(self, m, semicolon):
        self.path(m.path, "simple")
        self.word("!")
        open_, close = {"(": ("(", ")"), "[": ("[", "]"), "{": (" {", "}")}[m.delim]
        self.word(open_)
        if m.tokens:
            self.cbox(INDENT)
            self.zerobreak() if m.delim != "{" else self.hardbreak()
            self.ibox(0)
            self.macro_rules_tokens(m.tokens)
            self.end()
            self.zerobreak() if m.delim != "{" else self.hardbreak()
            self.offset(-INDENT)
            self.end()
        self.word(close)
        if semicolon:
            self.word(";")

    def macro_rules_tokens(self, stream):
        state = "Start"
        previous_is_joint = True
        prev_prefix = True  # the last token began an operand position (for unary operators)
        for idx, tok in enumerate(stream):
            kind = tok[0]
            if kind == "g":
                tk = ("group", tok[1])
            elif kind == "id" or kind == "lt":
                tk = ("ident", tok[1])
            elif kind == "lit":
                tk = ("lit", tok[1])
            else:
                tk = ("punct", tok[1], tok[2])
            needs_space, nxt = self._macro_step(state, tk)
            if not previous_is_joint:
                if needs_space:
                    self.space()
                elif tk[0] == "punct" and tk[1] == ".":
                    self.zerobreak()
            if tk[0] == "punct":
                joint = tk[2]
                previous_is_joint = joint or tk[1] == "$"
                prev_prefix = tk[1] not in ")]}" and True
            else:
                previous_is_joint = False
                prev_prefix = False
            self.single_token(tok)
            state = nxt

    def _macro_step(self, state, tk):
        k = tk[0]
        if k == "group":
            d = tk[1]
            if state == "Dollar" and d == "(":
                return False, "DollarParen"
            if state in ("Pound", "PoundBang") and d == "[":
                return False, "Other"
            if state == "Ident" and d in "([":
                return False, "Delim"
            if state == "IdentBang" and d in "([":
                return False, "Other"
            if d in "([":
                return True, "Delim"
            return True, "Other"
        if k == "ident":
            name = tk[1]
            if state == "Dollar":
                return False, "DollarCrate" if name == "crate" else "Other"
            if state == "DollarIdentColon":
                return False, "Other"
            if state == "DollarParen":
                return False, "DollarParenSep"
            if name not in _KEYWORDS:
                return (state != "Dot" and state != "Colon2"), "Ident"
            return True, "Other"
        if k == "lit":
            if tk[1].endswith("."):
                return state != "Dot", "Other"
            if state == "DollarParen":
                return False, "DollarParenSep"
            return state != "Dot", "Ident"
        ch, spacing = tk[1], tk[2]
        if state == "DollarIdent" and ch == ":" and not spacing:
            return False, "DollarIdentColon"
        if state == "DollarParen" and ch in "+*?" and not spacing:
            return False, "Other"
        if state == "DollarParen":
            return False, ("DollarParen" if spacing else "DollarParenSep")
        if state == "DollarParenSep" and ch in "+*":
            return False, "Other"
        if state == "Pound" and ch == "!":
            return False, "PoundBang"
        if state == "Ident" and ch == "!" and not spacing:
            return False, "IdentBang"
        if state == "Colon" and ch == ":":
            return False, "Colon2"
        if ch in ",;":
            return False, "Other"
        if ch == ".":
            return (state != "Ident" and state != "Delim"), "Dot"
        if ch == ":" and spacing:
            return (state != "Ident" and state != "DollarCrate"), "Colon"
        if ch == "$":
            return True, "Dollar"
        if ch == "#":
            return True, "Pound"
        return True, "Other"

    def single_token(self, tok):
        k = tok[0]
        if k == "g":
            d = tok[1]
            close = {"(": ")", "[": "]", "{": "}"}[d]
            self.word(d)
            if tok[2]:
                if d == "{":
                    self.space()
                self.macro_rules_tokens(tok[2])
                if d == "{":
                    self.space()
            self.word(close)
        elif k in ("id", "lt", "lit"):
            self.word(tok[1])
        else:
            self.word(tok[1])


def N_block_empty():
    from .rsparse import N
    return N("block", label=None, block=N("blk", stmts=[]))


def _attr_text(tree):
    out = []
    for t in tree:
        if t[0] == "g":
            close = {"(": ")", "[": "]", "{": "}"}[t[1]]
            out.append(t[1] + _attr_text(t[2]) + close)
        elif t[0] == "p":
            if t[1] == ",":
                out.append(", ")
            elif t[1] == "=":
                out.append(" = ")
            else:
                out.append(t[1])
        else:
            out.append(t[1])
    return "".join(out).rstrip()


def unparse(file_node):
    p = PP()
    p.file(file_node)
    return p.eof()
