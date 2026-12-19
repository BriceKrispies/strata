module strata.substrate.bundle.

type $Bundle :: Bundle(id: adt(strata.types.TenantId, []), name: str, owner: adt(strata.types.PrincipalId, []), created_at: str, theme: option(str), roles: array(adt(strata.substrate.bundle.RoleSpec, [])), objects: array(adt(strata.substrate.bundle.ObjectSpec, [])), workflows: array(adt(strata.substrate.bundle.WorkflowSpec, [])), policies: array(adt(strata.substrate.bundle.PolicySpec, [])), queries: array(adt(strata.substrate.bundle.QuerySpec, [])), views: array(adt(strata.substrate.bundle.ViewSpec, [])), members: array(adt(strata.substrate.bundle.MemberSpec, [])), teams: array(adt(strata.substrate.bundle.TeamSpec, [])), records: array(adt(strata.substrate.bundle.RecordSpec, [])), automations: array(adt(strata.types.Json, [])), settings: array(adt(strata.types.Json, [])), triggers: array(adt(strata.types.Json, [])), operations: array(adt(strata.types.Json, []))).
note $Bundle :: doc("rust crates/substrate/src/bundle.rs:23 bundle::Bundle").
type $RoleSpec :: RoleSpec(id: adt(strata.types.RoleId, []), label: str, permissions: array(adt(strata.substrate.bundle.PermissionSpec, []))).
note $RoleSpec :: doc("rust crates/substrate/src/bundle.rs:71 bundle::RoleSpec -- A role: a name and the permissions it grants, each a capability name or actions on an object type.").
type $PermissionSpec :: Capability(str) | Object(object: adt(strata.types.ObjectTypeId, []), actions: set(adt(strata.types.ObjectAction, []))).
note $PermissionSpec :: doc("rust crates/substrate/src/bundle.rs:83 bundle::PermissionSpec -- One permission of a role, as a bundle writes it: a capability name as a bare string, or an object type with the actions on it (`{\"object\": \"post\", \"actions\": [\"create\"]}`). It becomes the kernel's [`Permission`].").
type $ObjectSpec :: ObjectSpec(id: adt(strata.types.ObjectTypeId, []), label: str, fields: array(adt(strata.substrate.bundle.FieldSpec, [])), constraints: array(adt(strata.substrate.bundle.ConstraintSpec, [])), unique: array(adt(strata.substrate.bundle.UniqueSpec, [])), retention: option(adt(strata.types.RetentionRule, [])), publication: option(adt(strata.types.PublicationDef, [])), language_field: option(adt(strata.types.FieldId, [])), translation_group: option(adt(strata.types.FieldId, [])), searchable: array(adt(strata.types.FieldId, [])), append_only: bool).
note $ObjectSpec :: doc("rust crates/substrate/src/bundle.rs:106 bundle::ObjectSpec").
type $UniqueSpec :: UniqueSpec(id: adt(strata.types.ConstraintId, []), fields: array(adt(strata.types.FieldId, [])), message: str).
note $UniqueSpec :: doc("rust crates/substrate/src/bundle.rs:140 bundle::UniqueSpec -- A composite unique constraint of an object type, as a bundle writes it.").
type $FieldSpec :: FieldSpec(id: adt(strata.types.FieldId, []), label: str, ty: str, required: bool, unique: bool, default: option(str), read: option(str), computed: option(str), on_delete: option(str), personal: option(adt(strata.types.PersonalDeclaration, [])), normalise: option(str)).
note $FieldSpec :: doc("rust crates/substrate/src/bundle.rs:148 bundle::FieldSpec").
type $ConstraintSpec :: ConstraintSpec(id: adt(strata.types.ConstraintId, []), check: str, message: str).
note $ConstraintSpec :: doc("rust crates/substrate/src/bundle.rs:183 bundle::ConstraintSpec").
type $WorkflowSpec :: WorkflowSpec(id: adt(strata.types.WorkflowId, []), object: adt(strata.types.ObjectTypeId, []), field: adt(strata.types.FieldId, []), initial: set(str), transitions: array(adt(strata.substrate.bundle.TransitionSpec, []))).
note $WorkflowSpec :: doc("rust crates/substrate/src/bundle.rs:191 bundle::WorkflowSpec").
type $TransitionSpec :: TransitionSpec(name: str, from: str, to: str, guard: option(str), set: map(adt(strata.types.FieldId, []), str)).
note $TransitionSpec :: doc("rust crates/substrate/src/bundle.rs:201 bundle::TransitionSpec").
type $PolicySpec :: PolicySpec(id: adt(strata.types.PolicyId, []), role: adt(strata.types.RoleId, []), on: str, actions: array(str), when: option(str)).
note $PolicySpec :: doc("rust crates/substrate/src/bundle.rs:213 bundle::PolicySpec").
type $QuerySpec :: QuerySpec(id: adt(strata.types.QueryId, []), object: adt(strata.types.ObjectTypeId, []), filter: option(str), params: set(str), order: array(str), limit: option(u32), aggregates: array(adt(strata.substrate.bundle.AggregateSpec, [])), declared_fields: array(adt(strata.types.FieldId, [])), tree: option(adt(strata.substrate.bundle.TreeSpec, []))).
note $QuerySpec :: doc("rust crates/substrate/src/bundle.rs:225 bundle::QuerySpec").
type $TreeSpec :: TreeSpec(via: adt(strata.types.FieldId, []), root: str, max_depth: u32).
note $TreeSpec :: doc("rust crates/substrate/src/bundle.rs:252 bundle::TreeSpec -- The tree form of a query (WG-5510). `max_depth` is at most 32; the kernel refuses a larger one, or a `via` that is not a single reference of the query object type, when the bundle is installed.").
type $AggregateSpec :: AggregateSpec(id: adt(strata.types.AggregateId, []), kind: adt(strata.types.AggregateKind, []), field: option(adt(strata.types.FieldId, [])), group_by: option(adt(strata.types.FieldId, [])), group_by_second: option(adt(strata.types.FieldId, [])), n: option(u32), descending: bool, scan_bound: u32).
note $AggregateSpec :: doc("rust crates/substrate/src/bundle.rs:263 bundle::AggregateSpec -- An aggregate of a query: what it computes over which field, grouped by which, and how many records it may examine (`aggregate-def`, D-5062). The kernel refuses one that names a field the query does not declare when the bundle is installed.").
type $ViewSpec :: ViewSpec(id: adt(strata.types.ViewId, []), route: str, title: str, sections: map(str, adt(strata.substrate.bundle.SectionSpec, []))).
note $ViewSpec :: doc("rust crates/substrate/src/bundle.rs:304 bundle::ViewSpec").
type $SectionSpec :: SectionSpec(query: adt(strata.types.QueryId, []), args: map(str, str), include: array(adt(strata.types.FieldId, [])), markdown: array(adt(strata.types.FieldId, [])), single: bool, aggregate: option(adt(strata.types.AggregateId, [])), marks: map(str, adt(strata.substrate.bundle.RowLookupSpec, [])), joins: map(str, adt(strata.substrate.bundle.RowLookupSpec, []))).
note $SectionSpec :: doc("rust crates/substrate/src/bundle.rs:313 bundle::SectionSpec").
type $RowLookupSpec :: RowLookupSpec(query: adt(strata.types.QueryId, []), aggregate: adt(strata.types.AggregateId, []), key: str, args: map(str, str)).
note $RowLookupSpec :: doc("rust crates/substrate/src/bundle.rs:344 bundle::RowLookupSpec -- A row mark or a row join of a view section (WG-5599). `query` and `aggregate` name the query and its aggregate; `key` is the query's list parameter that receives the section's row ids, in batches of at most sixteen; `args` gives the query's other parameters, each as an argument source (`route:<name>`, `request:<name>`, `setting:<id>`, `principal`, or a literal). A mark needs a count grouped by a reference to the rows; a join groups by that reference and a second field.").
type $MemberSpec :: MemberSpec(principal: adt(strata.types.PrincipalId, []), roles: array(adt(strata.types.RoleId, []))).
note $MemberSpec :: doc("rust crates/substrate/src/bundle.rs:354 bundle::MemberSpec").
type $TeamSpec :: TeamSpec(id: adt(strata.types.TeamId, []), label: str, roles: array(adt(strata.types.RoleId, [])), members: array(adt(strata.types.PrincipalId, []))).
note $TeamSpec :: doc("rust crates/substrate/src/bundle.rs:362 bundle::TeamSpec -- A team: a named set of principals that holds roles together.").
type $RecordSpec :: RecordSpec(object: adt(strata.types.ObjectTypeId, []), key: option(str), principal: adt(strata.types.PrincipalId, []), at: str, fields: map(str, adt(strata.types.Json, [])), then: array(adt(strata.substrate.bundle.FollowUp, []))).
note $RecordSpec :: doc("rust crates/substrate/src/bundle.rs:373 bundle::RecordSpec").
type $FollowUp :: FollowUp(principal: adt(strata.types.PrincipalId, []), at: str, set: map(str, adt(strata.types.Json, []))).
note $FollowUp :: doc("rust crates/substrate/src/bundle.rs:389 bundle::FollowUp").
type $InstallError(TE) :: Bundle(str) | Step(step: str, error: TE).
note $InstallError :: doc("rust crates/substrate/src/bundle.rs:792 bundle::InstallError -- Why an installation stopped.").

def $AggregateSpec.def :: arrow(adt(strata.substrate.bundle.AggregateSpec, []), [], adt(strata.types.AggregateDef, [])).
$AggregateSpec.def(Self) := hole(adt(strata.types.AggregateDef, []), "crates/substrate/src/bundle.rs:286").
note $AggregateSpec.def :: doc("rust crates/substrate/src/bundle.rs:286-299 bundle::AggregateSpec::def -- The kernel's definition.").

def $Bundle.from_json :: arrow(str, [], adt(strata.types.Result, [adt(strata.substrate.bundle.Bundle, []), str])).
$Bundle.from_json(Text) := hole(adt(strata.types.Result, [adt(strata.substrate.bundle.Bundle, []), str]), "crates/substrate/src/bundle.rs:465").
note $Bundle.from_json :: doc("rust crates/substrate/src/bundle.rs:465-467 bundle::Bundle::from_json -- Parse a bundle document; a document that is not a bundle is refused. Implements: CT-237").

def $Bundle.schema_changes :: arrow(adt(strata.substrate.bundle.Bundle, []), [], adt(strata.types.Result, [array(adt(strata.types.SchemaChange, [])), str])).
$Bundle.schema_changes(Self) := hole(adt(strata.types.Result, [array(adt(strata.types.SchemaChange, [])), str]), "crates/substrate/src/bundle.rs:470").
note $Bundle.schema_changes :: doc("rust crates/substrate/src/bundle.rs:470-787 bundle::Bundle::schema_changes [rules: loop-as-recursion] [loops: L472 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L488 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L494 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ?, return | L495 for (nested 1) carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ?, return | L525 for (nested 1) carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ? | L536 for (nested 1) carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted | L582 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ? | L584 for (nested 1) carries transitions: ?; exits exhausted, ? | L587 for (nested 2) carries set: ?; exits exhausted, ? | L609 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ? | L640 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ? | L675 for carries changes: array(adt(strata.types.SchemaChange, [])); exits exhausted, ? | L677 for (nested 1) carries sections: ?; exits exhausted, ? | L679 for (nested 2) carries args: ?; exits exhausted, ? | L691 for (nested 2) carries params: ?; exits exhausted, ?] -- The schema changes that define this tenant's structure, in dependency order.").

def $InstallError.display.fmt(TE) :: arrow(adt(strata.substrate.bundle.InstallError, [TE]), [], str).
$InstallError.display.fmt(Self_) := hole(str, "crates/substrate/src/bundle.rs:800").
note $InstallError.display.fmt :: doc("rust crates/substrate/src/bundle.rs:800-805 bundle::InstallError::fmt [rules: display-as-str]").

def $PermissionSpec.permission :: arrow(adt(strata.substrate.bundle.PermissionSpec, []), [], adt(strata.types.Permission, [])).
$PermissionSpec.permission(Capability(F1)) := hole(adt(strata.types.Permission, []), "crates/substrate/src/bundle.rs:95 Capability").
$PermissionSpec.permission(Object(Object, Actions)) := hole(adt(strata.types.Permission, []), "crates/substrate/src/bundle.rs:96 Object").
note $PermissionSpec.permission :: doc("rust crates/substrate/src/bundle.rs:93-101 bundle::PermissionSpec::permission -- The kernel's permission.").

def $install_into :: arrow(adt(strata.kernel.world.World, []), [], arrow(adt(strata.substrate.bundle.Bundle, []), [], adt(strata.types.Result, [adt(strata.kernel.world.World, []), adt(strata.substrate.bundle.InstallError, [adt(strata.types.DomainError, [])])]))).
$install_into(World, Bundle) := hole(adt(strata.types.Result, [adt(strata.kernel.world.World, []), adt(strata.substrate.bundle.InstallError, [adt(strata.types.DomainError, [])])]), "crates/substrate/src/bundle.rs:992").
note $install_into :: doc("rust crates/substrate/src/bundle.rs:992-1000 bundle::install_into -- Build a world holding just this tenant, by installing the bundle into an empty world.").

def $optional :: arrow(option(str), [], adt(strata.types.Result, [option(adt(strata.types.Expr, [])), str])).
$optional(Expr) := hole(adt(strata.types.Result, [option(adt(strata.types.Expr, [])), str]), "crates/substrate/src/bundle.rs:428").
note $optional :: doc("rust crates/substrate/src/bundle.rs:428-430 bundle::optional").

def $parse_action :: arrow(str, [], adt(strata.types.Result, [adt(strata.types.Action, []), str])).
$parse_action(Text) := hole(adt(strata.types.Result, [adt(strata.types.Action, []), str]), "crates/substrate/src/bundle.rs:417").
note $parse_action :: doc("rust crates/substrate/src/bundle.rs:417-426 bundle::parse_action").

def $parse_arg :: arrow(str, [], adt(strata.types.Result, [adt(strata.types.ArgSource, []), str])).
$parse_arg(Text) := hole(adt(strata.types.Result, [adt(strata.types.ArgSource, []), str]), "crates/substrate/src/bundle.rs:432").
note $parse_arg :: doc("rust crates/substrate/src/bundle.rs:432-459 bundle::parse_arg").

def $parse_type :: arrow(str, [], arrow(adt(strata.types.OnDelete, []), [], adt(strata.types.Result, [adt(strata.types.FieldType, []), str]))).
$parse_type(Text, OnDelete) := hole(adt(strata.types.Result, [adt(strata.types.FieldType, []), str]), "crates/substrate/src/bundle.rs:396").
note $parse_type :: doc("rust crates/substrate/src/bundle.rs:396-415 bundle::parse_type").

