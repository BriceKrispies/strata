"""The Rust module of a language: a port of `Plan::emit` and the functions it is
made of in `crates/spec-compiler/src/language.rs` (`emit`, `module_docs`,
`shape_enum`, `traits`, `parser`, `level_fns`, `primary_fn`, `printer`,
`print_op`, `evaluator`, `eval_op`, `checker`, `check_op`, `expect`), with the
printing of `crates/spec-compiler/src/emit.rs` (`rust_file`: prettyplease,
`separate_items`, then rustfmt).

The Rust renders a `proc_macro2::TokenStream` with `quote!`; here each
`quote!` body is the text of its tokens, written in the layout rustfmt
settles (rustfmt is run on the result, as specc runs it). The structure
(which helper is present, the iteration orders, the escaping) follows the
Rust function by function. The resolved plan (`resolve`, the operators, the
scopes, the value forms) is `web_e2e/web_language.py`'s `Plan`, which is the
port of the same `resolve`; this module adds the Rust-only parts of `Plan`
(`type_path`, `pattern`, `construct`, the payload types and the text ids).

Python standard library only.
"""

import re

from ..web_e2e import codetext
from ..web_e2e import web_language as wl
from ..web_e2e.web_ir import parse_type

SAFE_INT = wl.SAFE_INT
MAX_TEXT_BYTES = 4096
INTEGER_OVERFLOW = "integer-overflow"
STRING_TOO_LONG = "string-too-long"

# `naming.rs`: the names `ident` refuses outright (they cannot be raw).
UNRAWABLE = codetext.RUST_UNRAWABLE
KEYWORDS = codetext.RUST_KEYWORDS


# ---------------------------------------------------------------------------
# tokens: `naming::ident`, `Literal::string`, `format_ident!`
# ---------------------------------------------------------------------------
def _is_identifier(name):
    return bool(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name)) and name != "_"


def ident(name):
    """`naming::ident`: raw when a keyword, `invalid_name` when it cannot name an item."""
    if name in UNRAWABLE or not _is_identifier(name):
        return "invalid_name"
    if name in KEYWORDS:
        return "r#" + name
    return name


def pascal(name):
    """`naming::pascal(name).unwrap_or_default()`."""
    try:
        return codetext.pascal(name)
    except ValueError:
        return ""


def snake(name):
    """`naming::snake(name).unwrap_or_default()`."""
    try:
        return codetext.snake(name)
    except ValueError:
        return ""


def lit_str(s):
    """`Literal::string(s)`: proc_macro2 writes the string as `char::escape_debug` does,
    except that a single quote is left as it is."""
    out = ['"']
    for ch in s:
        if ch == "'":
            out.append(ch)
        elif ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ch == "\0":
            out.append("\\0")
        elif ord(ch) < 0x20 or 0x7F <= ord(ch) <= 0x9F:
            out.append("\\u{%x}" % ord(ch))
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def v(i):
    return f"v{i}"


def lines(*parts):
    """The token streams written one after the other (an empty stream is nothing)."""
    return "\n".join(p for p in parts if p)


def fill(template, **kw):
    """A `quote!` body: `@name@` is `#name`."""
    out = template
    for key, value in kw.items():
        out = out.replace(f"@{key}@", value)
    return out


def _safe_doc(text):
    return [codetext.one_line(part) for part in text.split("\n")]


# ---------------------------------------------------------------------------
# the Rust plan: `Plan`'s emission-only methods
# ---------------------------------------------------------------------------
def _builtin_type(b):
    """`render::builtin_type`."""
    return {
        "bool": "bool", "u8": "u8", "u16": "u16", "u32": "u32", "u64": "u64", "i32": "i32",
        "i64": "i64", "f64": "f64", "string": "String", "bytes": "Vec<u8>",
        "timestamp": "prelude::Timestamp", "duration": "prelude::DurationMs",
        "uuid": "uuid::Uuid", "json": "serde_json::Value",
    }[b]


class RustPlan(wl.Plan):
    """`Plan` of `language.rs`, with the methods of its `impl` block that write Rust."""

    # -- types ----------------------------------------------------------------
    def type_path(self, decl):
        return f"types::{ident(pascal(decl.id))}"

    def ast_ty(self):
        return self.type_path(self.ast)

    def value_ty(self):
        return self.type_path(self.values)

    def shape(self, name):
        return f"Shape::{ident(pascal(name))}"

    def any(self):
        return self.shape(self.lang.get("anyShape") or "")

    def value(self, form):
        name = next((n for n, f in self.value_forms if f == form), "")
        return f"{self.value_ty()}::{ident(pascal(name))}"

    def payload_decl(self, form):
        t = self.payload_ref(form)
        if t is not None and t[0] == "declared":
            return self.decl(t[1])
        return None

    def payload_ty(self, form):
        decl = self.payload_decl(form)
        if decl is not None:
            return self.type_path(decl)
        b = self.payload(form)
        return _builtin_type(b) if b is not None else "()"

    def wrap_payload(self, form, value):
        decl = self.payload_decl(form)
        if decl is not None:
            return f"{self.type_path(decl)}({value})"
        return value

    def text_ref(self, variant, i):
        b = v(i)
        if self.text_decl(variant, i) is not None:
            return f"{b}.as_str()"
        return b

    def text_conversion(self, variant, i, name):
        decl = self.text_decl(variant, i)
        if decl is None:
            return ""
        path = self.type_path(decl)
        if not decl.constraints:
            return f"let {name} = {path}({name});"
        return f"let {name} = {path}::new({name}).map_err(|e| e.to_string())?;"

    @staticmethod
    def variant_ident(variant):
        return ident(pascal(variant.name))

    def scope_enum_path(self):
        if self.scope_enum is not None:
            return self.type_path(self.scope_enum)
        return "()"

    def scope_value(self, value):
        return f"{self.scope_enum_path()}::{ident(pascal(value))}"

    def case_value(self, op):
        i, value = op.case
        field = op.variant.fields[i]
        t = parse_type(field.type_name)
        decl = self.decl(t[1]) if t[0] == "declared" else None
        ty = self.type_path(decl) if decl is not None else "()"
        return f"{ty}::{ident(pascal(value))}"

    # -- boxing (backend/types.rs `inline_types`, `reaches_inline`, `field_is_boxed`) ------
    def _inline_types(self, id_):
        d = self.spec.type_decl(id_)
        if d is None:
            return []
        if d["kind"] == "struct":
            fields = d.get("fields", [])
        elif d["kind"] == "union":
            fields = [f for var in d.get("variants", []) for f in var.get("fields", [])]
        else:
            return []
        out = []
        for f in fields:
            t = parse_type(f["type"])
            while t[0] == "option":
                t = t[1]
            if t[0] == "declared":
                n = self.spec.type_decl(t[1])
                if n is not None and n["kind"] in ("struct", "union"):
                    out.append(t[1])
        return out

    def _reaches_inline(self, frm, to):
        seen, stack = set(), [frm]
        while stack:
            x = stack.pop()
            if x == to:
                return True
            if x not in seen:
                seen.add(x)
                stack.extend(self._inline_types(x))
        return False

    def boxed(self, variant, i):
        t = parse_type(variant.fields[i].type_name)
        while t[0] == "option":
            t = t[1]
        return t[0] == "declared" and self._reaches_inline(t[1], self.ast.id)

    # -- patterns and constructors -----------------------------------------------------
    def pattern(self, variant, used):
        ty = self.ast_ty()
        name = self.variant_ident(variant)
        if not variant.fields:
            return f"{ty}::{name}"
        if variant.newtype or variant.tuple:
            binds = [v(i) if i in used else "_" for i in range(len(variant.fields))]
            return f"{ty}::{name}({', '.join(binds)})"
        fields = []
        for i, f in enumerate(variant.fields):
            fname = ident(snake(f.name))
            fields.append(f"{fname}: {v(i)}" if i in used else f"{fname}: _")
        return f"{ty}::{name} {{ {', '.join(fields)} }}"

    def construct(self, variant, values):
        ty = self.ast_ty()
        name = self.variant_ident(variant)
        values = [f"Box::new({value})" if self.boxed(variant, i) else value
                  for i, value in enumerate(values)]
        if not variant.fields:
            return f"{ty}::{name}"
        if variant.newtype or variant.tuple:
            return f"{ty}::{name}({', '.join(values)})"
        fields = [f"{ident(snake(f.name))}: {value}" for f, value in zip(variant.fields, values)]
        return f"{ty}::{name} {{ {', '.join(fields)} }}"

    def construct_op(self, op, operands):
        it = iter(operands)
        values = []
        for i in range(len(op.variant.fields)):
            if op.case is not None and op.case[0] == i:
                values.append(self.case_value(op))
            else:
                values.append(next(it, ""))
        return self.construct(op.variant, values)

    def literal(self, value):
        variant = self.literal_variant()
        if variant is None:
            return "unreachable!()"
        return self.construct(variant, [value])

    def used_fields(self, o):
        return list(range(len(o.variant.fields)))

    def other_index(self, o, k):
        idx = [i for i in range(len(o.variant.fields))
               if i not in o.exprs and not (o.case is not None and o.case[0] == i)]
        return idx[k] if k < len(idx) else 0

    # -- the module ----------------------------------------------------------------------
    def emit(self):
        docs = self.module_docs()
        shapes = self.shape_enum()
        errors = lines(
            "/// An evaluation error: a type error, or a read the environment refused. Never a silent `false`.",
            "#[derive(Clone, Debug, PartialEq, Eq)]",
            "pub struct EvalError(pub String);",
            "impl fmt::Display for EvalError {",
            "fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
            "f.write_str(&self.0)",
            "}",
            "}",
            "impl std::error::Error for EvalError {}",
        )
        return lines(
            docs,
            "use std::fmt;",
            "use crate::types;",
            shapes,
            errors,
            self.traits(),
            self.parser(),
            self.printer(),
            self.evaluator(),
            self.checker(),
        )

    def module_docs(self):
        out = [f" {self.lang['name']} (`{self.lang['id']}`): its parser, printer, static checker and evaluator, "
               "generated from the language entity and specc's primitive catalogue."]
        if self.lang.get("description"):
            out.append("")
            out.append(" " + " ".join(self.lang["description"].split()))
        out.append("")
        out.append(f" Expressions are `types::{pascal(self.ast.id)}` and evaluate to `types::{pascal(self.values.id)}`. "
                   "The printer (`Display`) prints the authoring syntax `parse` reads back.")
        items = self.operator_docs()
        out.append("")
        out.append(" Operators:")
        out.append("")
        out.extend(f" - {i}" for i in items)
        return "\n".join(f"//!{line}" for line in _doc_attribute_lines(out))

    def shape_enum(self):
        any_shape = self.lang.get("anyShape")
        body = []
        for s in self.shapes:
            if s == any_shape:
                body.append(f"/// The shape `{s}`: null, and what the check cannot pin down.")
            else:
                body.append(f"/// The shape `{s}`.")
            body.append(f"{ident(pascal(s))},")
        return lines(
            "/// The statically known shape of an expression.",
            "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
            "pub enum Shape {",
            *body,
            "}",
        )

    def traits(self):
        value = self.value_ty()
        env, type_env = [], []
        records = bool(self.record_scopes) and (self.uses("Var") or self.uses("Through"))
        scope = self.scope_enum_path()
        if records:
            env.append(lines(
                "/// The record a record scope reads, or `None` when the scope has none (such as the old record on a create).",
                f"fn record(&self, scope: &{scope}) -> Option<&dyn Record>;"))
            type_env.append(lines(
                "/// The shape of a field that is not a system attribute: of the definition site's record, or, with `through`, of the record that reference field points at. An error when the name is not a field id or names no field.",
                "fn field_shape(&self, through: Option<&str>, name: &str) -> Result<Shape, String>;"))
            record = lines(
                "/// A record an expression reads.",
                "pub trait Record {",
                "/// A system attribute the scope declares (only those are asked for).",
                f"fn system_attribute(&self, name: &str) -> {value};",
                "/// A field's value, null when unset; an error, with the reason, when the name is not a valid field id.",
                f"fn field(&self, name: &str) -> Result<{value}, String>;",
                "}")
        else:
            record = ""
        if self.uses("Through"):
            target = self.payload_ty("ref")
            env.append(lines(
                "/// The record a reference field of the scope's record points at: `None` when it does not exist; an error when the field is not a single reference, or the reference cannot be followed here.",
                f"fn follow(&self, scope: &{scope}, field: &str, target: &{target}) -> Result<Option<Box<dyn Record + '_>>, EvalError>;"))
            type_env.append(lines(
                "/// Checks that a field of the definition site's record is a single reference to an existing object type.",
                "fn follow(&self, field: &str) -> Result<(), String>;"))
        if self.uses("AncestorOf"):
            id_ = self.payload_ty("ref")
            env.append(lines(
                "/// Whether `target` is `from` or one of its ancestors: the walk from `from` through `field` of the object type `object`, bounded (WG-5510). An error when the walk is longer than the limit, returns to a record it visited, or meets a record the snapshot does not cover.",
                f"fn ancestor_of(&self, object: &str, field: &str, target: &{id_}, from: &{id_}) -> Result<bool, EvalError>;"))
            type_env.append(lines(
                "/// Checks that `field` of the object type `object` is a single reference to `object`, so that the walk can follow it.",
                "fn ancestor_of(&self, object: &str, field: &str) -> Result<(), String>;"))
        if self.uses("Param"):
            env.append(lines(
                "/// A named parameter, `None` when it is not supplied.",
                f"fn param(&self, name: &str) -> Option<{value}>;"))
            type_env.append(lines(
                "/// Whether the definition site declares the parameter.",
                "fn has_param(&self, name: &str) -> bool;"))
        if self.uses("Now"):
            time = self.payload_ty("time")
            env.append(lines(
                "/// The context timestamp.",
                f"fn now(&self) -> {time};"))
        if self.uses("Principal"):
            text = self.payload_ty("string")
            env.append(lines(
                "/// The acting principal's id for a user, `None` for an anonymous or system principal.",
                f"fn principal(&self) -> Option<{text}>;"))
        if self.uses("HasRole"):
            env.append(lines(
                "/// Whether the acting principal holds the role.",
                "fn has_role(&self, role: &str) -> bool;"))
            type_env.append(lines(
                "/// Whether the role is declared at the definition site.",
                "fn has_role(&self, role: &str) -> bool;"))
        return lines(
            record,
            "/// Everything an expression may observe.",
            "pub trait Env {",
            *env,
            "}",
            "/// What an expression may refer to at its definition site.",
            "pub trait TypeEnv {",
            *type_env,
            "}",
        )

    # -- parser ------------------------------------------------------------------------------
    def parser(self):
        ast = self.ast_ty()
        symbols = self.symbol_table()
        longest = max((len(s) for s in symbols), default=1)
        count = len(symbols)
        words = any((o.form.kind == "binary" and not o.form.symbol) or o.form.kind == "prefix" for o in self.ops)
        idents = any(o.info.prim in ("Var", "Through", "Param", "HasRole") for o in self.ops)
        int_args = any(o.form.kind == "literal" and o.form.form in ("time", "ref") for o in self.ops)
        calls = any(o.form.kind == "call" for o in self.ops)
        if words:
            word_fn = lines(
                "fn word(&mut self, word: &str) -> bool {",
                "if matches!(self.peek(), Some(Token::Ident(w)) if w == word) {",
                "self.at += 1;",
                "true",
                "} else {",
                "false",
                "}",
                "}")
        else:
            word_fn = ""
        if idents:
            ident_fn = lines(
                "fn ident(&mut self) -> Result<String, String> {",
                "match self.next() {",
                "Some(Token::Ident(name)) => Ok(name),",
                'other => Err(format!("expected a name, found {other:?}")),',
                "}",
                "}")
        else:
            ident_fn = ""
        if int_args:
            int_fn = lines(
                "fn int_arg(&mut self) -> Result<i64, String> {",
                'self.expect("(")?;',
                "let value = match self.next() {",
                "Some(Token::Int(i)) => i,",
                'other => return Err(format!("expected a number, found {other:?}")),',
                "};",
                'self.expect(")")?;',
                "Ok(value)",
                "}")
        else:
            int_fn = ""
        top = self.top_level()
        if calls:
            args_fn = lines(
                f"fn args<const N: usize>(&mut self) -> Result<[{ast}; N], String> {{",
                'self.expect("(")?;',
                "let mut args = Vec::new();",
                "for i in 0..N {",
                "if i > 0 {",
                'self.expect(",")?;',
                "}",
                f"args.push(self.{top}()?);",
                "}",
                'self.expect(")")?;',
                "args.try_into()",
                '.map_err(|_| "an argument list of the wrong length".to_string())',
                "}")
        else:
            args_fn = ""
        levels = self.level_fns()
        primary = self.primary_fn()
        minus = any(o.form.kind == "binary" and o.form.symbol and o.form.token.startswith("-") for o in self.ops)
        if minus:
            words_ = [lit_str(o.form.token) for o in self.ops
                      if (o.form.kind == "binary" and not o.form.symbol) or o.form.kind == "prefix"]
            n = len(words_)
            sign_test = "&& !ends_operand(tokens.last())"
            ends_operand = lines(
                "/// Whether a token ends an operand, so that a `-` after it is the binary operator rather than the sign of a literal.",
                "fn ends_operand(token: Option<&Token>) -> bool {",
                f"const WORD_OPERATORS: [&str; {n}] = [{', '.join(words_)}];",
                "match token {",
                "Some(Token::Int(_) | Token::Str(_)) => true,",
                'Some(Token::Sym(s)) => *s == ")" || *s == "]",',
                "Some(Token::Ident(w)) => !WORD_OPERATORS.contains(&w.as_str()),",
                "None => false,",
                "}",
                "}")
        else:
            sign_test, ends_operand = "", ""
        symbols_ = [lit_str(s) for s in symbols]
        tokenizer = fill(r"""
fn tokenize(source: &str) -> Result<Vec<Token>, String> {
const SYMBOLS: [&str; @count@] = [@symbols@];
let chars: Vec<char> = source.chars().collect();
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
|| (c == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit) @sign_test@)
{
let start = i;
i += 1;
while i < chars.len() && chars[i].is_ascii_digit() {
i += 1;
}
let text: String = chars[start..i].iter().collect();
tokens.push(Token::Int(
text.parse().map_err(|_| format!("number out of range: {text}"))?,
));
} else if c == '\'' {
let mut text = String::new();
i += 1;
loop {
match chars.get(i) {
None => return Err("unterminated string".into()),
Some('\'') => break,
Some('\\') => {
i += 1;
match chars.get(i) {
Some('n') => text.push('\n'),
Some(c @ ('\'' | '\\')) => text.push(*c),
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
let rest: String = chars[i..chars.len().min(i + @longest@)].iter().collect();
let symbol = SYMBOLS
.iter()
.find(|s| rest.starts_with(**s))
.ok_or_else(|| format!("unexpected character {c:?}"))?;
tokens.push(Token::Sym(symbol));
i += symbol.chars().count();
}
}
Ok(tokens)
}
""".strip("\n"), count=str(count), symbols=", ".join(symbols_), sign_test=sign_test, longest=str(longest))
        return lines(
            "#[derive(Clone, Debug, PartialEq)]",
            "enum Token {",
            "Ident(String),",
            "Int(i64),",
            "Str(String),",
            "Sym(&'static str),",
            "}",
            ends_operand,
            tokenizer,
            "struct Parser {",
            "tokens: Vec<Token>,",
            "at: usize,",
            "}",
            "impl Parser {",
            "fn peek(&self) -> Option<&Token> {",
            "self.tokens.get(self.at)",
            "}",
            "fn next(&mut self) -> Option<Token> {",
            "let token = self.tokens.get(self.at).cloned();",
            "self.at += 1;",
            "token",
            "}",
            word_fn,
            "fn sym(&mut self, symbol: &str) -> bool {",
            "if matches!(self.peek(), Some(Token::Sym(s)) if * s == symbol) {",
            "self.at += 1;",
            "true",
            "} else {",
            "false",
            "}",
            "}",
            "fn expect(&mut self, symbol: &str) -> Result<(), String> {",
            "if self.sym(symbol) {",
            "Ok(())",
            "} else {",
            'Err(format!("expected {symbol:?}, found {:?}", self.peek()))',
            "}",
            "}",
            ident_fn,
            int_fn,
            args_fn,
            levels,
            primary,
            "}",
            "/// Parses an expression from its authoring syntax.",
            f"pub fn parse(source: &str) -> Result<{ast}, String> {{",
            "let mut parser = Parser {",
            "tokens: tokenize(source)?,",
            "at: 0,",
            "};",
            f'let expr = parser.{top}().map_err(|e| format!("{{e}} in {{source:?}}"))?;',
            "match parser.peek() {",
            "None => Ok(expr),",
            'Some(extra) => Err(format!("unexpected {extra:?} after the expression in {source:?}")),',
            "}",
            "}",
        )

    def level_fns(self):
        ast = self.ast_ty()
        levels = self.levels()
        out = []

        def matcher(symbol, token):
            token = lit_str(token)
            return f"self.sym({token})" if symbol else f"self.word({token})"

        for k, (precedence, ops) in enumerate(levels):
            this = f"level_{k}"
            nxt = f"level_{k + 1}" if k + 1 < len(levels) else "primary"
            doc = f" Precedence {precedence}."
            prefixes = []
            for o in ops:
                if o.form.kind == "prefix":
                    m = matcher(False, o.form.token)
                    built = self.construct_op(o, [f"self.{this}()?"])
                    prefixes.append(lines(f"if {m} {{", f"return Ok({built});", "}"))
            binaries = [o for o in ops if o.form.kind == "binary"]
            assoc = binaries[0].form.assoc if binaries else None
            if assoc is None:
                body = f"self.{nxt}()"
            elif assoc == "nary":
                o = binaries[0]
                m = matcher(o.form.symbol, o.form.token)
                built = self.construct_op(o, ["items"])
                body = lines(
                    f"let mut items = vec![self.{nxt}()?];",
                    f"while {m} {{",
                    f"items.push(self.{nxt}()?);",
                    "}",
                    f"Ok(if items.len() == 1 {{ items.remove(0) }} else {{ {built} }})")
            elif assoc == "none":
                arms = []
                for o in binaries:
                    m = matcher(o.form.symbol, o.form.token)
                    built = self.construct_op(o, ["left", f"self.{nxt}()?"])
                    arms.append(lines(f"if {m} {{", f"return Ok({built});", "}"))
                body = lines(f"let left = self.{nxt}()?;", *arms, "Ok(left)")
            elif assoc == "left":
                arms = []
                for o in binaries:
                    m = matcher(o.form.symbol, o.form.token)
                    built = self.construct_op(o, ["left", f"self.{nxt}()?"])
                    arms.append(lines(f"if {m} {{", f"left = {built};", "continue;", "}"))
                body = lines(f"let mut left = self.{nxt}()?;", "loop {", *arms, "return Ok(left);", "}")
            else:  # right
                arms = []
                for o in binaries:
                    m = matcher(o.form.symbol, o.form.token)
                    built = self.construct_op(o, ["left", f"self.{this}()?"])
                    arms.append(lines(f"if {m} {{", f"return Ok({built});", "}"))
                body = lines(f"let left = self.{nxt}()?;", *arms, "Ok(left)")
            out.append(lines(
                f"///{doc}",
                f"fn {this}(&mut self) -> Result<{ast}, String> {{",
                *prefixes,
                body,
                "}"))
        return lines(*out)

    def primary_fn(self):
        ast = self.ast_ty()
        top = self.top_level()
        token_arms = []
        if self.has_form("int"):
            lit = self.literal(f"{self.value('int')}(i)")
            token_arms.append(f"Some(Token::Int(i)) => Ok({lit}),")
        if self.has_form("string"):
            lit = self.literal(f"{self.value('string')}(s)")
            token_arms.append(f"Some(Token::Str(s)) => Ok({lit}),")
        token_arms.append(lines(
            'Some(Token::Sym("(")) => {',
            f"let inner = self.{top}()?;",
            'self.expect(")")?;',
            "Ok(inner)",
            "}"))
        if self.has_form("list"):
            lst = self.value("list")
            lit = self.literal(f"{lst}(items)")
            lv = self.literal_variant()
            pattern = self.pattern(lv, [0]) if lv is not None else ""
            token_arms.append(lines(
                'Some(Token::Sym("[")) => {',
                "let mut items = Vec::new();",
                'while !self.sym("]") {',
                "if !items.is_empty() {",
                'self.expect(",")?;',
                "}",
                "match self.primary()? {",
                f"{pattern} => items.push(v0),",
                'other => return Err(format!("a list holds literals only, found {other}")),',
                "}",
                "}",
                f"Ok({lit})",
                "}"))
        word_arms = []
        if self.has_form("bool"):
            b = self.value("bool")
            t = self.literal(f"{b}(true)")
            f = self.literal(f"{b}(false)")
            word_arms.append(f'"true" => Ok({t}),')
            word_arms.append(f'"false" => Ok({f}),')
        if self.has_form("null"):
            n = self.value("null")
            lit = self.literal(n)
            word_arms.append(f'"null" => Ok({lit}),')
        for o in self.ops:
            if o.form.kind != "scope":
                continue
            token = o.form.token
            prim = o.info.prim
            if prim in ("Now", "Principal") and token is not None:
                t = lit_str(token)
                built = self.construct_op(o, [])
                word_arms.append(f"{t} => Ok({built}),")
            elif prim == "Param" and token is not None:
                t = lit_str(token)
                if self.text_decl(o.variant, 0) is not None:
                    convert = self.text_conversion(o.variant, 0, "name")
                    built = self.construct(o.variant, ["name"])
                    word_arms.append(lines(
                        f"{t} => {{",
                        'self.expect(".")?;',
                        "let name = self.ident()?;",
                        convert,
                        f"Ok({built})",
                        "}"))
                else:
                    built = self.construct(o.variant, ["self.ident()?"])
                    word_arms.append(lines(
                        f"{t} => {{",
                        'self.expect(".")?;',
                        f"Ok({built})",
                        "}"))
            elif prim == "HasRole" and token is not None:
                t = lit_str(token)
                convert = self.text_conversion(o.variant, 0, "name")
                built = self.construct(o.variant, ["name"])
                word_arms.append(lines(
                    f"{t} => {{",
                    'self.expect("(")?;',
                    "let name = self.ident()?;",
                    convert,
                    'self.expect(")")?;',
                    f"Ok({built})",
                    "}"))
        var = next((o for o in self.ops if o.info.prim == "Var"), None)
        through = next((o for o in self.ops if o.info.prim == "Through"), None)
        if var is not None or through is not None:
            names = " | ".join(lit_str(s.name) for s in self.record_scopes)
            scope_arms = [f"{lit_str(s.name)} => {self.scope_value(s.value)}," for s in self.record_scopes]
            through_built = (self.construct(through.variant, ["which", "attribute", "self.ident()?"])
                             if through is not None else None)
            var_built = (self.construct(var.variant, ["which", "attribute"]) if var is not None else None)
            if var_built is not None and through_built is not None:
                rest = lines('if self.sym(".") {', f"Ok({through_built})", "} else {", f"Ok({var_built})", "}")
            elif var_built is not None:
                rest = f"Ok({var_built})"
            elif through_built is not None:
                rest = lines('self.expect(".")?;', f"Ok({through_built})")
            else:
                rest = "unreachable!()"
            word_arms.append(lines(
                f"{names} => {{",
                'self.expect(".")?;',
                "let which = match name.as_str() {",
                *scope_arms,
                '_ => unreachable!("the arm matched a record scope"),',
                "};",
                "let attribute = self.ident()?;",
                rest,
                "}"))
        if self.has_form("time"):
            t = self.value("time")
            if self.payload("time") == "u64":
                value = 'u64::try_from(self.int_arg()?).map_err(|_| "a time is not negative")?'
            else:
                value = "self.int_arg()?"
            value = self.wrap_payload("time", value)
            lit = self.literal(f"{t}({value})")
            word_arms.append(f'"time" => Ok({lit}),')
        if self.has_form("ref"):
            r = self.value("ref")
            if self.payload("ref") == "i64":
                value = "self.int_arg()?"
            else:
                value = 'u64::try_from(self.int_arg()?).map_err(|_| "a record id is not negative")?'
            value = self.wrap_payload("ref", value)
            lit = self.literal(f"{r}({value})")
            word_arms.append(f'"ref" => Ok({lit}),')
        for o in self.ops:
            if o.form.kind != "call":
                continue
            t = lit_str(o.form.token)
            n = len(o.exprs)
            names = [f"a{i}" for i in range(n)]
            built = self.construct_op(o, list(names))
            word_arms.append(lines(
                f"{t} => {{",
                f"let [{', '.join(names)}] = self.args::<{n}>()?;",
                f"Ok({built})",
                "}"))
        return lines(
            f"fn primary(&mut self) -> Result<{ast}, String> {{",
            "match self.next() {",
            *token_arms,
            "Some(Token::Ident(name)) => match name.as_str() {",
            *word_arms,
            'other => Err(format!("unknown name {other:?}")),',
            "},",
            'other => Err(format!("unexpected {other:?}")),',
            "}",
            "}")

    # -- printer ------------------------------------------------------------------------------
    def printer(self):
        ast = self.ast_ty()
        value = self.value_ty()
        arms = []
        for variant, ops in self.by_variant():
            first = ops[0]
            if first.form.kind == "literal":
                arms.append(f"{self.pattern(variant, [0])} => write_value(v0, f),")
                continue
            if first.case is not None:
                ci = first.case[0]
                used = list(first.exprs) + [ci]
                pattern = self.pattern(variant, used)
                inner = [f"{self.case_value(o)} => {self.print_op(o)}," for o in ops]
                arms.append(lines(f"{pattern} => match {v(ci)} {{", *inner, "},"))
                continue
            used = list(range(len(variant.fields)))
            arms.append(f"{self.pattern(variant, used)} => {self.print_op(first)},")
        value_arms = []
        for name, form in self.value_forms:
            vi = ident(pascal(name))
            if form == "null":
                value_arms.append(f'{value}::{vi} => f.write_str("null"),')
            elif form in ("bool", "int"):
                value_arms.append(f'{value}::{vi}(x) => write!(f, "{{x}}"),')
            elif form == "time":
                value_arms.append(f'{value}::{vi}(x) => write!(f, "time({{x}})"),')
            elif form == "ref":
                value_arms.append(f'{value}::{vi}(x) => write!(f, "ref({{x}})"),')
            elif form == "string":
                value_arms.append(fill(r"""
@v@::@i@(s) => {
f.write_str("'")?;
for c in s.chars() {
match c {
'\'' => f.write_str("\\'")?,
'\\' => f.write_str("\\\\")?,
'\n' => f.write_str("\\n")?,
c => write!(f, "{c}")?,
}
}
f.write_str("'")
}
""".strip("\n"), v=value, i=vi))
            else:
                value_arms.append(fill(r"""
@v@::@i@(items) => {
f.write_str("[")?;
for (i, item) in items.iter().enumerate() {
if i > 0 {
f.write_str(", ")?;
}
write_value(item, f)?;
}
f.write_str("]")
}
""".strip("\n"), v=value, i=vi))
        if self.literal_variant() is not None:
            write_value = lines(
                f"fn write_value(value: &{value}, f: &mut fmt::Formatter<'_>) -> fmt::Result {{",
                "match value {",
                *value_arms,
                "}",
                "}")
        else:
            write_value = ""
        if any(o.form.kind == "binary" and o.form.assoc == "nary" for o in self.ops):
            joined = fill(r"""
fn write_joined(items: &[@ast@], word: &str, identity: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
""".strip("\n"), ast=ast)
        else:
            joined = ""
        if self.uses("Var") or self.uses("Through"):
            scope = self.scope_enum_path()
            sarms = [f"{self.scope_value(s.value)} => {lit_str(s.name)}," for s in self.record_scopes]
            scope_word = lines(
                f"fn scope_word(scope: &{scope}) -> &'static str {{",
                "match scope {",
                *sarms,
                "}",
                "}")
        else:
            scope_word = ""
        return lines(
            write_value,
            joined,
            scope_word,
            "/// The authoring syntax: what `parse` reads back.",
            f"impl fmt::Display for {ast} {{",
            "fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
            "match self {",
            *arms,
            "}",
            "}",
            "}")

    def print_op(self, o):
        ex = [f"{{v{i}}}" for i in o.exprs]
        others = o.others()
        f = o.form
        if f.kind == "binary" and f.assoc == "nary":
            items = v(o.exprs[0])
            identity = lit_str("true" if o.info.prim == "And3" else "false")
            return f"write_joined({items}, {lit_str(f.token)}, {identity}, f)"
        if f.kind == "binary":
            fmt = lit_str(f"({ex[0]} {f.token} {ex[1]})")
            return f"write!(f, {fmt})"
        if f.kind == "prefix":
            fmt = lit_str(f"{f.token}({ex[0]})")
            return f"write!(f, {fmt})"
        if f.kind == "call":
            fmt = lit_str(f"{f.token}({', '.join(ex)})")
            return f"write!(f, {fmt})"
        if f.kind == "literal":
            return "write_value(v0, f)"
        prim = o.info.prim
        token = f.token
        if prim == "Var":
            scope = v(others[0])
            fmt = lit_str(f"{{}}.{{v{others[1]}}}")
            return f"write!(f, {fmt}, scope_word({scope}))"
        if prim == "Through":
            scope = v(others[0])
            fmt = lit_str(f"{{}}.{{v{others[1]}}}.{{v{others[2]}}}")
            return f"write!(f, {fmt}, scope_word({scope}))"
        if prim == "Param":
            fmt = lit_str(f"{token or ''}.{{v{others[0]}}}")
            return f"write!(f, {fmt})"
        if prim == "HasRole":
            fmt = lit_str(f"{token or ''}({{v{others[0]}}})")
            return f"write!(f, {fmt})"
        word = lit_str(token or "")
        return f"f.write_str({word})"

    # -- evaluator ----------------------------------------------------------------------------
    def evaluator(self):
        ast = self.ast_ty()
        value = self.value_ty()
        null = self.value("null")
        arms = []
        for variant, ops in self.by_variant():
            first = ops[0]
            if first.form.kind == "literal":
                arms.append(f"{self.pattern(variant, [0])} => v0.clone(),")
                continue
            used = self.used_fields(first)
            pattern = self.pattern(variant, used)
            if first.case is not None:
                ci = first.case[0]
                inner = [f"{self.case_value(o)} => {self.eval_op(o)}," for o in ops]
                arms.append(lines(f"{pattern} => match {v(ci)} {{", *inner, "},"))
            else:
                arms.append(f"{pattern} => {self.eval_op(first)},")
        helpers = []
        kinds = []
        for name, form in self.value_forms:
            vi = ident(pascal(name))
            kind = wl.LITERAL_FORMS.get(form, "")
            if form == "null":
                kinds.append(f"{value}::{vi} => {lit_str(kind)},")
            else:
                kinds.append(f"{value}::{vi}(_) => {lit_str(kind)},")
        helpers.append(lines(
            "/// The kind of a value, as evaluation errors name it.",
            f"fn kind(value: &{value}) -> &'static str {{",
            "match value {",
            *kinds,
            "}",
            "}",
            f"fn type_error(op: &str, value: &{value}) -> EvalError {{",
            'EvalError(format!("{op} does not apply to a {}", kind(value)))',
            "}"))
        if self.uses("Var") or self.uses("Through"):
            scope = self.scope_enum_path()
            helpers.append(lines(
                "/// A field or system attribute of a record; null when there is no record.",
                f"fn attribute(record: Option<&dyn Record>, scope: &{scope}, name: &str) -> Result<{value}, EvalError> {{",
                "let Some(record) = record else {",
                f"return Ok({null});",
                "};",
                "if system_attribute_shape(scope, name).is_some() {",
                "return Ok(record.system_attribute(name));",
                "}",
                "record",
                ".field(name)",
                '.map_err(|_| EvalError(format!("unknown attribute {name}")))',
                "}"))
        if self.uses("And3") or self.uses("Or3"):
            b = self.value("bool")
            helpers.append(lines(
                "/// Kleene logic over operands evaluated left to right: `decisive` (false for and, true for or) ends the run.",
                "fn kleene(",
                f"values: impl Iterator<Item = Result<{value}, EvalError>>,",
                "decisive: bool,",
                "op: &str,",
                f") -> Result<{value}, EvalError> {{",
                "let mut saw_null = false;",
                "for value in values {",
                "match value? {",
                f"{b}(b) if b == decisive => return Ok({b}(decisive)),",
                f"{b}(_) => {{}}",
                f"{null} => saw_null = true,",
                "other => return Err(type_error(op, &other)),",
                "}",
                "}",
                f"Ok(if saw_null {{ {null} }} else {{ {b}(!decisive) }})",
                "}"))
        compares = ["Eq", "Ne", "Lt", "Le", "Gt", "Ge"]
        if any(self.uses(p) for p in compares):
            b = self.value("bool")
            helpers.append(lines(
                "/// Null when either side is null; an error when the two are of different kinds.",
                f"fn comparable(left: &{value}, right: &{value}) -> Result<bool, EvalError> {{",
                f"if matches!(left, {null}) || matches!(right, {null}) {{",
                "return Ok(false);",
                "}",
                "if kind(left) != kind(right) {",
                "return Err(EvalError(format!(",
                '"cannot compare a {} with a {}",',
                "kind(left),",
                "kind(right)",
                ")));",
                "}",
                "Ok(true)",
                "}",
                f"fn equality(left: {value}, right: {value}, equal: bool) -> Result<{value}, EvalError> {{",
                "if !comparable(&left, &right)? {",
                f"return Ok({null});",
                "}",
                f"Ok({b}((left == right) == equal))",
                "}"))
            if any(self.uses(p) for p in ["Lt", "Le", "Gt", "Ge"]):
                ordered = []
                for f in ("int", "time", "string"):
                    if self.has_form(f):
                        path = self.value(f)
                        ordered.append(f"({path}(a), {path}(b)) => a.cmp(b),")
                helpers.append(lines(
                    "fn order(",
                    f"left: {value},",
                    f"right: {value},",
                    "test: fn(std::cmp::Ordering) -> bool,",
                    f") -> Result<{value}, EvalError> {{",
                    "if !comparable(&left, &right)? {",
                    f"return Ok({null});",
                    "}",
                    "let ordering = match (&left, &right) {",
                    *ordered,
                    '_ => return Err(type_error("ordering", &left)),',
                    "};",
                    f"Ok({b}(test(ordering)))",
                    "}"))
        if self.uses("IsSlug"):
            helpers.append(r"""
/// Whether a string is a slug: `[a-z0-9]+(-[a-z0-9]+)*`.
pub fn is_slug(s: &str) -> bool {
!s.is_empty()
&& s.split('-').all(|part| {
!part.is_empty()
&& part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
})
}
""".strip("\n"))
        if self.uses("Graphemes"):
            helpers.append(r"""
/// The number of extended grapheme clusters of a string (UAX #29): the characters a reader sees.
pub fn graphemes(s: &str) -> i64 {
use unicode_segmentation::UnicodeSegmentation;
s.graphemes(true).count() as i64
}
""".strip("\n"))
        if self.uses("AncestorOf"):
            lit = next((self.variant_ident(o.variant) for o in self.ops if o.info.prim == "Literal"), None)
            if lit is None:
                raise ValueError("the language has a literal operator")
            text = self.value("string")
            helpers.append(lines(
                "/// The text of a string literal operand of ancestor_of: the object type or the field it names (WG-5510). Any other operand is an error.",
                f"pub fn literal_text(expr: &{ast}) -> Result<String, String> {{",
                "match expr {",
                f"{ast}::{lit}({text}(text)) => Ok(text.clone()),",
                '_ => Err("ancestor_of takes a string literal here".to_string()),',
                "}",
                "}"))
        if self.uses("IsEmoji"):
            helpers.append(_EMOJI_TEXT.strip("\n"))
        if any(o.info.prim in wl.CHECKED_INT for o in self.ops):
            overflow = lit_str(INTEGER_OVERFLOW)
            helpers.append(lines(
                "/// The largest magnitude of an integer of checked arithmetic, 2^53-1: what Rust and JavaScript both hold exactly.",
                f"const SAFE_INT: i64 = {SAFE_INT};",
                "/// An operand of checked arithmetic: within ±(2^53-1), or the error `integer-overflow`.",
                "fn safe(value: i64) -> Result<i64, EvalError> {",
                "if (-SAFE_INT..=SAFE_INT).contains(&value) {",
                "Ok(value)",
                "} else {",
                f"Err(EvalError({overflow}.to_string()))",
                "}",
                "}",
                "/// The result of checked arithmetic: an `i64` operation that did not overflow and lies within ±(2^53-1), or the error `integer-overflow`. Never wrapped or saturated.",
                "fn checked(value: Option<i64>) -> Result<i64, EvalError> {",
                "match value {",
                "Some(value) => safe(value),",
                f"None => Err(EvalError({overflow}.to_string())),",
                "}",
                "}"))
        if self.uses("ConcatChecked"):
            helpers.append(lines(
                "/// The longest string `concat` builds, in bytes of UTF-8.",
                f"const MAX_TEXT_BYTES: usize = {MAX_TEXT_BYTES};"))
        b = self.value("bool")
        return lines(
            *helpers,
            "/// Evaluates an expression. Total and deterministic; a type error is an error, never a silent `false`.",
            f"pub fn eval(expr: &{ast}, env: &dyn Env) -> Result<{value}, EvalError> {{",
            "Ok(match expr {",
            *arms,
            "})",
            "}",
            "/// Evaluates to a definite truth value: only `true` passes.",
            f"pub fn holds(expr: &{ast}, env: &dyn Env) -> Result<bool, EvalError> {{",
            f"Ok(eval(expr, env)? == {b}(true))",
            "}")

    def eval_op(self, o):
        null = self.value("null")
        others = [v(i) for i in o.others()]

        def e(k):
            return v(o.exprs[k])
        label = lit_str(o.token())

        def b():
            return self.value("bool")
        prim = o.info.prim
        if prim in ("Literal", "ListLiteral"):
            return "v0.clone()"
        if prim == "Var":
            scope, name = others[0], others[1]
            return f"attribute(env.record({scope}), {scope}, {name})?"
        if prim == "Through":
            scope, field, target = others[0], others[1], others[2]
            r = self.value("ref")
            return lines(
                f"match env.record({scope}) {{",
                f"None => {null},",
                f"Some(record) => match record.field({field}).map_err(EvalError)? {{",
                f"{null} => {null},",
                f"{r}(id) => match env.follow({scope}, {field}, &id)? {{",
                f"Some(found) => attribute(Some(&*found), {scope}, {target})?,",
                f"None => {null},",
                "},",
                'other => return Err(type_error("following a reference", &other)),',
                "},",
                "}")
        if prim == "Param":
            name = self.text_ref(o.variant, self.other_index(o, 0))
            return f"env.param({name}).unwrap_or({null})"
        if prim == "Now":
            t = self.value("time")
            return f"{t}(env.now())"
        if prim == "Principal":
            s = self.value("string")
            return lines(
                "match env.principal() {",
                f"Some(id) => {s}(id),",
                f"None => {null},",
                "}")
        if prim == "HasRole":
            role = self.text_ref(o.variant, self.other_index(o, 0))
            return f"{b()}(env.has_role({role}))"
        if prim == "Not3":
            x, bb = e(0), b()
            return lines(
                f"match eval({x}, env)? {{",
                f"{bb}(x) => {bb}(!x),",
                f"{null} => {null},",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim in ("And3", "Or3"):
            items = e(0)
            decisive = "true" if prim == "Or3" else "false"
            return f"kleene({items}.iter().map(|item| eval(item, env)), {decisive}, {label})?"
        if prim in ("Eq", "Ne"):
            l, r = e(0), e(1)
            equal = "true" if prim == "Eq" else "false"
            return f"equality(eval({l}, env)?, eval({r}, env)?, {equal})?"
        if prim in ("Lt", "Le", "Gt", "Ge"):
            l, r = e(0), e(1)
            test = {"Lt": "std::cmp::Ordering::is_lt", "Le": "std::cmp::Ordering::is_le",
                    "Gt": "std::cmp::Ordering::is_gt"}.get(prim, "std::cmp::Ordering::is_ge")
            return f"order(eval({l}, env)?, eval({r}, env)?, {test})?"
        if prim == "InList":
            item, lst = e(0), e(1)
            l = self.value("list")
            bb = b()
            return lines(
                f"match (eval({item}, env)?, eval({lst}, env)?) {{",
                f"({null}, _) | (_, {null}) => {null},",
                f"(item, {l}(items)) => {bb}(items.contains(&item)),",
                f"(_, other) => return Err(type_error({label}, &other)),",
                "}")
        if prim == "IsNull":
            x, bb = e(0), b()
            return f"{bb}(matches!(eval({x}, env)?, {null}))"
        if prim == "Len":
            x = e(0)
            s, l, i = self.value("string"), self.value("list"), self.value("int")
            return lines(
                f"match eval({x}, env)? {{",
                f"{null} => {null},",
                f"{s}(s) => {i}(s.chars().count() as i64),",
                f"{l}(items) => {i}(items.len() as i64),",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim == "Lower":
            x, s = e(0), self.value("string")
            return lines(
                f"match eval({x}, env)? {{",
                f"{null} => {null},",
                f"{s}(s) => {s}(s.to_lowercase()),",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim == "Contains":
            h, n = e(0), e(1)
            s, l = self.value("string"), self.value("list")
            bb = b()
            return lines(
                f"match (eval({h}, env)?, eval({n}, env)?) {{",
                f"({null}, _) | (_, {null}) => {null},",
                f"({s}(h), {s}(n)) => {bb}(h.contains(n.as_str())),",
                f"({l}(items), needle) => {bb}(items.contains(&needle)),",
                f"(other, _) => return Err(type_error({label}, &other)),",
                "}")
        if prim == "StartsWith":
            t, p = e(0), e(1)
            s, bb = self.value("string"), b()
            return lines(
                f"match (eval({t}, env)?, eval({p}, env)?) {{",
                f"({null}, _) | (_, {null}) => {null},",
                f"({s}(t), {s}(p)) => {bb}(t.starts_with(p.as_str())),",
                f"(other, _) => return Err(type_error({label}, &other)),",
                "}")
        if prim == "Graphemes":
            x = e(0)
            s, i = self.value("string"), self.value("int")
            return lines(
                f"match eval({x}, env)? {{",
                f"{null} => {null},",
                f"{s}(s) => {i}(graphemes(&s)),",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim == "AncestorOf":
            x, y, obj, via = e(0), e(1), e(2), e(3)
            r, bb = self.value("ref"), b()
            return lines(
                "{",
                f"let (x, y) = (eval({x}, env)?, eval({y}, env)?);",
                f"let object = literal_text({obj}).map_err(EvalError)?;",
                f"let via = literal_text({via}).map_err(EvalError)?;",
                "match (x, y) {",
                f"({null}, _) | (_, {null}) => {null},",
                f"({r}(x), {r}(y)) => {bb}(env.ancestor_of(&object, &via, &x, &y)?),",
                f"(other, _) => return Err(type_error({label}, &other)),",
                "}",
                "}")
        if prim == "IsEmoji":
            x, s, bb = e(0), self.value("string"), b()
            return lines(
                f"match eval({x}, env)? {{",
                f"{null} => {null},",
                f"{s}(s) => {bb}(is_emoji(&s)),",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim == "IsSlug":
            x, s, bb = e(0), self.value("string"), b()
            return lines(
                f"match eval({x}, env)? {{",
                f"{null} => {null},",
                f"{s}(s) => {bb}(is_slug(&s)),",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim == "If":
            c, t, otherwise = e(0), e(1), e(2)
            bb = b()
            return lines(
                f"match eval({c}, env)? {{",
                f"{bb}(true) => eval({t}, env)?,",
                f"{bb}(false) | {null} => eval({otherwise}, env)?,",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim in ("AddChecked", "SubChecked", "MulChecked"):
            l, r = e(0), e(1)
            i = self.value("int")
            op = {"AddChecked": "checked_add", "SubChecked": "checked_sub"}.get(prim, "checked_mul")
            if prim != "MulChecked" and self.has_form("time"):
                t = self.value("time")
                time_arm = f"({t}(a), {i}(b)) => {t}(checked(safe(a)?.{op}(safe(b)?))?),"
                left_ok = f"{i}(_) | {t}(_)"
            else:
                time_arm = ""
                left_ok = f"{i}(_)"
            return lines(
                f"match (eval({l}, env)?, eval({r}, env)?) {{",
                f"({null}, _) | (_, {null}) => {null},",
                f"({i}(a), {i}(b)) => {i}(checked(safe(a)?.{op}(safe(b)?))?),",
                time_arm,
                f"({left_ok}, other) => return Err(type_error({label}, &other)),",
                f"(other, _) => return Err(type_error({label}, &other)),",
                "}")
        if prim == "TimeDifference":
            frm, to = e(0), e(1)
            i, t = self.value("int"), self.value("time")
            return lines(
                f"match (eval({frm}, env)?, eval({to}, env)?) {{",
                f"({null}, _) | (_, {null}) => {null},",
                f"({t}(a), {t}(b)) => {i}(checked(safe(b)?.checked_sub(safe(a)?))?),",
                f"({t}(_), other) => return Err(type_error({label}, &other)),",
                f"(other, _) => return Err(type_error({label}, &other)),",
                "}")
        if prim in ("DaysMs", "HoursMs", "MinutesMs"):
            x, i = e(0), self.value("int")
            unit = {"DaysMs": 86_400_000, "HoursMs": 3_600_000}.get(prim, 60_000)
            return lines(
                f"match eval({x}, env)? {{",
                f"{null} => {null},",
                f"{i}(n) => {i}(checked(safe(n)?.checked_mul({unit}))?),",
                f"other => return Err(type_error({label}, &other)),",
                "}")
        if prim == "ConcatChecked":
            l, r = e(0), e(1)
            s = self.value("string")
            too_long = lit_str(STRING_TOO_LONG)
            return lines(
                f"match (eval({l}, env)?, eval({r}, env)?) {{",
                f"({null}, _) | (_, {null}) => {null},",
                f"({s}(a), {s}(b)) => {{",
                "let joined = a + b.as_str();",
                "if joined.len() > MAX_TEXT_BYTES {",
                f"return Err(EvalError({too_long}.to_string()));",
                "}",
                f"{s}(joined)",
                "}",
                f"({s}(_), other) => return Err(type_error({label}, &other)),",
                f"(other, _) => return Err(type_error({label}, &other)),",
                "}")
        if prim == "ToText":
            x, s = e(0), self.value("string")
            arms = [f"{null} => {null},", f"{s}(s) => {s}(s),"]
            for form in ("bool", "int", "time", "ref"):
                if self.has_form(form):
                    path = self.value(form)
                    arms.append(f"{path}(x) => {s}(x.to_string()),")
            covered = ["null", "string", "bool", "int", "time", "ref"]
            if any(f not in covered for _, f in self.value_forms):
                arms.append(f"other => return Err(type_error({label}, &other)),")
            return lines(f"match eval({x}, env)? {{", *arms, "}")
        raise ValueError(f"no evaluation of the primitive {prim}")

    # -- checker ------------------------------------------------------------------------------
    def checker(self):
        ast = self.ast_ty()
        value = self.value_ty()
        any_ = self.any()
        arms = []
        for variant, ops in self.by_variant():
            first = ops[0]
            if first.form.kind == "literal":
                arms.append(f"{self.pattern(variant, [0])} => shape_of_value(v0),")
                continue
            used = self.used_fields(first)
            pattern = self.pattern(variant, used)
            if first.case is not None:
                ci = first.case[0]
                inner = [lines(f"{self.case_value(o)} => {{", self.check_op(o), "}") for o in ops]
                arms.append(lines(f"{pattern} => match {v(ci)} {{", *inner, "},"))
            else:
                arms.append(lines(f"{pattern} => {{", self.check_op(first), "}"))
        helpers = [lines(
            "fn expect(shape: Shape, allowed: &[Shape], what: &str) -> Result<(), String> {",
            f"if shape == {any_} || allowed.contains(&shape) {{",
            "Ok(())",
            "} else {",
            'Err(format!("{what} does not accept a {shape:?} operand"))',
            "}",
            "}")]
        if self.literal_variant() is not None:
            sarms = []
            for name, shape in self.value_shapes:
                vi = ident(pascal(name))
                form = next((f for n, f in self.value_forms if n == name), "")
                s = self.shape(shape)
                if form == "null":
                    sarms.append(f"{value}::{vi} => {s},")
                else:
                    sarms.append(f"{value}::{vi}(_) => {s},")
            helpers.append(lines(
                f"fn shape_of_value(value: &{value}) -> Shape {{",
                "match value {",
                *sarms,
                "}",
                "}"))
        if self.uses("Var") or self.uses("Through"):
            scope = self.scope_enum_path()
            groups = []
            for s in self.record_scopes:
                for attrs, values in groups:
                    if attrs == s.attributes:
                        values.append(s.value)
                        break
                else:
                    groups.append((s.attributes, [s.value]))
            garms = []
            for attributes, values in groups:
                vals = " | ".join(self.scope_value(x) for x in values)
                inner = [f"{lit_str(n)} => Some({self.shape(s)})," for n, s in attributes]
                garms.append(lines(f"{vals} => match name {{", *inner, "_ => None,", "},"))
            helpers.append(lines(
                "/// The shape of a system attribute the scope declares, `None` for any other name.",
                f"fn system_attribute_shape(scope: &{scope}, name: &str) -> Option<Shape> {{",
                "match scope {",
                *garms,
                "}",
                "}",
                f"fn attribute_shape(env: &dyn TypeEnv, through: Option<&str>, scope: &{scope}, name: &str) -> Result<Shape, String> {{",
                "match system_attribute_shape(scope, name) {",
                "Some(shape) => Ok(shape),",
                "None => env.field_shape(through, name),",
                "}",
                "}"))
        return lines(
            *helpers,
            "/// Checks an expression against its definition site and returns its shape.",
            f"pub fn check(expr: &{ast}, env: &dyn TypeEnv) -> Result<Shape, String> {{",
            "Ok(match expr {",
            *arms,
            "})",
            "}")

    def expect(self, shape, allowed, what):
        any_ = self.lang.get("anyShape") or ""
        if any(a == any_ for a in allowed):
            return f"let _ = {shape};"
        allowed_ = [self.shape(a) for a in allowed]
        return f"expect({shape}, &[{', '.join(allowed_)}], {lit_str(what)})?;"

    def result_shape(self, o):
        return self.shape(o.op.get("result") or "")

    def check_op(self, o):
        def e(k):
            return v(o.exprs[k])
        others = [v(i) for i in o.others()]
        any_ = self.any()
        token = o.token()
        operands = o.operands
        prim = o.info.prim

        def result():
            return self.result_shape(o)
        if prim in ("Literal", "ListLiteral"):
            return "shape_of_value(v0)"
        if prim == "Var":
            scope, name = others[0], others[1]
            return f"attribute_shape(env, None, {scope}, {name})?"
        if prim == "Through":
            scope, field, target = others[0], others[1], others[2]
            return lines(
                f"env.follow({field})?;",
                f"attribute_shape(env, Some({field}.as_str()), {scope}, {target})?")
        if prim == "Param":
            name = others[0]
            text = self.text_ref(o.variant, self.other_index(o, 0))
            message = lit_str(f"undeclared parameter {{{name}}}")
            return lines(
                f"if !env.has_param({text}) {{",
                f"return Err(format!({message}));",
                "}",
                result())
        if prim == "HasRole":
            role = others[0]
            text = self.text_ref(o.variant, self.other_index(o, 0))
            message = lit_str(f"unknown role {{{role}}}")
            return lines(
                f"if !env.has_role({text}) {{",
                f"return Err(format!({message}));",
                "}",
                result())
        if prim in ("Now", "Principal"):
            return result()
        if prim in ("And3", "Or3"):
            items = e(0)
            ex = self.expect("check(item, env)?", operands[0], "and/or")
            return lines(f"for item in {items} {{", ex, "}", result())
        if prim in ("Eq", "Ne", "Lt", "Le", "Gt", "Ge"):
            l, r = e(0), e(1)
            el = self.expect("left", operands[0], "ordering")
            er = self.expect("right", operands[1], "ordering")
            return lines(
                f"let (left, right) = (check({l}, env)?, check({r}, env)?);",
                f"if left != {any_} && right != {any_} && left != right {{",
                'return Err(format!("cannot compare {left:?} with {right:?}"));',
                "}",
                el, er, result())
        if prim in ("InList", "Contains"):
            a, b = e(0), e(1)
            ea = self.expect("first", operands[0], token)
            eb = self.expect("second", operands[1], token)
            if prim == "Contains":
                text = next((s for n, s in self.value_shapes
                             if any(w == n and f == "string" for w, f in self.value_forms)), "")
                ex = self.expect("second", [text], token)
                text_shape = self.shape(text)
                extra = lines(f"if first == {text_shape} {{", ex, "}")
            else:
                extra = ""
            return lines(f"let (first, second) = (check({a}, env)?, check({b}, env)?);", ea, eb, extra, result())
        if prim == "AncestorOf":
            x, y, obj, via = e(0), e(1), e(2), e(3)
            ex = self.expect(f"check({x}, env)?", operands[0], token)
            ey = self.expect(f"check({y}, env)?", operands[1], token)
            return lines(
                ex, ey,
                f"let object = literal_text({obj})?;",
                f"let via = literal_text({via})?;",
                "env.ancestor_of(&object, &via)?;",
                result())
        if prim == "If":
            c, t, otherwise = e(0), e(1), e(2)
            ec = self.expect(f"check({c}, env)?", operands[0], token)
            message = lit_str(f"{token} branches differ: {{then:?}} and {{otherwise:?}}")
            return lines(
                ec,
                f"let (then, otherwise) = (check({t}, env)?, check({otherwise}, env)?);",
                f"if then != {any_} && otherwise != {any_} && then != otherwise {{",
                f"return Err(format!({message}));",
                "}",
                f"if then == {any_} {{ otherwise }} else {{ then }}")
        ref = wl._operand_ref(o.op.get("result"))
        if ref is not None:
            n = ref
            shapes = [f"s{k}" for k in range(len(o.exprs))]
            checks = []
            for k in range(len(o.exprs)):
                x = e(k)
                s = shapes[k]
                ex = self.expect(s, operands[k], token)
                checks.append(lines(f"let {s} = check({x}, env)?;", ex))
            return lines(*checks, shapes[n - 1])
        checks = [self.expect(f"check({e(k)}, env)?", operands[k], token) for k in range(len(o.exprs))]
        return lines(*checks, result())


def _doc_attribute_lines(texts):
    """`doc_attribute_text` of each doc line: a line feed would split it."""
    out = []
    for t in texts:
        out.extend(_safe_doc(t))
    return out


_EMOJI_TEXT = r"""
/// Whether a string is exactly one emoji grapheme (WG-5597).
pub fn is_emoji(s: &str) -> bool {
use unicode_segmentation::UnicodeSegmentation;
let mut graphemes = s.graphemes(true);
match (graphemes.next(), graphemes.next()) {
(Some(grapheme), None) => is_emoji_grapheme(grapheme),
_ => false,
}
}
/// Whether one grapheme is an emoji (WG-5597): a keycap, a flag, a subdivision tag sequence, or
/// ZWJ-joined parts. A part is a base with an emoji presentation (Emoji_Presentation, or a
/// text-default Emoji followed by VS16 or a skin tone modifier), and no other scalar.
fn is_emoji_grapheme(grapheme: &str) -> bool {
let s: Vec<char> = grapheme.chars().collect();
let regional = |c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c);
let keycap_base = |c: char| matches!(c, '0'..='9' | '#' | '*');
let keycap = match s.as_slice() {
[k, '\u{20E3}'] | [k, '\u{FE0F}', '\u{20E3}'] => keycap_base(*k),
_ => false,
};
if keycap || (s.len() == 2 && regional(s[0]) && regional(s[1])) {
return true;
}
if s.len() >= 3
&& s[0] == '\u{1F3F4}'
&& s[s.len() - 1] == '\u{E007F}'
&& s[1..s.len() - 1].iter().all(|c| ('\u{E0020}'..='\u{E007E}').contains(c))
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
let modifier = matches!(rest.first(), Some(& m) if emoji_modifier(m) && emoji_modifier_base(base));
let tail = if modifier { &rest[1..] } else { rest };
let vs16 = matches!(tail, ['\u{FE0F}']);
(tail.is_empty() || vs16) && (emoji_presentation(base) || modifier || vs16)
})
}
/// Whether a scalar has Emoji=Yes.
fn emoji_char(c: char) -> bool {
use unicode_properties::emoji::{EmojiStatus, UnicodeEmoji};
!matches!(c.emoji_status(), EmojiStatus::NonEmoji | EmojiStatus::NonEmojiButEmojiComponent)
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
matches!(c.emoji_status(), EmojiStatus::EmojiPresentationAndModifierAndEmojiComponent)
}
/// Whether a scalar has Emoji_Modifier_Base=Yes.
fn emoji_modifier_base(c: char) -> bool {
use unicode_properties::emoji::{EmojiStatus, UnicodeEmoji};
matches!(
c.emoji_status(),
EmojiStatus::EmojiModifierBase | EmojiStatus::EmojiPresentationAndModifierBase
)
}
"""


# ---------------------------------------------------------------------------
# printing: `emit.rs` `rust_file` and `separate_items`
# ---------------------------------------------------------------------------
_ITEM_KEYWORDS = ("pub ", "impl ", "impl<", "fn ", "struct ", "enum ", "trait ", "const ", "static ",
                  "type ", "mod ", "use ")

_CHAR_LIT = re.compile(r"'(?:\\u\{[0-9A-Fa-f]+\}|\\.|[^\\'])'")


_ARM_MATCH = re.compile(r"=> (?:match|if) .*\{$")


def _brackets(line):
    """The brackets of a line outside strings and chars, in order: (char, is_leading_closer)."""
    out = []
    seen = False
    i = 0
    n = len(line)
    while i < n:
        c = line[i]
        if c == '"':
            i += 1
            while i < n and line[i] != '"':
                i += 2 if line[i] == "\\" else 1
            i += 1
            seen = True
            continue
        if c == "'":
            m = _CHAR_LIT.match(line, i)
            if m:
                i = m.end()
                seen = True
                continue
        if c in "{([":
            out.append((c, False))
            seen = True
        elif c in "})]":
            out.append((c, not seen))
        elif not c.isspace():
            seen = True
        i += 1
    return out


def indent_lines(text):
    """The lines of `text` indented as prettyplease nests them: one level per open bracket,
    and two for an arm whose body is a `match`/`if` (prettyplease wraps a multi-line arm
    body in a block of its own)."""
    out = []
    stack = []
    for raw in text.split("\n"):
        line = raw.strip()
        if line.startswith("//"):
            out.append("    " * sum(stack) + line)
            continue
        brackets = _brackets(line)
        leading = 0
        while leading < len(brackets) and brackets[leading][1]:
            leading += 1
        for _ in range(leading):
            if stack:
                stack.pop()
        out.append("    " * sum(stack) + line)
        rest = brackets[leading:]
        arm = bool(_ARM_MATCH.search(line))
        for k, (c, _) in enumerate(rest):
            if c in "{([":
                last = k == len(rest) - 1
                stack.append(2 if (arm and last and c == "{") else 1)
            elif stack:
                stack.pop()
    return "\n".join(out)


_RETURN_ARM = re.compile(r"^(\s*)(.+?) => (return .+),$")
MARGIN = 89


_GUARD_MACRO = re.compile(r"^(\s*)(.*\bmatches!\()(.+ if .+)(\);)$")


def wrap_return_arms(text):
    """prettyplease puts an arm body that does not fit the margin in a block; a `return`
    keeps it (with its `;`) through rustfmt."""
    out = []
    for line in text.split("\n"):
        g = _GUARD_MACRO.match(line)
        if g and len(line) > MARGIN:
            # A macro whose arguments are not expressions (a pattern with a guard) is printed
            # as its tokens; past the margin prettyplease breaks after the parenthesis.
            pad = g.group(1)
            out.append(f"{pad}{g.group(2)}")
            out.append(f"{pad}    {g.group(3)}")
            out.append(f"{pad}{g.group(4)}")
            continue
        m = _RETURN_ARM.match(line)
        if m and len(line) > MARGIN:
            pad = m.group(1)
            out.append(f"{pad}{m.group(2)} => {{")
            out.append(f"{pad}    {m.group(3)};")
            out.append(f"{pad}}}")
        else:
            out.append(line)
    return "\n".join(out)


def separate_items(text):
    """`emit.rs` `separate_items`."""
    out = []
    previous = ""
    for line in text.split("\n"):
        trimmed = line.lstrip()
        starts_item = (trimmed.startswith("///") or trimmed.startswith("#[")
                       or any(trimmed.startswith(k) for k in _ITEM_KEYWORDS))
        prev = previous.lstrip()
        prev_continues = (prev == "" or prev.startswith("///") or prev.startswith("//!")
                          or prev.startswith("#[") or prev.startswith("#![")
                          or prev.endswith("{") or prev.endswith("(") or prev.endswith(","))
        same_indent = (len(line) - len(trimmed)) == (len(previous) - len(prev))
        if starts_item and not prev_continues and same_indent:
            out.append("")
        out.append(line)
        previous = line
    return "\n".join(out)


def generate(spec, type_facts, header):
    """-> ({module name: text}, [diagnostics]): the module of each language, as
    `model_core.rs` writes them (`language::emit` of every `spec.languages`)."""
    files, out = {}, []
    for lang in spec.model["languages"]:
        try:
            files[snake(lang["id"])] = render(spec, type_facts, lang, header)
        except wl.Refused as r:
            out.extend(r.diagnostics)
    return files, out


def render(spec, type_facts, lang, header):
    """The text of the module of `lang` as `rust_file` writes it, before rustfmt:
    the header line, then the printed and separated tokens."""
    plan = RustPlan(spec, type_facts, lang)
    body = separate_items(indent_lines(wrap_return_arms(indent_lines(plan.emit()))))
    return f"{header}\n{body}\n"
