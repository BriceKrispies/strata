#!/usr/bin/env python3
"""Prototype emitter: native Noema type declarations -> specc-shaped Rust `types.rs`.

WG-6882 generation phase, task G1a. This is a Python prototype for the first slice
of a future Strata-target (Noema plugin) emitter; it is not Lean/Noema code.

Input (default): the native spec fragment `noema/spec/01-types.nl`
(module `strata.types`, 545 `type` decls). The emitter parses the `.nl` fragment
directly (see REPORT.md for why this was chosen over a Tier-0 store dump: the
store holds the same type/derive clauses for these types, and the fragment is
the committed source the store is derived from).

Output: one Rust module file shaped like specc's `crates/model-core/src/types.rs`
(behavioural/API parity, not byte identity): transparent newtypes (with validated
`new`/`validate` where specc generates them), string enums with `as_str`, braced
structs, externally/internally tagged union enums, `Vec`/`BTreeSet`/`BTreeMap`/
`Option` collections, `Box` on recursive inline fields, set decoders that refuse
repeated items, and prelude pseudo-types (`prelude::Timestamp`,
`prelude::DurationMs`, `uuid::Uuid`, `serde_json::Value`) in place of the native
pseudo declarations.

WG-6901 enrichment (this copy): the native fragment now carries, in one
structured doc note per type (grammar documented in pipeline/convert.py
`_type_note`), every fact the G1a COMPAT table transcribed from specc's
generated Rust: kind (id/scalar/enum/struct/union), constraints, union
encoding, per-variant shape + spec name, enum values, per-type wire case +
original field names, required/double-option fields, shared<> (Arc) paths,
and display name/description. This copy reads those notes; the COMPAT table
below is retained ONLY as a fallback for fragments without notes (compat
mode) and is never consulted under `--no-compat`, which is therefore the
pure native mapping: decls + notes, no oracle-derived data. Specc rules
applied to note data are ports of backend/types.rs, backend/render.rs
(`Field`, `Doc.clean`), ir.rs `variant_wire_name`, wire.rs `WireCase.name`
and naming.rs `words`, cited at each use.
"""

import argparse
import json
import re
import sys
from pathlib import Path

# --------------------------------------------------------------------------
# COMPAT table (oracle-transcribed gaps; see module docstring). Replaced by
# the extraction step; keys are documented in REPORT.md.
# --------------------------------------------------------------------------
COMPAT = {'constrained': {'AggregateId': ('^[a-z][a-z0-9_]*$', None, 64), 'ConstraintId': ('^[a-z][a-z0-9_]*$', None, 64), 'EventKind': ('^[a-z][a-z0-9-]*(\\.[a-z][a-z0-9-]*){0,3}$', None, 96), 'FieldId': ('^[a-z][a-z0-9_]*$', None, 64), 'HeldOperationId': ('^[a-z][a-z0-9_-]*$', None, 64), 'HoldRuleId': ('^[a-z][a-z0-9_]*$', None, 64), 'InboxTopic': ('^[a-z][a-z0-9-]*(\\.[a-z][a-z0-9-]*){0,3}$', None, 96), 'InvitationId': ('^[A-Za-z0-9_:.-]+$', None, 96), 'LanguageTag': ('^[a-z]{2,3}(-[a-z0-9]{2,8})*$', None, 35), 'LedgerPoolName': ('^[a-z][a-z0-9_-]*$', None, 64), 'LedgerScope': (None, None, 128), 'LedgerUnit': ('^[a-z][a-z0-9_-]*$', None, 64), 'LocalTime': ('^([01][0-9]|2[0-3]):[0-5][0-9]$', None, 5), 'MessageCategoryId': ('^[a-z][a-z0-9-]*$', None, 48), 'ObjectTypeId': ('^[a-z][a-z0-9_]*$', None, 64), 'PolicyId': ('^[a-z][a-z0-9_]*$', None, 64), 'PrincipalId': ('^[A-Za-z0-9_:.-]+$', None, 96), 'ProductId': ('^[a-z][a-z0-9-]*$', None, 64), 'QueryId': ('^[a-z][a-z0-9_]*$', None, 64), 'RoleId': ('^[a-z][a-z0-9_]*$', None, 64), 'SegmentKey': ('^[a-z][a-z0-9_]*$', None, 64), 'SendReference': ('^[A-Za-z0-9][A-Za-z0-9._:-]*$', None, 64), 'SeparationId': ('^[a-z][a-z0-9_-]*$', None, 64), 'SessionId': ('^[A-Za-z0-9_:.-]+$', None, 96), 'SettingId': ('^[a-z][a-z0-9_]*$', None, 64), 'SettingType': ('^[a-z][a-z0-9_-]*$', None, 64), 'StepName': ('^[a-z][a-z0-9_]*$', None, 64), 'TeamId': ('^[a-z][a-z0-9_]*$', None, 64), 'TenantId': ('^[a-z][a-z0-9_]*$', None, 64), 'TenantOperationId': ('^[a-z][a-z0-9_]*$', None, 64), 'TimeZone': ('^[A-Za-z][A-Za-z0-9_+-]*(/[A-Za-z0-9_+-]+){0,2}$', None, 64), 'TriggerId': ('^[a-z][a-z0-9_]*$', None, 64), 'ViewId': ('^[a-z][a-z0-9_]*$', None, 64), 'WorkflowId': ('^[a-z][a-z0-9_]*$', None, 64)}, 'unit_unions': {'Normalisation', 'CmpOp', 'PolicyOutcome', 'ArithOp', 'Action', 'OnDelete', 'DurationUnit', 'ErrorKind', 'Scope', 'ExistingData'}, 'variant_shape': {'AutomationStepResult|Branch': 'structlike', 'AutomationStepResult|CreateNotice': 'structlike', 'AutomationStepResult|SendDigest': 'structlike', 'AutomationStepResult|SendMail': 'structlike', 'AutomationStepResult|UpdateRecord': 'structlike', 'AutomationStep|WaitFor': 'structlike', 'AutomationStep|WaitUntil': 'structlike', 'BranchTest|Condition': 'structlike', 'BranchTest|Found': 'structlike', 'DataSubject|Field': 'structlike', 'DeltaOp|CreateTenant': 'structlike', 'Effect|Publish': 'structlike', 'Effect|RevokeSessions': 'structlike', 'EventBody|RecordCreated': 'structlike', 'EventBody|RecordDeleted': 'structlike', 'EventBody|TenantCreated': 'structlike', 'Expr|AncestorOf': 'positional', 'Expr|Arith': 'positional', 'Expr|Cmp': 'positional', 'Expr|Concat': 'positional', 'Expr|Contains': 'positional', 'Expr|Duration': 'positional', 'Expr|If': 'positional', 'Expr|In': 'positional', 'Expr|MsBetween': 'positional', 'Expr|StartsWith': 'positional', 'Expr|Through': 'positional', 'Expr|Var': 'positional', 'Grant|Object': 'positional', 'HoldTarget|Operation': 'structlike', 'HoldTarget|Role': 'structlike', 'HoldTarget|Setting': 'structlike', 'Intent|PostLedger': 'structlike', 'Intent|PostLedgerTransaction': 'structlike', 'Intent|RedeemInvitation': 'structlike', 'Intent|RevokeInvitation': 'structlike', 'LedgerDefinitionRef|Pool': 'structlike', 'LedgerDefinitionRef|Unit': 'structlike', 'LedgerNeed|Account': 'structlike', 'LedgerNeed|PoolUsed': 'structlike', 'LedgerNeed|UnitUsed': 'structlike', 'LedgerOwner|Pool': 'structlike', 'LedgerOwner|Principal': 'structlike', 'Output|LedgerPosted': 'structlike', 'Output|Schema': 'structlike', 'Resource|Ledger': 'structlike', 'RetentionStart|Field': 'structlike', 'SchemaChange|ClearLanguageField': 'structlike', 'SchemaChange|ClearPublication': 'structlike', 'SchemaChange|ClearRetention': 'structlike', 'SchemaChange|ClearSearchable': 'structlike', 'SchemaChange|ClearTranslationGroup': 'structlike', 'SchemaChange|SetAppendOnly': 'structlike', 'SendRecipient|Address': 'structlike', 'SendRecipient|Principal': 'structlike', 'SendRecipient|Segment': 'structlike', 'SettingAllowed|Closed': 'structlike', 'SettingAllowed|Reference': 'structlike', 'SummaryChange|Reset': 'structlike', 'TemplateBlock|Paragraph': 'structlike', 'TemplateBlock|Quote': 'structlike', 'TemplateInline|Code': 'structlike', 'TemplateInline|Em': 'structlike', 'TemplateInline|Strong': 'structlike', 'TemplateInline|Text': 'structlike', 'TemplateInline|Token': 'structlike', 'TenantOperationPostingOwner|Pool': 'structlike', 'TenantOperationPostingOwner|Principal': 'structlike', 'TriggerEvent|DeclaredEvent': 'structlike', 'TriggerEvent|InboundWebhook': 'structlike', 'TriggerEvent|LedgerPosted': 'structlike', 'TriggerEvent|RecordCreated': 'structlike', 'TriggerEvent|RecordDeleted': 'structlike', 'TriggerEvent|ScheduleDue': 'structlike', 'TriggerEvent|SegmentEntered': 'structlike', 'TriggerEvent|SegmentExited': 'structlike', 'TriggerEvent|SettingChanged': 'structlike'}, 'union_tag': {'IdentityProviderKind': 'tag = "kind"', 'Mutation': 'tag = "op"', 'TemplateBlock': 'tag = "type"', 'TemplateInline': 'tag = "type"'}, 'variant_wire': {'IdentityProviderKind|Oauth2Userinfo': 'oauth2-userinfo', 'IdentityProviderKind|Oidc': 'oidc', 'IdentityProviderKind|OidcIssuerTemplate': 'oidc-issuer-template', 'IdentityProviderKind|Saml': 'saml', 'LedgerDefinitionRef|Limit': 'limit', 'LedgerDefinitionRef|Pool': 'pool', 'LedgerDefinitionRef|Unit': 'unit', 'LedgerOwner|Pool': 'pool', 'LedgerOwner|Principal': 'principal', 'Mutation|Create': 'create', 'Mutation|Delete': 'delete', 'Mutation|Update': 'update', 'SettingAllowed|Closed': 'closed', 'SettingAllowed|Range': 'range', 'SettingAllowed|Reference': 'reference', 'TemplateBlock|Code': 'code', 'TemplateBlock|Figure': 'figure', 'TemplateBlock|Heading': 'heading', 'TemplateBlock|List': 'list', 'TemplateBlock|Paragraph': 'paragraph', 'TemplateBlock|Quote': 'quote', 'TemplateBlock|Rule': 'rule', 'TemplateInline|Code': 'code', 'TemplateInline|Em': 'em', 'TemplateInline|Link': 'link', 'TemplateInline|Strong': 'strong', 'TemplateInline|Text': 'text', 'TemplateInline|Token': 'token', 'TemplateInline|Value': 'value'}, 'field_wire': {'ClientSecretJwt||key_id': 'key-id', 'ClientSecretJwt||signing_key_env': 'signing-key-env', 'ClientSecretJwt||team_id': 'team-id', 'Draft||next_record': 'next-record', 'EmitEventStep||idempotency_key': 'idempotency-key', 'IdentityProviderKind|Oauth2Userinfo|authorization_url': 'authorization-url', 'IdentityProviderKind|Oauth2Userinfo|email_claim': 'email-claim', 'IdentityProviderKind|Oauth2Userinfo|emails_url': 'emails-url', 'IdentityProviderKind|Oauth2Userinfo|name_claim': 'name-claim', 'IdentityProviderKind|Oauth2Userinfo|subject_claim': 'subject-claim', 'IdentityProviderKind|Oauth2Userinfo|token_url': 'token-url', 'IdentityProviderKind|Oauth2Userinfo|userinfo_url': 'userinfo-url', 'IdentityProviderKind|OidcIssuerTemplate|allowed_directories': 'allowed-directories', 'IdentityProviderKind|OidcIssuerTemplate|directory_claim': 'directory-claim', 'IdentityProviderKind|OidcIssuerTemplate|email_verification': 'email-verification', 'IdentityProviderKind|OidcIssuerTemplate|issuer_template': 'issuer-template', 'IdentityProviderKind|OidcIssuerTemplate|metadata_url': 'metadata-url', 'IdentityProviderKind|OidcIssuerTemplate|subject_claim': 'subject-claim', 'IdentityProviderKind|Oidc|client_secret_jwt': 'client-secret-jwt', 'IdentityProviderKind|Oidc|domain_claim': 'domain-claim', 'IdentityProviderKind|Oidc|email_verification': 'email-verification', 'IdentityProviderKind|Oidc|name_from_form_post': 'name-from-form-post', 'IdentityProviderKind|Oidc|response_mode': 'response-mode', 'IdentityProviderKind|Oidc|subject_claim': 'subject-claim', 'IdentityProviderKind|Saml|certificate_files': 'certificate-files', 'IdentityProviderKind|Saml|email_attribute': 'email-attribute', 'IdentityProviderKind|Saml|email_verified': 'email-verified', 'IdentityProviderKind|Saml|idp_entity_id': 'idp-entity-id', 'IdentityProviderKind|Saml|name_attribute': 'name-attribute', 'IdentityProviderKind|Saml|skew_secs': 'skew-secs', 'IdentityProviderKind|Saml|sp_entity_id': 'sp-entity-id', 'IdentityProviderKind|Saml|sso_url': 'sso-url', 'LedgerJournalCheck||first_break': 'first-break', 'LedgerLimitsApplying||period_cap': 'period-cap', 'OrgExample||groupGrants': 'groupGrants', 'OrgExample||groupMappings': 'groupMappings', 'ProductChange|Remove|delete_records': 'delete-records', 'Referrer||is_list': 'is-list', 'Referrer||on_delete': 'on-delete', 'ScimUser||display_name': 'display-name', 'ScimUser||external_id': 'external-id', 'SearchPage||schema_version': 'schema-version', 'SendDigestStep||idempotency_key': 'idempotency-key', 'SendMessageStep||allowance_class': 'allowance-class', 'SendMessageStep||idempotency_key': 'idempotency-key', 'TemplateInline|Value|value_type': 'value-type', 'TenantCatalogue||ledger_limits': 'ledger-limits', 'TenantCatalogue||ledger_pools': 'ledger-pools', 'TenantCatalogue||ledger_units': 'ledger-units', 'TenantCatalogue||mail_templates': 'mail-templates', 'TenantCatalogue||notice_templates': 'notice-templates', 'TenantInvitation||redeemed_by': 'redeemed-by'}, 'required_option': {'PolicyCheck||condition', 'Intent|RefreshComputed|after', 'Context||session', 'HeldChange|WriteSetting|value', 'Intent|DeleteRecord|expected_version', 'PolicyCheck||scope', 'TenantOperationStep|PostLedger|scope', 'Output|Refreshed|next_after', 'SettingEffectsAcc||problem', 'TriggerScopes||new', 'State||tenant', 'Subject||old', 'LedgerLimitsApplying||floor', 'Intent|WriteSetting|value', 'Record||created_by', 'Intent|UpdateRecord|expected_version', 'FieldDef||default', 'LedgerLimitsApplying||period_cap', 'QueryDef||limit', 'QueryDef||filter', 'TenantOperationDef||subject', 'RoutePick||found', 'TriggerScopes||record', 'PolicyDef||condition', 'TenantOperationStep|PostLedgerTransaction|reference', 'Output|Erased|next_object', 'Subject||new', 'Intent|ChangeSchema|expected_version', 'DomainError||missing', 'AncestryExampleNode||parent', 'TriggerScopes||old', 'PolicyProgress||granted', 'ExprEnv||old', 'StateDelta||base_revision', 'Intent|EraseSubject|resume_after', 'InvitationDef||redeemed_by', 'ExprEnv||new', 'ExprEnv||record', 'Intent|EraseSubject|resume_object', 'Intent|WriteSetting|team', 'Output|Erased|next_after', 'HeldChange|WriteSetting|team', 'LedgerLimitsApplying||cap', 'Intent|DecideHold|reason', 'PolicyDecision||needed', 'TenantOperationStep|PostLedger|reference', 'Intent|FileHold|on_behalf_of', 'WorkflowSearch||fired', 'SettingFound||team', 'PolicyProgress||needed', 'WorkflowTransition||guard'}, 'double_option': {'AutomationExceptionSummary||run', 'AutomationRunSummary||trigger', 'AutomationExceptionSummary||trigger', 'AutomationRunSummary||ended_at', 'AutomationRunSummary||error', 'AutomationApproval||decision', 'AutomationApprovalDecision||by', 'AutomationStepSummary||result', 'AutomationRunSummary||step', 'AutomationStepSummary||member', 'AutomationApproval||started_by', 'AutomationApprovalDecision||comment', 'AutomationExceptionSummary||step', 'AutomationStepSummary||approval', 'AutomationExceptionSummary||hop', 'AutomationExceptionSummary||event_seq', 'AutomationStepResult|RequestApproval|by', 'AutomationExceptionSummary||automation', 'AutomationRunSummary||on_behalf_of', 'AutomationStepSummary||ended_at', 'AutomationRunSummary||started_by'}, 'arc': {'DeltaOp|PutRecord|value': (), 'DeltaOp|PutSchema|value': (), 'EventBody|RecordCreated|record': (), 'EventBody|RecordDeleted|before': (), 'EventBody|RecordUpdated|after': (), 'EventBody|RecordUpdated|before': (), 'ReadResult||rows': ('vec',), 'State||tenant': ('option',), 'SummaryChange|Replace|value': (), 'TenantState||records': ('map_value', 'map_value'), 'TenantState||schema': (), 'TenantState||setting_values': ('option',), 'TenantState||summaries': ('option', 'map_value')}, 'display': {'ColourId', 'ProposalId', 'JobId', 'SettingId', 'DatabaseId', 'Identifier', 'CapabilityName', 'PrincipalId', 'ScheduleId', 'CorrelationId', 'GrantId', 'KeyId', 'SendId', 'TenantId', 'AggregateId', 'LanguageTag', 'LedgerPoolName', 'PolicyId', 'ProductId', 'ViewId', 'LogId', 'CellId', 'PlanId', 'VisitorId', 'LedgerAccountId', 'ConstraintId', 'FieldId', 'PlacementId', 'ReleaseId', 'SchemaVersion', 'ProviderId', 'TemplateId', 'MigrationId', 'RunId', 'SessionId', 'TenantOperationId', 'SendReference', 'ChallengeId', 'SubmissionId', 'EventKind', 'LedgerUnit', 'MoveId', 'RoleId', 'FormId', 'MessageId', 'QueryId', 'SeparationId', 'ClusterId', 'HoldId', 'InvitationId', 'RegionId', 'HeldOperationId', 'SegmentKey', 'SubprocessorId', 'StepName', 'CredentialId', 'ConversationId', 'TimeZone', 'TriggerId', 'HoldRuleId', 'LinkId', 'WorkflowId', 'ArchiveRef', 'EnvironmentId', 'LocalTime', 'RequestId', 'ObjectTypeId', 'SegmentId', 'TeamId', 'TurnId', 'RecordId', 'ConsentId', 'InboxTopic', 'PendingId', 'StateRevision', 'MessageCategoryId'}}

PSEUDO = {"Timestamp", "DurationMs", "Uuid", "Json", "Result"}

# --------------------------------------------------------------------------
# Naming: port of specc's naming.rs / wire.rs word rules.
# --------------------------------------------------------------------------
RAW_KEYWORDS = {
    "abstract", "as", "async", "await", "become", "box", "break", "const",
    "continue", "do", "dyn", "else", "enum", "extern", "false", "final", "fn",
    "for", "gen", "if", "impl", "in", "let", "loop", "macro", "match", "mod",
    "move", "mut", "override", "priv", "pub", "ref", "return", "static",
    "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized",
    "use", "virtual", "where", "while", "yield",
}
UNRAWABLE = {"self", "Self", "super", "crate"}


def words(name):
    """Lower-case words of a name, split at non-alphanumerics and at
    lower/digit->upper and acronym-end boundaries (naming.rs `words`)."""
    out = []
    for run in re.split(r"[^A-Za-z0-9]+", name):
        if not run:
            continue
        word = ""
        for i, c in enumerate(run):
            if i > 0:
                prev = run[i - 1]
                nxt = run[i + 1] if i + 1 < len(run) else ""
                lower_to_upper = (prev.islower() or prev.isdigit()) and c.isupper()
                acronym_end = prev.isupper() and c.isupper() and nxt.islower()
                if (lower_to_upper or acronym_end) and word:
                    out.append(word)
                    word = ""
            word += c.lower()
        if word:
            out.append(word)
    if not out:
        raise ValueError(f"name {name!r} has no letters or digits")
    if out[0][0].isdigit():
        raise ValueError(f"name {name!r} starts with a digit")
    return out


def _escape_unrawable(name):
    return name + "_" if name in UNRAWABLE else name


def pascal(name):
    joined = "".join(w[:1].upper() + w[1:] for w in words(name))
    return _escape_unrawable(joined)


def snake(name):
    return _escape_unrawable("_".join(words(name)))


def snake_wire(name):
    """Wire-case snake name without the Rust unrawable escape (specc
    WireCase::Snake: `self` stays `self` on the wire; the Rust field is
    `self_`)."""
    return "_".join(words(name))


def upper_snake(name):
    return "_".join(words(name)).upper()


def ident_str(name):
    """Rust identifier text for a converted name: raw for keywords."""
    if name in UNRAWABLE:
        return "invalid_name"  # specc fallback; readiness checks refuse these
    return "r#" + name if name in RAW_KEYWORDS else name


def kebab_id(type_name):
    """Specification id reconstructed from a PascalCase native decl name."""
    return "-".join(words(type_name))


def variant_wire_name(name, case):
    """Port of specc ir.rs `variant_wire_name`: the wire name of a union
    variant under its encoding's variantCase (`PascalCase`/`snake_case`/
    `kebab-case`); without a case, the name as written."""
    if case is None:
        return name
    spaced = []
    for i, c in enumerate(name):
        if i > 0 and c.isupper():
            prev = name[i - 1]
            nxt = name[i + 1] if i + 1 < len(name) else ""
            if (prev.islower() or prev.isdigit()) or (prev.isupper() and nxt.islower()):
                spaced.append(" ")
        spaced.append(c)
    ws = [w.lower() for w in re.split(r"[\s_-]+", "".join(spaced)) if w]
    if case == "snake_case":
        return "_".join(ws)
    if case == "kebab-case":
        return "-".join(ws)
    if case == "PascalCase":
        return "".join(w[:1].upper() + w[1:] for w in ws)
    raise ValueError(case)


def wire_case_name(case, spec_name):
    """Port of specc wire.rs `WireCase::name`: kebab-case keeps the name as
    written; snake_case/camelCase re-join its words (wire.rs `words`)."""
    if case == "kebab-case":
        return spec_name
    ws = words(spec_name)
    if case == "snake_case":
        return "_".join(ws)
    if case == "camelCase":
        out = ws[0]
        for w in ws[1:]:
            out += w[:1].upper() + w[1:]
        return out
    raise ValueError(case)


def doc_clean(text):
    """Port of specc render.rs `clean`: whitespace collapsed, fences broken."""
    return " ".join(text.split()).replace("```", "` ` `").replace("~~~", "~ ~ ~")


def variant_wire_preserve(variant_native_name):
    """Wire value of an enum value from its native variant name: word
    boundaries become '-' (or stay '_' where the native name has one, which is
    how the converter preserved snake-case source values such as `form_post`
    and `not_found`), everything lower-case."""
    s = variant_native_name
    out = []
    for i, c in enumerate(s):
        if i > 0 and c.isupper():
            prev = s[i - 1]
            nxt = s[i + 1] if i + 1 < len(s) else ""
            if (prev.islower() or prev.isdigit()) or (
                prev.isupper() and nxt.islower()
            ):
                out.append("-")
        out.append(c.lower())
    return "".join(out)


def rust_str(s):
    return json.dumps(s, ensure_ascii=False)


# --------------------------------------------------------------------------
# Native spec parsing (01-types.nl).
#
# Grammar used (one decl per line):
#   module strata.types.
#   type $Name(params)? :: Variant(f: T, ...) | Variant2(...).
#   derive $Name :: [eq, cmp].
# Types: str bool u8 u16 u32 u64 i32 i64 f64 bytes |
#   array(T) | set(T) | option(T) | map(K, V) | adt(strata.types.X, [args])
# Tree encoding: ('prim', name) | ('array'|'set'|'option', inner) |
#   ('map', k, v) | ('adt', decl_name, (args...))
# --------------------------------------------------------------------------
def split_top(s, sep):
    parts, depth, cur = [], 0, ""
    for ch in s:
        if ch == sep and depth == 0:
            parts.append(cur.strip())
            cur = ""
        else:
            if ch in "([":
                depth += 1
            elif ch in ")]":
                depth -= 1
            cur += ch
    if cur.strip():
        parts.append(cur.strip())
    return parts


def parse_native_type(s):
    s = s.strip()
    m = re.match(r"^(array|set|option)\((.*)\)$", s, re.S)
    if m:
        return (m.group(1), parse_native_type(m.group(2)))
    m = re.match(r"^map\((.*)\)$", s, re.S)
    if m:
        a = split_top(m.group(1), ",")
        assert len(a) == 2, s
        return ("map", parse_native_type(a[0]), parse_native_type(a[1]))
    m = re.match(r"^adt\(strata\.types\.([A-Za-z0-9_]+),\s*\[([^\]]*)\]\)$", s)
    if m:
        args = tuple(
            parse_native_type(x) for x in split_top(m.group(2), ",") if x.strip()
        )
        return ("adt", m.group(1), args)
    return ("prim", s)


def _nl_unescape(s):
    """Inverse of convert.py `nl_str` string escaping."""
    out = []
    i = 0
    while i < len(s):
        c = s[i]
        if c == "\\" and i + 1 < len(s):
            nxt = s[i + 1]
            out.append({'"': '"', "\\": "\\", "n": "\n", "r": "\r", "t": "\t"}.get(nxt, nxt))
            i += 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


_NOTE_MARKERS = [
    "; kind ", "; declared-by ", "; constraints ", "; encoding ", "; wire ", "; values ",
    "; shapes ", "; fields ", "; optfields ", "; shared ", "; name: ",
    "; description: ",
]


def parse_note(payload):
    """Parse one enrichment doc-note payload (grammar in convert.py
    `_type_note`) into a dict. Segments other than description contain no
    '; ' by construction, so scanning the markers in order is exact."""
    assert payload.startswith("type "), payload[:80]
    segs = {}
    pos = len("type ")
    cur = "type"
    for marker in _NOTE_MARKERS:
        idx = payload.find(marker, pos)
        if idx == -1:
            continue
        segs[cur] = payload[pos:idx]
        cur = marker[2:].rstrip(": ").strip()
        pos = idx + len(marker)
    segs[cur] = payload[pos:]
    note = {"id": segs["type"].strip()}
    if "kind" in segs:
        note["kind"] = segs["kind"].strip()
    if "declared-by" in segs:
        # The generated module that declares the type instead of model-core's types.rs, such as
        # `language tenant-rule-language` for the rule language's Shape and EvalError.
        note["declared_by"] = segs["declared-by"].strip()
    if "constraints" in segs:
        cons = {"pattern": None, "minLength": None, "maxLength": None}
        for tok in segs["constraints"].split(" "):
            k, _, v = tok.partition("=")
            if k in cons:
                cons[k] = int(v) if k != "pattern" else v
        note["constraints"] = cons
    if "encoding" in segs:
        enc = {}
        for tok in segs["encoding"].split(" "):
            k, _, v = tok.partition("=")
            enc[k] = v
        note["encoding"] = enc
    if "wire" in segs:
        note["wire"] = segs["wire"].strip()
    if "values" in segs:
        note["values"] = segs["values"].split(",") if segs["values"] else []
    if "shapes" in segs:
        shapes = {}
        for entry in segs["shapes"].split(","):
            ident, _, rest = entry.partition("=")
            shape, _, orig = rest.partition(":")
            shapes[ident] = (shape, orig)
        note["shapes"] = shapes
    for seg_name, key_name in (("fields", "fields"), ("optfields", "optfields")):
        if seg_name in segs:
            entries = {}
            for entry in segs[seg_name].split(","):
                k, _, v = entry.partition("=")
                entries[k] = v
            note[key_name] = entries
    if "shared" in segs:
        shared = {}
        for entry in segs["shared"].split(","):
            k, _, v = entry.partition("=")
            paths = []
            for p in v.split("+"):
                paths.append(() if p == "top" else tuple(p.split(".")))
            shared[k] = paths
        note["shared"] = shared
    if "name" in segs:
        note["name"] = segs["name"]
    if "description" in segs:
        note["description"] = segs["description"]
    return note


def parse_native(text, collect_notes=True):
    """Returns (order, decls, notes) where decls[name] = list of variants, each
    {'name': str, 'fields': [{'name': str, 'type': tree}]}, and notes[name]
    is the parsed enrichment doc note for that type ({} when absent).

    collect_notes=False reproduces the base G1a parser exactly (decls
    only): the machines area parses non-01 fragments (04-events etc.)
    whose notes are not type-enrichment notes and would trip parse_note's
    assert. Decl parsing is identical in both modes."""
    order, decls, notes = [], {}, {}
    for line in text.splitlines():
        if collect_notes:
            nm = re.match(r'^note \$([A-Za-z0-9_]+) :: doc\("((?:[^"\\]|\\.)*)"\)\.$', line)
            if nm:
                notes[nm.group(1)] = parse_note(_nl_unescape(nm.group(2)))
                continue
        if not line.startswith("type "):
            continue
        m = re.match(r"^type \$([A-Za-z0-9_]+)(?:\([^)]*\))? :: (.*)\.$", line)
        if not m:
            raise ValueError(f"unparsable type line: {line[:120]}")
        name, rhs = m.group(1), m.group(2)
        order.append(name)
        variants = []
        for p in split_top(rhs, "|"):
            mm = re.match(r"^([A-Za-z0-9_]+)(?:\((.*)\))?$", p, re.S)
            if not mm:
                raise ValueError(f"unparsable variant {p[:120]!r} in {name}")
            vname, args = mm.group(1), mm.group(2)
            fields = []
            if args and args.strip():
                for f in split_top(args, ","):
                    fm = re.match(r"^([A-Za-z0-9_]+):\s*(.*)$", f, re.S)
                    assert fm, f
                    fields.append(
                        {"name": fm.group(1), "type": parse_native_type(fm.group(2))}
                    )
            variants.append({"name": vname, "fields": fields})
        decls[name] = variants
    return order, decls, notes


# --------------------------------------------------------------------------
# Type-graph facts mirroring specc resolve.rs / backend/types.rs:
# totality (Eq/Ord/Hash), Copy, and recursive-inline boxing.
# --------------------------------------------------------------------------
PRIM_RUST = {
    "str": "String", "bool": "bool", "u8": "u8", "u16": "u16", "u32": "u32",
    "u64": "u64", "i32": "i32", "i64": "i64", "f64": "f64", "bytes": "Vec<u8>",
}
PRIM_SPEC = dict(PRIM_RUST, str="string")  # specc builtin name for spec text
PRIM_SPEC["bytes"] = "bytes"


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


class Emitter:
    def __init__(self, decls, use_compat, notes=None, spec_hash=DEFAULT_SPEC_HASH, boundary=None):
        self.spec_hash = spec_hash
        # Declared types read from outside the process (boundary.py; specc
        # boundary.rs). None: every type reads (specc without a boundary).
        self.boundary = boundary
        self._reading = True
        self.decls = decls
        self.notes = notes or {}
        self.use_compat = use_compat and COMPAT is not None
        self.compat = COMPAT if self.use_compat else {}
        self.kind = {n: self._kind(n) for n in decls if n not in PSEUDO}
        self._total_memo = {}
        self._copy_memo = {}
        self.decoders = {}  # name -> (spec_text, tree)
        self._inline_cache = {}

    # -- kind determination -------------------------------------------------
    def _kind(self, name):
        note = self.notes.get(name)
        if note and note.get("kind"):
            return {"id": "newtype", "scalar": "newtype", "enum": "enum",
                    "struct": "struct", "union": "union"}[note["kind"]]
        if self.use_compat and name in self.compat.get("unit_unions", ()):
            return "union"
        vs = self.decls[name]
        if len(vs) == 1:
            v = vs[0]
            if pascal(v["name"]) != pascal(name):
                return "union"  # single-variant union (e.g. PlainError)
            if len(v["fields"]) == 1 and v["fields"][0]["name"] == "v":
                return "newtype"
            return "struct"
        if all(len(v["fields"]) == 0 for v in vs):
            return "enum"
        return "union"

    def is_constrained(self, name):
        note = self.notes.get(name)
        if note is not None:
            return "constraints" in note
        return bool(self.use_compat and name in self.compat.get("constrained", {}))

    def note_constraints(self, name):
        note = self.notes.get(name)
        if note is not None and "constraints" in note:
            c = note["constraints"]
            return (c["pattern"], c["minLength"], c["maxLength"])
        if self.use_compat:
            return self.compat.get("constrained", {}).get(name)
        return None

    def spec_id(self, name):
        note = self.notes.get(name)
        return note["id"] if note and note.get("id") else kebab_id(name)

    # -- totality / copy -----------------------------------------------------
    def total_type(self, t, visiting):
        k = t[0]
        if k == "prim":
            return t[1] != "f64"
        if k in ("array", "set", "option"):
            return self.total_type(t[1], visiting)
        if k == "map":
            return self.total_type(t[1], visiting) and self.total_type(t[2], visiting)
        # adt
        nm = t[1]
        if nm == "Json":
            return False
        if nm in PSEUDO:
            return True
        return self.total_decl(nm, visiting)

    def total_decl(self, name, visiting=None):
        if name in self._total_memo and visiting is None:
            return self._total_memo[name]
        visiting = set() if visiting is None else visiting
        if name in visiting:
            return True  # recursive occurrence: total iff the rest is (specc)
        visiting.add(name)
        kind = self.kind.get(name)
        if kind is None:
            result = False
        elif kind == "newtype":
            result = self.total_type(self.decls[name][0]["fields"][0]["type"], visiting)
        elif kind == "enum":
            result = True
        else:
            result = all(
                self.total_type(f["type"], visiting)
                for v in self.decls[name]
                for f in v["fields"]
            )
        visiting.discard(name)
        if len(visiting) == 0:
            self._total_memo[name] = result
        return result

    def copy_type(self, t, visiting):
        k = t[0]
        if k == "prim":
            return t[1] not in ("str", "bytes")
        if k == "option":
            return self.copy_type(t[1], visiting)
        if k == "adt":
            nm = t[1]
            if nm in ("Timestamp", "DurationMs", "Uuid"):
                return True
            if nm in ("Json", "Result"):
                return False
            return self.copy_decl(nm, visiting)
        return False

    def copy_decl(self, name, visiting=None):
        visiting = set() if visiting is None else visiting
        if name in visiting:
            return False
        kind = self.kind.get(name)
        if kind is None:
            return False
        if kind == "newtype":
            if self.is_constrained(name):
                return False
            visiting.add(name)
            r = self.copy_type(self.decls[name][0]["fields"][0]["type"], visiting)
            visiting.discard(name)
            return r
        if kind == "enum":
            return True
        if kind == "union":
            return all(len(v["fields"]) == 0 for v in self.decls[name])
        return False  # struct

    def derives(self, name):
        text = self._derives(name)
        if self.boundary is not None and name not in self.boundary:
            # specc boundary::strip_deserialize: only types something reads
            # from the wire, storage or another machine derive Deserialize.
            text = text.replace(", Deserialize", "")
        return text

    def _derives(self, name):
        total = self.total_decl(name)
        copy = self.copy_decl(name)
        if copy and total:
            return "Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize"
        if copy:
            return "Debug, Clone, Copy, PartialEq, Serialize, Deserialize"
        if total:
            return "Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize"
        return "Debug, Clone, PartialEq, Serialize, Deserialize"

    # -- boxing (specc backend/types.rs inline_types / reaches_inline) ----
    def _inline_types(self, name):
        if name in self._inline_cache:
            return self._inline_cache[name]
        out = []
        for v in self.decls.get(name, []):
            for f in v["fields"]:
                t = f["type"]
                while t[0] == "option":
                    t = t[1]
                if t[0] == "adt" and t[1] not in PSEUDO:
                    if self.kind.get(t[1]) in ("struct", "union"):
                        out.append(t[1])
        self._inline_cache[name] = out
        return out

    def reaches_inline(self, frm, to):
        seen, stack = set(), [frm]
        while stack:
            x = stack.pop()
            if x == to:
                return True
            if x in seen:
                continue
            seen.add(x)
            stack.extend(self._inline_types(x))
        return False

    # -- Rust type rendering -----------------------------------------------
    def fkey(self, owner, variant_ident, field_name):
        return f"{owner}|{variant_ident or ''}|{field_name}"

    def _note_key(self, key):
        """fkey `Owner|Variant|field` -> note key (`field` or
        `Variant.field`), or None when the key is not a field."""
        if key is None:
            return None
        owner, variant, field = key.split("|")
        return f"{variant}.{field}" if variant else field

    def arc_paths_for(self, key):
        """All shared<> paths recorded for a field (notes vocabulary:
        option/list/set/map_key/map_value), or None when no note speaks."""
        nk = self._note_key(key)
        if nk is None:
            return None
        # owner is the first fkey component; notes are per-owner dicts, so
        # resolve through the owner rather than a flat key.
        owner = key.split("|")[0]
        note = self.notes.get(owner)
        if note is None or "shared" not in note:
            return None
        return note["shared"].get(nk)

    def arc_path(self, key):
        paths = self.arc_paths_for(key)
        if paths is not None:
            return paths  # list of path tuples; matched in rend()
        if not self.use_compat or key is None:
            return None
        p = self.compat.get("arc", {}).get(key)
        if p is None:
            return None
        # compat paths use 'vec' for list<>; rend() walks 'list' now.
        return [tuple("list" if c == "vec" else c for c in p)]

    def rend(self, t, owner=None, key=None, path=(), boxing_ok=False, _arc_done=False):
        arc = self.arc_path(key)
        if arc and tuple(path) in arc and not _arc_done:
            # shared<T> position (compat): Arc wraps here, and specc does not
            # box through a shared node.
            inner = self.rend(t, owner, key, path, boxing_ok=False, _arc_done=True)
            return f"std::sync::Arc<{inner}>"
        k = t[0]
        if k == "prim":
            return PRIM_RUST[t[1]]
        if k == "array":
            return f"Vec<{self.rend(t[1], owner, key, path + ('list',), False)}>"
        if k == "set":
            return f"std::collections::BTreeSet<{self.rend(t[1], owner, key, path + ('set',), False)}>"
        if k == "option":
            return f"Option<{self.rend(t[1], owner, key, path + ('option',), boxing_ok)}>"
        if k == "map":
            ks = self.rend(t[1], owner, key, path + ("map_key",), False)
            vs = self.rend(t[2], owner, key, path + ("map_value",), False)
            return f"std::collections::BTreeMap<{ks}, {vs}>"
        # adt
        nm = t[1]
        if nm == "Timestamp":
            return "prelude::Timestamp"
        if nm == "DurationMs":
            return "prelude::DurationMs"
        if nm == "Uuid":
            return "uuid::Uuid"
        if nm == "Json":
            return "serde_json::Value"
        if nm == "Result":
            args = ", ".join(self.rend(a, owner, key, path, False) for a in t[2])
            return f"Result<{args}>"
        decl_name = ident_str(pascal(nm))
        if boxing_ok and owner is not None and self.reaches_inline(nm, owner):
            return f"Box<{decl_name}>"
        return decl_name

    def rust_type_simple(self, t):
        """Unboxed, unshared Rust type (decoder signatures)."""
        return self.rend(t, owner=None, key=None)

    def spec_text(self, t):
        k = t[0]
        if k == "prim":
            return PRIM_SPEC[t[1]]
        if k == "array":
            return f"list<{self.spec_text(t[1])}>"
        if k == "set":
            return f"set<{self.spec_text(t[1])}>"
        if k == "option":
            return f"option<{self.spec_text(t[1])}>"
        if k == "map":
            return f"map<{self.spec_text(t[1])}, {self.spec_text(t[2])}>"
        nm = t[1]
        if nm == "Timestamp":
            return "timestamp"
        if nm == "DurationMs":
            return "duration"
        if nm == "Uuid":
            return "uuid"
        if nm == "Json":
            return "json"
        if nm == "Result":
            args = ", ".join(self.spec_text(a) for a in t[2])
            return f"result<{args}>"
        return kebab_id(nm)

    # -- set decoders --------------------------------------------------------
    def has_set(self, t):
        k = t[0]
        if k == "set":
            return True
        if k in ("array", "option"):
            return self.has_set(t[1])
        if k == "map":
            return self.has_set(t[1]) or self.has_set(t[2])
        return False

    def decoder_name(self, t):
        name = "decode"
        for part in re.split(r"[^A-Za-z0-9]+", self.spec_text(t)):
            if part:
                name += "_" + part.lower()
        return name

    def decoder_for(self, effective_tree):
        """Register (if needed) the decoder for a field type; returns its
        name or None. Mirrors specc Decoders::decoder."""
        if not self._reading or not self.has_set(effective_tree):
            # A type nothing reads needs no decoder (specc emit_with).
            return None
        nm = self.decoder_name(effective_tree)
        if nm not in self.decoders:
            self.decoders[nm] = effective_tree
        return nm

    def raw_type(self, t):
        if not self.has_set(t):
            return self.rust_type_simple(t)
        k = t[0]
        if k == "set":
            return f"DistinctSet<{self.raw_type(t[1])}>"
        if k == "array":
            return f"Vec<{self.raw_type(t[1])}>"
        if k == "option":
            return f"Option<{self.raw_type(t[1])}>"
        if k == "map":
            return (
                f"std::collections::BTreeMap<{self.rust_type_simple(t[1])}, "
                f"{self.raw_type(t[2])}>"
            )
        return self.rust_type_simple(t)

    def convert(self, t, expr):
        if not self.has_set(t):
            return expr
        k = t[0]
        if k == "set":
            if self.has_set(t[1]):
                return f"{expr}.0.into_iter().map(|x| {self.convert(t[1], 'x')}).collect()"
            return f"{expr}.0"
        if k == "array":
            return f"{expr}.into_iter().map(|x| {self.convert(t[1], 'x')}).collect()"
        if k == "option":
            return f"{expr}.map(|x| {self.convert(t[1], 'x')})"
        if k == "map":
            return f"{expr}.into_iter().map(|(k, x)| (k, {self.convert(t[2], 'x')})).collect()"
        return expr

    def decoder_section(self):
        if not self.decoders:
            return ""
        fns = []
        for nm in sorted(self.decoders):
            t = self.decoders[nm]
            fns.append(
                f"/// Decodes a `{self.spec_text(t)}`, refusing a set that repeats an item.\n"
                f"fn {nm}<'de, D: serde::Deserializer<'de>>(d: D) -> Result<{self.rust_type_simple(t)}, D::Error> {{\n"
                f"    let raw: {self.raw_type(t)} = Deserialize::deserialize(d)?;\n"
                f"    Ok({self.convert(t, 'raw')})\n"
                f"}}"
            )
        body = "\n\n".join(fns)
        return (
            "/// A `set<T>` as it is read from the wire: a JSON array of distinct items. A repeated\n"
            "/// item is refused, where serde's `BTreeSet` would drop it.\n"
            "#[derive(PartialEq, Eq, PartialOrd, Ord)]\n"
            "struct DistinctSet<T>(std::collections::BTreeSet<T>);\n"
            "\n"
            "impl<'de, T: Deserialize<'de> + Ord> Deserialize<'de> for DistinctSet<T> {\n"
            "    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {\n"
            "        struct Items<T>(std::marker::PhantomData<T>);\n"
            "\n"
            "        impl<'de, T: Deserialize<'de> + Ord> serde::de::Visitor<'de> for Items<T> {\n"
            "            type Value = DistinctSet<T>;\n"
            "\n"
            "            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n"
            "                f.write_str(\"an array of distinct items\")\n"
            "            }\n"
            "\n"
            "            fn visit_seq<A: serde::de::SeqAccess<'de>>(\n"
            "                self,\n"
            "                mut seq: A,\n"
            "            ) -> Result<Self::Value, A::Error> {\n"
            "                let mut items = std::collections::BTreeSet::new();\n"
            "                let mut index = 0usize;\n"
            "                while let Some(item) = seq.next_element::<T>()? {\n"
            "                    if !items.insert(item) {\n"
            "                        return Err(serde::de::Error::custom(format!(\n"
            "                            \"item {index} of a set repeats an earlier item\"\n"
            "                        )));\n"
            "                    }\n"
            "                    index += 1;\n"
            "                }\n"
            "                Ok(DistinctSet(items))\n"
            "            }\n"
            "        }\n"
            "        d.deserialize_seq(Items(std::marker::PhantomData))\n"
            "    }\n"
            "}\n"
            "\n" + body
        )

    # -- field rendering -----------------------------------------------------
    def field_orig(self, owner, variant_ident, field):
        """Spec field name: the note's `fields` exception map, else the
        native name itself (convert.py snake() invariant, see _type_note)."""
        note = self.notes.get(owner)
        if note and "fields" in note:
            nk = self._note_key(self.fkey(owner, variant_ident, field["name"]))
            return note["fields"].get(nk, field["name"])
        return field["name"]

    def field_opt_kind(self, owner, variant_ident, field, key):
        """'required'/'double' for an option<...>-typed field, from the
        note's optfields; None when no note speaks for this owner."""
        note = self.notes.get(owner)
        if note is None:
            return None
        nk = self._note_key(key)
        return (note.get("optfields") or {}).get(nk)

    def field_info(self, owner, variant_ident, field):
        """Returns (rust_type, default_opt, effective_tree, key)."""
        key = self.fkey(owner, variant_ident, field["name"])
        t = field["type"]
        opt_kind = self.field_opt_kind(owner, variant_ident, field, key)
        if opt_kind is not None:
            double = opt_kind == "double"
            required = opt_kind == "required"
        else:
            double = self.use_compat and key in self.compat.get("double_option", ())
            required = self.use_compat and key in self.compat.get("required_option", ())
        if t[0] == "option":
            if double:
                inner = self.rend(
                    t[1], owner, key, ("option", "option"), boxing_ok=True
                )
                return f"Option<Option<{inner}>>", True, ("option", t), key
            inner = self.rend(t[1], owner, key, ("option",), boxing_ok=True)
            return f"Option<{inner}>", (not required), t, key
        return self.rend(t, owner, key, (), boxing_ok=True), False, t, key

    def render_field(self, owner, variant_ident, field, visibility):
        rust_ty, is_default, effective, key = self.field_info(
            owner, variant_ident, field
        )
        # Wire name (specc wire.rs WireCase.name over the spec field name,
        # case from the type's note; specc backend/types.rs Field text uses
        # the spec name for the doc as well). Without a note wire case the
        # canonical default is snake_wire of the native name.
        orig = self.field_orig(owner, variant_ident, field)
        note = self.notes.get(owner)
        if note is not None and note.get("wire"):
            wire = wire_case_name(note["wire"], orig)
        else:
            wire = snake_wire(field["name"])
            if self.use_compat:
                wire = self.compat.get("field_wire", {}).get(key, wire)
        rust_presraw = snake(field["name"])
        parts = []
        if wire != rust_presraw:
            parts.append(f"rename = {rust_str(wire)}")
        if is_default:
            parts += ["default", 'skip_serializing_if = "Option::is_none"']
        lines = [f"/// Field `{orig}`."]
        if parts:
            lines.append("#[serde(" + ", ".join(parts) + ")]")
        dec = self.decoder_for(effective)
        if dec:
            lines.append(f'#[serde(deserialize_with = "{dec}")]')
        lines.append(f"{visibility}{ident_str(rust_presraw)}: {rust_ty},")
        return lines

    def render_positional(self, owner, variant_ident, field):
        key = self.fkey(owner, variant_ident, field["name"])
        t = field["type"]
        opt_kind = self.field_opt_kind(owner, variant_ident, field, key)
        if opt_kind is not None:
            double = opt_kind == "double"
        else:
            double = self.use_compat and key in self.compat.get("double_option", ())
        if t[0] == "option":
            if double:
                inner = self.rend(t[1], owner, key, ("option", "option"), True)
                ty = f"Option<Option<{inner}>>"
                effective = ("option", t)
            else:
                inner = self.rend(t[1], owner, key, ("option",), True)
                ty = f"Option<{inner}>"
                effective = t
        else:
            ty = self.rend(t, owner, key, (), True)
            effective = t
        dec = self.decoder_for(effective)
        prefix = f'#[serde(deserialize_with = "{dec}")] ' if dec else ""
        return prefix + ty

    # -- docs ------------------------------------------------------------------
    def repr_name(self, name):
        t = self.decls[name][0]["fields"][0]["type"]
        if t[0] == "prim":
            return PRIM_SPEC[t[1]]
        if t[0] == "adt":
            return {"Timestamp": "timestamp", "DurationMs": "duration",
                    "Uuid": "uuid", "Json": "json"}.get(t[1], kebab_id(t[1]))
        return self.spec_text(t)

    def is_display_id(self, name):
        # specc types.rs value_methods: Display only for kind `id`.
        note = self.notes.get(name)
        if note is not None and note.get("kind"):
            return note["kind"] == "id"
        if self.use_compat:
            return name in self.compat.get("display", ())
        return name.endswith("Id")

    def type_doc(self, name, kind_sentence):
        # specc types.rs + render.rs Doc: title paragraph (spec display
        # name), description paragraph when stated, then the
        # `Specification type ...` paragraph. Without a note (old
        # fragments) the id is synthesised from the decl name.
        note = self.notes.get(name)
        if note is not None and note.get("name") is not None:
            kid = self.spec_id(name)
            lines = [f"/// {doc_clean(note['name'])}"]
            if note.get("description"):
                lines += ["///", f"/// {doc_clean(note['description'])}"]
            lines += ["///", f"/// Specification type `{kid}`: {kind_sentence}."]
            return lines
        kid = self.spec_id(name)
        return [f"/// {kid}", "///", f"/// Specification type `{kid}`: {kind_sentence}."]

    # -- items -----------------------------------------------------------------
    def violation_item(self):
        return (
            "/// A value of a declared type that breaks one of the type's constraints.\n"
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n"
            "pub struct TypeConstraintViolation {\n"
            "    /// The type, by its specification id.\n"
            "    pub type_id: &'static str,\n"
            "    /// The constraint broken: `pattern`, `minLength` or `maxLength`.\n"
            "    pub constraint: &'static str,\n"
            "}\n"
            "\n"
            "impl std::fmt::Display for TypeConstraintViolation {\n"
            "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n"
            "        write!(f, \"a value of type {} breaks its {} constraint\", self.type_id, self.constraint)\n"
            "    }\n"
            "}\n"
            "\n"
            "impl std::error::Error for TypeConstraintViolation {}"
        )

    def value_methods(self, name, inner_tree):
        out = []
        if inner_tree[0] == "prim" and inner_tree[1] == "str":
            out.append(
                f"impl {name} {{\n"
                "    /// The value as text.\n"
                "    pub fn as_str(&self) -> &str {\n"
                "        &self.0\n"
                "    }\n"
                "}"
            )
        if self.is_display_id(name):
            if inner_tree[0] == "prim" and inner_tree[1] == "str":
                body = "f.write_str(&self.0)"
            elif inner_tree[0] == "prim" and inner_tree[1] in (
                "bool", "u8", "u16", "u32", "u64", "i32", "i64", "f64",
            ):
                body = "std::fmt::Display::fmt(&self.0, f)"
            elif inner_tree[0] == "adt" and inner_tree[1] == "Uuid":
                body = "std::fmt::Display::fmt(&self.0, f)"
            else:
                body = None
            if body:
                out.append(
                    f"impl std::fmt::Display for {name} {{\n"
                    "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n"
                    f"        {body}\n"
                    "    }\n"
                    "}"
                )
        return out

    def constrained_item(self, name, rust_name):
        pattern, min_len, max_len = self.note_constraints(name)
        inner_tree = self.decls[name][0]["fields"][0]["type"]
        is_bytes = inner_tree == ("prim", "bytes")
        repr_text = "Vec<u8>" if is_bytes else "String"
        length_expr = "self.0.len()" if is_bytes else "self.0.chars().count()"
        stated = []
        if pattern is not None:
            stated.append(f"matches `{pattern}`")
        if min_len is not None:
            stated.append(f"has a length of at least {min_len}")
        if max_len is not None:
            stated.append(f"has a length of at most {max_len}")
        what = "an identifier" if self.is_display_id(name) else "a scalar"
        doc = self.type_doc(
            name, f"{what} represented as `{self.repr_name(name)}`"
        )
        doc.append("///")
        doc.append(
            f"/// A value {' and '.join(stated)}; decoding refuses one that does not, "
            f"and [`{rust_name}::new`] checks it."
        )
        checks = []
        if min_len is not None:
            checks.append(
                f"        if {length_expr} < {min_len} {{\n"
                "            return Err(TypeConstraintViolation {\n"
                f"                type_id: {rust_str(self.spec_id(name))},\n"
                "                constraint: \"minLength\",\n"
                "            });\n"
                "        }"
            )
        if max_len is not None:
            checks.append(
                f"        if {length_expr} > {max_len} {{\n"
                "            return Err(TypeConstraintViolation {\n"
                f"                type_id: {rust_str(self.spec_id(name))},\n"
                "                constraint: \"maxLength\",\n"
                "            });\n"
                "        }"
            )
        static_lines = []
        if pattern is not None:
            static_name = upper_snake(self.spec_id(name)) + "_PATTERN"
            anchored = "\\A(?:" + pattern + ")\\z"
            static_lines = [
                f"/// The pattern of type `{self.spec_id(name)}`, matched against the whole value.",
                f"static {static_name}: LazyLock<Regex> = LazyLock::new(|| {{",
                f"    Regex::new({rust_str(anchored)}).expect(\"specc checked that the pattern compiles\")",
                "});",
                "",
            ]
            checks.append(
                f"        if !{static_name}.is_match(&self.0) {{\n"
                "            return Err(TypeConstraintViolation {\n"
                f"                type_id: {rust_str(self.spec_id(name))},\n"
                "                constraint: \"pattern\",\n"
                "            });\n"
                "        }"
            )
        inner_rust = self.rend(inner_tree, owner=name, key=self.fkey(name, None, "v"))
        lines = []
        lines += static_lines
        lines += doc
        lines.append(f"#[derive({self.derives(name)})]")
        lines.append(f'#[serde(try_from = "{repr_text}", into = "{repr_text}")]')
        lines.append(f"pub struct {rust_name}(pub {inner_rust});")
        lines.append("")
        lines.append(f"impl {rust_name} {{")
        lines.append("    /// The value, when it meets the type's constraints.")
        lines.append(f"    pub fn new(value: impl Into<{repr_text}>) -> Result<Self, TypeConstraintViolation> {{")
        lines.append("        let value = Self(value.into());")
        lines.append("        value.validate()?;")
        lines.append("        Ok(value)")
        lines.append("    }")
        lines.append("")
        lines.append("    /// Checks the type's constraints.")
        lines.append("    pub fn validate(&self) -> Result<(), TypeConstraintViolation> {")
        lines += checks
        lines.append("        Ok(())")
        lines.append("    }")
        lines.append("}")
        lines.append("")
        lines.append(f"impl TryFrom<{repr_text}> for {rust_name} {{")
        lines.append("    type Error = TypeConstraintViolation;")
        lines.append("")
        lines.append(f"    fn try_from(value: {repr_text}) -> Result<Self, Self::Error> {{")
        lines.append("        Self::new(value)")
        lines.append("    }")
        lines.append("}")
        lines.append("")
        lines.append(f"impl From<{rust_name}> for {repr_text} {{")
        lines.append(f"    fn from(value: {rust_name}) -> Self {{")
        lines.append("        value.0")
        lines.append("    }")
        lines.append("}")
        return "\n".join(lines)

    def newtype_item(self, name, rust_name):
        field = self.decls[name][0]["fields"][0]
        inner_rust = self.rend(field["type"], owner=name, key=self.fkey(name, None, "v"))
        what = "an identifier" if self.is_display_id(name) else "a scalar"
        doc = self.type_doc(name, f"{what} represented as `{self.repr_name(name)}`")
        lines = doc + [
            f"#[derive({self.derives(name)})]",
            "#[serde(transparent)]",
            f"pub struct {rust_name}(pub {inner_rust});",
        ]
        return "\n".join(lines)

    def struct_item(self, name, rust_name):
        doc = self.type_doc(name, "a struct")
        lines = doc + [f"#[derive({self.derives(name)})]", f"pub struct {rust_name} {{"]
        for f in self.decls[name][0]["fields"]:
            for ln in self.render_field(name, None, f, "    pub "):
                lines.append("    " + ln if ln.startswith("///") or ln.startswith("#[") else ln)
                # render_field already carries visibility indent for the field line;
                # doc/attr lines get the struct indent here.
        lines.append("}")
        return "\n".join(lines)

    def enum_item(self, name, rust_name):
        doc = self.type_doc(
            name, "an enumeration, serialised as the specification's values"
        )
        lines = doc + [f"#[derive({self.derives(name)})]", f"pub enum {rust_name} {{"]
        pairs = []
        note = self.notes.get(name)
        note_values = note.get("values") if note else None
        for vi, v in enumerate(self.decls[name]):
            # specc types.rs Enum: wire/doc value is the spec value as written.
            wire = note_values[vi] if note_values is not None else variant_wire_preserve(v["name"])
            pairs.append((ident_str(pascal(v["name"])), wire))
            lines.append(f"    /// The value `{wire}`.")
            lines.append(f"    #[serde(rename = {rust_str(wire)})]")
            lines.append(f"    {pairs[-1][0]},")
        lines.append("}")
        lines.append("")
        lines.append(f"impl {rust_name} {{")
        lines.append("    /// The value as the specification writes it.")
        lines.append("    pub fn as_str(&self) -> &'static str {")
        lines.append("        match self {")
        for ident, wire in pairs:
            lines.append(f"            Self::{ident} => {rust_str(wire)},")
        lines.append("        }")
        lines.append("    }")
        lines.append("}")
        return "\n".join(lines)

    def variant_shape(self, owner, variant):
        canon = (
            "unit"
            if len(variant["fields"]) == 0
            else ("positional" if len(variant["fields"]) == 1 else "structlike")
        )
        note = self.notes.get(owner)
        if note is not None and "shapes" in note:
            ident = pascal(variant["name"]).replace("r#", "")
            entry = note["shapes"].get(ident)
            if entry:
                return {"unit": "unit", "newtype": "positional",
                        "tuple": "positional", "struct": "structlike"}[entry[0]]
            return canon
        if self.use_compat:
            key = f"{owner}|{ident_str(pascal(variant['name']))}"
            # compat keys use the plain pascal ident (no r#); variants are
            # never keywords in this corpus, but strip for safety.
            key = key.replace("r#", "")
            ov = self.compat.get("variant_shape", {}).get(key)
            if ov:
                return ov
        return canon

    def union_item(self, name, rust_name):
        # Container tag from the note's encoding segment (specc types.rs:
        # internal -> #[serde(tag)], adjacent -> #[serde(tag, content)],
        # external/absent -> no container attr). A present note with no
        # encoding segment means specc's default external encoding.
        note = self.notes.get(name)
        enc = note.get("encoding") if note is not None else None
        variant_case = enc.get("variantCase") if enc else None
        tag_attr = None
        if note is not None:
            if enc and enc.get("tag") == "internal":
                tag_attr = f'tag = "{enc.get("tagField", "")}"'
            elif enc and enc.get("tag") == "adjacent":
                tag_attr = f'tag = "{enc.get("tagField", "")}", content = "{enc.get("contentField", "")}"'
        elif self.use_compat:
            tag_attr = self.compat.get("union_tag", {}).get(name)
        if tag_attr:
            # stored as e.g. 'tag = "kind"' or 'tag = "type", content = "x"'
            sentence = f"a union, internally tagged by `{tag_attr.split(chr(34))[1]}`" \
                if "content" not in tag_attr else "a union, adjacently tagged"
        else:
            sentence = "a union, externally tagged"
        doc = self.type_doc(name, sentence)
        lines = doc + [f"#[derive({self.derives(name)})]"]
        if tag_attr:
            lines.append(f"#[serde({tag_attr})]")
        lines.append(f"pub enum {rust_name} {{")
        for v in self.decls[name]:
            ident_plain = pascal(v["name"])
            ident = ident_str(ident_plain)
            wire = ident_plain
            # Wire name + doc name from the note's shapes entry: the spec
            # variant name as written, run through specc ir.rs
            # variant_wire_name under the encoding's variantCase (types.rs
            # union_item: rename only where wire differs from the Rust name).
            orig_variant = None
            if note is not None and "shapes" in note:
                entry = note["shapes"].get(ident_plain.replace("r#", ""))
                if entry:
                    orig_variant = entry[1]
                    wire = variant_wire_name(orig_variant, variant_case)
            if orig_variant is None and self.use_compat:
                wire = self.compat.get("variant_wire", {}).get(
                    f"{name}|{ident_plain}", wire
                )
            doc_variant = orig_variant if orig_variant is not None else variant_wire_preserve(v["name"])
            lines.append(f"    /// The variant `{doc_clean(doc_variant)}`.")
            if wire != ident_plain:
                lines.append(f"    #[serde(rename = {rust_str(wire)})]")
            shape = self.variant_shape(name, v)
            if shape == "unit" or not v["fields"]:
                lines.append(f"    {ident},")
            elif shape == "positional":
                tys = [
                    self.render_positional(name, ident_plain, f) for f in v["fields"]
                ]
                lines.append(f"    {ident}({', '.join(tys)}),")
            else:
                lines.append(f"    {ident} {{")
                for f in v["fields"]:
                    for ln in self.render_field(name, ident_plain, f, "        "):
                        if ln.startswith("///") or ln.startswith("#["):
                            lines.append("        " + ln)
                        else:
                            lines.append(ln)
                lines.append("    },")
        lines.append("}")
        return "\n".join(lines)

    # -- module ------------------------------------------------------------------
    def emit(self, order):
        items = []
        constrained_any = False
        patterns_any = False
        prelude_used = False
        for name in order:
            if name in PSEUDO or self.notes.get(name, {}).get("declared_by"):
                continue
            rust_name = ident_str(pascal(name))
            kind = self.kind[name]
            self._reading = self.boundary is None or name in self.boundary
            blocks = []
            if kind == "newtype" and self.is_constrained(name):
                constrained_any = True
                if self.note_constraints(name)[0] is not None:
                    patterns_any = True
                blocks.append(self.constrained_item(name, rust_name))
            elif kind == "newtype":
                blocks.append(self.newtype_item(name, rust_name))
            elif kind == "struct":
                blocks.append(self.struct_item(name, rust_name))
            elif kind == "enum":
                blocks.append(self.enum_item(name, rust_name))
            else:  # union
                blocks.append(self.union_item(name, rust_name))
            if kind == "newtype":
                field = self.decls[name][0]["fields"][0]
                blocks += self.value_methods(rust_name, field["type"])
            items.append(separate_wrapped_derive("\n\n".join(blocks)))
        self._reading = True
        # renderers above already ran; decoders were collected during item
        # rendering, in declaration order of first use.
        text_items = "\n\n".join(items)
        if "prelude::" in text_items:
            prelude_used = True
        header = [
            contract_header(self.spec_hash),
            "//! The declared types of the specification: identifiers, scalars, "
            "enumerations, structs and unions.",
        ]
        if patterns_any:
            header += ["use std::sync::LazyLock;", "", "use regex::Regex;", ""]
        header.append("use serde::{Deserialize, Serialize};")
        if prelude_used:
            header += ["", "use crate::prelude;"]
        sections = ["\n".join(header)]
        if constrained_any:
            sections.append(self.violation_item())
        sections += items
        dec = self.decoder_section()
        if dec:
            sections.append(dec)
        return "\n\n".join(s.rstrip() for s in sections) + "\n"


# prettyplease (specc's printer) breaks an attribute longer than its margin
# over several lines; specc's separate_items then puts a blank line between
# the closing `)]` and the item that follows, and rustfmt, joining the
# attribute again, keeps that blank line (spec-compiler emit.rs
# separate_items). Only the longest derive list exceeds the margin.
PRETTYPLEASE_MARGIN = 89


def separate_wrapped_derive(text):
    out = []
    lines = text.split("\n")
    for i, line in enumerate(lines):
        out.append(line)
        nxt = lines[i + 1] if i + 1 < len(lines) else None
        if (line.startswith("#[derive(") and len(line) > PRETTYPLEASE_MARGIN
                and nxt is not None and not nxt.lstrip().startswith(("#[", "///"))
                and nxt.strip()):
            out.append("")
    return "\n".join(out)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument(
        "--in",
        dest="inp",
        default=None,
        help="native .nl fragment (module strata.types)",
    )
    ap.add_argument("--out", dest="out", default=None, help="output types.rs (default stdout)")
    ap.add_argument("--spec-hash", default=DEFAULT_SPEC_HASH,
                    help="semantic hash written into the specc contract header (mirrors specc --spec-hash)")
    ap.add_argument(
        "--no-compat",
        action="store_true",
        help="notes + decls only: no oracle-transcribed compat table (compat is only a fallback for fragments without notes)",
    )
    args = ap.parse_args(argv)
    if args.inp is None:
        args.inp = str(Path(__file__).resolve().parents[3] / "spec" / "01-types.nl")
    text = Path(args.inp).read_text(encoding="utf-8")
    order, decls, notes = parse_native(text)
    emitter = Emitter(decls, use_compat=not args.no_compat, notes=notes, spec_hash=args.spec_hash)
    out = emitter.emit(order)
    if args.out:
        Path(args.out).write_text(out, encoding="utf-8", newline="\n")
    else:
        sys.stdout.write(out)
    kinds = {}
    for n, k in emitter.kind.items():
        kinds[k] = kinds.get(k, 0) + 1
    print(
        f"emitted {len(emitter.kind)} types {kinds}; "
        f"decoders={len(emitter.decoders)}; compat={'on' if emitter.use_compat else 'off'}; "
        f"noted={sum(1 for n in emitter.kind if n in emitter.notes)}",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
