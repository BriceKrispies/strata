"""The specification as specc's function renderer reads it (`ir::Spec`: the declared types, the
languages, the functions), rebuilt from the native spec alone.

- the declared types: the model of `records_contracts_routes/native_spec.py` (built from the
  declarations and doc notes of fragment 01), with the constraints of each id or scalar read from
  the same notes (the form `web_language.type_meta` reads them in);
- the languages: the typed boundary data of fragment 12;
- the functions: the typed `SpecFunction` values of fragment 24 (`convert_function_source.py`);
- the generated bridge of a language (`language.rs` `Bridge`): `bridge.py`.
"""

from pathlib import Path

from ..records_contracts_routes import native_spec
from ..type_decls import types_emitter as te
from ..web_e2e import web_ir
from ..web_e2e.nlparse import parse_file
from ..web_e2e.web_ir import parse_type
from . import bridge as bridge_mod


class Constraints:
    __slots__ = ("pattern", "min_length", "max_length")

    def __init__(self, pattern=None, min_length=None, max_length=None):
        self.pattern = pattern
        self.min_length = min_length
        self.max_length = max_length

    def is_empty(self):
        return self.pattern is None and self.min_length is None and self.max_length is None


class StructField:
    __slots__ = ("name", "type_name", "optional")

    def __init__(self, f):
        self.name = f["name"]
        self.type_name = f["type"]
        self.optional = bool(f.get("optional"))


class Variant:
    __slots__ = ("name", "newtype", "tuple", "fields")

    def __init__(self, v):
        self.name = v["name"]
        self.newtype = bool(v.get("newtype"))
        self.tuple = bool(v.get("tuple"))
        self.fields = [StructField(f) for f in v.get("fields", [])]


class TypeDecl:
    def __init__(self, d, constraints):
        self.id = d["id"]
        self.kind = d["kind"]
        self.repr = d.get("repr")
        self.values = list(d.get("values") or [])
        self.fields = [StructField(f) for f in d.get("fields", [])]
        self.variants = [Variant(v) for v in d.get("variants", [])]
        self.constraints = constraints

    def repr_builtin(self):
        return self.repr if self.repr in web_ir.BUILTINS else None


class Function:
    def __init__(self, f):
        self.id = f["id"]
        self.description = f.get("description")
        self.params = [(p["name"], p["type"]) for p in f.get("params", [])]
        self.returns = f.get("returns")
        self.errors = f.get("errors")
        self.lets = [(l["name"], l["expr"]) for l in f.get("lets", [])]
        self.body = f.get("body")


class Spec:
    def __init__(self, spec_dir, model=None):
        spec_dir = Path(spec_dir)
        read = lambda n: (spec_dir / n).read_text(encoding="utf-8")
        model = model if model is not None else native_spec.load(spec_dir)
        _order, _decls, notes = te.parse_native(read("01-types.nl"))
        self._notes_text = parse_file(read("01-types.nl"))["notes"]
        self.types = []
        self._types = {}
        for t in model["types"]:
            note = notes.get(te.pascal(t["id"])) or {}
            c = note.get("constraints")
            cons = Constraints(c["pattern"], c["minLength"], c["maxLength"]) if c else Constraints()
            decl = TypeDecl(t, cons)
            self.types.append(decl)
            self._types[decl.id] = decl
        self.languages = model["languages"]
        self.system_name = model["system"]["name"]
        self.web_spec = web_ir.Spec(model)
        typed = native_spec._Typed([read("24-function-source.nl")])
        self.functions = [Function(typed.to_json(v)) for _d, v in typed.values("SpecFunction")]
        self._bridges = {}
        self._inline = {}

    def type_decl(self, id_):
        return self._types.get(id_)

    # -- backend/types.rs: boxing ------------------------------------------------------------
    def _inline_types(self, id_):
        if id_ in self._inline:
            return self._inline[id_]
        d = self.type_decl(id_)
        if d is None:
            fields = []
        elif d.kind == "struct":
            fields = list(d.fields)
        elif d.kind == "union":
            fields = [f for v in d.variants for f in v.fields]
        else:
            self._inline[id_] = []
            return []
        out = []
        for f in fields:
            t = parse_type(f.type_name)
            while t[0] == "option":
                t = t[1]
            if t[0] == "declared":
                n = self.type_decl(t[1])
                if n is not None and n.kind in ("struct", "union"):
                    out.append(t[1])
        self._inline[id_] = out
        return out

    def reaches_inline(self, frm, to):
        seen = set()
        stack = [frm]
        while stack:
            id_ = stack.pop()
            if id_ == to:
                return True
            if id_ not in seen:
                seen.add(id_)
                stack.extend(self._inline_types(id_))
        return False

    def field_is_boxed(self, owner, f):
        t = parse_type(f.type_name)
        while t[0] == "option":
            t = t[1]
        return t[0] == "declared" and self.reaches_inline(t[1], owner.id)

    # -- language.rs: bridge -------------------------------------------------------------------
    def bridge(self, lang_id):
        """The bridge of a language; None when it is refused, False when none is declared."""
        if lang_id in self._bridges:
            return self._bridges[lang_id]
        lang = next((l for l in self.languages if l["id"] == lang_id), None)
        if lang is None:
            b = False
        else:
            b = bridge_mod.make(self, lang)
        self._bridges[lang_id] = b
        return b

    def language_module_names(self):
        from ..web_e2e import codetext
        out = []
        for l in self.languages:
            try:
                out.append(codetext.snake(l["id"]))
            except ValueError:
                out.append("")
        return out
