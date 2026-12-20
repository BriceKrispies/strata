"""Converter: Strata satellite JSONC specs -> native Noema .nl fragments (WG-6923).

Sources (read-only inputs):
  - specifications/ui-catalogue.jsonc                          (tokens)
  - tests/e2e/step-fixtures/spec.jsonc                         (step fixtures)
  - crates/bff/tests/conformance/fixtures/spec.jsonc           (conformance fixtures)
  - crates/spec-compiler/tests/fixtures/products/**/*.jsonc    (product fixtures)
  (all under STRATA_ROOT, resolved by strata_paths)

  - specifications/deploy.jsonc                                 (deployment profile, 20)

Outputs: ../fragments/{16,17,18,19,20}-*.nl plus ../census/conversion-manifest.json.

Conventions mirror noema/spec (12-boundarydata.nl instance style,
10-scenario-types.nl step shapes, 13-remaining.nl f64 bit-pattern literals):
  * types first (module strata.types.), then one evaluated `def` per entity;
  * strings lit(str("...")), u64 lit(u64(n)), i64 lit(i64(n)), bool lit(bool(b));
  * f64 lit(f64(<IEEE754 bits as u64>)) -- the 13-remaining.nl precedent, since
    the Tier-0 number syntax is decimal integers only;
  * arrays prim(arrPush(T), [... prim(arrEmpty(T), []), x]) nested;
  * maps app(map.insert...) chains over ref(std.map.empty) (11 style);
  * optionals con(std.Option,[T],'Some'|'None');
  * arbitrary JSON (apiCall body, ui-catalogue bindings/templates, product
    section items) as $SatJson, same constructors as $Json in 01-types.nl
    (the decision-5 fallback precedent in 10-scenario-types.nl).

Fragments 16/19 are self-contained (types + instances in one file) so that
`noema-lang check --in <fragment>` passes on a single file. Fragments 17/18
are seam-merged for the shared store (WG-6929): declarations identical to
the main fragments (01/08/10/12) are dropped and their instances reference
the main types, and satellite-only shapes keep satellite type names
($SpecUiStepSat, $SpecStepFixtureScenario, $SpecStepCookieAttributes,
$SpecStep* / $SpecFixture* subsets) instead of redefining main types under
main names. 17/18 therefore check/commit in shared-store context
(`noema-lang check/commit --db <store>`, or a concatenated
01+08+10+12+fragment context), not as single files.
"""

import json
import pathlib
import re
import struct
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2]))
from strata_paths import STRATA_ROOT as STRATA, OUT_ROOT
SATELLITES = OUT_ROOT / "work"
FRAGMENTS = SATELLITES / "fragments"
CENSUS = SATELLITES / "census"
UI_CATALOGUE = STRATA / "specifications" / "ui-catalogue.jsonc"
STEP_SPEC = STRATA / "tests" / "e2e" / "step-fixtures" / "spec.jsonc"
CONF_SPEC = STRATA / "crates" / "bff" / "tests" / "conformance" / "fixtures" / "spec.jsonc"
PRODUCTS = STRATA / "crates" / "spec-compiler" / "tests" / "fixtures" / "products"
DEPLOY_PROFILE = STRATA / "specifications" / "deploy.jsonc"


# --------------------------------------------------------------------------
# JSONC loading (comment stripping + trailing commas, string-aware).
# --------------------------------------------------------------------------

def _strip_jsonc(text):
    out = []
    i, n = 0, len(text)
    in_str = False
    esc = False
    while i < n:
        c = text[i]
        if in_str:
            out.append(c)
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
            out.append(c)
            i += 1
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue
        if c == "/" and i + 1 < n and text[i + 1] == "*":
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                i += 1
            i += 2
            continue
        out.append(c)
        i += 1
    # trailing commas: remove a comma that is followed (skipping whitespace)
    # by } or ], outside strings.
    s = "".join(out)
    out = []
    i, n = 0, len(s)
    in_str = False
    esc = False
    while i < n:
        c = s[i]
        if in_str:
            out.append(c)
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            i += 1
            continue
        if c == '"':
            in_str = True
            out.append(c)
            i += 1
            continue
        if c == ",":
            j = i + 1
            while j < n and s[j] in " \t\r\n":
                j += 1
            if j < n and s[j] in "}]":
                i += 1
                continue
        out.append(c)
        i += 1
    return "".join(out)


def load_jsonc(path):
    return json.loads(_strip_jsonc(pathlib.Path(path).read_text(encoding="utf-8")))


# --------------------------------------------------------------------------
# Tier-0 term generation.
# --------------------------------------------------------------------------

def nl_str(s):
    out = []
    for ch in str(s):
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20:
            out.append("\\u{%x}" % ord(ch))
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def lit_str(s):
    return f"lit(str({nl_str(s)}))"


def lit_u64(n):
    return f"lit(u64({int(n)}))"


def lit_i64(n):
    return f"lit(i64({int(n)}))"


def lit_int(n):
    # WG-6929: a field/map value typed `int` must be lit(int(...)), as in
    # 08-intent-types.nl $spec_system. lit(i64(...)) against an `int`
    # argument is refused by the kernel in store context (18 sat_conf_system).
    return f"lit(int({int(n)}))"


def lit_bool(b):
    return f"lit(bool({'true' if b else 'false'}))"


def lit_f64(x):
    bits = struct.unpack(">Q", struct.pack(">d", float(x)))[0]
    return f"lit(f64({bits}))"


def opt(ty, term):
    if term is None:
        return f"con(std.Option, [{ty}], 'None', [])"
    return f"con(std.Option, [{ty}], 'Some', [{term}])"


def arr(ty, terms):
    expr = f"prim(arrEmpty({ty}), [])"
    for t in terms:
        expr = f"prim(arrPush({ty}), [{expr}, {t}])"
    return expr


def map_term(kty, vty, pairs):
    expr = f"ref(std.map.empty, [{kty}, {vty}])"
    for k, v in pairs:
        expr = (f"app(app(app(ref(std.map.insert, [{kty}, {vty}]), cmp({kty}), {expr}), "
                f"{k}), {v})")
    return expr


def con(type_name, ctor, args):
    return f"con(strata.types.{type_name}, [], '{ctor}', [{', '.join(args)}])"


def adt(type_name):
    return f"adt(strata.types.{type_name}, [])"


def slug(text):
    s = re.sub(r"[^A-Za-z0-9]+", "_", str(text)).strip("_").lower()
    return s or "x"


SATJSON = adt("SatJson")


def satjson_term(value, typename="SatJson"):
    ty = adt(typename)
    if value is None:
        return con(typename, "JNull", [])
    if value is True or value is False:
        return con(typename, "JBool", [lit_bool(value)])
    if isinstance(value, int):
        return con(typename, "JNum", [lit_str(str(value))])
    if isinstance(value, float):
        return con(typename, "JNum", [lit_str(repr(value))])
    if isinstance(value, str):
        return con(typename, "JStr", [lit_str(value)])
    if isinstance(value, list):
        return con(typename, "JList", [arr(ty, [satjson_term(v, typename) for v in value])])
    if isinstance(value, dict):
        pairs = [(lit_str(k), satjson_term(v, typename)) for k, v in value.items()]
        return con(typename, "JObject", [map_term("str", ty, pairs)])
    raise TypeError(f"cannot encode {type(value)} as {typename}")


SATJSON_TYPE = """type $SatJson :: JNull | JBool(v: bool) | JNum(v: str) | JStr(v: str) | JList(v: array(adt(strata.types.SatJson, []))) | JObject(v: map(str, adt(strata.types.SatJson, []))).
derive $SatJson :: [eq, cmp].
note $SatJson :: doc("JSON value fallback with the constructors of strata.types.Json in 01-types.nl (decision-5 precedent in 10-scenario-types.nl for apiCall body/expectJson); duplicated here so this fragment kernel-checks as a single file.").
"""

JSON_TYPE = """type $Json :: JNull | JBool(v: bool) | JNum(v: str) | JStr(v: str) | JList(v: array(adt(strata.types.Json, []))) | JObject(v: map(str, adt(strata.types.Json, []))).
derive $Json :: [eq, cmp].
note $Json :: doc("JSON value, identical to strata.types.Json in 01-types.nl; duplicated here so this fragment kernel-checks as a single file. Used for apiCall body/expectJson (as in 10-scenario-types.nl) and for fill values, which are bool/int/str in the step fixtures (10 declares them str on the main corpus, where they are always strings).").
"""


def write_fragment(path, header_lines, type_lines, def_lines):
    # Tier-0 has no line comments (existing fragments carry provenance in
    # doc notes), so header_lines are documentation for this converter only
    # and are not written into the .nl file.
    text = "module strata.types.\n\n" + "\n\n".join(
        [l.rstrip() for l in type_lines + def_lines if l.strip()]) + "\n"
    path.write_text(text, encoding="utf-8", newline="\n")
    return len(text.encode("utf-8"))


def source_def(name, source):
    """The specification path the generated files' headers name for this
    fixture set (specc's --spec argument; the main spec's is
    specifications/spec.jsonc), as a str-typed def (WG-7252)."""
    rel = str(source.relative_to(STRATA)).replace("\\", "/")
    return (f"def ${name} :: str.\n"
            f"${name} := {lit_str(rel)}.\n"
            f"note ${name} :: doc({nl_str('The specification path named in the header of every file generated from this fragment.')}).")


def instance_def(name, type_name, term, note_text):
    return (f"def ${name} :: adt(strata.types.{type_name}, []).\n"
            f"${name} := {term}.\n"
            f"note ${name} :: doc({nl_str(note_text)}).")


# --------------------------------------------------------------------------
# 16: design tokens (ui-catalogue.jsonc)
# --------------------------------------------------------------------------

TOKEN_TYPES = """type $SpecTokenType :: Colour() | Duration() | Easing() | Family() | Length() | Number() | Shadow().
derive $SpecTokenType :: [eq, cmp].
note $SpecTokenType :: doc("ui-catalogue tokens[].type vocabulary in this dump (colour was spelled with a u in the source; constructors are alphabetical as in 12-boundarydata.nl).").

type $SpecToken :: SpecToken(id: str, group: str, type: adt(strata.types.SpecTokenType, []), reduced: option(str)).
derive $SpecToken :: [eq, cmp].
note $SpecToken :: doc("ui-catalogue tokens[] item (78): a design token by id, its catalogue group, its type, and the reduced-motion value where the token has one (dur-quick/dur-settle only).").

type $SpecContrastPair :: SpecContrastPair(fg: str, on: array(str), min: f64).
derive $SpecContrastPair :: [eq, cmp].
note $SpecContrastPair :: doc("ui-catalogue contrastPairs[] item (14): foreground token held to at least min contrast (contract f64, lit(f64(bits)) per 13-remaining.nl) on each background token in on.").

type $SpecTokenValue :: SpecTokenValue(token: str, value: str).
derive $SpecTokenValue :: [eq, cmp].
note $SpecTokenValue :: doc("One token-to-value entry of a theme shared/light/dark map, a variant map, or the defaults map; the array preserves the source map order (the tokens renderer re-sorts by token catalogue order).").

type $SpecAcceptedShortfall :: SpecAcceptedShortfall(pair: str, scheme: str, floor: f64, reason: str).
derive $SpecAcceptedShortfall :: [eq, cmp].
note $SpecAcceptedShortfall :: doc("ui-catalogue themes[].acceptedShortfalls[] item (fieldnotes only, 8): a contrast pair accepted below its minimum, down to floor, for the stated reason.").

type $SpecThemeVariantValues :: SpecThemeVariantValues(light: array(adt(strata.types.SpecTokenValue, [])), dark: array(adt(strata.types.SpecTokenValue, []))).
derive $SpecThemeVariantValues :: [eq, cmp].
note $SpecThemeVariantValues :: doc("ui-catalogue themes[].variants.<dim>.<name> value: the token overrides of one variant option in the light scheme and in the dark scheme.").

type $SpecThemeVariantOption :: SpecThemeVariantOption(name: str, values: adt(strata.types.SpecThemeVariantValues, [])).
derive $SpecThemeVariantOption :: [eq, cmp].
note $SpecThemeVariantOption :: doc("One named option of a theme variant dimension (e.g. paper = stone | chalk; accent = clay | ink | ochre | plum).").

type $SpecThemeVariantDimension :: SpecThemeVariantDimension(dim: str, options: array(adt(strata.types.SpecThemeVariantOption, []))).
derive $SpecThemeVariantDimension :: [eq, cmp].
note $SpecThemeVariantDimension :: doc("ui-catalogue themes[].variants.<dim> dimension (paper, accent in fieldnotes): a named choice dimension with its options, in source order.").

type $SpecTheme :: SpecTheme(id: str, summary: str, shared: array(adt(strata.types.SpecTokenValue, [])), light: array(adt(strata.types.SpecTokenValue, [])), dark: array(adt(strata.types.SpecTokenValue, [])), variants: array(adt(strata.types.SpecThemeVariantDimension, [])), defaults: array(adt(strata.types.SpecTokenValue, [])), accepted_shortfalls: array(adt(strata.types.SpecAcceptedShortfall, [])), from: option(str)).
derive $SpecTheme :: [eq, cmp].
note $SpecTheme :: doc("ui-catalogue themes[] item (2 of 2): a theme preset - shared token values, light and dark scheme values, variant dimensions, chosen defaults, accepted shortfalls, and the preset it extends (from; none in this dump - both presets are complete).").
"""


def convert_tokens(stats):
    data = load_jsonc(UI_CATALOGUE)
    defs = []
    c = {"tokens": 0, "contrastPairs": 0, "themes": 0, "themeEntries": 0,
         "variantDimensions": 0, "variantOptions": 0, "acceptedShortfalls": 0,
         "bindings": 0, "templates": 0, "version": 1, "defaultTheme": 1}
    for tok in data["tokens"]:
        ctor = tok["type"].capitalize()
        term = con("SpecToken", "SpecToken", [
            lit_str(tok["id"]), lit_str(tok["group"]),
            con("SpecTokenType", ctor, []),
            opt("str", lit_str(tok["reduced"]) if "reduced" in tok else None)])
        defs.append(instance_def(f"sat_token_{slug(tok['id'])}", "SpecToken", term,
                                 f"ui-catalogue token \"{tok['id']}\" (typed value of SpecToken)."))
        c["tokens"] += 1
    for i, pair in enumerate(data["contrastPairs"], 1):
        term = con("SpecContrastPair", "SpecContrastPair", [
            lit_str(pair["fg"]),
            arr("str", [lit_str(x) for x in pair["on"]]),
            lit_f64(pair["min"])])
        defs.append(instance_def(f"sat_contrast_pair_{i}", "SpecContrastPair", term,
                                 f"ui-catalogue contrast pair \"{pair['fg']} on {', '.join(pair['on'])}\" (typed value of SpecContrastPair)."))
        c["contrastPairs"] += 1

    def token_values(mapping):
        c["themeEntries"] += len(mapping)
        return arr(adt("SpecTokenValue"),
                   [con("SpecTokenValue", "SpecTokenValue", [lit_str(k), lit_str(v)])
                    for k, v in mapping.items()])

    for theme in data["themes"]:
        dims = []
        for dim, options in (theme.get("variants") or {}).items():
            c["variantDimensions"] += 1
            opts = []
            for name, schemes in options.items():
                c["variantOptions"] += 1
                opts.append(con("SpecThemeVariantOption", "SpecThemeVariantOption", [
                    lit_str(name),
                    con("SpecThemeVariantValues", "SpecThemeVariantValues", [
                        token_values(schemes.get("light") or {}),
                        token_values(schemes.get("dark") or {})])]))
            dims.append(con("SpecThemeVariantDimension", "SpecThemeVariantDimension", [
                lit_str(dim), arr(adt("SpecThemeVariantOption"), opts)]))
        shorts = []
        for a in theme.get("acceptedShortfalls") or []:
            c["acceptedShortfalls"] += 1
            shorts.append(con("SpecAcceptedShortfall", "SpecAcceptedShortfall", [
                lit_str(a["pair"]), lit_str(a["scheme"]), lit_f64(a["floor"]), lit_str(a["reason"])]))
        term = con("SpecTheme", "SpecTheme", [
            lit_str(theme["id"]), lit_str(theme["summary"]),
            token_values(theme.get("shared") or {}),
            token_values(theme.get("light") or {}),
            token_values(theme.get("dark") or {}),
            arr(adt("SpecThemeVariantDimension"), dims),
            token_values(theme.get("defaults") or {}),
            arr(adt("SpecAcceptedShortfall"), shorts),
            opt("str", lit_str(theme["from"]) if theme.get("from") else None)])
        defs.append(instance_def(f"sat_theme_{slug(theme['id'])}", "SpecTheme", term,
                                 f"ui-catalogue theme \"{theme['id']}\" (typed value of SpecTheme)."))
        c["themes"] += 1
    for kind in ("bindings", "templates"):
        for item in data.get(kind) or []:
            defs.append(instance_def(
                f"sat_ui_{kind[:-1]}_{slug(item['id'])}", "SatJson", satjson_term(item),
                f"ui-catalogue {kind[:-1]} \"{item['id']}\" (JSON fallback value; not consumed by the tokens renderer)."))
            c[kind] += 1
    defs.append(f"def $sat_ui_catalogue_version :: u64.\n"
                f"$sat_ui_catalogue_version := {lit_u64(data['version'])}.\n"
                f"note $sat_ui_catalogue_version :: doc(\"ui-catalogue version (1).\").")
    defs.append(f"def $sat_ui_catalogue_default_theme :: str.\n"
                f"$sat_ui_catalogue_default_theme := {lit_str(data['defaultTheme'])}.\n"
                f"note $sat_ui_catalogue_default_theme :: doc(\"ui-catalogue defaultTheme.\").")
    defs.append(source_def("sat_tokens_source", UI_CATALOGUE))
    size = write_fragment(FRAGMENTS / "16-satellite-tokens.nl",
                          [f"// Design tokens from specifications/ui-catalogue.jsonc (WG-6923): token/theme types and evaluated instances.",
                           "// Source order preserved; bindings/templates ride the $SatJson fallback (tokens",
                           "// renderer does not consume them). Single-file kernel check: see REPORT.md."],
                          [SATJSON_TYPE, TOKEN_TYPES], defs)
    stats["tokens"] = {"source": str(UI_CATALOGUE), "fragment": "16-satellite-tokens.nl",
                       "bytes": size, "converted": c,
                       "total": {"tokens": len(data["tokens"]), "contrastPairs": len(data["contrastPairs"]),
                                 "themes": len(data["themes"]),
                                 "bindings": len(data.get("bindings") or []),
                                 "templates": len(data.get("templates") or [])}}


# --------------------------------------------------------------------------
# 17: step fixtures (tests/e2e/step-fixtures/spec.jsonc)
# --------------------------------------------------------------------------

STEP_TYPES = """type $SpecStepCookieAttributes :: SpecStepCookieAttributes(httpOnly: option(bool), secure: option(bool), sameSite: option(str), path: option(str), hostPrefix: option(bool)).
derive $SpecStepCookieAttributes :: [eq, cmp].
note $SpecStepCookieAttributes :: doc("Step-fixture cookie attributes object: SpecUiCookieAttributes of 10-scenario-types.nl unified by optionals because the fixture violates-expectCookie-attributes names httpOnly alone. A satellite name is used on purpose (WG-6929 seam): the main SpecUiCookieAttributes requires httpOnly/secure/sameSite/path, and redefining it under the main name with optionals breaks the committed main instances in 11 (spec_ui_scenario_ui_sign_in_and_out, spec_ui_scenario_ui_tenants_share_nothing elaborate against the main type with plain bool/str fields). SpecUiStepSat steps elaborate against this type; main SpecUiStep steps against the 10 type.").

type $SpecStepFormFieldOption :: SpecStepFormFieldOption(value: str, label: str).
derive $SpecStepFormFieldOption :: [eq, cmp].
note $SpecStepFormFieldOption :: doc("Step-fixture form field option; same shape as SpecFormFieldOption in 12-boundarydata.nl.").

type $SpecStepFormFieldOptionsFrom :: SpecStepFormFieldOptionsFrom(path: str, value: option(str), label: option(str)).
derive $SpecStepFormFieldOptionsFrom :: [eq, cmp].
note $SpecStepFormFieldOptionsFrom :: doc("Step-fixture form field optionsFrom (a named collection the control reads); same shape as SpecFormFieldOptionsFrom in 12-boundarydata.nl.").

type $SpecStepFormField :: SpecStepFormField(name: str, input: str, label: str, control: adt(strata.types.SpecFormControl, []), optionsFrom: option(adt(strata.types.SpecStepFormFieldOptionsFrom, [])), options: option(array(adt(strata.types.SpecStepFormFieldOption, [])))).
derive $SpecStepFormField :: [eq, cmp].
note $SpecStepFormField :: doc("Step-fixtures forms[].fields[] item: the fixture subset of SpecFormField in 12-boundarydata.nl (normalize/deriveFrom/transform/until/initial do not occur in the fixture).").

type $SpecStepForm :: SpecStepForm(id: str, screen: str, contract: str, fields: array(adt(strata.types.SpecStepFormField, [])), submitLabel: str).
derive $SpecStepForm :: [eq, cmp].
note $SpecStepForm :: doc("Step-fixtures forms[] item (1): the fixture subset of SpecForm in 12-boundarydata.nl (onSuccess/onError/then/arguments do not occur in the fixture form).").

type $SpecStepAction :: SpecStepAction(id: str, screen: str, label: str, contract: str, forEach: option(str), confirm: option(str)).
derive $SpecStepAction :: [eq, cmp].
note $SpecStepAction :: doc("Step-fixtures actions[] item (2): the fixture subset of SpecAction in 12-boundarydata.nl (onSuccess/onError and the ui_* annotations do not occur in the fixture actions).").

type $SpecStepScreen :: SpecStepScreen(id: str, name: str, route: str, query: option(array(str))).
derive $SpecStepScreen :: [eq, cmp].
note $SpecStepScreen :: doc("Step-fixtures screens[] item (4): the fixture subset of SpecScreen in 12-boundarydata.nl (viewModel/kind/auth/title/nav do not occur in the fixture screens).").

type $SpecStepEventField :: SpecStepEventField(name: str, type: str).
derive $SpecStepEventField :: [eq, cmp].
note $SpecStepEventField :: doc("Step-fixture event payload field: name and spec type text (string in this fixture).").

type $SpecStepEventLoggingField :: SpecStepEventLoggingField(field: str).
derive $SpecStepEventLoggingField :: [eq, cmp].
note $SpecStepEventLoggingField :: doc("One field the logging block allowlists on the log line.").

type $SpecStepEventLogging :: SpecStepEventLogging(logged: bool, service: str, level: str, name: str, tenant: option(str), fields: array(adt(strata.types.SpecStepEventLoggingField, []))).
derive $SpecStepEventLogging :: [eq, cmp].
note $SpecStepEventLogging :: doc("Step-fixture event logging block (ev-done only): logged at level by service under the log name, tenant field and allowlisted fields.").

type $SpecStepEvent :: SpecStepEvent(id: str, name: str, payload: option(array(adt(strata.types.SpecStepEventField, []))), logging: option(adt(strata.types.SpecStepEventLogging, []))).
derive $SpecStepEvent :: [eq, cmp].
note $SpecStepEvent :: doc("Step-fixtures events[] item (2): an event by id/name with optional payload fields and an optional logging block.").

type $SpecStepSystemTelemetryService :: SpecStepSystemTelemetryService(id: str, log: str).
derive $SpecStepSystemTelemetryService :: [eq, cmp].
note $SpecStepSystemTelemetryService :: doc("One telemetry service of the step-fixture system: id and its log file.").

type $SpecStepSystemTelemetry :: SpecStepSystemTelemetry(services: array(adt(strata.types.SpecStepSystemTelemetryService, []))).
derive $SpecStepSystemTelemetry :: [eq, cmp].
note $SpecStepSystemTelemetry :: doc("Step-fixture system.telemetry: the services whose log files the journeys read.").

type $SpecStepSystem :: SpecStepSystem(id: str, name: str, telemetry: adt(strata.types.SpecStepSystemTelemetry, [])).
derive $SpecStepSystem :: [eq, cmp].
note $SpecStepSystem :: doc("Step-fixtures system object: id/name of the fixture suite and its telemetry services.").

type $SpecUiStepSat :: Goto(screen: str, params: option(map(str, str)), host: option(str)) | ExpectTitle(text: option(str), pattern: option(str)) | ExpectRole(role: str, name: option(str), namePattern: option(str), level: option(u64), state: option(str), within: option(adt(strata.types.SpecUiLocator, [])), timeoutMs: option(u64)) | ExpectCount(role: str, count: u64, level: option(u64), name: option(str), namePattern: option(str), within: option(adt(strata.types.SpecUiLocator, []))) | ExpectNoText(text: str) | ExpectAttribute(attribute: str, value: option(str), pattern: option(str), role: option(str), name: option(str), timeoutMs: option(u64)) | RecordRequests(value: str) | ExpectNoRequest(log: str, path: str) | Mark(value: str) | Click(role: str, name: option(str), namePattern: option(str), within: option(adt(strata.types.SpecUiLocator, []))) | ExpectScreen(screen: str, params: option(map(str, str))) | ExpectText(text: option(str), pattern: option(str), within: option(adt(strata.types.SpecUiLocator, [])), timeoutMs: option(u64)) | ExpectNoReload(value: str) | Back() | Fill(form: option(str), field: option(str), role: option(str), name: option(str), value: adt(strata.types.Json, [])) | Press(value: str) | GotoPath(path: str, fragment: option(str)) | ExpectStatus(value: u64) | ExpectRequests(log: str, to: str, atLeast: option(u64), fromWorker: option(bool), only: option(bool)) | ApiCall(method: str, path: str, as: option(str), anonymous: option(bool), host: option(str), headers: option(map(str, str)), body: option(map(str, adt(strata.types.Json, []))), expectStatus: option(u64), expectJson: option(map(str, adt(strata.types.Json, []))), expectBodyIncludes: option(array(str)), expectBodyExcludes: option(array(str)), capture: option(map(str, str))) | Submit(form: str) | ExpectLog(service: str, event: str, fields: map(str, str), timeoutMs: option(u64)) | ExpectCookie(name: str, absent: option(bool), attributes: option(adt(strata.types.SpecStepCookieAttributes, []))) | ClickAction(action: str, item: option(adt(strata.types.SpecUiClickItem, [])), confirm: option(bool)) | SwitchBrowser(value: str) | Capture(name: str, from: str, cookie: option(str), element: option(adt(strata.types.SpecUiLocator, [])), attribute: option(str), header: option(str)) | CaptureMail(name: str, pattern: str, to: str, timeoutMs: option(u64), as: option(str)) | Focus(role: str, name: str) | WaitFor(event: str, timeoutMs: option(u64)) | LogScan(forbid: array(str)) | GoOffline(value: option(bool)) | GoOnline(value: option(bool)) | Emulate(colorScheme: option(str), mobile: option(bool), touch: option(bool), reducedMotion: option(str)) | Reload(value: option(bool)) | AxeScan(value: option(bool)) | ExpectNoOverflow(value: option(bool)) | ExpectBeside(a: adt(strata.types.SpecUiLocator, []), b: adt(strata.types.SpecUiLocator, []), side: str) | SetCookie(name: str, value: str, host: str, attributes: option(adt(strata.types.SpecStepCookieAttributes, []))) | ExpectNoEvent(event: str, forMs: u64) | ExpectUrl(pattern: str, absent: option(bool), timeoutMs: option(u64)) | SetViewport(width: u64, height: u64).
derive $SpecUiStepSat :: [eq, cmp].
note $SpecUiStepSat :: doc("Step-fixture uiScenarios.steps[] element: SpecUiStep of 10-scenario-types.nl extended only where the fixture schema differs - ExpectTitle gains pattern, ExpectScreen params becomes optional (bare-string form), GotoPath gains fragment, ExpectLog and WaitFor gain timeoutMs, Capture gains attribute/header, Emulate gains reducedMotion, SetCookie attributes becomes optional, the empty-object verbs back/axeScan/goOffline/goOnline/reload/expectNoOverflow carry an optional bool payload ({} vs true in the fixture), and three verbs the main corpus never uses are added: captureMail, expectUrl, setViewport. apiCall body/expectJson are $Json as in 10, and fill value is $Json because fixture fill values are bool/int/str (str in 10, where the main corpus fills are always strings).").
""" + """
type $SpecStepFixtureScenario :: SpecStepFixtureScenario(id: str, name: str, steps: array(adt(strata.types.SpecUiStepSat, [])), verifies: option(array(str)), browsers: option(array(str)), viewport: option(adt(strata.types.SpecUiViewport, []))).
derive $SpecStepFixtureScenario :: [eq, cmp].
note $SpecStepFixtureScenario :: doc("Step-fixtures uiScenarios[] item (99: 36 pass-*, 63 violates-*): SpecUiScenario of 10-scenario-types.nl without description (the fixture scenarios carry none) and with steps of SpecUiStepSat. verifies/viewport never occur in the fixture; browsers occur on 3 scenarios.").
"""


def _locator_term(obj):
    if obj is None:
        return None
    return con("SpecUiLocator", "SpecUiLocator", [
        lit_str(obj["role"]),
        opt("str", lit_str(obj["name"]) if "name" in obj else None),
        opt("str", lit_str(obj["namePattern"]) if "namePattern" in obj else None)])


def _cookie_attrs_term(obj):
    if obj is None:
        return None
    return con("SpecStepCookieAttributes", "SpecStepCookieAttributes", [
        _opt_bool(obj, "httpOnly"), _opt_bool(obj, "secure"), _opt_str(obj, "sameSite"),
        _opt_str(obj, "path"), _opt_bool(obj, "hostPrefix")])


def _str_map(obj):
    return map_term("str", "str", [(lit_str(k), lit_str(v)) for k, v in (obj or {}).items()])


def _json_map(obj):
    return map_term("str", adt("Json"), [(lit_str(k), satjson_term(v, "Json")) for k, v in (obj or {}).items()])


def _opt_str(obj, key):
    return opt("str", lit_str(obj[key]) if key in obj else None)


def _opt_u64(obj, key):
    return opt("u64", lit_u64(obj[key]) if key in obj else None)


def _opt_bool(obj, key):
    return opt("bool", lit_bool(obj[key]) if key in obj else None)


def step_term(verb, payload, counts):
    counts[verb] = counts.get(verb, 0) + 1
    p = payload
    if verb in ("mark", "press", "recordRequests", "expectNoReload", "switchBrowser"):
        ctor = {"mark": "Mark", "press": "Press", "recordRequests": "RecordRequests",
                "expectNoReload": "ExpectNoReload", "switchBrowser": "SwitchBrowser"}[verb]
        return con("SpecUiStepSat", ctor, [lit_str(p)])
    if verb == "expectStatus":
        return con("SpecUiStepSat", "ExpectStatus", [lit_u64(p)])
    if verb == "back":
        return con("SpecUiStepSat", "Back", [])
    if verb in ("axeScan", "goOffline", "goOnline", "reload", "expectNoOverflow"):
        ctor = {"axeScan": "AxeScan", "goOffline": "GoOffline", "goOnline": "GoOnline",
                "reload": "Reload", "expectNoOverflow": "ExpectNoOverflow"}[verb]
        val = None
        if p is True:
            val = lit_bool(True)
        elif p is False:
            val = lit_bool(False)
        elif isinstance(p, dict) and p:
            raise ValueError(f"{verb} unexpected payload {p!r}")
        return con("SpecUiStepSat", ctor, [opt("bool", val)])
    if verb == "expectScreen":
        if isinstance(p, str):
            return con("SpecUiStepSat", "ExpectScreen", [lit_str(p), opt("map(str, str)", None)])
        return con("SpecUiStepSat", "ExpectScreen", [
            lit_str(p["screen"]),
            opt("map(str, str)", _str_map(p.get("params")) if "params" in p else None)])
    if verb == "goto":
        return con("SpecUiStepSat", "Goto", [
            lit_str(p["screen"]),
            opt("map(str, str)", _str_map(p["params"]) if "params" in p else None),
            _opt_str(p, "host")])
    if verb == "gotoPath":
        return con("SpecUiStepSat", "GotoPath", [lit_str(p["path"]), _opt_str(p, "fragment")])
    if verb == "expectTitle":
        return con("SpecUiStepSat", "ExpectTitle", [_opt_str(p, "text"), _opt_str(p, "pattern")])
    if verb == "expectRole":
        return con("SpecUiStepSat", "ExpectRole", [
            lit_str(p["role"]), _opt_str(p, "name"), _opt_str(p, "namePattern"),
            _opt_u64(p, "level"), _opt_str(p, "state"),
            opt(adt("SpecUiLocator"), _locator_term(p["within"]) if "within" in p else None),
            _opt_u64(p, "timeoutMs")])
    if verb == "expectCount":
        return con("SpecUiStepSat", "ExpectCount", [
            lit_str(p["role"]), lit_u64(p["count"]), _opt_u64(p, "level"),
            _opt_str(p, "name"), _opt_str(p, "namePattern"),
            opt(adt("SpecUiLocator"), _locator_term(p["within"]) if "within" in p else None)])
    if verb == "expectNoText":
        return con("SpecUiStepSat", "ExpectNoText", [lit_str(p["text"])])
    if verb == "expectAttribute":
        return con("SpecUiStepSat", "ExpectAttribute", [
            lit_str(p["attribute"]), _opt_str(p, "value"), _opt_str(p, "pattern"),
            _opt_str(p, "role"), _opt_str(p, "name"), _opt_u64(p, "timeoutMs")])
    if verb == "expectNoRequest":
        return con("SpecUiStepSat", "ExpectNoRequest", [lit_str(p["log"]), lit_str(p["path"])])
    if verb == "click":
        return con("SpecUiStepSat", "Click", [
            lit_str(p["role"]), _opt_str(p, "name"), _opt_str(p, "namePattern"),
            opt(adt("SpecUiLocator"), _locator_term(p["within"]) if "within" in p else None)])
    if verb == "expectText":
        return con("SpecUiStepSat", "ExpectText", [
            _opt_str(p, "text"), _opt_str(p, "pattern"),
            opt(adt("SpecUiLocator"), _locator_term(p["within"]) if "within" in p else None),
            _opt_u64(p, "timeoutMs")])
    if verb == "fill":
        return con("SpecUiStepSat", "Fill", [
            _opt_str(p, "form"), _opt_str(p, "field"), _opt_str(p, "role"),
            _opt_str(p, "name"), satjson_term(p["value"], "Json")])
    if verb == "expectRequests":
        return con("SpecUiStepSat", "ExpectRequests", [
            lit_str(p["log"]), lit_str(p["to"]), _opt_u64(p, "atLeast"),
            _opt_bool(p, "fromWorker"), _opt_bool(p, "only")])
    if verb == "apiCall":
        return con("SpecUiStepSat", "ApiCall", [
            lit_str(p["method"]), lit_str(p["path"]), _opt_str(p, "as"),
            _opt_bool(p, "anonymous"), _opt_str(p, "host"),
            opt("map(str, str)", _str_map(p["headers"]) if "headers" in p else None),
            opt(f"map(str, {adt('Json')})", _json_map(p["body"]) if "body" in p else None),
            _opt_u64(p, "expectStatus"),
            opt(f"map(str, {adt('Json')})", _json_map(p["expectJson"]) if "expectJson" in p else None),
            opt("array(str)", arr("str", [lit_str(x) for x in p["expectBodyIncludes"]]) if "expectBodyIncludes" in p else None),
            opt("array(str)", arr("str", [lit_str(x) for x in p["expectBodyExcludes"]]) if "expectBodyExcludes" in p else None),
            opt("map(str, str)", _str_map(p["capture"]) if "capture" in p else None)])
    if verb == "submit":
        return con("SpecUiStepSat", "Submit", [lit_str(p["form"])])
    if verb == "expectLog":
        return con("SpecUiStepSat", "ExpectLog", [
            lit_str(p["service"]), lit_str(p["event"]), _str_map(p["fields"]),
            _opt_u64(p, "timeoutMs")])
    if verb == "expectCookie":
        return con("SpecUiStepSat", "ExpectCookie", [
            lit_str(p["name"]), _opt_bool(p, "absent"),
            opt(adt("SpecStepCookieAttributes"),
                _cookie_attrs_term(p["attributes"]) if "attributes" in p else None)])
    if verb == "clickAction":
        item = None
        if "item" in p:
            item = con("SpecUiClickItem", "SpecUiClickItem", [lit_str(p["item"]["title"])])
        return con("SpecUiStepSat", "ClickAction", [
            lit_str(p["action"]), opt(adt("SpecUiClickItem"), item), _opt_bool(p, "confirm")])
    if verb == "capture":
        return con("SpecUiStepSat", "Capture", [
            lit_str(p["name"]), lit_str(p["from"]), _opt_str(p, "cookie"),
            opt(adt("SpecUiLocator"), _locator_term(p["element"]) if "element" in p else None),
            _opt_str(p, "attribute"), _opt_str(p, "header")])
    if verb == "captureMail":
        return con("SpecUiStepSat", "CaptureMail", [
            lit_str(p["name"]), lit_str(p["pattern"]), lit_str(p["to"]),
            _opt_u64(p, "timeoutMs"), _opt_str(p, "as")])
    if verb == "focus":
        return con("SpecUiStepSat", "Focus", [lit_str(p["role"]), lit_str(p["name"])])
    if verb == "waitFor":
        return con("SpecUiStepSat", "WaitFor", [lit_str(p["event"]), _opt_u64(p, "timeoutMs")])
    if verb == "logScan":
        return con("SpecUiStepSat", "LogScan", [arr("str", [lit_str(x) for x in p["forbid"]])])
    if verb == "emulate":
        return con("SpecUiStepSat", "Emulate", [
            _opt_str(p, "colorScheme"), _opt_bool(p, "mobile"), _opt_bool(p, "touch"),
            _opt_str(p, "reducedMotion")])
    if verb == "expectBeside":
        return con("SpecUiStepSat", "ExpectBeside", [
            _locator_term(p["a"]), _locator_term(p["b"]), lit_str(p["side"])])
    if verb == "setCookie":
        return con("SpecUiStepSat", "SetCookie", [
            lit_str(p["name"]), lit_str(p["value"]), lit_str(p["host"]),
            opt(adt("SpecStepCookieAttributes"),
                _cookie_attrs_term(p["attributes"]) if "attributes" in p else None)])
    if verb == "expectNoEvent":
        return con("SpecUiStepSat", "ExpectNoEvent", [lit_str(p["event"]), lit_u64(p["forMs"])])
    if verb == "expectUrl":
        return con("SpecUiStepSat", "ExpectUrl", [
            lit_str(p["pattern"]), _opt_bool(p, "absent"), _opt_u64(p, "timeoutMs")])
    if verb == "setViewport":
        return con("SpecUiStepSat", "SetViewport", [lit_u64(p["width"]), lit_u64(p["height"])])
    raise ValueError(f"unhandled step verb {verb!r} payload={p!r}")


def convert_steps(stats):
    data = load_jsonc(STEP_SPEC)
    defs = []
    counts = {}
    c = {"system": 0, "events": 0, "screens": 0, "forms": 0, "formFields": 0,
         "actions": 0, "liveBindings": 0, "uiScenarios": 0, "steps": 0}
    sysobj = data["system"]
    services = [con("SpecStepSystemTelemetryService", "SpecStepSystemTelemetryService",
                    [lit_str(s["id"]), lit_str(s["log"])]) for s in sysobj["telemetry"]["services"]]
    defs.append(instance_def("sat_step_system", "SpecStepSystem",
                             con("SpecStepSystem", "SpecStepSystem", [
                                 lit_str(sysobj["id"]), lit_str(sysobj["name"]),
                                 con("SpecStepSystemTelemetry", "SpecStepSystemTelemetry",
                                     [arr(adt("SpecStepSystemTelemetryService"), services)])]),
                             "step-fixtures system (typed value of SpecStepSystem)."))
    c["system"] += 1
    for ev in data["events"]:
        payload = None
        if "payload" in ev:
            payload = arr(adt("SpecStepEventField"),
                          [con("SpecStepEventField", "SpecStepEventField",
                               [lit_str(f["name"]), lit_str(f["type"])]) for f in ev["payload"]])
        logging = None
        if "logging" in ev:
            lg = ev["logging"]
            logging = con("SpecStepEventLogging", "SpecStepEventLogging", [
                lit_bool(lg["logged"]), lit_str(lg["service"]), lit_str(lg["level"]),
                lit_str(lg["name"]),
                opt("str", lit_str(lg["tenant"]) if "tenant" in lg else None),
                arr(adt("SpecStepEventLoggingField"),
                    [con("SpecStepEventLoggingField", "SpecStepEventLoggingField", [lit_str(f["field"])])
                     for f in lg.get("fields") or []])])
        defs.append(instance_def(f"sat_step_event_{slug(ev['id'])}", "SpecStepEvent",
                                 con("SpecStepEvent", "SpecStepEvent", [
                                     lit_str(ev["id"]), lit_str(ev["name"]),
                                     opt(f"array({adt('SpecStepEventField')})", payload),
                                     opt(adt("SpecStepEventLogging"), logging)]),
                                 f"step-fixtures event \"{ev['id']}\" (typed value of SpecStepEvent)."))
        c["events"] += 1
    for scr in data["screens"]:
        defs.append(instance_def(f"sat_step_screen_{slug(scr['id'])}", "SpecStepScreen",
                                 con("SpecStepScreen", "SpecStepScreen", [
                                     lit_str(scr["id"]), lit_str(scr["name"]), lit_str(scr["route"]),
                                     opt("array(str)", arr("str", [lit_str(q) for q in scr["query"]]) if "query" in scr else None)]),
                                 f"step-fixtures screen \"{scr['id']}\" (typed value of SpecStepScreen)."))
        c["screens"] += 1
    for form in data["forms"]:
        fields = []
        for f in form["fields"]:
            c["formFields"] += 1
            options_from = None
            if "optionsFrom" in f:
                of = f["optionsFrom"]
                options_from = con("SpecStepFormFieldOptionsFrom", "SpecStepFormFieldOptionsFrom", [
                    lit_str(of["path"]), _opt_str(of, "value"), _opt_str(of, "label")])
            options = None
            if "options" in f:
                options = arr(adt("SpecStepFormFieldOption"),
                              [con("SpecStepFormFieldOption", "SpecStepFormFieldOption",
                                   [lit_str(o["value"]), lit_str(o["label"])]) for o in f["options"]])
            fields.append(con("SpecStepFormField", "SpecStepFormField", [
                lit_str(f["name"]), lit_str(f["input"]), lit_str(f["label"]),
                con("SpecFormControl", f["control"].capitalize(), []),
                opt(adt("SpecStepFormFieldOptionsFrom"), options_from),
                opt(f"array({adt('SpecStepFormFieldOption')})", options)]))
        defs.append(instance_def(f"sat_step_form_{slug(form['id'])}", "SpecStepForm",
                                 con("SpecStepForm", "SpecStepForm", [
                                     lit_str(form["id"]), lit_str(form["screen"]), lit_str(form["contract"]),
                                     arr(adt("SpecStepFormField"), fields), lit_str(form["submitLabel"])]),
                                 f"step-fixtures form \"{form['id']}\" (typed value of SpecStepForm)."))
        c["forms"] += 1
    for act in data["actions"]:
        defs.append(instance_def(f"sat_step_action_{slug(act['id'])}", "SpecStepAction",
                                 con("SpecStepAction", "SpecStepAction", [
                                     lit_str(act["id"]), lit_str(act["screen"]), lit_str(act["label"]),
                                     lit_str(act["contract"]), _opt_str(act, "forEach"), _opt_str(act, "confirm")]),
                                 f"step-fixtures action \"{act['id']}\" (typed value of SpecStepAction)."))
        c["actions"] += 1
    for live in data["liveBindings"]:
        defs.append(instance_def(f"sat_step_live_{slug(live['id'])}", "SpecLiveBinding",
                                 con("SpecLiveBinding", "SpecLiveBinding", [
                                     lit_str(live["id"]), lit_str(live["screen"]), lit_str(live["event"]),
                                     lit_str(live["refresh"]), opt(adt("SpecLiveBindingWhen"), None)]),
                                 f"step-fixtures live binding \"{live['id']}\" (typed value of SpecLiveBinding)."))
        c["liveBindings"] += 1
    for sc in data["uiScenarios"]:
        steps = []
        for st in sc["steps"]:
            if len(st) != 1:
                raise ValueError(f"step with !=1 key in {sc['id']}: {st!r}")
            verb, payload = next(iter(st.items()))
            steps.append(step_term(verb, payload, counts))
            c["steps"] += 1
        defs.append(instance_def(f"sat_ui_scenario_{slug(sc['id'])}", "SpecStepFixtureScenario",
                                 con("SpecStepFixtureScenario", "SpecStepFixtureScenario", [
                                     lit_str(sc["id"]), lit_str(sc["name"]),
                                     arr(adt("SpecUiStepSat"), steps),
                                     opt("array(str)", arr("str", [lit_str(x) for x in sc["verifies"]]) if "verifies" in sc else None),
                                     opt("array(str)", arr("str", [lit_str(x) for x in sc["browsers"]]) if "browsers" in sc else None),
                                     opt(adt("SpecUiViewport"), None)]),
                                 f"step-fixture uiScenario \"{sc['id']}\" (typed value of SpecStepFixtureScenario)."))
        c["uiScenarios"] += 1
    defs.append(source_def("sat_step_source", STEP_SPEC))
    size = write_fragment(FRAGMENTS / "17-satellite-stepfixtures.nl",
                          ["// Step fixtures from tests/e2e/step-fixtures/spec.jsonc (WG-6923): the fixture",
                           "// system/events/screens/forms/actions/live bindings and the 99 pass-*/violates-*",
                           "// journeys as evaluated instances. Step type is SpecUiStepSat (see its note)."],
                          [STEP_TYPES], defs)
    stats["stepFixtures"] = {"source": str(STEP_SPEC), "fragment": "17-satellite-stepfixtures.nl",
                             "bytes": size, "converted": c, "verbCounts": dict(sorted(counts.items())),
                             "total": {"system": 1, "events": len(data["events"]), "screens": len(data["screens"]),
                                       "forms": len(data["forms"]), "actions": len(data["actions"]),
                                       "liveBindings": len(data["liveBindings"]),
                                       "uiScenarios": len(data["uiScenarios"]),
                                       "steps": sum(len(s["steps"]) for s in data["uiScenarios"])}}


# --------------------------------------------------------------------------
# 18: conformance fixtures (crates/bff/tests/conformance/fixtures/spec.jsonc)
# --------------------------------------------------------------------------

CONF_TYPES = """type $SpecFixtureRole :: SpecFixtureRole(id: str, level: adt(strata.types.SpecRoleLevel, []), capabilities: array(str)).
derive $SpecFixtureRole :: [eq, cmp].
note $SpecFixtureRole :: doc("Conformance-fixture roles[] item (5): the fixture subset of SpecRole in 12-boundarydata.nl (name/description/holders do not occur in the fixture).").

type $SpecFixtureQuota :: SpecFixtureQuota(id: str, scope: str, contract: str, limit: u64, window: str, onExceed: str, error: str).
derive $SpecFixtureQuota :: [eq, cmp].
note $SpecFixtureQuota :: doc("Conformance-fixture quotas[] item (2): the fixture subset of SpecQuota in 12-boundarydata.nl (description/heldBy/meter do not occur; scope/onExceed/error stay the source words source-address/refuse/throttled).").

type $SpecFixtureComponentImplementation :: SpecFixtureComponentImplementation(status: adt(strata.types.SpecComponentImplementationStatus, [])).
derive $SpecFixtureComponentImplementation :: [eq, cmp].
note $SpecFixtureComponentImplementation :: doc("Conformance-fixture component implementation block: status only (manual for fixture-server).").

type $SpecFixtureComponent :: SpecFixtureComponent(id: str, name: str, kind: str, description: str, implementation: adt(strata.types.SpecFixtureComponentImplementation, [])).
derive $SpecFixtureComponent :: [eq, cmp].
note $SpecFixtureComponent :: doc("Conformance-fixtures components[] item (1, fixture-server): the fixture subset of SpecComponent in 12-boundarydata.nl (category/trustZone/responsibilities/ref do not occur).").

type $SpecFixtureField :: SpecFixtureField(name: str, type: str).
derive $SpecFixtureField :: [eq, cmp].
note $SpecFixtureField :: doc("One contract input or output of the conformance fixtures: a name and its spec type text (note-id, tenant-id, string, u32, bool in this dump).").

type $SpecFixtureError :: SpecFixtureError(name: str, kind: str).
derive $SpecFixtureError :: [eq, cmp].
note $SpecFixtureError :: doc("One declared contract error of the conformance fixtures: its name and its error kind (kind is the wire word, e.g. not_found for not-found, forbidden for tenant-mismatch/step-up-required).").

type $SpecFixtureAuth :: SpecFixtureAuth(scheme: str, requires: option(array(str)), roles: option(array(str)), csrf: option(bool), origin: option(bool), stepUp: option(str)).
derive $SpecFixtureAuth :: [eq, cmp].
note $SpecFixtureAuth :: doc("Conformance-fixture contract auth block: scheme with optional requires/roles capability lists, csrf/origin switches and the stepUp window text (15 min where present).").

type $SpecFixtureContract :: SpecFixtureContract(id: str, name: str, ref: option(str), deployment: str, bffRoute: str, auth: adt(strata.types.SpecFixtureAuth, []), readOnly: option(bool), tenantScope: option(str), inputs: array(adt(strata.types.SpecFixtureField, [])), outputs: array(adt(strata.types.SpecFixtureField, [])), errors: array(adt(strata.types.SpecFixtureError, [])), conformanceExample: option(str), realisation: str, implementedBy: str, exposure: str, postconditions: array(str)).
derive $SpecFixtureContract :: [eq, cmp].
note $SpecFixtureContract :: doc("Conformance-fixtures contracts[] item (14: 13 shipped, 1 target unshipped-note): the fixture contract shape - 06-contracts.nl carries contract facts only as note text, so the fixture fields (including the conformanceExample the G4 renderer does not yet use, and per-error kinds) become typed fields here.").

type $SpecFixtureGeneration :: SpecFixtureGeneration(wireCase: str, errorKinds: map(str, int), errorBody: adt(strata.types.SpecSystemErrorBody, [])).
derive $SpecFixtureGeneration :: [eq, cmp].
note $SpecFixtureGeneration :: doc("Conformance-fixture system.generation: wire case, the error-kind HTTP statuses, and the error body declaration.").

type $SpecFixtureSystem :: SpecFixtureSystem(id: str, name: str, generation: adt(strata.types.SpecFixtureGeneration, [])).
derive $SpecFixtureSystem :: [eq, cmp].
note $SpecFixtureSystem :: doc("Conformance-fixtures system object (id conformance-fixtures).").
"""


def _fixture_declared_types(data):
    lines = []
    by_id = {t["id"]: t for t in data["types"]}
    # WG-6929 seam: the fixture types error-code/check/api-error/tenant-id
    # are identical to the 01-types.nl declarations of the same names and
    # are dropped here (instances and loaders reference the 01 types in
    # store context). Only note-id/note, which have no 01 counterpart
    # under those names, are declared in this fragment.
    # dependency order: NoteId, Note
    lines.append("type $NoteId :: NoteId(v: u64).")
    lines.append("derive $NoteId :: [eq, cmp].")
    lines.append("note $NoteId :: doc(\"conformance fixture type note-id (id, repr u64); no description in the source.\").")
    lines.append("")
    lines.append("type $Note :: Note(title: str, word_count: u32, tags: option(array(str))).")
    lines.append("derive $Note :: [eq, cmp].")
    lines.append("note $Note :: doc(\"conformance fixture type note (struct); field word-count of the source is word_count here, tags is optional (list<string> in the source).\").")
    return "\n".join(lines) + "\n"


def convert_conformance(stats):
    data = load_jsonc(CONF_SPEC)
    defs = []
    c = {"system": 0, "roles": 0, "quotas": 0, "capabilities": 0, "components": 0,
         "contracts": 0, "contractErrors": 0, "contractInputs": 0, "contractOutputs": 0,
         "conformanceExamples": 0}
    gen = data["system"]["generation"]
    eb = gen["errorBody"]
    error_body = con("SpecSystemErrorBody", "SpecSystemErrorBody", [
        lit_str(eb["type"]), lit_str(eb["code"]), lit_str(eb["message"]), lit_str(eb["correlation"]),
        map_term("str", "str", [(lit_str(k), lit_str(v)) for k, v in eb["runtime"].items()])])
    generation = con("SpecFixtureGeneration", "SpecFixtureGeneration", [
        lit_str(gen["wireCase"]),
        map_term("str", "int", [(lit_str(k), lit_int(v)) for k, v in gen["errorKinds"].items()]),
        error_body])
    defs.append(instance_def("sat_conf_system", "SpecFixtureSystem",
                             con("SpecFixtureSystem", "SpecFixtureSystem", [
                                 lit_str(data["system"]["id"]), lit_str(data["system"]["name"]), generation]),
                             "conformance-fixtures system (typed value of SpecFixtureSystem)."))
    c["system"] += 1
    for role in data["roles"]:
        defs.append(instance_def(f"sat_conf_role_{slug(role['id'])}", "SpecFixtureRole",
                                 con("SpecFixtureRole", "SpecFixtureRole", [
                                     lit_str(role["id"]),
                                     con("SpecRoleLevel", role["level"].capitalize(), []),
                                     arr("str", [lit_str(x) for x in role["capabilities"]])]),
                                 f"conformance-fixtures role \"{role['id']}\" (typed value of SpecFixtureRole)."))
        c["roles"] += 1
    for q in data["quotas"]:
        defs.append(instance_def(f"sat_conf_quota_{slug(q['id'])}", "SpecFixtureQuota",
                                 con("SpecFixtureQuota", "SpecFixtureQuota", [
                                     lit_str(q["id"]), lit_str(q["scope"]), lit_str(q["contract"]),
                                     lit_u64(q["limit"]), lit_str(q["window"]), lit_str(q["onExceed"]),
                                     lit_str(q["error"])]),
                                 f"conformance-fixtures quota \"{q['id']}\" (typed value of SpecFixtureQuota)."))
        c["quotas"] += 1
    for cap in data["capabilities"]:
        defs.append(instance_def(f"sat_conf_capability_{slug(cap['id'])}", "SpecCapability",
                                 con("SpecCapability", "SpecCapability", [
                                     lit_str(cap["id"]), lit_str(cap["name"]), lit_str(cap["description"]),
                                     opt("bool", lit_bool(cap["core"]) if "core" in cap else None),
                                     opt("str", None)]),
                                 f"conformance-fixtures capability \"{cap['id']}\" (typed value of SpecCapability)."))
        c["capabilities"] += 1
    for comp in data["components"]:
        defs.append(instance_def(f"sat_conf_component_{slug(comp['id'])}", "SpecFixtureComponent",
                                 con("SpecFixtureComponent", "SpecFixtureComponent", [
                                     lit_str(comp["id"]), lit_str(comp["name"]), lit_str(comp["kind"]),
                                     lit_str(comp["description"]),
                                     con("SpecFixtureComponentImplementation", "SpecFixtureComponentImplementation", [
                                         con("SpecComponentImplementationStatus",
                                             comp["implementation"]["status"].capitalize(), [])])]),
                                 f"conformance-fixtures component \"{comp['id']}\" (typed value of SpecFixtureComponent)."))
        c["components"] += 1
    for ct in data["contracts"]:
        auth = ct["auth"]
        auth_term = con("SpecFixtureAuth", "SpecFixtureAuth", [
            lit_str(auth["scheme"]),
            opt("array(str)", arr("str", [lit_str(x) for x in auth["requires"]]) if "requires" in auth else None),
            opt("array(str)", arr("str", [lit_str(x) for x in auth["roles"]]) if "roles" in auth else None),
            _opt_bool(auth, "csrf"), _opt_bool(auth, "origin"), _opt_str(auth, "stepUp")])
        def field_list(items):
            return arr(adt("SpecFixtureField"),
                       [con("SpecFixtureField", "SpecFixtureField", [lit_str(f["name"]), lit_str(f["type"])])
                        for f in items])
        c["contractInputs"] += len(ct["inputs"])
        c["contractOutputs"] += len(ct["outputs"])
        c["contractErrors"] += len(ct["errors"])
        if "conformanceExample" in ct:
            c["conformanceExamples"] += 1
        errors = arr(adt("SpecFixtureError"),
                     [con("SpecFixtureError", "SpecFixtureError", [lit_str(e["name"]), lit_str(e["kind"])])
                      for e in ct["errors"]])
        defs.append(instance_def(f"sat_conf_contract_{slug(ct['id'])}", "SpecFixtureContract",
                                 con("SpecFixtureContract", "SpecFixtureContract", [
                                     lit_str(ct["id"]), lit_str(ct["name"]),
                                     _opt_str(ct, "ref"), lit_str(ct["deployment"]), lit_str(ct["bffRoute"]),
                                     auth_term, _opt_bool(ct, "readOnly"), _opt_str(ct, "tenantScope"),
                                     field_list(ct["inputs"]), field_list(ct["outputs"]), errors,
                                     opt("str", lit_str(ct["conformanceExample"]) if "conformanceExample" in ct else None),
                                     lit_str(ct["realisation"]), lit_str(ct["implementedBy"]),
                                     lit_str(ct["exposure"]),
                                     arr("str", [lit_str(x) for x in ct["postconditions"]])]),
                                 f"conformance-fixtures contract \"{ct['id']}\" (typed value of SpecFixtureContract)."))
        c["contracts"] += 1
    defs.append(source_def("sat_conf_source", CONF_SPEC))
    size = write_fragment(FRAGMENTS / "18-satellite-conformancefixtures.nl",
                          ["// Conformance fixtures from crates/bff/tests/conformance/fixtures/spec.jsonc (WG-6923):",
                           "// fixture system/roles/quotas/capabilities/component/contracts as evaluated",
                           "// instances, and the fixture's six declared types as Tier-0 type declarations",
                           "// (01/03 style; descriptions carried in doc notes)."],
                          [CONF_TYPES, _fixture_declared_types(data)], defs)
    stats["conformanceFixtures"] = {"source": str(CONF_SPEC), "fragment": "18-satellite-conformancefixtures.nl",
                                    "bytes": size, "converted": c,
                                    "declaredTypes": [t["id"] for t in data["types"]],
                                    "total": {"system": 1, "types": len(data["types"]), "roles": len(data["roles"]),
                                              "quotas": len(data["quotas"]), "capabilities": len(data["capabilities"]),
                                              "components": len(data["components"]), "contracts": len(data["contracts"])}}


# --------------------------------------------------------------------------
# 19: product bundles (crates/spec-compiler/tests/fixtures/products)
# --------------------------------------------------------------------------

PRODUCT_TYPES = """type $SpecProductPlatform :: SpecProductPlatform(min: option(str), below: option(str)).
derive $SpecProductPlatform :: [eq, cmp].
note $SpecProductPlatform :: doc("Product header platform range (min, and optionally below); every converted fixture states min 0.2 only.").

type $SpecProductImports :: SpecProductImports(spec: str, entities: array(str)).
derive $SpecProductImports :: [eq, cmp].
note $SpecProductImports :: doc("Product header imports: the platform spec path and the platform entities the product imports by id.").

type $SpecProductHeader :: SpecProductHeader(id: str, name: str, description: option(str), version: option(str), platform: option(adt(strata.types.SpecProductPlatform, [])), imports: option(adt(strata.types.SpecProductImports, []))).
derive $SpecProductHeader :: [eq, cmp].
note $SpecProductHeader :: doc("Product file header (the product object of a product fixture): id, name, optional description, version and platform range (the bundle release facts), and imports.").

type $SpecProductSection :: SpecProductSection(section: str, items: array(adt(strata.types.SatJson, []))).
derive $SpecProductSection :: [eq, cmp].
note $SpecProductSection :: doc("One typed section of a product file, in source order, its items as $SatJson values (the items are values of the platform section types - object-type-def, query-def, view-def, tenant-operation-def and the rest of layer_values TYPED_SECTIONS - and the G4 bundle renderer assembles them as JSON; see the report for the per-section typing follow-up).").

type $SpecProduct :: SpecProduct(source: str, header: adt(strata.types.SpecProductHeader, []), sections: array(adt(strata.types.SpecProductSection, []))).
derive $SpecProduct :: [eq, cmp].
note $SpecProduct :: doc("One product fixture file (20 bundle-accepted fixtures): its path under crates/spec-compiler/tests/fixtures/products (source), its typed header and its sections in source order.").
"""

# Bundle-accepted product inputs: every root/bundle/hot-reload fixture except
# badges.jsonc (no version/platform in its header, so specc bundle refuses it
# with bundle.version-missing; it is a layer-check fixture, inventoried in the
# census but not converted as a product).
BUNDLE_FILE_TYPE = """type $SpecProductBundleFile :: SpecProductBundleFile(product: str, path: str).
derive $SpecProductBundleFile :: [eq, cmp].
note $SpecProductBundleFile :: doc("A committed bundle file: the tenant bundle of the product fixture product (its path under crates/spec-compiler/tests/fixtures/products) is kept at path (relative to the repository root), where Strata's tests read it (crates/spec-compiler/tests/bundle.rs goldens, crates/substrate hot-reload and thread tests). Products with no such entry have no committed bundle; the bundle command writes exactly these files.").
"""


def bundle_files(products):
    """[(product rel, committed bundle path)] for every committed bundle under
    products/expected: expected/<id>.bundle.json is the root or bundle/
    product with that header id; expected/hot-reload/<name>.bundle.json is
    hot-reload/<name>.jsonc, else the hot-reload product with header id <name>."""
    out = []
    for golden in sorted((PRODUCTS / "expected").rglob("*.bundle.json")):
        rel_golden = golden.relative_to(PRODUCTS / "expected")
        name = golden.name[:-len(".bundle.json")]
        if rel_golden.parent == pathlib.Path("hot-reload"):
            pool = [(r, i) for r, i in products if r.startswith("hot-reload/")]
            match = [r for r, _ in pool if r == f"hot-reload/{name}.jsonc"] or [r for r, i in pool if i == name]
        else:
            match = [r for r, i in products if not r.startswith("hot-reload/") and i == name]
            if len(match) > 1:  # several fixtures share the id: the one named after it
                match = [r for r in match if r.rsplit("/", 1)[-1] == f"{name}.jsonc"]
        if len(match) != 1:
            raise ValueError(f"{golden}: no single product fixture matches ({match})")
        out.append((match[0], str(golden.relative_to(STRATA)).replace("\\", "/")))
    return out


PRODUCT_EXCLUDED = {"badges.jsonc": "no version/platform in header (bundle.version-missing by design); layer fixture"}


def product_files():
    out = []
    for sub in (PRODUCTS, PRODUCTS / "bundle", PRODUCTS / "hot-reload"):
        for f in sorted(sub.glob("*.jsonc")):
            if f.name in PRODUCT_EXCLUDED:
                continue
            out.append(f)
    return out


def convert_products(stats):
    defs = []
    c = {"products": 0, "sections": 0, "items": 0}
    per_file = {}
    product_ids = []
    for f in product_files():
        data = load_jsonc(f)
        rel = str(f.relative_to(PRODUCTS)).replace("\\", "/")
        product_ids.append((rel, data["product"]["id"]))
        h = data["product"]
        platform = None
        if "platform" in h:
            p = h["platform"]
            platform = con("SpecProductPlatform", "SpecProductPlatform", [
                opt("str", lit_str(p["min"]) if "min" in p else None),
                opt("str", lit_str(p["below"]) if "below" in p else None)])
        imports = None
        if "imports" in h:
            im = h["imports"]
            imports = con("SpecProductImports", "SpecProductImports", [
                lit_str(im["spec"]),
                arr("str", [lit_str(x) for x in im.get("entities") or []])])
        header = con("SpecProductHeader", "SpecProductHeader", [
            lit_str(h["id"]), lit_str(h["name"]),
            _opt_str(h, "description"), _opt_str(h, "version"),
            opt(adt("SpecProductPlatform"), platform),
            opt(adt("SpecProductImports"), imports)])
        sections = []
        fitems = 0
        for section, items in data.items():
            if section == "product":
                continue
            if not isinstance(items, list):
                raise ValueError(f"{rel}: section {section} is not a list")
            fitems += len(items)
            sections.append(con("SpecProductSection", "SpecProductSection", [
                lit_str(section),
                arr(SATJSON, [satjson_term(it) for it in items])]))
        c["products"] += 1
        c["sections"] += len(sections)
        c["items"] += fitems
        per_file[rel] = {"productId": h["id"], "version": h.get("version"),
                         "sections": {k: len(v) for k, v in data.items() if k != "product"},
                         "items": fitems}
        defs.append(instance_def(f"sat_product_{slug(rel[:-6])}", "SpecProduct",
                                 con("SpecProduct", "SpecProduct", [
                                     lit_str(rel), header, arr(adt("SpecProductSection"), sections)]),
                                 f"product fixture {rel} (typed value of SpecProduct)."))
    for i, (prod, path) in enumerate(bundle_files(product_ids)):
        defs.append(instance_def(f"sat_bundle_file_{slug(path.split('/expected/', 1)[1][:-len('.bundle.json')])}",
                                 "SpecProductBundleFile",
                                 con("SpecProductBundleFile", "SpecProductBundleFile", [lit_str(prod), lit_str(path)]),
                                 f"committed bundle of product fixture \"{prod}\"."))
    size = write_fragment(FRAGMENTS / "19-satellite-products.nl",
                          ["// Product fixtures from crates/spec-compiler/tests/fixtures/products (WG-6923):",
                           "// the 20 bundle-accepted product files (root, bundle/, hot-reload/) as typed",
                           "// headers plus sections of $SatJson items, in source order. The refused/ layers",
                           "// fixtures, bundle-refused/ fixtures, badges.jsonc (no version) and the expected/",
                           "// oracle bundles are inventoried in the census, not converted here."],
                          [SATJSON_TYPE, PRODUCT_TYPES, BUNDLE_FILE_TYPE], defs)
    inventory = []
    for sub in ("", "bundle", "hot-reload", "bundle-refused", "refused"):
        d = PRODUCTS / sub if sub else PRODUCTS
        if d.exists():
            inventory += [str(p.relative_to(PRODUCTS)).replace("\\", "/") for p in sorted(d.glob("*.jsonc"))]
    expected = [str(p.relative_to(PRODUCTS)).replace("\\", "/")
                for p in sorted((PRODUCTS / "expected").rglob("*.bundle.json"))]
    stats["products"] = {"source": str(PRODUCTS), "fragment": "19-satellite-products.nl",
                         "bytes": size, "converted": c, "perFile": per_file,
                         "excluded": PRODUCT_EXCLUDED,
                         "inventoryFiles": inventory, "expectedGolden": expected}


# --------------------------------------------------------------------------
# 20: deployment profile (specifications/deploy.jsonc, WG-7252)
# --------------------------------------------------------------------------

DEPLOY_TYPES = """type $SpecDeployUnitProfile :: SpecDeployUnitProfile(unit: str, target: option(str), port: option(u16), health: option(str), env: map(str, str), volumes: array(str), publish: array(str), share_network_with: option(str)).
derive $SpecDeployUnitProfile :: [eq, cmp].
note $SpecDeployUnitProfile :: doc("How one deployable unit (a component of category computational, storage, infrastructure or transport) is started: unit is the component id; target the build target (default: the unit id); port what the unit listens on (default 8080); health the HTTP path of its health check on its own port; env its environment, values as compose reads them (${NAME} and ${NAME:-default} are interpolated by compose when the stack starts); volumes its mounts as source:target (named sources are declared at the top level); publish the ports that reach the host, in compose syntax; share_network_with the unit whose network namespace it joins (its published ports are then published on that unit).").

type $SpecDeployRollout :: SpecDeployRollout(progress_deadline_seconds: u32).
derive $SpecDeployRollout :: [eq, cmp].
note $SpecDeployRollout :: doc("How long a rollout may take to make its new instances healthy before it is reported failed and the version that was serving stays in place (DEP-012). Kubernetes reads it as progressDeadlineSeconds; a positive whole number of seconds (default 600, the Kubernetes default).").

type $SpecDeployProfile :: SpecDeployProfile(containerfile: option(str), context: option(str), rollout: option(adt(strata.types.SpecDeployRollout, [])), units: array(adt(strata.types.SpecDeployUnitProfile, []))).
derive $SpecDeployProfile :: [eq, cmp].
note $SpecDeployProfile :: doc("The deployment profile: what the specification does not otherwise say about how the implemented components are started. containerfile is the Containerfile units are built from, relative to the build context (none: no build section); context the build context, relative to the deploy output directory (default ..); rollout the rollout deadline; units the units it configures. With a profile, the local stack starts only the implemented units the profile configures; the other implemented units are named in a comment.").
"""


def _jsonc_key_comments(text):
    """{key: comment text} for every object key preceded by // comment lines."""
    out = {}
    pending = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("//"):
            pending.append(stripped[2:].strip())
            continue
        m = re.match(r'"([^"]+)"\s*:', stripped)
        if m and pending:
            out[m.group(1)] = " ".join(pending)
        if stripped:
            pending = []
    return out


def convert_deploy(stats):
    text = DEPLOY_PROFILE.read_text(encoding="utf-8")
    data = load_jsonc(DEPLOY_PROFILE)
    comments = _jsonc_key_comments(text)
    unit_terms = []
    for uid, entry in data.get("units", {}).items():
        port = entry.get("port")
        unit_terms.append(con("SpecDeployUnitProfile", "SpecDeployUnitProfile", [
            lit_str(uid),
            _opt_str(entry, "target"),
            opt("u16", f"lit(u16({int(port)}))" if port is not None else None),
            _opt_str(entry, "health"),
            map_term("str", "str", [(lit_str(k), lit_str(v)) for k, v in entry.get("env", {}).items()]),
            arr("str", [lit_str(v) for v in entry.get("volumes", [])]),
            arr("str", [lit_str(v) for v in entry.get("publish", [])]),
            _opt_str(entry, "shareNetworkWith")]))
    rollout = None
    if "rollout" in data:
        rollout = con("SpecDeployRollout", "SpecDeployRollout",
                      [f"lit(u32({int(data['rollout']['progressDeadlineSeconds'])}))"])
    profile = con("SpecDeployProfile", "SpecDeployProfile", [
        _opt_str(data, "containerfile"), _opt_str(data, "context"),
        opt(adt("SpecDeployRollout"), rollout),
        arr(adt("SpecDeployUnitProfile"), unit_terms)])
    rationale = " ".join(f"{k}: {comments[k]}" for k in ["rollout"] + list(data.get("units", {})) if k in comments)
    defs = [instance_def("spec_deploy_profile", "SpecDeployProfile", profile,
                         "The deployment profile of the Strata stack (from specifications/deploy.jsonc). " + rationale)]
    size = write_fragment(FRAGMENTS / "21-deploy.nl", [], [DEPLOY_TYPES], defs)
    stats["deploy"] = {"source": str(DEPLOY_PROFILE), "fragment": "21-deploy.nl", "bytes": size,
                       "converted": {"units": len(unit_terms)}}


def main(which="all"):
    FRAGMENTS.mkdir(parents=True, exist_ok=True)
    CENSUS.mkdir(parents=True, exist_ok=True)
    stats = {}
    if which in ("all", "tokens"):
        convert_tokens(stats)
    if which in ("all", "steps"):
        convert_steps(stats)
    if which in ("all", "conformance"):
        convert_conformance(stats)
    if which in ("all", "products"):
        convert_products(stats)
    if which in ("all", "deploy"):
        convert_deploy(stats)
    manifest_path = CENSUS / "conversion-manifest.json"
    if manifest_path.exists():
        existing = json.loads(manifest_path.read_text(encoding="utf-8"))
        existing.update(stats)
        stats = existing
    manifest_path.write_text(
        json.dumps(stats, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    for k, v in stats.items():
        print(k, v["fragment"], v["bytes"], "bytes")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "all")
