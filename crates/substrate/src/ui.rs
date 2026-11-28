//! The interface definition of a tenant as it is served: parts named by their hashes, and a
//! manifest named by the hash of its list of parts (D-8250, INT-3253).
//!
//! The kernel holds the interface elements in the tenant schema (`strata_kernel::ui`). This module
//! groups them into the parts a client fetches:
//!
//! - one part for each screen: the screen, with the forms, actions and live bindings on it;
//! - one part holding every error message, when the tenant has any.
//!
//! A part is a JSON document named by the lower-case hex SHA-256 of its canonical encoding
//! ([`strata_kernel::canon::hash_of`]). The manifest lists every part, in the order of the ids of
//! the screens and then the error messages, each with its hash and, for a screen, the facts a
//! router and a page frame need before they fetch the part: its route, its view, its title, its
//! layout, who may open it and its query parameters. The manifest is named by the hash of that
//! list, so a change to one screen changes one part and the manifest, and a change elsewhere in
//! the schema that no screen reads (a policy, a record type no section or form reads) changes
//! neither: a client compares one hash to know whether
//! what it holds is current (WG-5332), and a part it holds stays valid for as long as its hash is
//! listed (WG-5307). The schema version the manifest was computed at is carried beside the hash,
//! not inside it.
//!
//! A screen part also carries the shape of what it binds: for each section of its view, the object
//! type and, for each field, its id, type and whether it is required (and its display type, when
//! one is declared); for each form and action, the operation and its inputs. Each shape has a
//! fingerprint, the SHA-256 of its canonical JSON, so a change to a field's type changes the
//! shape, the fingerprint and the part's hash, and a client that formats values by type redraws.
//!
//! Pure: the same schema gives the same definition, byte for byte.
//!
//! What a visitor is served is [`definition_for`], narrowed to that viewer before anything is
//! hashed (D1 of `docs/design/site-as-data.md` 1.2): screens whose `auth` the viewer does not meet,
//! forms and actions whose operation the viewer may not invoke, and section shapes of object types
//! the viewer may not read are left out, and so is a screen that keeps none of what it had. What is
//! kept never names what is not: an action opening a dropped form, a navigation to a dropped
//! screen, an error message for dropped forms or unreadable checks, and the object type behind a
//! reference the viewer may not read are all left out.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value as Json};
use std::collections::{BTreeMap, BTreeSet};
use strata_kernel::agents::visible_operations;
use strata_kernel::canon::hash_of;
use strata_kernel::expr::{holds, Env};
use strata_kernel::rules::{may_attempt, roles_of};
use strata_kernel::{
    Action, FieldDef, FieldType, ObjectTypeId, Principal, PrincipalId, QueryId, Resource,
    TenantSchema, TenantState, Timestamp, UiAuth, UiElement, UiErrorMessage, UiOutcome, ViewId,
};

/// The kind of a part that holds one screen.
pub const SCREEN_PART: &str = "screen";
/// The kind of the part that holds the error messages.
pub const ERRORS_PART: &str = "errors";
/// The id of the part that holds the error messages.
pub const ERRORS_ID: &str = "errors";

/// One entry of the manifest: a part, its hash and, for a screen, what is needed to route to it
/// and to title it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    /// `screen` or `errors`.
    pub kind: String,
    /// The id of the screen, or `errors`.
    pub id: String,
    /// The hash of the part.
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// The view of the tenant schema the screen shows (the `view` of its view model).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    /// The title the screen states; `${path}` parts are read from the view model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// How the interpreter lays the screen out (`ui-screen-kind`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// Who may open it (`ui-auth`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<Vec<String>>,
}

/// The manifest of a definition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// The hash of `parts` (INT-3253).
    pub hash: String,
    /// The schema version the manifest was computed at; not part of the hash.
    pub schema_version: u64,
    pub parts: Vec<ManifestEntry>,
}

/// The definition of a tenant: its manifest and every part, by hash.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Definition {
    pub manifest: Manifest,
    pub parts: BTreeMap<String, Json>,
}

impl Definition {
    /// The part with this hash, when the definition holds one.
    pub fn part(&self, hash: &str) -> Option<&Json> {
        self.parts.get(hash)
    }
}

impl Manifest {
    /// The screen whose view is `view`, if the definition has one.
    pub fn screen_of_view(&self, view: &str) -> Option<&ManifestEntry> {
        self.parts
            .iter()
            .find(|entry| entry.kind == SCREEN_PART && entry.view.as_deref() == Some(view))
    }
}

/// The value of an enumeration as the specification writes it.
fn text_of<T: Serialize>(value: &T) -> Option<String> {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
}

/// The elements of one kind that are on `screen` and that the viewer keeps, by id, as JSON.
fn on_screen(
    schema: &TenantSchema,
    screen: &str,
    narrow: &Narrow<'_>,
    pick: fn(&TenantSchema, &Narrow<'_>, &str, &UiElement) -> Option<(String, Json)>,
) -> Map<String, Json> {
    strata_kernel::ui::elements(schema)
        .filter_map(|(id, element)| {
            let (on, value) = pick(schema, narrow, id, element)?;
            (on == screen).then(|| (id.clone(), value))
        })
        .collect()
}

/// The viewer a definition is narrowed for: the tenant as it is now, the principal, whether the
/// request carried a live session, and the agent acting for the principal, if any (an agent is
/// served what both it and the person may have).
pub struct Viewer<'a> {
    pub tenant: &'a TenantState,
    pub principal: &'a Principal,
    pub signed_in: bool,
    pub agent: Option<&'a PrincipalId>,
}

impl Viewer<'_> {
    /// Whether some policy could let the viewer read records of `object`.
    pub fn may_read(&self, object: &ObjectTypeId) -> bool {
        let reads = |who: &Principal| {
            may_attempt(
                self.tenant,
                who,
                Action::Read,
                &Resource::Object(object.clone()),
            )
        };
        reads(self.principal)
            && self
                .agent
                .is_none_or(|agent| reads(&Principal::User(agent.clone())))
    }

    /// Whether the viewer may read what `query` reads.
    pub fn may_query(&self, query: &QueryId) -> bool {
        self.tenant
            .schema
            .queries
            .get(query)
            .is_some_and(|q| self.may_read(&q.object))
    }

    /// The kernel's own invoker check (`stage_invoker`): a signed-in person the invokers name, and
    /// for an agent an operation its policy and roles let it see.
    fn may_invoke(&self, operation: &str) -> bool {
        if !self.signed_in {
            return false;
        }
        let invokes = self
            .tenant
            .schema
            .operations
            .iter()
            .flatten()
            .find(|(id, _)| id.0 == operation)
            .is_some_and(|(_, op)| {
                op.invokers.signed_in
                    || !op
                        .invokers
                        .roles
                        .is_disjoint(&roles_of(self.tenant, self.principal))
            });
        invokes
            && self.agent.is_none_or(|agent| {
                visible_operations(self.tenant, agent)
                    .iter()
                    .any(|(id, _)| id.0 == operation)
            })
    }

    /// Whether a field's read rule (D-6586) may let the viewer read it on some record. Only a rule
    /// that reads neither a record, a parameter nor the clock is decided here; any other is kept,
    /// and the kernel redacts it per record.
    fn may_read_field(&self, field: &FieldDef) -> bool {
        let Some(rule) = &field.read else {
            return true;
        };
        let text = serde_json::to_string(rule).unwrap_or_default();
        if ["\"Var\"", "\"Through\"", "\"Param\"", "\"Now\""]
            .iter()
            .any(|tag| text.contains(tag))
        {
            return true;
        }
        let roles = roles_of(self.tenant, self.principal);
        let params = BTreeMap::new();
        let env = Env {
            record: None,
            old: None,
            new: None,
            params: &params,
            now: Timestamp(0),
            principal: self.principal,
            roles: &roles,
            lookup: None,
        };
        !matches!(holds(rule, &env), Ok(false))
    }

    fn may_open(&self, auth: &UiAuth) -> bool {
        match auth {
            UiAuth::Anyone => true,
            UiAuth::Session => self.signed_in,
        }
    }

    /// What this viewer keeps of the elements, decided before any part is built.
    fn kept(&self, schema: &TenantSchema) -> Kept {
        let elements = || strata_kernel::ui::elements(schema);
        let forms: BTreeSet<String> = elements()
            .filter_map(|(id, element)| match element {
                UiElement::Form(form) if self.may_invoke(&form.operation.0) => Some(id.clone()),
                _ => None,
            })
            .collect();
        // An action that opens a form the viewer is not served would open nothing.
        let actions: BTreeSet<String> = elements()
            .filter_map(|(id, element)| match element {
                UiElement::Action(action)
                    if self.may_invoke(&action.operation.0)
                        && action.form.as_ref().is_none_or(|form| forms.contains(form)) =>
                {
                    Some(id.clone())
                }
                _ => None,
            })
            .collect();
        let mut screens = BTreeSet::new();
        for (id, element) in elements() {
            let UiElement::Screen(screen) = element else {
                continue;
            };
            if !self.may_open(&screen.auth) {
                continue;
            }
            let sections = schema.views.get(&screen.view).map(|view| &view.sections);
            let mut had = sections.is_some_and(|s| !s.is_empty());
            let mut keeps = sections.is_some_and(|s| s.values().any(|s| self.may_query(&s.query)));
            for (other, element) in elements() {
                let (on, kept) = match element {
                    UiElement::Form(form) => (&form.screen, &forms),
                    UiElement::Action(action) => (&action.screen, &actions),
                    _ => continue,
                };
                if on == id {
                    had = true;
                    keeps |= kept.contains(other);
                }
            }
            // A screen that keeps none of the sections, forms and actions it had is not the viewer's.
            if keeps || !had {
                screens.insert(id.clone());
            }
        }
        Kept {
            forms,
            actions,
            screens,
        }
    }
}

/// The ids of the forms, actions and screens one viewer is served.
struct Kept {
    forms: BTreeSet<String>,
    actions: BTreeSet<String>,
    screens: BTreeSet<String>,
}

/// The viewer a definition is built for and what it keeps; without a viewer everything is kept.
struct Narrow<'v> {
    viewer: Option<&'v Viewer<'v>>,
    kept: Option<Kept>,
}

impl Narrow<'_> {
    fn keeps(&self, pick: fn(&Kept) -> &BTreeSet<String>, id: &str) -> bool {
        self.kept
            .as_ref()
            .is_none_or(|kept| pick(kept).contains(id))
    }

    fn may_read(&self, object: &ObjectTypeId) -> bool {
        self.viewer.is_none_or(|v| v.may_read(object))
    }

    fn may_query(&self, query: &QueryId) -> bool {
        self.viewer.is_none_or(|v| v.may_query(query))
    }

    fn may_read_field(&self, field: &FieldDef) -> bool {
        self.viewer.is_none_or(|v| v.may_read_field(field))
    }

    /// An outcome that navigates only to a screen the viewer is served.
    fn outcome(&self, outcome: &mut UiOutcome) {
        if outcome
            .navigate
            .as_ref()
            .is_some_and(|screen| !self.keeps(|k| &k.screens, screen))
        {
            outcome.navigate = None;
        }
    }

    /// An error message as the viewer may have it: only the forms and actions it is served, and no
    /// check named after an object type it may not read. A message left wording none of what it
    /// worded is dropped rather than turned into one for every refusal.
    fn message(&self, message: &UiErrorMessage) -> Option<UiErrorMessage> {
        if self.viewer.is_none() {
            return Some(message.clone());
        }
        let mut message = message.clone();
        if !message.applies_to.is_empty() {
            message
                .applies_to
                .retain(|id| self.keeps(|k| &k.forms, id) || self.keeps(|k| &k.actions, id));
            if message.applies_to.is_empty() {
                return None;
            }
        }
        if !message.kinds.is_empty() {
            message
                .kinds
                .retain(|kind| kind_object(kind).is_none_or(|object| self.may_read(&object)));
            if message.kinds.is_empty() {
                return None;
            }
        }
        Some(message)
    }
}

/// The object type a check kind names, as `constraint:<object>.<id>` does.
fn kind_object(kind: &str) -> Option<ObjectTypeId> {
    let (_, rest) = kind.split_once(':')?;
    ObjectTypeId::new(rest.split('.').next()?).ok()
}

/// A field type as a shape writes it: `str`, `int`, `bool`, `time`, `file`, `language`,
/// `ref<object>` and `list<type>`. A reference to an object type the viewer may not read is a
/// plain `ref`, so its name is not served.
fn type_name(ty: &FieldType, narrow: &Narrow<'_>) -> String {
    match ty {
        FieldType::Str => "str".into(),
        FieldType::Int => "int".into(),
        FieldType::Bool => "bool".into(),
        FieldType::Time => "time".into(),
        FieldType::Ref { target, .. } if narrow.may_read(target) => format!("ref<{target}>"),
        FieldType::Ref { .. } => "ref".into(),
        FieldType::List(inner) => format!("list<{}>", type_name(inner, narrow)),
        FieldType::File { .. } => "file".into(),
        FieldType::Language => "language".into(),
    }
}

/// A shape with its fingerprint: the SHA-256 of the canonical JSON of the shape without it.
fn fingerprinted(mut shape: Map<String, Json>) -> Json {
    let fingerprint = hash_of(&Json::Object(shape.clone()));
    shape.insert("fingerprint".into(), json!(fingerprint));
    Json::Object(shape)
}

/// The shape of what a section reads: its object type, its title field and each of its fields by
/// id (type, whether required, and the display type the object type's presentation declares for
/// it, with its props). A field whose read rule refuses the viewer on every record is left out.
fn object_shape(
    schema: &TenantSchema,
    object: &strata_kernel::ObjectTypeId,
    narrow: &Narrow<'_>,
) -> Map<String, Json> {
    let presentation = strata_kernel::ui::presentation_of(schema, object);
    let def = schema.objects.get(object);
    let fields: Vec<Json> = def
        .into_iter()
        .flat_map(|def| def.fields.values())
        .filter(|field| narrow.may_read_field(field))
        .map(|field| {
            let mut entry = Map::new();
            entry.insert("id".into(), json!(field.id.as_str()));
            entry.insert("type".into(), json!(type_name(&field.ty, narrow)));
            entry.insert("required".into(), json!(field.required));
            if let Some(shown) = presentation.and_then(|p| p.fields.get(&field.id)) {
                entry.insert("displayType".into(), json!(shown.display));
                if let Some(props) = shown.props.as_ref().filter(|props| !props.is_empty()) {
                    entry.insert("props".into(), json!(props));
                }
            }
            Json::Object(entry)
        })
        .collect();
    let mut shape = Map::new();
    shape.insert("object".into(), json!(object.as_str()));
    let title = def
        .and_then(|def| crate::project::title_field(def, presentation).map(|t| (def, t)))
        .filter(|(def, title)| {
            def.fields
                .get(title)
                .is_none_or(|f| narrow.may_read_field(f))
        })
        .map(|(_, title)| title);
    if let Some(title) = title {
        shape.insert("title".into(), json!(title.as_str()));
    }
    shape.insert("fields".into(), Json::Array(fields));
    shape
}

/// The shape of one row mark or row join of a section (WG-5599): the object type of its query,
/// the aggregate, the reference field the rows are keyed by, and for a join the second field its
/// groups are made by. A mark has no second field.
fn lookup_shape(
    schema: &TenantSchema,
    query: &strata_kernel::QueryId,
    aggregate: &strata_kernel::AggregateId,
) -> Json {
    let object = schema
        .queries
        .get(query)
        .map(|q| q.object.as_str().to_string());
    let agg = strata_kernel::aggregates::section_aggregate(schema, query, aggregate);
    let mut out = Map::new();
    out.insert("object".into(), json!(object));
    out.insert("aggregate".into(), json!(aggregate.as_str()));
    out.insert(
        "key".into(),
        json!(agg.and_then(|a| a.group_by.as_ref()).map(|f| f.as_str())),
    );
    out.insert(
        "second".into(),
        json!(agg
            .and_then(|a| a.group_by_second.as_ref())
            .map(|f| f.as_str())),
    );
    Json::Object(out)
}

/// The shapes of the sections of a view, by section name.
fn section_shapes(schema: &TenantSchema, view: &ViewId, narrow: &Narrow<'_>) -> Map<String, Json> {
    let Some(def) = schema.views.get(view) else {
        return Map::new();
    };
    def.sections
        .iter()
        .filter(|(_, section)| narrow.may_query(&section.query))
        .filter_map(|(name, section)| {
            let query = schema.queries.get(&section.query)?;
            let mut shape = object_shape(schema, &query.object, narrow);
            if let Some(aggregate) = &section.aggregate {
                shape.insert("aggregate".into(), json!(aggregate.as_str()));
                shape.remove("fields");
            }
            if query.tree.is_some() {
                shape.insert("depth".into(), json!("int"));
            }

            // The row marks and joins of a list section (WG-5599): by name, each with its shape.
            if let Some(marks) = section.marks.as_ref().filter(|m| !m.is_empty()) {
                let by_name: Map<String, Json> = marks
                    .iter()
                    .filter(|(_, m)| narrow.may_query(&m.query))
                    .map(|(mark, m)| (mark.clone(), lookup_shape(schema, &m.query, &m.aggregate)))
                    .collect();
                shape.insert("marks".into(), Json::Object(by_name));
            }
            if let Some(joins) = section.joins.as_ref().filter(|j| !j.is_empty()) {
                let by_name: Map<String, Json> = joins
                    .iter()
                    .filter(|(_, j)| narrow.may_query(&j.query))
                    .map(|(join, j)| (join.clone(), lookup_shape(schema, &j.query, &j.aggregate)))
                    .collect();
                shape.insert("joins".into(), Json::Object(by_name));
            }
            Some((
                name.clone(),
                json!({ "single": section.single, "shape": fingerprinted(shape) }),
            ))
        })
        .collect()
}

/// The shape of an operation a form or action invokes: its id and each input's name, type and
/// whether it is required.
fn operation_shape(schema: &TenantSchema, operation: &str, narrow: &Narrow<'_>) -> Json {
    let mut shape = Map::new();
    shape.insert("operation".into(), json!(operation));
    let def = schema
        .operations
        .iter()
        .flatten()
        .find(|(id, _)| id.0 == operation)
        .map(|(_, def)| def);
    if let Some(def) = def {
        let inputs: Vec<Json> = def
            .inputs
            .iter()
            .map(|input| {
                json!({
                    "name": input.name,
                    "type": type_name(&input.ty, narrow),
                    "required": input.required,
                })
            })
            .collect();
        shape.insert("inputs".into(), Json::Array(inputs));
    }
    fingerprinted(shape)
}

/// The element's JSON with its shape added.
fn with_shape(element: Json, shape: Json) -> Json {
    match element {
        Json::Object(mut map) => {
            map.insert("shape".into(), shape);
            Json::Object(map)
        }
        other => other,
    }
}

fn form_of(
    schema: &TenantSchema,
    narrow: &Narrow<'_>,
    id: &str,
    element: &UiElement,
) -> Option<(String, Json)> {
    let UiElement::Form(form) = element else {
        return None;
    };
    if !narrow.keeps(|k| &k.forms, id) {
        return None;
    }
    let mut form = form.clone();
    narrow.outcome(&mut form.on_success);
    let shape = operation_shape(schema, &form.operation.0, narrow);
    Some((form.screen.clone(), with_shape(json!(form), shape)))
}

fn action_of(
    schema: &TenantSchema,
    narrow: &Narrow<'_>,
    id: &str,
    element: &UiElement,
) -> Option<(String, Json)> {
    let UiElement::Action(action) = element else {
        return None;
    };
    if !narrow.keeps(|k| &k.actions, id) {
        return None;
    }
    let mut action = action.clone();
    narrow.outcome(&mut action.on_success);
    let shape = operation_shape(schema, &action.operation.0, narrow);
    Some((action.screen.clone(), with_shape(json!(action), shape)))
}

fn live_of(
    _: &TenantSchema,
    _: &Narrow<'_>,
    _: &str,
    element: &UiElement,
) -> Option<(String, Json)> {
    match element {
        UiElement::LiveBinding(live) => Some((live.screen.clone(), json!(live))),
        _ => None,
    }
}

/// The whole definition of a tenant, from its schema, for checks and tests. What a visitor is
/// served is [`definition_for`].
pub fn definition(schema: &TenantSchema) -> Definition {
    build(
        schema,
        &Narrow {
            viewer: None,
            kept: None,
        },
    )
}

/// The definition of a tenant narrowed to one viewer, so a part or shape the viewer may not have
/// is never listed in its manifest.
pub fn definition_for(viewer: &Viewer<'_>) -> Definition {
    let schema = &viewer.tenant.schema;
    build(
        schema,
        &Narrow {
            viewer: Some(viewer),
            kept: Some(viewer.kept(schema)),
        },
    )
}

/// Whether a viewer may read the view a tenant screen shows: `None` when no screen shows `view`,
/// otherwise the names of the sections the viewer may read, or `Some(None)` when the viewer is
/// served no screen of it. A view read through its address is narrowed the way its screen is.
pub fn screen_view_access(viewer: &Viewer<'_>, view: &ViewId) -> Option<Option<BTreeSet<String>>> {
    let schema = &viewer.tenant.schema;
    let shown_by: Vec<&String> = strata_kernel::ui::elements(schema)
        .filter_map(|(id, element)| match element {
            UiElement::Screen(screen) if screen.view == *view => Some(id),
            _ => None,
        })
        .collect();
    if shown_by.is_empty() {
        return None;
    }
    let kept = viewer.kept(schema);
    if !shown_by.iter().any(|id| kept.screens.contains(*id)) {
        return Some(None);
    }
    let readable = schema
        .views
        .get(view)
        .into_iter()
        .flat_map(|def| def.sections.iter())
        .filter(|(_, section)| viewer.may_query(&section.query))
        .map(|(name, _)| name.clone())
        .collect();
    Some(Some(readable))
}

fn build(schema: &TenantSchema, narrow: &Narrow<'_>) -> Definition {
    let mut parts = BTreeMap::new();
    let mut entries = Vec::new();
    for (id, element) in strata_kernel::ui::elements(schema) {
        let UiElement::Screen(screen) = element else {
            continue;
        };
        if !narrow.keeps(|k| &k.screens, id) {
            continue;
        }
        let part = json!({
            "kind": SCREEN_PART,
            "id": id,
            "screen": screen,
            "sections": section_shapes(schema, &screen.view, narrow),
            "forms": on_screen(schema, id, narrow, form_of),
            "actions": on_screen(schema, id, narrow, action_of),
            "live": on_screen(schema, id, narrow, live_of),
        });
        let hash = hash_of(&part);
        entries.push(ManifestEntry {
            kind: SCREEN_PART.to_string(),
            id: id.clone(),
            hash: hash.clone(),
            route: Some(screen.route.clone()),
            view: Some(screen.view.to_string()),
            title: Some(screen.title.clone()),
            layout: text_of(&screen.kind),
            auth: text_of(&screen.auth),
            query: Some(screen.query.clone()),
        });
        parts.insert(hash, part);
    }
    let messages: Map<String, Json> = strata_kernel::ui::elements(schema)
        .filter_map(|(id, element)| match element {
            UiElement::ErrorMessage(message) => narrow
                .message(message)
                .map(|kept| (id.clone(), json!(kept))),
            _ => None,
        })
        .collect();
    if !messages.is_empty() {
        let part = json!({ "kind": ERRORS_PART, "id": ERRORS_ID, "messages": messages });
        let hash = hash_of(&part);
        entries.push(ManifestEntry {
            kind: ERRORS_PART.to_string(),
            id: ERRORS_ID.to_string(),
            hash: hash.clone(),
            route: None,
            view: None,
            title: None,
            layout: None,
            auth: None,
            query: None,
        });
        parts.insert(hash, part);
    }
    Definition {
        manifest: Manifest {
            hash: hash_of(&entries),
            schema_version: schema.version.0,
            parts: entries,
        },
        parts,
    }
}

/// A page title as a screen states it: the text, with each `${a.b.c}` replaced by the text or
/// number at that dotted path of the view model (nothing when there is none). An unclosed `${` is
/// kept as text.
pub fn title_text(template: &str, model: &Json) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        let Some(len) = rest[start + 2..].find('}') else {
            break;
        };
        out.push_str(&rest[..start]);
        let path = &rest[start + 2..start + 2 + len];
        match path.split('.').fold(model, |at, key| &at[key]) {
            Json::String(text) => out.push_str(text),
            Json::Number(number) => out.push_str(&number.to_string()),
            _ => {}
        }
        rest = &rest[start + 3 + len..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_reads_its_paths_from_the_model() {
        let model = json!({ "data": { "ticket": { "fields": { "title": "Leak", "n": 3 } } } });
        assert_eq!(
            title_text(
                "Ticket ${data.ticket.fields.title} (${data.ticket.fields.n})",
                &model
            ),
            "Ticket Leak (3)"
        );
        assert_eq!(title_text("Tickets", &model), "Tickets");
        assert_eq!(title_text("${data.none}", &model), "");
        assert_eq!(title_text("open ${", &model), "open ${");
    }
}
