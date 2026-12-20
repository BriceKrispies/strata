"""Port of the bridge of `crates/spec-compiler/src/language.rs` (WG-4934): how a function's
`eval` and `check` of a language reach the generated language module: its environment traits
implemented over the environment structs the function passes, read as Exegra reads them
(`src/core/language-eval.js`). The `Plan` it reads is `web_e2e/web_language.Plan` (the port of
`resolve`).

Text is laid out as prettyplease lays statements out (one per line, items on their own lines);
`rustgen.separate_items` and rustfmt then finish it as specc's `rust_file` does.
"""

from ..web_e2e import codetext
from ..web_e2e.web_ir import parse_type
from ..web_e2e import web_language as wl
from .rustlit import lit_str, ident_of

RUST_BUILTIN = {
    "bool": "bool", "u8": "u8", "u16": "u16", "u32": "u32", "u64": "u64", "i32": "i32",
    "i64": "i64", "f64": "f64", "string": "String", "bytes": "Vec<u8>",
    "timestamp": "prelude::Timestamp", "duration": "prelude::DurationMs",
    "uuid": "uuid::Uuid", "json": "serde_json::Value",
}


def make(spec, lang):
    """The bridge of a language specc generates; None when `resolve` refuses the language."""
    try:
        plan = wl.Plan(spec.web_spec, spec._notes_text, lang)
    except wl.Refused:
        return None
    return Bridge(spec, plan)


def pascal_ident(name):
    try:
        return ident_of(codetext.pascal(name))
    except ValueError:
        return "invalid_name"


def snake_text(name):
    try:
        return codetext.snake(name)
    except ValueError:
        return ""


class Bridge:
    def __init__(self, spec, plan):
        self.spec = spec
        self.plan = plan

    def ast_id(self):
        return self.plan.ast.id

    def values_id(self):
        return self.plan.values.id

    def scopes(self):
        return [{"name": s["name"], "kind": s["kind"]} for s in self.plan.lang.get("scopes", [])]

    # -- Plan helpers (language.rs impl Plan) ---------------------------------------------------
    def _type_path(self, decl_id):
        return "types::" + ident_of(codetext.pascal(decl_id))

    def ast_ty(self):
        return self._type_path(self.plan.ast.id)

    def value_ty(self):
        return self._type_path(self.plan.values.id)

    def value(self, form):
        name = next((v for v, f in self.plan.value_forms if f == form), "")
        return "%s::%s" % (self.value_ty(), pascal_ident(name))

    def payload_decl(self, form):
        t = self.plan.payload_ref(form)
        if t is None or t[0] != "declared":
            return None
        return self.spec.type_decl(t[1])

    def payload_ty(self, form):
        d = self.payload_decl(form)
        if d is not None:
            return self._type_path(d.id)
        t = self.plan.payload_ref(form)
        b = None
        if t is not None:
            if t[0] == "builtin":
                b = t[1]
            elif t[0] == "declared":
                b = self.plan.payload(form)
        if b is not None:
            return RUST_BUILTIN[b]
        return "()"

    def uses(self, p):
        return self.plan.uses(p)

    def scope_enum_path(self):
        e = self.plan.scope_enum
        return self._type_path(e.id) if e is not None else "()"

    def scope_value(self, value):
        return "%s::%s" % (self.scope_enum_path(), pascal_ident(value))

    def reads_records(self):
        return bool(self.plan.record_scopes) and (self.uses("Var") or self.uses("Through"))

    def module(self):
        return "crate::" + ident_of(snake_text(self.plan.id))

    def token_of(self, p):
        for o in self.plan.ops:
            if o.info.prim == p:
                if o.form.kind == "scope" and o.form.token is not None:
                    return o.form.token
                return None
        return None

    @staticmethod
    def field(name):
        return ident_of(snake_text(name))

    # -- the generated items ----------------------------------------------------------------------
    def record_impl(self):
        if not self.reads_records():
            return ""
        module = self.module()
        value = self.value_ty()
        null = self.value("null")
        return "\n".join([
            "impl %s::Record for std::collections::BTreeMap<String, %s> {" % (module, value),
            "fn system_attribute(&self, name: &str) -> %s {" % value,
            "self.get(name).cloned().unwrap_or(%s)" % null,
            "}",
            "fn field(&self, name: &str) -> Result<%s, String> {" % value,
            "Ok(self.get(name).cloned().unwrap_or(%s))" % null,
            "}",
            "}",
        ])

    def eval_fn(self, name, env, lookup):
        module = self.module()
        ast = self.ast_ty()
        value = self.value_ty()
        null = self.value("null")
        fields, inits, extracts, methods = [], [], [], []
        needs_env = self.reads_records() or self.uses("Param") or self.uses("HasRole")
        if needs_env:
            fields.append("env: &'a %s" % env)
            inits.append("env")
        lookup_ty = ("std::collections::BTreeMap<String, std::collections::BTreeMap<String, "
                     "std::collections::BTreeMap<String, %s>>>" % value)
        follows = lookup and self.uses("Through")
        if follows:
            fields.append("lookup: &'a %s" % lookup_ty)
            inits.append("lookup")
        if self.reads_records():
            scope = self.scope_enum_path()
            arms = []
            for s in self.plan.record_scopes:
                arms.append("%s => &self.env.%s," % (self.scope_value(s.value), self.field(s.name)))
            methods.append("\n".join([
                "fn record(&self, scope: &%s) -> Option<&dyn %s::Record> {" % (scope, module),
                "let record = match scope {",
                *arms,
                "};",
                "record.as_ref().map(|r| r as &dyn %s::Record)" % module,
                "}",
            ]))
        if follows:
            scope = self.scope_enum_path()
            target = self.payload_ty("ref")
            if self.payload_decl("ref") is not None:
                key = "target.0.to_string()"
            else:
                key = "target.to_string()"
            methods.append("\n".join([
                "fn follow(&self, _scope: &%s, field: &str, target: &%s) -> "
                "Result<Option<Box<dyn %s::Record + '_>>, %s::EvalError> {" % (scope, target, module, module),
                "let Some(covered) = self.lookup.get(field) else {",
                'return Err(%s::EvalError(format!("the lookup does not cover {field}")));' % module,
                "};",
                "Ok(covered.get(&%s).map(|found| Box::new(found.clone()) as Box<dyn %s::Record + '_>))"
                % (key, module),
                "}",
            ]))
        elif self.uses("Through"):
            scope = self.scope_enum_path()
            target = self.payload_ty("ref")
            methods.append("\n".join([
                "fn follow(&self, _scope: &%s, _field: &str, _target: &%s) -> "
                "Result<Option<Box<dyn %s::Record + '_>>, %s::EvalError> {" % (scope, target, module, module),
                "Err(%s::EvalError(%s.to_string()))" % (
                    module, lit_str("following a reference needs a lookup, and none is available")),
                "}",
            ]))
        if self.uses("AncestorOf"):
            target = self.payload_ty("ref")
            methods.append("\n".join([
                "fn ancestor_of(&self, _object: &str, _field: &str, _target: &%s, _from: &%s) -> "
                "Result<bool, %s::EvalError> {" % (target, target, module),
                "Err(%s::EvalError(%s.to_string()))" % (
                    module, lit_str("ancestor_of needs a lookup, and none is available")),
                "}",
            ]))
        t = self.token_of("Param")
        if self.uses("Param") and t is not None:
            methods.append("\n".join([
                "fn param(&self, name: &str) -> Option<%s> {" % value,
                "self.env.%s.get(name).cloned()" % self.field(t),
                "}",
            ]))
        t = self.token_of("Now")
        if self.uses("Now") and t is not None:
            f = self.field(t)
            time = self.payload_ty("time")
            tv = self.value("time")
            message = lit_str("the scope %s holds {other:?}, not a time" % t)
            fields.append("now: %s" % time)
            inits.append("now")
            extracts.append("\n".join([
                "let now = match &env.%s {" % f,
                "%s(t) => *t," % tv,
                "other => return Err(format!(%s))," % message,
                "};",
            ]))
            methods.append("\n".join([
                "fn now(&self) -> %s {" % time,
                "self.now",
                "}",
            ]))
        t = self.token_of("Principal")
        if self.uses("Principal") and t is not None:
            f = self.field(t)
            text = self.payload_ty("string")
            sv = self.value("string")
            message = lit_str("the scope %s holds {other:?}, not a principal's id or null" % t)
            fields.append("principal: Option<%s>" % text)
            inits.append("principal")
            extracts.append("\n".join([
                "let principal = match &env.%s {" % f,
                "%s(id) => Some(id.clone())," % sv,
                "%s => None," % null,
                "other => return Err(format!(%s))," % message,
                "};",
            ]))
            methods.append("\n".join([
                "fn principal(&self) -> Option<%s> {" % text,
                "self.principal.clone()",
                "}",
            ]))
        t = self.token_of("HasRole")
        if self.uses("HasRole") and t is not None:
            methods.append("\n".join([
                "fn has_role(&self, role: &str) -> bool {",
                "self.env.%s.iter().any(|held| held == role)" % self.field(t),
                "}",
            ]))
        if not fields:
            decl, header, build = "struct Scopes;", "Scopes", "Scopes"
        elif needs_env or follows:
            decl = "struct Scopes<'a> { %s }" % "".join(f + ", " for f in fields)
            header = "Scopes<'_>"
            build = "Scopes { %s }" % "".join(i + ", " for i in inits)
        else:
            decl = "struct Scopes { %s }" % "".join(f + ", " for f in fields)
            header = "Scopes"
            build = "Scopes { %s }" % "".join(i + ", " for i in inits)
        unused = "" if (needs_env or extracts) else "let _ = env;"
        if not lookup:
            lookup_param, lookup_unused = "", ""
        elif follows:
            lookup_param, lookup_unused = ", lookup: &%s" % lookup_ty, ""
        else:
            lookup_param, lookup_unused = ", lookup: &%s" % lookup_ty, "let _ = lookup;"
        lines = ["pub(super) fn %s(expr: &%s, env: &%s%s) -> Result<%s, String> {"
                 % (name, ast, env, lookup_param, value)]
        if unused:
            lines.append(unused)
        if lookup_unused:
            lines.append(lookup_unused)
        lines.extend(extracts)
        lines.append(decl)
        lines.append("impl %s::Env for %s {" % (module, header))
        lines.extend(methods)
        lines.append("}")
        lines.append("%s::eval(expr, &%s).map_err(|e| e.0)" % (module, build))
        lines.append("}")
        return "\n".join(lines)

    def check_fn(self, name, env):
        module = self.module()
        ast = self.ast_ty()

        def shape_path(s):
            return "%s::Shape::%s" % (module, pascal_ident(s))

        any_ = shape_path(self.plan.lang.get("anyShape") or "")
        names = [lit_str(s) for s in self.plan.shapes]
        paths = [shape_path(s) for s in self.plan.shapes]
        methods = []
        if self.reads_records():
            lines = [
                "fn field_shape(&self, through: Option<&str>, name: &str) -> Result<%s::Shape, String> {" % module,
                "if through.is_some() {",
                "return Ok(%s);" % any_,
                "}",
                "match self.0.fields.get(name).map(String::as_str) {",
            ]
            for n, p in zip(names, paths):
                lines.append("Some(%s) => Ok(%s)," % (n, p))
            lines.append('Some(other) => Err(format!("the field {name} has the unknown shape {other}")),')
            lines.append('None => Err(format!("unknown field {name}")),')
            lines.append("}")
            lines.append("}")
            methods.append("\n".join(lines))
        if self.uses("Through"):
            methods.append("\n".join([
                "fn follow(&self, field: &str) -> Result<(), String> {",
                "if self.0.fields.contains_key(field) {",
                "Ok(())",
                "} else {",
                'Err(format!("unknown field {field}"))',
                "}",
                "}",
            ]))
        if self.uses("AncestorOf"):
            methods.append("\n".join([
                "fn ancestor_of(&self, _object: &str, _field: &str) -> Result<(), String> {",
                "Err(%s.to_string())" % lit_str("ancestor_of needs an object type, and none is available"),
                "}",
            ]))
        if self.uses("Param"):
            methods.append("\n".join([
                "fn has_param(&self, name: &str) -> bool {",
                "self.0.params.iter().any(|p| p == name)",
                "}",
            ]))
        if self.uses("HasRole"):
            methods.append("\n".join([
                "fn has_role(&self, role: &str) -> bool {",
                "self.0.roles.iter().any(|r| r == role)",
                "}",
            ]))
        if not methods:
            decl, header, build = "let _ = env;\nstruct Site;", "Site", "Site"
        else:
            decl, header, build = "struct Site<'a>(&'a %s);" % env, "Site<'_>", "Site(env)"
        lines = ["pub(super) fn %s(expr: &%s, env: &%s) -> Result<String, String> {" % (name, ast, env),
                 decl,
                 "impl %s::TypeEnv for %s {" % (module, header)]
        lines.extend(methods)
        lines.append("}")
        lines.append("%s::check(expr, &%s).map(|shape| {" % (module, build))
        lines.append("let name = match shape {")
        for p, n in zip(paths, names):
            lines.append("%s => %s," % (p, n))
        lines.append("};")
        lines.append("name.to_string()")
        lines.append("})")
        lines.append("}")
        return "\n".join(lines)
