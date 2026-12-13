#!/usr/bin/env python3
"""Strata spec boundary DATA sections -> typed Noema language (.nl), WG-6895.

Input: strata-spec-full.json (the sections WG-6883 classified
DATA-ONLY-SEED-NOTES, plus `presentations`, absent from the platform dump).
Output (written next to this file):
  strata-boundarydata.nl  module strata.types; one $Spec<SectionSingular>
                          ADT per section (+ nested/enum ADTs), and one
                          closed value def per dump item:
                            def $spec_<section>_<id> :: adt(strata.types.$Spec…, []).
                            $spec_<section>_<id>() := con(…).
  census.txt              per-section counts, shape census, and
                          typed/fallback/refused with reasons.

Helpers are convert.py's (imported, never copied): pascal/snake/nl_str/
render_ty/con_term/con_option/Refuse. The eq/cmp able tables for the new
types are derived locally by the same greatest-fixpoint logic convert.py
uses for its spec types (convert.py's _able_fixpoint), over this module's
own type registry.

Design decisions (flagged in census.txt):
 1. NAMES. Main type per section is $Spec<Singular> (SpecComponent,
    SpecTokenScope, SpecAction, …), checked against every type/def name in
    the native tree and against convert.py's TYPES. Value defs are
    $spec_<section>_<snake(id)> in the same module (defs are allowed in
    strata.types; one module per file, so no strata.fn fragment is needed).
 2. CROSS-REFS STAY str. Every id/reference string (own id, contract ids,
    capability ids, meter/record/screen/component ids in lists and fields)
    is `str`, as in the dump. Only the shape is typed, never the referent.
 3. STRINGS THAT ARE STRINGS stay str: prose, templates (${…}), routes,
    duration/window texts ("15 min", "72 h", "365 d" – the dump gives no
    numeric duration or duration grammar in these sections, so none is
    invented), view-output descriptor strings, expression texts in
    liveBindings when.any, and operator `result` texts ("operand:1").
    None of these is a serialised object; census.txt lists them per section.
 4. INTEGERS are unbounded `int` (JSON numbers; the dump declares no width
    in these sections). Bool/str follow the JSON types exactly.
 5. ENUMS. Identifier-like string fields whose dump values form a small
    closed set (2–12 distinct values, no spaces) become enum ADTs
    (component category/trustZone/status, relationship kind, copy
    scope/unit, quota scope/onExceed, validation rule, language
    shape/scope-kind/case-field/syntax-form/assoc/nulls, screen
    auth/navArea/navVisibleTo, form control/onError show, action
    onError show/auth, errorMessage on, retention then, retry classify
    action, meter kind, role level). Constructors are pascal(value),
    alphabetical by value. Singleton domains (featureFlag default "off",
    quota error "throttled", liveBinding refresh "whole", retry backoff
    kind "exponential", validation unit "bytes") stay str: one observed
    value is not evidence of a closed vocabulary. Cross-reference id
    strings stay str even when their value set is small (decision 2).
 6. OPTIONALS. An absent JSON key becomes option None; a present key
    becomes Some(value). The absent/present distinction is preserved
    (e.g. capabilities.core absent on placement-dedicated only).
 7. FIELD ORDER is first-appearance union order over the section's items
    (nested shapes likewise). Field names are the snake_case rendering of
    the JSON key (camelCase and kebab-case both folded, e.g. trustZone ->
    trust_zone; convert.py's snake() only folds hyphens, so this folding
    is written out in the schema) with one rename: forms.fields[].derive
    -> derive_from (the declarator word `derive` is not used as a field
    name). `from`, `to`, `of`, `in`,
    `case`, `type`, `then`, `on`, `default`, `result` are kept as-is
    (probe-checked against noema-lang check).
 8. NESTED OBJECTS become ADTs (see SCHEMA). Three shapes are unions:
    copies.freshness (TextBound|NumericBound: bound is str and unit
    absent, or bound is int with unit – verified on all 31 items),
    languages operators[].operands[] elements (Shape|AnyOf: a shape name
    or a list of shape names), liveBindings.when.any[] elements
    (Text|In: an expression string or {value,in}). Argument bags whose
    keys vary per item (forms/actions arguments, forms.then.arguments,
    onSuccess view/navigate params) are typed map(str, str), built with
    std.map.of_entries/std.map.empty – not JSON text, not entry lists.
 9. NOTES. One doc note per type (section, specc consumer, design) and
    one short doc note per value def. No gate/satisfies links (seed ids
    are the coordinator's integration step; see census.txt).

Every value is built aside and appended only on success; any Refuse or
unexpected error is recorded per item in census.txt, never raised. An
unexpected JSON key in any (nested) object is a refusal, so no field can
be dropped silently.
"""
import collections
import json
import pathlib
import re
import sys

sys.path.insert(0, r"C:\Users\owner\AppData\Local\Temp\opencode")
import convert as C  # pascal, snake, nl_str, render_ty, con_term, con_option, Refuse, TYPES, ty_able

FULL_DUMP = r"C:\Users\owner\AppData\Local\Temp\opencode\strata-spec-full.json"
OUT = pathlib.Path(__file__).resolve().parent
NATIVE_ROOT = pathlib.Path(r"C:\dev\noema\out\strata-store\native")
OUT_FILE = OUT / "strata-boundarydata.nl"

IDENT = re.compile(r"^[A-Za-z_$][A-Za-z0-9_$]*$")

# ---------- mini type tuples (convert.py shape, rendered by C.render_ty) ----------
S = ("b", "string")
I = ("b", "int")
B = ("b", "bool")

def A(t):
    return ("list", t)

def O(t):
    return ("option", t)

def AD(name):
    return ("named", name)

MAPSS = ("map", S, S)


def check_ident(name, what):
    if not name or not IDENT.match(name):
        raise C.Refuse(f"bad-ident-{what}-{name!r}")
    return name


# ---------- schema ----------
# ENUMS: type name -> source values (constructors alphabetical by value).
ENUMS = {
    "SpecComponentCategory": ["client", "computational", "external", "infrastructure", "logical", "storage", "transport"],
    "SpecComponentTrustZone": ["control", "core", "data", "edge", "egress", "identity", "operations", "public", "tenant"],
    "SpecComponentImplementationStatus": ["manual", "not-implemented"],
    "SpecRelationshipKind": ["controls", "data-flow", "depends-on", "invokes", "notifies", "observes", "publishes", "reads", "subscribes", "writes"],
    "SpecCopyUnit": ["day", "hour", "minute", "second"],
    "SpecCopyScope": ["internal", "per-principal", "per-session", "shared"],
    "SpecQuotaScope": ["principal", "session", "source-address", "tenant"],
    "SpecQuotaOnExceed": ["refuse", "throttle"],
    "SpecValidationRule": ["maxLength", "pattern", "required"],
    "SpecLanguageShape": ["any", "bool", "int", "list", "ref", "str", "time"],
    "SpecLanguageScopeKind": ["constant", "param", "record-scope", "role-test"],
    "SpecLanguageOperatorCaseField": ["op", "unit", "value"],
    "SpecLanguageOperatorSyntaxForm": ["call", "infix", "keyword-infix", "literal", "prefix-word", "scope"],
    "SpecLanguageOperatorSyntaxAssoc": ["left", "n-ary", "none"],
    "SpecLanguageOperatorNulls": ["kleene-and", "kleene-not", "kleene-or", "null-is-false", "propagate", "total"],
    "SpecScreenAuth": ["none", "session"],
    "SpecScreenNavArea": ["menu", "tools"],
    "SpecScreenNavVisibleTo": ["anyone", "session"],
    "SpecFormControl": ["checkbox", "number", "password", "radio", "select", "text", "textarea"],
    "SpecFormOnErrorShow": ["inline", "toast"],
    "SpecActionOnErrorShow": ["inline", "toast"],
    "SpecActionAuth": ["none", "session"],
    "SpecErrorMessageOn": ["check", "error"],
    "SpecRetentionThen": ["anonymise", "delete"],
    "SpecRetryClassifyAction": ["final", "retry", "retry-after"],
    "SpecMeterKind": ["level", "rate"],
    "SpecRoleLevel": ["platform", "tenant"],
}

# Field spec: (nl_name, json_key, ty, kind). kind is one of
# str/int/bool, enum:<T>, adt:<T>, array_str, array_adt:<T>, array_enum:<T>,
# map_str_str, and opt_ variants of those.
F = lambda nl, js, ty, kind: (nl, js, ty, kind)

STRUCTS = {
    # components
    "SpecComponentImplementation": ("SpecComponentImplementation", [
        F("status", "status", AD("SpecComponentImplementationStatus"), "enum:SpecComponentImplementationStatus"),
        F("notes", "notes", O(S), "opt_str"),
        F("language", "language", O(S), "opt_str"),
        F("modules", "modules", O(A(S)), "opt_array_str"),
    ]),
    "SpecComponent": ("SpecComponent", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("category", "category", AD("SpecComponentCategory"), "enum:SpecComponentCategory"),
        F("purpose", "purpose", S, "str"),
        F("responsibilities", "responsibilities", A(S), "array_str"),
        F("trust_zone", "trustZone", AD("SpecComponentTrustZone"), "enum:SpecComponentTrustZone"),
        F("ref", "ref", O(S), "opt_str"),
        F("implementation", "implementation", AD("SpecComponentImplementation"), "adt:SpecComponentImplementation"),
    ]),
    # relationships
    "SpecRelationship": ("SpecRelationship", [
        F("id", "id", S, "str"),
        F("kind", "kind", AD("SpecRelationshipKind"), "enum:SpecRelationshipKind"),
        F("from", "from", S, "str"),
        F("to", "to", S, "str"),
        F("description", "description", S, "str"),
        F("label", "label", O(S), "opt_str"),
    ]),
    # copies
    "SpecCopyErasure": ("SpecCopyErasure", [
        F("point", "point", S, "str"),
        F("bound", "bound", O(I), "opt_int"),
        F("unit", "unit", O(AD("SpecCopyUnit")), "opt_enum:SpecCopyUnit"),
        F("source", "source", O(S), "opt_str"),
    ]),
    "SpecCopy": ("SpecCopy", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("of", "of", A(S), "array_str"),
        F("held_by", "heldBy", S, "str"),
        F("scope", "scope", AD("SpecCopyScope"), "enum:SpecCopyScope"),
        F("freshness", "freshness", AD("SpecCopyFreshness"), "adt:SpecCopyFreshness"),
        F("description", "description", S, "str"),
        F("erasure", "erasure", AD("SpecCopyErasure"), "adt:SpecCopyErasure"),
        F("fields", "fields", O(A(S)), "opt_array_str"),
        F("depends_on_authority", "dependsOnAuthority", O(B), "opt_bool"),
    ]),
    # capabilities
    "SpecCapability": ("SpecCapability", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("core", "core", O(B), "opt_bool"),
        F("source", "source", O(S), "opt_str"),
    ]),
    # quotas
    "SpecQuota": ("SpecQuota", [
        F("id", "id", S, "str"),
        F("description", "description", S, "str"),
        F("scope", "scope", AD("SpecQuotaScope"), "enum:SpecQuotaScope"),
        F("contract", "contract", S, "str"),
        F("limit", "limit", O(I), "opt_int"),
        F("window", "window", O(S), "opt_str"),
        F("on_exceed", "onExceed", AD("SpecQuotaOnExceed"), "enum:SpecQuotaOnExceed"),
        F("error", "error", O(S), "opt_str"),
        F("held_by", "heldBy", S, "str"),
        F("meter", "meter", O(S), "opt_str"),
    ]),
    # plans
    "SpecPlanAllowance": ("SpecPlanAllowance", [
        F("meter", "meter", S, "str"),
        F("limit", "limit", O(I), "opt_int"),
        F("window", "window", O(S), "opt_str"),
        F("description", "description", O(S), "opt_str"),
        F("unlimited", "unlimited", O(B), "opt_bool"),
    ]),
    "SpecPlan": ("SpecPlan", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("capabilities", "capabilities", A(S), "array_str"),
        F("source", "source", S, "str"),
        F("allowances", "allowances", A(AD("SpecPlanAllowance")), "array_adt:SpecPlanAllowance"),
    ]),
    # grants / delegations / tokenScopes / featureFlags
    "SpecGrant": ("SpecGrant", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("issuer", "issuer", S, "str"),
        F("grantee", "grantee", S, "str"),
        F("capabilities", "capabilities", A(S), "array_str"),
        F("per_tenant", "perTenant", B, "bool"),
        F("source", "source", S, "str"),
        F("max_duration", "maxDuration", S, "str"),
    ]),
    "SpecDelegation": ("SpecDelegation", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("from", "from", S, "str"),
        F("to", "to", S, "str"),
        F("capabilities", "capabilities", A(S), "array_str"),
        F("source", "source", O(S), "opt_str"),
    ]),
    "SpecTokenScope": ("SpecTokenScope", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("capabilities", "capabilities", A(S), "array_str"),
        F("source", "source", O(S), "opt_str"),
    ]),
    "SpecFeatureFlag": ("SpecFeatureFlag", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("gates", "gates", A(S), "array_str"),
        F("default", "default", S, "str"),
        F("source", "source", S, "str"),
    ]),
    # validations
    "SpecValidation": ("SpecValidation", [
        F("id", "id", S, "str"),
        F("description", "description", S, "str"),
        F("contract", "contract", S, "str"),
        F("input", "input", S, "str"),
        F("rule", "rule", AD("SpecValidationRule"), "enum:SpecValidationRule"),
        F("pattern", "pattern", O(S), "opt_str"),
        F("message", "message", S, "str"),
        F("max_length", "maxLength", O(I), "opt_int"),
        F("unit", "unit", O(S), "opt_str"),
    ]),
    # languages
    "SpecLanguageScopeAttribute": ("SpecLanguageScopeAttribute", [
        F("name", "name", S, "str"),
        F("shape", "shape", AD("SpecLanguageShape"), "enum:SpecLanguageShape"),
    ]),
    "SpecLanguageScope": ("SpecLanguageScope", [
        F("name", "name", S, "str"),
        F("kind", "kind", AD("SpecLanguageScopeKind"), "enum:SpecLanguageScopeKind"),
        F("value", "value", O(S), "opt_str"),
        F("attributes", "attributes", O(A(AD("SpecLanguageScopeAttribute"))), "opt_array_adt:SpecLanguageScopeAttribute"),
    ]),
    "SpecLanguageOperatorCase": ("SpecLanguageOperatorCase", [
        F("field", "field", AD("SpecLanguageOperatorCaseField"), "enum:SpecLanguageOperatorCaseField"),
        F("value", "value", S, "str"),
    ]),
    "SpecLanguageOperatorSyntax": ("SpecLanguageOperatorSyntax", [
        F("form", "form", AD("SpecLanguageOperatorSyntaxForm"), "enum:SpecLanguageOperatorSyntaxForm"),
        F("token", "token", O(S), "opt_str"),
        F("precedence", "precedence", O(I), "opt_int"),
        F("assoc", "assoc", O(AD("SpecLanguageOperatorSyntaxAssoc")), "opt_enum:SpecLanguageOperatorSyntaxAssoc"),
    ]),
    "SpecLanguageOperator": ("SpecLanguageOperator", [
        F("name", "name", S, "str"),
        F("variant", "variant", S, "str"),
        F("case", "case", O(AD("SpecLanguageOperatorCase")), "opt_adt:SpecLanguageOperatorCase"),
        F("syntax", "syntax", AD("SpecLanguageOperatorSyntax"), "adt:SpecLanguageOperatorSyntax"),
        F("operands", "operands", A(AD("SpecLanguageOperand")), "array_adt:SpecLanguageOperand"),
        F("result", "result", O(S), "opt_str"),
        F("nulls", "nulls", AD("SpecLanguageOperatorNulls"), "enum:SpecLanguageOperatorNulls"),
        F("primitive", "primitive", S, "str"),
    ]),
    "SpecLanguage": ("SpecLanguage", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("ast", "ast", S, "str"),
        F("values", "values", S, "str"),
        F("shapes", "shapes", A(AD("SpecLanguageShape")), "array_enum:SpecLanguageShape"),
        F("any_shape", "anyShape", AD("SpecLanguageShape"), "enum:SpecLanguageShape"),
        F("scopes", "scopes", A(AD("SpecLanguageScope")), "array_adt:SpecLanguageScope"),
        F("operators", "operators", A(AD("SpecLanguageOperator")), "array_adt:SpecLanguageOperator"),
        F("description", "description", S, "str"),
    ]),
    # screens
    "SpecScreenLocal": ("SpecScreenLocal", [
        F("name", "name", S, "str"),
        F("type", "type", S, "str"),
    ]),
    "SpecScreen": ("SpecScreen", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("route", "route", S, "str"),
        F("view_model", "viewModel", S, "str"),
        F("kind", "kind", S, "str"),
        F("auth", "auth", AD("SpecScreenAuth"), "enum:SpecScreenAuth"),
        F("description", "description", S, "str"),
        F("view_name", "viewName", S, "str"),
        F("title", "title", S, "str"),
        F("nav_label", "navLabel", O(S), "opt_str"),
        F("nav_order", "navOrder", O(I), "opt_int"),
        F("nav_area", "navArea", O(AD("SpecScreenNavArea")), "opt_enum:SpecScreenNavArea"),
        F("nav_visible_to", "navVisibleTo", O(AD("SpecScreenNavVisibleTo")), "opt_enum:SpecScreenNavVisibleTo"),
        F("nav_current", "navCurrent", O(A(S)), "opt_array_str"),
        F("query", "query", O(A(S)), "opt_array_str"),
        F("sign_in", "signIn", O(B), "opt_bool"),
        F("local", "local", O(A(AD("SpecScreenLocal"))), "opt_array_adt:SpecScreenLocal"),
        F("on_enter", "onEnter", O(A(S)), "opt_array_str"),
        F("view_outputs", "viewOutputs", O(A(S)), "opt_array_str"),
    ]),
    # forms
    "SpecFormFieldOption": ("SpecFormFieldOption", [
        F("value", "value", S, "str"),
        F("label", "label", S, "str"),
    ]),
    "SpecFormFieldOptionsFrom": ("SpecFormFieldOptionsFrom", [
        F("path", "path", S, "str"),
        F("value", "value", O(S), "opt_str"),
        F("label", "label", O(S), "opt_str"),
    ]),
    "SpecFormFieldInitialWhere": ("SpecFormFieldInitialWhere", [
        F("field", "field", S, "str"),
        F("equals", "equals", S, "str"),
    ]),
    "SpecFormFieldInitial": ("SpecFormFieldInitial", [
        F("path", "path", S, "str"),
        F("where", "where", O(AD("SpecFormFieldInitialWhere")), "opt_adt:SpecFormFieldInitialWhere"),
        F("value", "value", O(S), "opt_str"),
        F("join", "join", O(S), "opt_str"),
    ]),
    "SpecFormField": ("SpecFormField", [
        F("name", "name", S, "str"),
        F("input", "input", S, "str"),
        F("label", "label", S, "str"),
        F("control", "control", AD("SpecFormControl"), "enum:SpecFormControl"),
        F("normalize", "normalize", O(S), "opt_str"),
        F("derive_from", "derive", O(S), "opt_str"),
        F("transform", "transform", O(S), "opt_str"),
        F("until", "until", O(S), "opt_str"),
        F("options_from", "optionsFrom", O(AD("SpecFormFieldOptionsFrom")), "opt_adt:SpecFormFieldOptionsFrom"),
        F("initial", "initial", O(AD("SpecFormFieldInitial")), "opt_adt:SpecFormFieldInitial"),
        F("options", "options", O(A(AD("SpecFormFieldOption"))), "opt_array_adt:SpecFormFieldOption"),
    ]),
    "SpecFormNavigate": ("SpecFormNavigate", [
        F("path", "path", O(S), "opt_str"),
        F("screen", "screen", S, "str"),
        F("params", "params", O(MAPSS), "opt_map_str_str"),
    ]),
    "SpecFormOnSuccess": ("SpecFormOnSuccess", [
        F("toast", "toast", O(S), "opt_str"),
        F("navigate", "navigate", O(AD("SpecFormNavigate")), "opt_adt:SpecFormNavigate"),
        F("view", "view", O(MAPSS), "opt_map_str_str"),
    ]),
    "SpecFormOnError": ("SpecFormOnError", [
        F("show", "show", AD("SpecFormOnErrorShow"), "enum:SpecFormOnErrorShow"),
        F("announce", "announce", O(S), "opt_str"),
    ]),
    "SpecFormThen": ("SpecFormThen", [
        F("contract", "contract", S, "str"),
        F("arguments", "arguments", MAPSS, "map_str_str"),
    ]),
    "SpecForm": ("SpecForm", [
        F("id", "id", S, "str"),
        F("screen", "screen", S, "str"),
        F("contract", "contract", S, "str"),
        F("fields", "fields", A(AD("SpecFormField")), "array_adt:SpecFormField"),
        F("submit_label", "submitLabel", S, "str"),
        F("on_success", "onSuccess", AD("SpecFormOnSuccess"), "adt:SpecFormOnSuccess"),
        F("on_error", "onError", AD("SpecFormOnError"), "adt:SpecFormOnError"),
        F("then", "then", O(AD("SpecFormThen")), "opt_adt:SpecFormThen"),
        F("arguments", "arguments", O(MAPSS), "opt_map_str_str"),
    ]),
    # actions
    "SpecActionOnSuccessNavigate": ("SpecActionOnSuccessNavigate", [
        F("screen", "screen", S, "str"),
    ]),
    "SpecActionOnSuccess": ("SpecActionOnSuccess", [
        F("navigate", "navigate", O(AD("SpecActionOnSuccessNavigate")), "opt_adt:SpecActionOnSuccessNavigate"),
        F("toast", "toast", O(S), "opt_str"),
    ]),
    "SpecActionOnError": ("SpecActionOnError", [
        F("show", "show", AD("SpecActionOnErrorShow"), "enum:SpecActionOnErrorShow"),
        F("prefix", "prefix", O(S), "opt_str"),
    ]),
    "SpecActionAlsoOn": ("SpecActionAlsoOn", [
        F("auth", "auth", AD("SpecActionAuth"), "enum:SpecActionAuth"),
    ]),
    "SpecActionResult": ("SpecActionResult", [
        F("into", "into", S, "str"),
        F("output", "output", S, "str"),
    ]),
    "SpecAction": ("SpecAction", [
        F("id", "id", S, "str"),
        F("screen", "screen", S, "str"),
        F("label", "label", S, "str"),
        F("contract", "contract", S, "str"),
        F("on_success", "onSuccess", AD("SpecActionOnSuccess"), "adt:SpecActionOnSuccess"),
        F("on_error", "onError", AD("SpecActionOnError"), "adt:SpecActionOnError"),
        F("also_on", "alsoOn", O(AD("SpecActionAlsoOn")), "opt_adt:SpecActionAlsoOn"),
        F("form", "form", O(S), "opt_str"),
        F("arguments", "arguments", O(MAPSS), "opt_map_str_str"),
        F("result", "result", O(AD("SpecActionResult")), "opt_adt:SpecActionResult"),
        F("for_each", "forEach", O(S), "opt_str"),
        F("ui_name", "uiName", O(S), "opt_str"),
        F("ui_marker", "uiMarker", O(S), "opt_str"),
        F("ui_row_key", "uiRowKey", O(S), "opt_str"),
        F("ui_label_key", "uiLabelKey", O(S), "opt_str"),
        F("confirm", "confirm", O(S), "opt_str"),
        F("confirm_announce", "confirmAnnounce", O(S), "opt_str"),
        F("ui_ask", "uiAsk", O(S), "opt_str"),
    ]),
    # liveBindings
    "SpecLiveBindingWhen": ("SpecLiveBindingWhen", [
        F("any", "any", A(AD("SpecLiveBindingCondition")), "array_adt:SpecLiveBindingCondition"),
    ]),
    "SpecLiveBinding": ("SpecLiveBinding", [
        F("id", "id", S, "str"),
        F("screen", "screen", S, "str"),
        F("event", "event", S, "str"),
        F("refresh", "refresh", S, "str"),
        F("when", "when", O(AD("SpecLiveBindingWhen")), "opt_adt:SpecLiveBindingWhen"),
    ]),
    # errorMessages
    "SpecErrorMessage": ("SpecErrorMessage", [
        F("id", "id", S, "str"),
        F("on", "on", AD("SpecErrorMessageOn"), "enum:SpecErrorMessageOn"),
        F("kinds", "kinds", O(A(S)), "opt_array_str"),
        F("text", "text", S, "str"),
        F("field", "field", O(S), "opt_str"),
        F("description", "description", O(S), "opt_str"),
        F("fallback", "fallback", O(S), "opt_str"),
        F("applies_to", "appliesTo", O(A(S)), "opt_array_str"),
    ]),
    # retentions
    "SpecRetention": ("SpecRetention", [
        F("id", "id", S, "str"),
        F("description", "description", S, "str"),
        F("record", "record", S, "str"),
        F("until", "until", O(S), "opt_str"),
        F("then", "then", AD("SpecRetentionThen"), "enum:SpecRetentionThen"),
        F("source", "source", O(S), "opt_str"),
        F("keep_for", "keepFor", O(S), "opt_str"),
        F("fields", "fields", O(A(S)), "opt_array_str"),
        F("minimum", "minimum", O(S), "opt_str"),
        F("suspended_by", "suspendedBy", O(A(S)), "opt_array_str"),
    ]),
    # retries
    "SpecRetryBackoff": ("SpecRetryBackoff", [
        F("kind", "kind", S, "str"),
        F("base", "base", S, "str"),
        F("cap", "cap", S, "str"),
    ]),
    "SpecRetryClassify": ("SpecRetryClassify", [
        F("status", "status", S, "str"),
        F("action", "action", AD("SpecRetryClassifyAction"), "enum:SpecRetryClassifyAction"),
    ]),
    "SpecRetryServerDelay": ("SpecRetryServerDelay", [
        F("from", "from", S, "str"),
        F("max", "max", S, "str"),
    ]),
    "SpecRetry": ("SpecRetry", [
        F("id", "id", S, "str"),
        F("description", "description", S, "str"),
        F("contract", "contract", S, "str"),
        F("attempts", "attempts", I, "int"),
        F("backoff", "backoff", AD("SpecRetryBackoff"), "adt:SpecRetryBackoff"),
        F("idempotency_key", "idempotencyKey", S, "str"),
        F("timeout", "timeout", S, "str"),
        F("classify", "classify", A(AD("SpecRetryClassify")), "array_adt:SpecRetryClassify"),
        F("server_delay", "serverDelay", AD("SpecRetryServerDelay"), "adt:SpecRetryServerDelay"),
        F("source", "source", S, "str"),
    ]),
    # meters
    "SpecMeter": ("SpecMeter", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("kind", "kind", AD("SpecMeterKind"), "enum:SpecMeterKind"),
        F("unit", "unit", S, "str"),
    ]),
    # roles
    "SpecRole": ("SpecRole", [
        F("id", "id", S, "str"),
        F("name", "name", S, "str"),
        F("description", "description", S, "str"),
        F("level", "level", AD("SpecRoleLevel"), "enum:SpecRoleLevel"),
        F("holders", "holders", A(S), "array_str"),
        F("capabilities", "capabilities", A(S), "array_str"),
        F("source", "source", O(S), "opt_str"),
    ]),
}

# Union types: name -> [(ctor, fields), ...]
UNIONS = {
    "SpecCopyFreshness": [
        ("TextBound", [
            F("bound", "bound", S, "str"),
            F("mechanism", "mechanism", S, "str"),
            F("source", "source", S, "str"),
        ]),
        ("NumericBound", [
            F("bound", "bound", I, "int"),
            F("unit", "unit", AD("SpecCopyUnit"), "enum:SpecCopyUnit"),
            F("mechanism", "mechanism", S, "str"),
            F("source", "source", S, "str"),
        ]),
    ],
    "SpecLanguageOperand": [
        ("Shape", [F("shape", "shape", AD("SpecLanguageShape"), "enum:SpecLanguageShape")]),
        ("AnyOf", [F("shapes", "shapes", A(AD("SpecLanguageShape")), "array_enum:SpecLanguageShape")]),
    ],
    "SpecLiveBindingCondition": [
        ("Text", [F("expr", "expr", S, "str")]),
        ("In", [
            F("value", "value", S, "str"),
            F("in", "in", S, "str"),
        ]),
    ],
}

# All types in emission order is per-section (SECTIONS below); this registry
# is only for lookup/able computation.
def all_variants():
    out = {}
    for name, vals in ENUMS.items():
        out[name] = [(C.pascal(v), []) for v in sorted(vals)]
    for name, (ctor, fields) in STRUCTS.items():
        out[name] = [(ctor, fields)]
    for name, variants in UNIONS.items():
        out[name] = variants
    return out


SCHEMA = all_variants()

# ---------- eq/cmp able fixpoint (convert.py logic, local registry) ----------

def _able_fixpoint():
    able = {name: True for name in SCHEMA}

    def ok(ty):
        return C.ty_able(ty, able)

    changed = True
    while changed:
        changed = False
        for name, variants in SCHEMA.items():
            if not able[name]:
                continue
            for _ctor, fields in variants:
                for (_nl, _js, ty, _kind) in fields:
                    if not ok(ty):
                        able[name] = False
                        changed = True
                        break
    return able


ABLE = _able_fixpoint()


def able_of(tys):
    ders = []
    if all(C.ty_able(t, ABLE) for t in tys):
        ders.append("eq")
    if all(C.ty_able(t, ABLE) for t in tys):
        ders.append("cmp")
    return ders


# ---------- term builders ----------

def lit_str(v):
    if type(v) is not str:
        raise C.Refuse(f"expected-str-{type(v).__name__}")
    return f"lit(str({C.nl_str(v)}))"


def lit_int(v):
    if type(v) is not int:  # bool is a subclass; type() excludes it
        raise C.Refuse(f"expected-int-{type(v).__name__}")
    return f"lit(int({v}))"


def lit_bool(v):
    if type(v) is not bool:
        raise C.Refuse(f"expected-bool-{type(v).__name__}")
    return f"lit(bool({'true' if v else 'false'}))"


def array_term(elem_ty, terms):
    r = C.render_ty(elem_ty)
    term = f"prim(arrEmpty({r}), [])"
    for t in terms:
        term = f"prim(arrPush({r}), [{term}, {t}])"
    return term


def map_str_str_term(obj):
    if not isinstance(obj, dict):
        raise C.Refuse(f"expected-map-{type(obj).__name__}")
    if not obj:
        return "ref(std.map.empty, [str, str])"
    tup_r = "adt(std.Tuple2, [str, str])"
    terms = []
    for k, v in obj.items():
        terms.append(f"con(std.Tuple2, [str, str], 'Mk', [{lit_str(k)}, {lit_str(v)}])")
    # Tuple2 has no renderable convert.py ty tuple here; build its array by hand.
    term = f"prim(arrEmpty({tup_r}), [])"
    for t in terms:
        term = f"prim(arrPush({tup_r}), [{term}, {t}])"
    return f"app(app(ref(std.map.of_entries, [str, str]), cmp(str)), {term})"


def enum_term(type_name, v):
    if type(v) is not str:
        raise C.Refuse(f"expected-enum-str-{type_name}")
    if v not in ENUMS[type_name]:
        raise C.Refuse(f"enum-value-{type_name}-{v!r}")
    return C.con_term(type_name, C.pascal(v), [])


def decode(kind, v):
    if kind == "str":
        return lit_str(v)
    if kind == "int":
        return lit_int(v)
    if kind == "bool":
        return lit_bool(v)
    if kind.startswith("enum:"):
        return enum_term(kind[5:], v)
    if kind.startswith("adt:"):
        return build_adt(kind[4:], v)
    if kind == "array_str":
        if not isinstance(v, list):
            raise C.Refuse(f"expected-list-{type(v).__name__}")
        return array_term(S, [lit_str(x) for x in v])
    if kind.startswith("array_adt:"):
        if not isinstance(v, list):
            raise C.Refuse(f"expected-list-{type(v).__name__}")
        tn = kind[10:]
        return array_term(AD(tn), [build_adt(tn, x) for x in v])
    if kind.startswith("array_enum:"):
        if not isinstance(v, list):
            raise C.Refuse(f"expected-list-{type(v).__name__}")
        tn = kind[11:]
        return array_term(AD(tn), [enum_term(tn, x) for x in v])
    if kind == "map_str_str":
        return map_str_str_term(v)
    raise C.Refuse(f"unknown-kind-{kind}")


def build_adt(type_name, v):
    if type_name in CUSTOM_BUILDERS:
        return CUSTOM_BUILDERS[type_name](v)
    if type_name in ENUMS:
        return enum_term(type_name, v)
    ctor, fields = STRUCTS[type_name]
    return build_struct(type_name, ctor, fields, v)


def build_struct(type_name, ctor, fields, obj):
    if not isinstance(obj, dict):
        raise C.Refuse(f"expected-obj-{type_name}-{type(obj).__name__}")
    allowed = {js for (_nl, js, _ty, _kind) in fields}
    unknown = sorted(set(obj) - allowed)
    if unknown:
        raise C.Refuse(f"unknown-key-{type_name}-{','.join(unknown)}")
    args = []
    for (_nl, js, ty, kind) in fields:
        if js not in obj:
            if kind.startswith("opt_"):
                if ty[0] != "option":
                    raise C.Refuse(f"opt-kind-nonoption-{type_name}-{js}")
                args.append(C.con_option(ty[1], None))
            else:
                raise C.Refuse(f"missing-required-{type_name}-{js}")
            continue
        val = obj[js]
        if kind.startswith("opt_"):
            if ty[0] != "option":
                raise C.Refuse(f"opt-kind-nonoption-{type_name}-{js}")
            elem_ty = ty[1]
            if val is None:
                args.append(C.con_option(elem_ty, None))
            else:
                args.append(C.con_option(elem_ty, decode(kind[4:], val)))
        else:
            args.append(decode(kind, val))
    return C.con_term(type_name, ctor, args)


def _check_keys(type_name, obj, allowed):
    unknown = sorted(set(obj) - set(allowed))
    if unknown:
        raise C.Refuse(f"unknown-key-{type_name}-{','.join(unknown)}")


def build_freshness(v):
    tn = "SpecCopyFreshness"
    if not isinstance(v, dict):
        raise C.Refuse(f"expected-obj-{tn}")
    if "bound" not in v:
        raise C.Refuse(f"missing-required-{tn}-bound")
    bound = v["bound"]
    if type(bound) is str:
        _check_keys(tn, v, ["bound", "mechanism", "source"])
        for req in ("mechanism", "source"):
            if req not in v:
                raise C.Refuse(f"missing-required-{tn}-{req}")
        return C.con_term(tn, "TextBound", [lit_str(bound), lit_str(v["mechanism"]), lit_str(v["source"])])
    if type(bound) is int:
        _check_keys(tn, v, ["bound", "unit", "mechanism", "source"])
        for req in ("unit", "mechanism", "source"):
            if req not in v:
                raise C.Refuse(f"missing-required-{tn}-{req}")
        return C.con_term(tn, "NumericBound",
                          [lit_int(bound), enum_term("SpecCopyUnit", v["unit"]),
                           lit_str(v["mechanism"]), lit_str(v["source"])])
    raise C.Refuse(f"freshness-bound-type-{type(bound).__name__}")


def build_operand(v):
    tn = "SpecLanguageOperand"
    if type(v) is str:
        return C.con_term(tn, "Shape", [enum_term("SpecLanguageShape", v)])
    if isinstance(v, list):
        return C.con_term(tn, "AnyOf", [decode("array_enum:SpecLanguageShape", v)])
    raise C.Refuse(f"operand-type-{type(v).__name__}")


def build_condition(v):
    tn = "SpecLiveBindingCondition"
    if type(v) is str:
        return C.con_term(tn, "Text", [lit_str(v)])
    if isinstance(v, dict):
        _check_keys(tn, v, ["value", "in"])
        for req in ("value", "in"):
            if req not in v:
                raise C.Refuse(f"missing-required-{tn}-{req}")
        return C.con_term(tn, "In", [lit_str(v["value"]), lit_str(v["in"])])
    raise C.Refuse(f"condition-type-{type(v).__name__}")


CUSTOM_BUILDERS = {
    "SpecCopyFreshness": build_freshness,
    "SpecLanguageOperand": build_operand,
    "SpecLiveBindingCondition": build_condition,
}


# ---------- sections ----------
# (dump section, def prefix, main type, types to emit in order, specc consumer, design note)
SECTIONS = [
    ("components", "component", "SpecComponent",
     ["SpecComponentCategory", "SpecComponentTrustZone", "SpecComponentImplementationStatus",
      "SpecComponentImplementation", "SpecComponent"],
     "backend/contracts.rs trait per implementedBy component; backend/routes.rs "
     "per-component routes/client; deploy.rs manifests",
     "implementation is a nested ADT (status enum; notes/language/modules optional); "
     "category and trustZone are enums; ref optional (56/57)."),
    ("relationships", "relationship", "SpecRelationship",
     ["SpecRelationshipKind", "SpecRelationship"],
     "deploy.rs deployment manifests only",
     "kind enum (10 values); from/to are component-id strings; label optional (1/174)."),
    ("copies", "copy", "SpecCopy",
     ["SpecCopyUnit", "SpecCopyScope", "SpecCopyFreshness", "SpecCopyErasure", "SpecCopy"],
     "layers.rs only (product-file section-name validation); no backend consumes it",
     "freshness is the TextBound|NumericBound union (bound str without unit, or "
     "bound int with unit; unit present iff bound is int on all 31); erasure is a "
     "struct with optional bound/unit/source; scope and unit are enums."),
    ("capabilities", "capability", "SpecCapability",
     ["SpecCapability"],
     "backend/access_model.rs constant tables in the routes module; catalogue.rs",
     "This is the specc constant table as typed values: one def per capability. "
     "core is option(bool): present-and-true on 126, absent on placement-dedicated."),
    ("quotas", "quota", "SpecQuota",
     ["SpecQuotaScope", "SpecQuotaOnExceed", "SpecQuota"],
     "backend/quotas.rs (Quota/MeteredQuota constants + Quota::check) over prelude types",
     "One def per quota (the constants quotas.rs tabulates). scope/onExceed enums; "
     "limit/window optional (absent together on the one metered quota "
     "q-deliver-view-session, which carries meter instead); error present on 30/65 "
     "(always throttled, kept str as a singleton domain)."),
    ("plans", "plan", "SpecPlan",
     ["SpecPlanAllowance", "SpecPlan"],
     "backend/access_model.rs plan-entitlement constant tables",
     "allowances[] is a nested ADT: meter str, limit/window/description/unlimited "
     "optional (enterprise allowances carry unlimited instead of limit)."),
    ("grants", "grant", "SpecGrant",
     ["SpecGrant"],
     "backend/access_model.rs constant tables",
     "Single platform grant template as a typed value."),
    ("delegations", "delegation", "SpecDelegation",
     ["SpecDelegation"],
     "backend/access_model.rs constant tables",
     "from/to are token-scope/component id strings; source optional (2/3)."),
    ("tokenScopes", "token_scope", "SpecTokenScope",
     ["SpecTokenScope"],
     "backend/access_model.rs (spec.token_scopes) constant tables; load.rs IR",
     "Capability lists stay array(str) of capability ids (cross-refs)."),
    ("featureFlags", "feature_flag", "SpecFeatureFlag",
     ["SpecFeatureFlag"],
     "backend/routes.rs + backend/access_model.rs flag-rollout tables",
     "default stays str (only value off in the dump; singleton domain, no enum invented)."),
    ("validations", "validation", "SpecValidation",
     ["SpecValidationRule", "SpecValidation"],
     "backend/validations.rs validate() impls on contract request and record types",
     "rule enum (pattern/required/maxLength); pattern/max_length/unit optional by rule; "
     "unit stays str (only bytes)."),
    ("languages", "language", "SpecLanguage",
     ["SpecLanguageShape", "SpecLanguageScopeKind", "SpecLanguageOperatorCaseField",
      "SpecLanguageOperatorSyntaxForm", "SpecLanguageOperatorSyntaxAssoc",
      "SpecLanguageOperatorNulls", "SpecLanguageScopeAttribute", "SpecLanguageScope",
      "SpecLanguageOperatorCase", "SpecLanguageOperatorSyntax", "SpecLanguageOperand",
      "SpecLanguageOperator", "SpecLanguage"],
     "language.rs + function/* (the expression-language definition)",
     "Typed faithfully as data only (no evaluator semantics; WG-6890): scopes with "
     "optional value/attributes, operators with optional case/result and syntax "
     "token/precedence/assoc, operands[] as Shape|AnyOf over the shape enum. "
     "operator.variant and result stay str (variant names; results include "
     "operand:1/operand:2, which are not shapes)."),
    ("screens", "screen", "SpecScreen",
     ["SpecScreenAuth", "SpecScreenNavArea", "SpecScreenNavVisibleTo", "SpecScreenLocal", "SpecScreen"],
     "bundle_ui.rs / web_screens.rs / web_kernel.rs UI bundle code",
     "auth/navArea/navVisibleTo enums; nav* fields, query, signIn, local, onEnter, "
     "viewOutputs optional; local[] is a nested ADT; viewOutputs/onEnter/query are "
     "arrays of spec strings (descriptor texts, not objects)."),
    ("forms", "form", "SpecForm",
     ["SpecFormControl", "SpecFormOnErrorShow", "SpecFormFieldOption",
      "SpecFormFieldOptionsFrom", "SpecFormFieldInitialWhere", "SpecFormFieldInitial",
      "SpecFormField", "SpecFormNavigate", "SpecFormOnSuccess", "SpecFormOnError",
      "SpecFormThen", "SpecForm"],
     "bundle_ui.rs / web_kernel.rs UI bundle code",
     "fields[] nested ADT (control enum; initial/options/optionsFrom optional "
     "nested ADTs; derive renamed derive_from); onSuccess navigate/view, then and "
     "top-level arguments are typed structs/maps (view and arguments are "
     "map(str,str) – keys vary per form, values are all strings)."),
    ("actions", "action", "SpecAction",
     ["SpecActionOnErrorShow", "SpecActionAuth", "SpecActionOnSuccessNavigate",
      "SpecActionOnSuccess", "SpecActionOnError", "SpecActionAlsoOn",
      "SpecActionResult", "SpecAction"],
     "bundle_ui.rs / web_kernel.rs UI bundle code",
     "UI actions (distinct from strata.types.Action; this type is SpecAction). "
     "onSuccess/onError/result/alsoOn nested ADTs; arguments is map(str,str)."),
    ("liveBindings", "live_binding", "SpecLiveBinding",
     ["SpecLiveBindingCondition", "SpecLiveBindingWhen", "SpecLiveBinding"],
     "bundle_ui.rs / web_kernel.rs UI bundle code",
     "when.any[] elements are Text(expr) | In(value,in); refresh stays str "
     "(only whole in the dump)."),
    ("errorMessages", "error_message", "SpecErrorMessage",
     ["SpecErrorMessageOn", "SpecErrorMessage"],
     "bundle_ui.rs UI bundle code",
     "on enum (check/error); kinds/field/description/fallback/appliesTo optional."),
    ("retentions", "retention", "SpecRetention",
     ["SpecRetentionThen", "SpecRetention"],
     "backend/retentions.rs RETENTIONS table + anonymise() methods on record types",
     "One def per retention (the RETENTIONS table as typed values). then enum "
     "(delete/anonymise); until/keepFor are alternative ends, both optional; "
     "fields/minimum/suspendedBy optional."),
    ("retries", "retry", "SpecRetry",
     ["SpecRetryClassifyAction", "SpecRetryBackoff", "SpecRetryClassify",
      "SpecRetryServerDelay", "SpecRetry"],
     "backend/retries.rs RetryPolicy constants + wait_after()",
     "Single RetryPolicy constant as a typed value; backoff/classify[]/"
     "serverDelay nested ADTs; backoff.kind stays str (only exponential)."),
    ("meters", "meter", "SpecMeter",
     ["SpecMeterKind", "SpecMeter"],
     "no direct specc consumer (referenced by id from quotas and plan allowances)",
     "Catalogue other sections reference by id; kind enum (rate/level)."),
    ("roles", "role", "SpecRole",
     ["SpecRoleLevel", "SpecRole"],
     "backend/access_model.rs + backend/routes.rs auth tables; bundle.rs",
     "One def per role (the auth tables). level enum; capabilities/holders are "
     "array(str) of ids."),
]

SECTION_BY_NAME = {s[0]: s for s in SECTIONS}

TYPE_DOCS = {
    "SpecComponentCategory": "component category values in the dump (enum-ized, alphabetical constructors).",
    "SpecComponentTrustZone": "component trustZone values in the dump (enum-ized, alphabetical constructors).",
    "SpecComponentImplementationStatus": "component implementation.status values in the dump (manual / not-implemented).",
    "SpecComponentImplementation": "nested implementation object of a component: status, optional notes, optional language, optional modules.",
    "SpecRelationshipKind": "relationship kind values in the dump (enum-ized, alphabetical constructors).",
    "SpecCopyUnit": "duration unit words in copies freshness/erasure bounds (day/hour/minute/second).",
    "SpecCopyScope": "copy scope values in the dump (internal / per-principal / per-session / shared).",
    "SpecCopyFreshness": "freshness union: TextBound when bound is a string (no unit), NumericBound when bound is an int with a unit. Verified on all 31 copies.",
    "SpecCopyErasure": "erasure object of a copy: point plus optional bound/unit/source.",
    "SpecQuotaScope": "quota scope values in the dump (principal/session/source-address/tenant).",
    "SpecQuotaOnExceed": "quota onExceed values in the dump (refuse/throttle).",
    "SpecPlanAllowance": "one plan allowance: meter id, optional limit, window, description, unlimited flag.",
    "SpecValidationRule": "validation rule values in the dump (pattern/required/maxLength).",
    "SpecLanguageShape": "tenant-rule-language shape names (bool/int/str/time/ref/list/any).",
    "SpecLanguageScopeKind": "language scope kind values (record-scope/param/constant/role-test).",
    "SpecLanguageOperatorCaseField": "operator case discriminator field names (value/op/unit).",
    "SpecLanguageOperatorSyntaxForm": "operator syntax form values (literal/scope/keyword-infix/prefix-word/infix/call).",
    "SpecLanguageOperatorSyntaxAssoc": "operator syntax assoc values (left/none/n-ary); NAry is pascal(n-ary).",
    "SpecLanguageOperatorNulls": "operator null-propagation kinds (total/propagate/kleene-*/null-is-false).",
    "SpecLanguageScopeAttribute": "one scope attribute: name (e.g. $id) and shape.",
    "SpecLanguageScope": "one language scope: name, kind, optional value, optional attributes (record scopes only).",
    "SpecLanguageOperatorCase": "operator case discriminator {field, value} naming the AST variant arm.",
    "SpecLanguageOperatorSyntax": "operator syntax: form, optional token, precedence, assoc.",
    "SpecLanguageOperand": "one operator operand spec: a single shape (Shape) or a choice of shapes (AnyOf).",
    "SpecLanguageOperator": "one language operator row, as data only (no evaluator semantics).",
    "SpecScreenAuth": "screen auth values (none/session).",
    "SpecScreenNavArea": "screen navArea values (menu/tools).",
    "SpecScreenNavVisibleTo": "screen navVisibleTo values (anyone/session).",
    "SpecScreenLocal": "one screen-local variable: name and type name (string/json, kept str as a type-name reference).",
    "SpecFormControl": "form field control values in the dump (enum-ized, alphabetical constructors).",
    "SpecFormOnErrorShow": "form onError.show values (inline/toast).",
    "SpecFormFieldOption": "one literal select option {value, label}.",
    "SpecFormFieldOptionsFrom": "optionsFrom descriptor: path plus optional value/label field names.",
    "SpecFormFieldInitialWhere": "initial.where filter {field, equals}.",
    "SpecFormFieldInitial": "field initial descriptor: path plus optional where/value/join.",
    "SpecFormField": "one form field; derive_from is the JSON key derive (renamed; see census).",
    "SpecFormNavigate": "onSuccess navigate: optional path, screen id, optional params map.",
    "SpecFormOnSuccess": "form onSuccess: optional toast, navigate, and view map (response values by name).",
    "SpecFormOnError": "form onError: show enum plus optional announce text.",
    "SpecFormThen": "form then: a follow-up contract call with a map(str,str) of arguments.",
    "SpecActionOnErrorShow": "action onError.show values (inline/toast).",
    "SpecActionAuth": "action alsoOn.auth values (none/session).",
    "SpecActionOnSuccessNavigate": "action onSuccess navigate {screen}.",
    "SpecActionOnSuccess": "action onSuccess: optional navigate and toast ({} is both absent).",
    "SpecActionOnError": "action onError: show enum plus optional prefix text.",
    "SpecActionAlsoOn": "action alsoOn {auth}: the extra auth context the action also applies under.",
    "SpecActionResult": "action result {into, output}: where the contract output is written.",
    "SpecLiveBindingCondition": "one when.any element: Text(expr) for an expression string, In(value,in) for a membership test.",
    "SpecLiveBindingWhen": "live binding condition {any: [...]}.",
    "SpecErrorMessageOn": "errorMessages.on values (check/error).",
    "SpecRetentionThen": "retention action values (delete/anonymise).",
    "SpecRetryClassifyAction": "retry classify action values (final/retry/retry-after).",
    "SpecRetryBackoff": "retry backoff {kind, base, cap}; kind stays str (only exponential in the dump).",
    "SpecRetryClassify": "one retry classification row {status, action}.",
    "SpecRetryServerDelay": "retry serverDelay {from, max}: honour the named response header up to max.",
    "SpecMeterKind": "meter kind values (rate/level).",
    "SpecRoleLevel": "role level values (platform/tenant).",
}


# ---------- taken names ----------

def taken_names():
    types = {C.pascal(t) for t in C.TYPES} | {"Timestamp", "DurationMs", "Uuid", "Json"}
    defs = set()
    if NATIVE_ROOT.exists():
        for p in NATIVE_ROOT.rglob("*.nl"):
            if p.resolve() == OUT_FILE.resolve():
                continue
            try:
                txt = p.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            types.update(re.findall(r"type \$([A-Za-z0-9_]+)", txt))
            defs.update(re.findall(r"def \$([A-Za-z0-9_]+)", txt))
            defs.update(re.findall(r"(?m)^\$([A-Za-z0-9_]+)\(", txt))
    return types, defs


# ---------- emission ----------

def ctor_text(ctor, fields):
    if not fields:
        return f"{ctor}()"
    inner = ", ".join(f"{nl}: {C.render_ty(ty)}" for (nl, _js, ty, _k) in fields)
    return f"{ctor}({inner})"


def type_lines(name, doc):
    variants = SCHEMA[name]
    head = " | ".join(ctor_text(c, f) for (c, f) in variants)
    lines = [f"type ${name} :: {head}."]
    tys = [ty for (_c, fields) in variants for (_nl, _js, ty, _k) in fields]
    ders = able_of(tys)
    if ders:
        lines.append(f"derive ${name} :: [{', '.join(ders)}].")
    lines.append(f"note ${name} :: doc({C.nl_str(doc)}).")
    return lines


def doc_note(subject, text):
    return f"note ${subject} :: doc({C.nl_str(text)})."


def main_doc(section, main_type, n_items, consumer, design):
    return (f"boundary data section {section} ({n_items} items in dump): {main_type} mirrors "
            f"the dump fields (see census.txt for the shape census); specc consumer: "
            f"{consumer}; {design}")


def emit_all(d):
    taken_types, taken_defs = taken_names()
    blocks = []
    stats = {}
    collisions = []
    for (section, prefix, main_type, type_names, consumer, design) in SECTIONS:
        items = d.get(section)
        if not isinstance(items, list):
            stats[section] = {"total": 0, "emitted": 0, "refused": {}, "absent": True,
                              "types": [], "fallback": []}
            continue
        # type-name collisions (schema-static; a collision refuses the section)
        bad = [t for t in type_names if t in taken_types]
        if bad:
            collisions.extend(bad)
            refusals = {it.get("id", "<no-id>"): f"dup-type-name-{','.join(bad)}" for it in items}
            stats[section] = {"total": len(items), "emitted": 0, "refused": refusals,
                              "absent": False, "types": [], "fallback": []}
            continue
        sec_lines = []
        for tn in type_names:
            doc = TYPE_DOCS.get(tn)
            if tn == main_type:
                doc = main_doc(section, tn, len(items), consumer, design)
            sec_lines += type_lines(tn, doc or f"boundary data type {tn} (section {section}).")
            taken_types.add(tn)
        def_blocks = []
        refusals = {}
        for it in items:
            iid = it.get("id", "<no-id>") if isinstance(it, dict) else "<no-id>"
            try:
                if not isinstance(it, dict):
                    raise C.Refuse(f"item-not-obj-{type(it).__name__}")
                defname = check_ident(f"spec_{prefix}_{C.snake(str(iid))}", "value-def")
                if defname in taken_defs:
                    raise C.Refuse(f"dup-def-name-{defname}")
                term = build_adt(main_type, it)
                taken_defs.add(defname)
                def_blocks.append("\n".join([
                    f"def ${defname} :: {C.render_ty(AD(main_type))}.",
                    f"${defname}() := {term}.",
                    doc_note(defname, f'boundary data {section} "{iid}" (typed value of {main_type}).'),
                ]))
            except C.Refuse as e:
                refusals[str(iid)] = str(e)
            except Exception as e:
                refusals[str(iid)] = f"unexpected-{type(e).__name__}: {e}"
        sec_lines += def_blocks
        blocks.append("\n".join(sec_lines))
        stats[section] = {"total": len(items), "emitted": len(def_blocks), "refused": refusals,
                          "absent": False, "types": list(type_names), "fallback": []}
    # presentations: absent from the platform dump
    stats["presentations"] = {"total": 0, "emitted": 0, "refused": {},
                              "absent": d.get("presentations") is None,
                              "types": [], "fallback": []}
    text = "module strata.types.\n\n" + "\n\n".join(blocks) + "\n"
    stats["_collisions"] = collisions
    return text, stats


# ---------- census ----------

def json_type(v):
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "bool"
    if isinstance(v, int):
        return "int"
    if isinstance(v, float):
        return "float"
    if isinstance(v, str):
        return "str"
    if isinstance(v, list):
        return "list"
    if isinstance(v, dict):
        return "obj"
    return type(v).__name__


def key_census(objs, label, indent="   "):
    """Union key order + present counts + value types for a list of dicts."""
    keys = []
    for o in objs:
        if isinstance(o, dict):
            for k in o:
                if k not in keys:
                    keys.append(k)
    lines = []
    for k in keys:
        vals = [o[k] for o in objs if isinstance(o, dict) and k in o]
        types = collections.Counter(json_type(v) for v in vals)
        tstr = ",".join(f"{t}:{n}" for t, n in sorted(types.items()))
        lines.append(f"{indent}{label}.{k}: present {len(vals)}/{len(objs)} [{tstr}]")
    return lines


def shape_census_lines(items):
    lines = []
    lines += key_census(items, "item")
    # nested: object fields and list-of-object fields, one level down each
    keys = []
    for o in items:
        if isinstance(o, dict):
            for k in o:
                if k not in keys:
                    keys.append(k)
    for k in keys:
        vals = [o[k] for o in items if isinstance(o, dict) and k in o]
        dicts = [v for v in vals if isinstance(v, dict)]
        if dicts:
            lines.append(f"  nested {k} (obj, {len(dicts)}):")
            lines += key_census(dicts, k, indent="     ")
        lists = [v for v in vals if isinstance(v, list)]
        if lists and any(isinstance(x, dict) for lst in lists for x in lst):
            elems = [x for lst in lists for x in lst if isinstance(x, dict)]
            lines.append(f"  nested {k}[] (obj elements, {len(elems)}):")
            lines += key_census(elems, k + "[]", indent="     ")
            # second level for list-of-object fields whose elements hold objects/lists of objects
            subkeys = []
            for o in elems:
                for kk in o:
                    if kk not in subkeys:
                        subkeys.append(kk)
            for kk in subkeys:
                subvals = [o[kk] for o in elems if kk in o]
                subdicts = [v for v in subvals if isinstance(v, dict)]
                if subdicts:
                    lines.append(f"  nested {k}[].{kk} (obj, {len(subdicts)}):")
                    lines += key_census(subdicts, f"{k}[].{kk}", indent="       ")
                subl = [v for v in subvals if isinstance(v, list)]
                if subl and any(isinstance(x, dict) for lst in subl for x in lst):
                    selems = [x for lst in subl for x in lst if isinstance(x, dict)]
                    lines.append(f"  nested {k}[].{kk}[] (obj elements, {len(selems)}):")
                    lines += key_census(selems, f"{k}[].{kk}[]", indent="       ")
        # heterogeneity: list element types are mixed (str | obj, str | list, ...)
        if lists:
            etypes = collections.Counter(json_type(x) for lst in lists for x in lst)
            if len(etypes) > 1:
                estr = ",".join(f"{t}:{n}" for t, n in sorted(etypes.items()))
                lines.append(f"  heterogeneous {k}[] element types: [{estr}]")
    return lines


# enum-ized fields per section (json path -> type), for the census
ENUM_FIELDS = {
    "components": "category->SpecComponentCategory, trustZone->SpecComponentTrustZone, implementation.status->SpecComponentImplementationStatus",
    "relationships": "kind->SpecRelationshipKind",
    "copies": "scope->SpecCopyScope, freshness.unit/erasure.unit->SpecCopyUnit",
    "quotas": "scope->SpecQuotaScope, onExceed->SpecQuotaOnExceed",
    "validations": "rule->SpecValidationRule",
    "languages": "shapes[]/anyShape/scopes[].attributes[].shape/operands shape tokens->SpecLanguageShape, scopes[].kind->SpecLanguageScopeKind, operators[].case.field->SpecLanguageOperatorCaseField, operators[].syntax.form->SpecLanguageOperatorSyntaxForm, operators[].syntax.assoc->SpecLanguageOperatorSyntaxAssoc, operators[].nulls->SpecLanguageOperatorNulls",
    "screens": "auth->SpecScreenAuth, navArea->SpecScreenNavArea, navVisibleTo->SpecScreenNavVisibleTo",
    "forms": "fields[].control->SpecFormControl, onError.show->SpecFormOnErrorShow",
    "actions": "onError.show->SpecActionOnErrorShow, alsoOn.auth->SpecActionAuth",
    "liveBindings": "(none enum-ized; refresh=whole only)",
    "errorMessages": "on->SpecErrorMessageOn",
    "retentions": "then->SpecRetentionThen",
    "retries": "classify[].action->SpecRetryClassifyAction (backoff.kind stays str: exponential only)",
    "meters": "kind->SpecMeterKind",
    "roles": "level->SpecRoleLevel",
}

STR_TYPED_NOTES = {
    "components": "purpose/responsibilities/notes are prose strings as in the dump.",
    "copies": "freshness TextBound.bound is a prose/keyword bound string (zero/declared/pinned/…), part of the union, not serialised JSON.",
    "quotas": "window/error are strings (error is throttled on the 30 items that carry it).",
    "plans": "window/description are strings.",
    "featureFlags": "default is the string off (singleton domain).",
    "validations": "pattern is a regex string; unit is bytes (singleton).",
    "languages": "ast/values are type-name references (expr/value); variant/result/primitive/token are name strings; description is prose.",
    "screens": "route/kind/viewName/title/viewOutputs[]/onEnter[]/query[] are spec strings (viewOutputs are descriptor texts, not objects).",
    "forms": "labels/submitLabel/toast/announce and path/expression strings in initial/arguments are spec strings; argument values are expression texts held in map(str,str).",
    "actions": "labels/toasts/prefixes/confirm texts and argument expression values (map(str,str)) are spec strings.",
    "liveBindings": "Text(expr) holds the when expression string verbatim; refresh is whole (singleton).",
    "errorMessages": "text may be a ${…} template string as in the dump.",
    "retentions": "until is an event id string; keepFor/minimum are duration texts.",
    "retries": "base/cap/timeout/max are duration texts; status is a status-class string (4xx/429/…); backoff.kind is exponential (singleton).",
}


def union_evidence_lines(section, items):
    """Measured evidence for the three section unions (depth-2 shapes)."""
    out = []
    if section == "copies":
        kinds = collections.Counter()
        for it in items:
            b = it["freshness"]["bound"]
            kinds["str-bound" if type(b) is str else "int-bound"] += 1
        unit_iff = all(("unit" in it["freshness"]) == (type(it["freshness"]["bound"]) is int) for it in items)
        out.append(f" union evidence freshness: bound types {dict(sorted(kinds.items()))}; "
                   f"unit present iff bound is int: {unit_iff} -> TextBound|NumericBound")
    elif section == "languages":
        kinds = collections.Counter()
        for op in items[0]["operators"]:
            for x in op["operands"]:
                kinds[json_type(x)] += 1
        out.append(f" union evidence operators[].operands[] element types: {dict(sorted(kinds.items()))} "
                   f"(str = one shape name, list = choice of shapes) -> Shape|AnyOf")
    elif section == "liveBindings":
        kinds = collections.Counter()
        whens = [it["when"] for it in items if "when" in it]
        for w in whens:
            for x in w["any"]:
                kinds[json_type(x)] += 1
        out.append(f" union evidence when.any[] element types: {dict(sorted(kinds.items()))} "
                   f"over {len(whens)} when objects -> Text|In")
    return out


def census_text(d, stats):
    collisions = stats.get("_collisions") or []
    L = []
    L.append("Strata boundary-data census (WG-6895; supersedes the DATA-ONLY-SEED-NOTES decisions in work/boundary/census.txt)")
    L.append(f"source: {FULL_DUMP}")
    L.append("helpers: convert.py (pascal/snake/nl_str/render_ty/con_term/con_option/ty_able/Refuse), imported read-only")
    L.append(f"type-name collisions with existing native tree: {len(collisions)}{collisions if collisions else ''}")
    L.append("")
    L.append("== general decisions ==")
    L.append(" module strata.types in one file (strata-boundarydata.nl): types + closed value defs; no strata.fn fragment needed.")
    L.append(" main type per section $Spec<Singular>; value def $spec_<section>_<snake(id)>() returning that ADT.")
    L.append(" cross-reference id strings stay str (own ids, contract/capability/meter/record/screen/component ids).")
    L.append(" JSON ints -> unbounded int; JSON bool/str keep their types; duration/window texts stay str.")
    L.append(" enum-ized: identifier-like closed vocabularies (2-12 distinct values in this dump); constructors pascal(value), alphabetical.")
    L.append("   singleton domains stay str (featureFlag default=off, quota error=throttled, liveBinding refresh=whole,")
    L.append("   retry backoff.kind=exponential, validation unit=bytes, language operator result texts incl. operand:1).")
    L.append(" absent key -> option None; present key -> Some (absent/present distinction preserved, e.g. capabilities.core).")
    L.append(" field order = first-appearance union order in the dump; names are snake_case renderings of JSON keys (camelCase/kebab folded).")
    L.append(" renames: forms.fields[].derive -> derive_from (declarator word avoided). Kept as-is (probe-checked): from/to/of/in/case/type/then/on/default/result.")
    L.append(" nested objects -> ADTs; unions for copies.freshness, languages operands[], liveBindings when.any[];")
    L.append("   key-varying string bags (forms/actions arguments, then.arguments, onSuccess view/params) -> map(str,str) via std.map.of_entries.")
    L.append(" derives: eq/cmp by local greatest-fixpoint able logic mirroring convert.py (all types here are able: no bytes).")
    L.append(" FALLBACK (JSON-text str for an object/list value): none in any section. Every object/list value in the dump")
    L.append("   is an ADT, union, enum, map(str,str), or array of those/str/int/bool. str fields below hold spec strings,")
    L.append("   not serialised objects (evidence per section in STR-TYPED lines).")
    L.append("")
    total_typed = total_refused = 0
    for (section, prefix, main_type, type_names, consumer, design) in SECTIONS:
        st = stats[section]
        items = d.get(section) or []
        total_typed += st["emitted"]
        total_refused += len(st["refused"])
        L.append(f"== {section} -> {main_type} (def $spec_{prefix}_<id>) ==")
        L.append(f" items: {st['total']}; typed value defs emitted: {st['emitted']}; refused: {len(st['refused'])}; fallback fields: 0")
        L.append(f" types emitted ({len(type_names)}): {', '.join(type_names)}")
        L.append(f" consumer (WG-6883 census): {consumer}")
        L.append(f" design: {design}")
        if section in ENUM_FIELDS:
            L.append(f" enum fields: {ENUM_FIELDS[section]}")
        if section in STR_TYPED_NOTES:
            L.append(f" str-typed (spec strings, not fallback): {STR_TYPED_NOTES[section]}")
        for rid, reason in sorted(st["refused"].items()):
            L.append(f"  REFUSED {rid}\t{reason}")
        L.append(" shape census:")
        L += shape_census_lines(items)
        L += union_evidence_lines(section, items)
        L.append("")
    # presentations
    pres = d.get("presentations")
    L.append("== presentations ==")
    if isinstance(pres, list):
        L.append(f" present in dump: {len(pres)} items (unexpected; not in SECTIONS)")
    else:
        L.append(" ABSENT from dump; emitted 0; refused 0 [ABSENT-SECTION]")
        L.append(" consumer: bundle.rs / bundle_ui.rs / layers.rs product-file handling only; absent from the platform dump")
        L.append(" reason: not a platform section in this dump (0 items); product files may declare it as views (layers.rs PRODUCT_SECTIONS)")
    L.append("")
    taxonomy = collections.Counter()
    for sec, st in stats.items():
        if isinstance(st, dict):
            for reason in (st.get("refused") or {}).values():
                taxonomy[reason] += 1
    L.append("== summary ==")
    L.append(f" typed items emitted: {total_typed}; refused: {total_refused}; fallback fields: 0; absent sections: presentations")
    L.append(" sections typed: " + ", ".join(s for (s, *_r) in SECTIONS))
    if taxonomy:
        L.append(" refusal reasons:")
        for k, n in taxonomy.most_common():
            L.append(f"  {n:4d}  {k}")
    else:
        L.append(" refusal reasons: (none)")
    type_count = len(SCHEMA)
    L.append(f" types emitted in file: {type_count} ({len(ENUMS)} enums, {len(STRUCTS)} structs, {len(UNIONS)} unions)")
    return "\n".join(L) + "\n"


def main():
    d = json.load(open(FULL_DUMP, encoding="utf-8"))
    OUT.mkdir(parents=True, exist_ok=True)
    text, stats = emit_all(d)
    (OUT / "strata-boundarydata.nl").write_text(text, encoding="utf-8")
    (OUT / "census.txt").write_text(census_text(d, stats), encoding="utf-8")
    for (section, _p, _mt, _tn, _c, _des) in SECTIONS:
        st = stats[section]
        print(f"{section}: emitted {st['emitted']}/{st['total']}, refused {len(st['refused'])}")
        for rid, reason in sorted(st["refused"].items()):
            print(f"  REFUSED {rid}\t{reason}")
    print("presentations: absent from dump (0 items)")
    print(f"wrote {OUT_FILE} and {OUT / 'census.txt'}")


if __name__ == "__main__":
    main()
