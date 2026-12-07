#![allow(clippy::err_expect)] // `unwrap_err` would print a whole world when it fails.
//! The interface definition of a tenant (D-8250): a product's screen, form, action, live binding
//! and error message, as `specc bundle` writes them, are installed into the tenant schema by the
//! schema change that installs the product, owned by its record; the definition is read back in
//! parts named by their hashes, with a manifest named by the hash of its list of parts; an upgrade
//! changes the parts it changes, and a removal takes the elements out with the rest.

use serde_json::{json, Value as Json};
use strata_kernel::*;
use strata_substrate::bundle::{
    install_into, install_product, remove_product, upgrade_product, Bundle, ProductBundle,
    ProductInstall, ProductInstallError, ProductTarget,
};
use strata_substrate::project::view_capability;
use strata_substrate::ui::{
    definition, definition_for, screen_view_access, Definition, Viewer, ERRORS_ID,
};

/// The bundle `specc bundle` writes for `tests/fixtures/products/bundle/ticket-desk.jsonc`.
const TICKET_DESK: &str =
    include_str!("../../spec-compiler/tests/fixtures/products/expected/ticket-desk.bundle.json");

fn tenant() -> TenantId {
    TenantId::new("acme").unwrap()
}

fn admin() -> Principal {
    Principal::User(PrincipalId::new("user:admin").unwrap())
}

/// A tenant that exists and has no product.
fn world() -> World {
    let doc = json!({
        "id": "acme",
        "name": "Acme",
        "owner": "user:admin",
        "created_at": "2026-01-01T00:00:00Z"
    });
    let bundle = Bundle::from_json(&doc.to_string()).unwrap();
    install_into(&World::default(), &bundle).unwrap_or_else(|e| panic!("{e}"))
}

fn ticket_desk() -> Json {
    serde_json::from_str(TICKET_DESK).unwrap()
}

fn read(doc: &Json) -> ProductBundle {
    ProductBundle::from_json(&doc.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

fn schema_of(world: &World) -> TenantSchema {
    (*world.tenants[&tenant()].schema).clone()
}

type Changed = Result<ProductInstall, ProductInstallError<DomainError>>;

/// Runs one product change against `world`, which takes the schema change when there is one.
fn change(
    world: &mut World,
    run: impl FnOnce(
        &ProductTarget<'_>,
        &mut dyn FnMut(Context, Intent) -> Result<Output, DomainError>,
    ) -> Changed,
) -> Changed {
    let tenant = tenant();
    let schema = schema_of(world);
    let target = ProductTarget {
        tenant: &tenant,
        principal: admin(),
        now: 1_800_000_000_000,
        release: "0.2",
        schema: &schema,
        installed: None,
        expected_version: None,
        idempotency_key: None,
    };
    let mut execute = |ctx: Context, intent: Intent| -> Result<Output, DomainError> {
        let (next, outcome) = world.step(&intent, &ctx)?;
        *world = next;
        Ok(outcome.output)
    };
    run(&target, &mut execute)
}

fn installed(world: &mut World, doc: &Json) -> u64 {
    let bundle = read(doc);
    match change(world, |t, e| install_product(&bundle, t, e)).unwrap_or_else(|e| panic!("{e}")) {
        ProductInstall::Applied { schema_version, .. } => schema_version,
        other => panic!("the install was not applied: {other:?}"),
    }
}

const SCREEN: &str = "ticket_desk__board_screen";

/// Verifies: INT-3252, INT-3253
///
/// An upgrade that changes the screen's title changes that screen's part and the manifest, not the
/// part of the error messages; the removal of the product takes every element out.
#[test]
fn an_upgrade_changes_the_parts_it_changes_and_a_removal_takes_the_interface_out() {
    let mut world = world();
    installed(&mut world, &ticket_desk());
    let first = definition(&schema_of(&world));

    let mut newer = ticket_desk();
    newer["version"] = json!("1.1.0");
    newer["content"]["ui"][SCREEN]["Screen"]["title"] = json!("Tickets to answer");
    let bundle = read(&newer);
    let upgraded = change(&mut world, |t, e| upgrade_product(&bundle, t, e));
    assert!(
        matches!(upgraded, Ok(ProductInstall::Applied { .. })),
        "{upgraded:?}"
    );
    let second = definition(&schema_of(&world));
    assert_ne!(second.manifest.hash, first.manifest.hash);
    assert_ne!(second.manifest.parts[0].hash, first.manifest.parts[0].hash);
    assert_eq!(second.manifest.parts[1].hash, first.manifest.parts[1].hash);
    assert_eq!(
        second.manifest.parts[0].title.as_deref(),
        Some("Tickets to answer")
    );

    let removed = change(&mut world, |t, e| {
        remove_product("ticket-desk", false, t, e)
    });
    assert!(
        matches!(removed, Ok(ProductInstall::Applied { .. })),
        "{removed:?}"
    );
    let schema = schema_of(&world);
    assert!(
        schema.ui.is_none(),
        "no element is left, and no empty table"
    );
    assert!(definition(&schema).manifest.parts.is_empty());
}

/// A screen part carries the shape of what it binds, with a fingerprint: the object a section
/// reads with each field's type and requirement, and the operation of a form or action with its
/// inputs. A change to a field's type changes the shape, its fingerprint and the part's hash.
/// Verifies: DS-122
#[test]
fn a_field_type_change_moves_the_section_fingerprint() {
    let mut world = world();
    installed(&mut world, &ticket_desk());
    let mut schema = schema_of(&world);
    let before = definition(&schema);
    let part = |definition: &strata_substrate::ui::Definition| -> Json {
        let entry = &definition.manifest.parts[0];
        assert_eq!(entry.id, SCREEN);
        definition.part(&entry.hash).unwrap().clone()
    };
    let first = part(&before);
    let section = &first["sections"]["open"];
    assert_eq!(section["single"], false);
    assert_eq!(section["shape"]["object"], "ticket_desk__ticket");
    let title = section["shape"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["id"] == "title")
        .expect("the title field is in the shape");
    assert_eq!(title["type"], "str");
    assert_eq!(title["required"], true);
    assert!(title.get("displayType").is_none(), "none is declared");
    assert_eq!(
        section["shape"]["fingerprint"].as_str().unwrap().len(),
        64,
        "a SHA-256 in hex"
    );
    assert!(
        first["forms"]["ticket_desk__open_form"]["shape"]["operation"].is_string(),
        "a form carries the shape of its operation"
    );

    let object = ObjectTypeId::new("ticket_desk__ticket").unwrap();
    let field = FieldId::new("title").unwrap();
    schema
        .objects
        .get_mut(&object)
        .unwrap()
        .fields
        .get_mut(&field)
        .unwrap()
        .ty = FieldType::Int;
    let after = definition(&schema);
    let second = part(&after);
    assert_eq!(
        second["sections"]["open"]["shape"]["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "title")
            .unwrap()["type"],
        "int"
    );
    assert_ne!(
        second["sections"]["open"]["shape"]["fingerprint"],
        section["shape"]["fingerprint"]
    );
    assert_ne!(after.manifest.parts[0].hash, before.manifest.parts[0].hash);
    assert_ne!(after.manifest.hash, before.manifest.hash);
}

/// The shape of a section carries the display type its object type's presentation declares for
/// each field, and the title field the presentation names.
/// Verifies: DS-122
#[test]
fn a_section_shape_carries_the_declared_display_types_and_title() {
    let mut world = world();
    installed(&mut world, &ticket_desk());
    let mut schema = schema_of(&world);
    let plain = definition(&schema);
    let before = plain.part(&plain.manifest.parts[0].hash).unwrap().clone();
    let fields = [(
        FieldId::new("status").unwrap(),
        UiFieldDisplay {
            display: UiDisplayType::Status,
            props: None,
        },
    )];
    schema.ui.get_or_insert_with(Default::default).insert(
        "ticket_desk__ticket_presentation".to_string(),
        UiElement::Presentation(UiPresentation {
            object: ObjectTypeId::new("ticket_desk__ticket").unwrap(),
            title: Some(FieldId::new("status").unwrap()),
            fields: fields.into_iter().collect(),
        }),
    );
    let shown = definition(&schema);
    let part = shown.part(&shown.manifest.parts[0].hash).unwrap();
    let shape = &part["sections"]["open"]["shape"];
    assert_eq!(shape["title"], "status");
    let status = shape["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "status")
        .unwrap();
    assert_eq!(status["displayType"], "status");
    assert_ne!(
        shape["fingerprint"], before["sections"]["open"]["shape"]["fingerprint"],
        "a declared display type changes the fingerprint"
    );
}

/// The ticket desk with a staff screen beside it: a screen any visitor may open whose section
/// reads notes nobody but the owner reads and whose form invokes an operation for the owner only,
/// and a public screen showing the board.
fn with_staff_screen() -> Json {
    let mut doc = ticket_desk();
    let content = &mut doc["content"];
    content["objects"]["ticket_desk__note"] = json!({
        "constraints": {}, "id": "ticket_desk__note", "label": "Note",
        "fields": { "secret_field": { "id": "secret_field", "label": "Secret", "required": true, "ty": "Str", "unique": false } }
    });
    content["queries"]["ticket_desk__notes"] = json!({
        "id": "ticket_desk__notes", "limit": 50, "object": "ticket_desk__note", "order": [], "params": []
    });
    content["views"]["ticket_desk__staff"] = json!({
        "id": "ticket_desk__staff", "route": "/staff", "title": "Staff",
        "sections": { "notes": { "args": {}, "include": [], "markdown": [], "query": "ticket_desk__notes", "single": false } }
    });
    let mut close = content["operations"][0].clone();
    close["id"] = json!("ticket_desk__close_ticket");
    close["invokers"] = json!({ "roles": ["owner"], "signed-in": false });
    content["operations"].as_array_mut().unwrap().push(close);
    let ui = &mut content["ui"];
    ui["ticket_desk__staff_screen"] = json!({ "Screen": {
        "auth": "anyone", "kind": "list", "query": [], "route": "/staff", "title": "Staff", "view": "ticket_desk__staff"
    }});
    let mut form = ui["ticket_desk__open_form"].clone();
    form["Form"]["screen"] = json!("ticket_desk__staff_screen");
    form["Form"]["operation"] = json!("ticket_desk__close_ticket");
    ui["ticket_desk__close_form"] = form;
    ui["ticket_desk__public_screen"] = json!({ "Screen": {
        "auth": "anyone", "kind": "list", "query": [], "route": "/open", "title": "Open", "view": "ticket_desk__public"
    }});
    let mut public = content["views"]["ticket_desk__board"].clone();
    public["id"] = json!("ticket_desk__public");
    public["route"] = json!("/open");
    content["views"]["ticket_desk__public"] = public;
    doc
}

/// The tenant of `world`, with tickets readable by every visitor.
fn tickets_public(world: &World) -> TenantState {
    let mut tenant = (*world.tenants[&tenant()]).clone();
    let mut schema = (*tenant.schema).clone();
    let id = PolicyId::new("public_reads_tickets").unwrap();
    schema.policies.insert(
        id.clone(),
        PolicyDef {
            id,
            role: RoleId("public".into()),
            resource: Resource::Object(ObjectTypeId::new("ticket_desk__ticket").unwrap()),
            actions: [Action::Read].into_iter().collect(),
            condition: None,
        },
    );
    tenant.schema = std::sync::Arc::new(schema);
    tenant
}

fn narrowed(tenant: &TenantState, principal: Principal, signed_in: bool) -> Definition {
    definition_for(&Viewer {
        tenant,
        principal: &principal,
        signed_in,
        agent: None,
    })
}

fn ids(definition: &Definition) -> Vec<&str> {
    definition
        .manifest
        .parts
        .iter()
        .map(|entry| entry.id.as_str())
        .collect()
}

/// Every byte a viewer is served: the manifest and every part it lists.
fn served(definition: &Definition) -> String {
    let parts: Vec<&Json> = definition
        .manifest
        .parts
        .iter()
        .map(|entry| definition.part(&entry.hash).expect("a listed part is held"))
        .collect();
    format!("{}{}", json!(definition.manifest), json!(parts))
}

/// D1 of docs/design/site-as-data.md 1.2.
///
/// An anonymous visitor and a signed-in member without a role are served no screen for signed-in
/// people they may not open, no staff screen, no form of an operation they may not invoke and no
/// shape of an object type they may not read; the owner is served all of it. A part outside a
/// viewer's own manifest is not held for that viewer.
#[test]
fn each_viewer_is_served_only_the_screens_forms_and_shapes_it_may_have() {
    let mut world = world();
    installed(&mut world, &with_staff_screen());
    let tenant = tickets_public(&world);
    let whole = definition(&tenant.schema);
    let staff_hash = whole
        .manifest
        .parts
        .iter()
        .find(|entry| entry.id == "ticket_desk__staff_screen")
        .unwrap()
        .hash
        .clone();

    let anonymous = narrowed(&tenant, Principal::Anonymous, false);
    // The one error message words a form the visitor is not served, so it is not served either.
    assert_eq!(ids(&anonymous), ["ticket_desk__public_screen"]);
    let bytes = served(&anonymous);
    for hidden in [
        "ticket_desk__board_screen",
        "ticket_desk__staff",
        "ticket_desk__note",
        "secret_field",
        "ticket_desk__close_ticket",
        "ticket_desk__open_ticket",
        "ticket_desk__open_form",
        "ticket_desk__title_needed",
    ] {
        assert!(
            !bytes.contains(hidden),
            "an anonymous visitor is served {hidden}"
        );
    }
    let public = anonymous.part(&anonymous.manifest.parts[0].hash).unwrap();
    assert_eq!(
        public["sections"]["open"]["shape"]["object"],
        "ticket_desk__ticket"
    );
    assert_eq!(
        public["forms"],
        json!({}),
        "only a signed-in person invokes"
    );
    assert!(anonymous.part(&staff_hash).is_none());

    let member = narrowed(
        &tenant,
        Principal::User(PrincipalId::new("user:bob").unwrap()),
        true,
    );
    assert_eq!(
        ids(&member),
        [
            "ticket_desk__board_screen",
            "ticket_desk__public_screen",
            ERRORS_ID
        ]
    );
    let bytes = served(&member);
    for hidden in [
        "ticket_desk__staff",
        "ticket_desk__note",
        "secret_field",
        "ticket_desk__close_ticket",
    ] {
        assert!(
            !bytes.contains(hidden),
            "a member without the role is served {hidden}"
        );
    }
    assert!(
        bytes.contains("ticket_desk__open_ticket"),
        "every signed-in person invokes it"
    );
    assert!(member.part(&staff_hash).is_none());

    let owner = narrowed(&tenant, admin(), true);
    assert!(ids(&owner).contains(&"ticket_desk__staff_screen"));
    let staff = owner
        .manifest
        .parts
        .iter()
        .find(|entry| entry.id == "ticket_desk__staff_screen")
        .unwrap();
    let part = owner.part(&staff.hash).unwrap();
    assert_eq!(
        part["sections"]["notes"]["shape"]["object"],
        "ticket_desk__note"
    );
    assert!(part["forms"]["ticket_desk__close_form"].is_object());
}

/// D1 of docs/design/site-as-data.md 1.2.
///
/// What is hidden from a viewer does not reach that viewer even as a change of hash: adding the
/// staff screen, its object type and its operation leaves the anonymous manifest byte-identical.
#[test]
fn what_a_viewer_may_not_have_does_not_move_its_manifest() {
    let staffed_doc = with_staff_screen();
    let mut doc = ticket_desk();
    doc["content"]["ui"]["ticket_desk__public_screen"] =
        staffed_doc["content"]["ui"]["ticket_desk__public_screen"].clone();
    doc["content"]["views"]["ticket_desk__public"] =
        staffed_doc["content"]["views"]["ticket_desk__public"].clone();
    let mut public_only = world();
    installed(&mut public_only, &doc);
    let mut staffed = world();
    installed(&mut staffed, &staffed_doc);
    let before = narrowed(&tickets_public(&public_only), Principal::Anonymous, false);
    let after = narrowed(&tickets_public(&staffed), Principal::Anonymous, false);
    assert_eq!(json!(before.manifest.parts), json!(after.manifest.parts));
    assert_eq!(before.manifest.hash, after.manifest.hash);
}

/// The staffed tenant with what a narrowed definition must not let slip: a form for the owner on
/// the board, an action of the board that opens it, a navigation from the board's form to the
/// staff screen, error messages for the owner's form and for a check of the notes, a reference to
/// the notes, a field only the owner reads and a field whose rule reads the record.
fn with_references(world: &World) -> TenantState {
    let mut tenant = tickets_public(world);
    let mut schema = (*tenant.schema).clone();
    let element = |value: Json| -> UiElement { serde_json::from_value(value).unwrap() };
    let ui = schema.ui.get_or_insert_with(Default::default);
    let mut close_here = ui["ticket_desk__close_form"].clone();
    if let UiElement::Form(form) = &mut close_here {
        form.screen = "ticket_desk__board_screen".into();
    }
    ui.insert("ticket_desk__close_here".into(), close_here);
    ui.insert(
        "ticket_desk__close_again".into(),
        element(json!({ "Action": {
            "arguments": { "title": "form.title" }, "form": "ticket_desk__close_here",
            "label": "Close it", "on_error": "toast", "on_success": { "toast": "Closed." },
            "operation": "ticket_desk__open_ticket", "screen": "ticket_desk__board_screen"
        }})),
    );
    if let Some(UiElement::Form(form)) = ui.get_mut("ticket_desk__open_form") {
        form.on_success.navigate = Some("ticket_desk__staff_screen".into());
    }
    ui.insert(
        "ticket_desk__staff_wording".into(),
        element(json!({ "ErrorMessage": {
            "applies_to": ["ticket_desk__close_here"], "kinds": ["required"], "on": "check",
            "text": "Staff wording."
        }})),
    );
    ui.insert(
        "ticket_desk__note_wording".into(),
        element(json!({ "ErrorMessage": {
            "applies_to": [], "kinds": ["constraint:ticket_desk__note.secret_field"],
            "on": "check", "text": "Note wording."
        }})),
    );
    let ticket = schema
        .objects
        .get_mut(&ObjectTypeId::new("ticket_desk__ticket").unwrap())
        .unwrap();
    let field = |id: &str, ty: FieldType, read: Option<Expr>| FieldDef {
        id: FieldId::new(id).unwrap(),
        label: id.into(),
        ty,
        required: false,
        unique: false,
        default: None,
        read,
        personal: None,
        normalise: None,
        computed: None,
    };
    let note = ObjectTypeId::new("ticket_desk__note").unwrap();
    for def in [
        field(
            "about",
            FieldType::Ref {
                target: note.clone(),
                on_delete: OnDelete::SetNull,
            },
            None,
        ),
        field(
            "owner_only",
            FieldType::Str,
            Some(Expr::HasRole(RoleId("owner".into()))),
        ),
        field(
            "by_record",
            FieldType::Str,
            Some(Expr::Cmp(
                CmpOp::Eq,
                Box::new(Expr::Var(Scope::Record, "title".into())),
                Box::new(Expr::Principal),
            )),
        ),
    ] {
        ticket.fields.insert(def.id.clone(), def);
    }
    tenant.schema = std::sync::Arc::new(schema);
    tenant
}

/// The part of the screen `id` in a definition.
fn part_of<'d>(definition: &'d Definition, id: &str) -> &'d Json {
    let entry = definition
        .manifest
        .parts
        .iter()
        .find(|entry| entry.id == id)
        .unwrap_or_else(|| panic!("no {id}"));
    definition.part(&entry.hash).unwrap()
}

/// D1 of docs/design/site-as-data.md 1.2.
///
/// What a member is served names nothing it is not served: no action opening the owner's form,
/// no navigation to the staff screen, no error message wording the owner's form or a check of the
/// notes, no name of the notes behind a reference, and no field whose rule refuses the member
/// whatever the record. A field whose rule reads the record is kept, for the kernel to redact per
/// record. The owner is served all of it.
#[test]
fn what_a_viewer_is_served_never_names_what_it_is_not() {
    let mut world = world();
    installed(&mut world, &with_staff_screen());
    let tenant = with_references(&world);
    let member = narrowed(
        &tenant,
        Principal::User(PrincipalId::new("user:bob").unwrap()),
        true,
    );
    let bytes = served(&member);
    for hidden in [
        "ticket_desk__close_here",
        "ticket_desk__close_again",
        "ticket_desk__staff_screen",
        "ticket_desk__staff_wording",
        "ticket_desk__note_wording",
        "ticket_desk__note",
        "owner_only",
    ] {
        assert!(!bytes.contains(hidden), "a member is served {hidden}");
    }
    let board = part_of(&member, "ticket_desk__board_screen");
    assert!(board["actions"]["ticket_desk__open_again"].is_object());
    assert_eq!(
        board["forms"]["ticket_desk__open_form"]["on_success"],
        json!({ "toast": "Ticket opened." })
    );
    let fields = &board["sections"]["open"]["shape"]["fields"];
    let typed = |id: &str| {
        fields
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == id)
            .map(|f| f["type"].clone())
    };
    assert_eq!(typed("about"), Some(json!("ref")));
    assert_eq!(typed("by_record"), Some(json!("str")));
    assert_eq!(typed("owner_only"), None);
    let errors = part_of(&member, ERRORS_ID);
    assert_eq!(
        errors["messages"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["ticket_desk__title_needed"]
    );

    let owner = narrowed(&tenant, admin(), true);
    let bytes = served(&owner);
    for kept in [
        "ticket_desk__close_again",
        "ticket_desk__staff_wording",
        "ticket_desk__note_wording",
        "ref<ticket_desk__note>",
        "owner_only",
    ] {
        assert!(bytes.contains(kept), "the owner is not served {kept}");
    }
    let board = part_of(&owner, "ticket_desk__board_screen");
    assert_eq!(
        board["forms"]["ticket_desk__open_form"]["on_success"]["navigate"],
        "ticket_desk__staff_screen"
    );
}

/// docs/design/site-as-data.md section 4, "Other principals".
///
/// An agent acting for the owner is served what both may have: an agent with no role invokes no
/// operation and reads no notes, so it gets no form and no staff screen.
#[test]
fn an_agent_is_served_what_both_it_and_its_person_may_have() {
    let mut world = world();
    installed(&mut world, &with_staff_screen());
    let tenant = tickets_public(&world);
    let owner = admin();
    let agent = PrincipalId::new("agent:helper").unwrap();
    let served_to = definition_for(&Viewer {
        tenant: &tenant,
        principal: &owner,
        signed_in: true,
        agent: Some(&agent),
    });
    assert!(!ids(&served_to).contains(&"ticket_desk__staff_screen"));
    let bytes = served(&served_to);
    assert!(!bytes.contains("ticket_desk__close_ticket"), "{bytes}");
    assert!(!bytes.contains("ticket_desk__open_ticket"), "{bytes}");
}

/// D1 of docs/design/site-as-data.md 1.2.
///
/// A view a tenant screen shows answers through its address only as its screen is served: not at
/// all to a viewer served no screen of it, and with only the sections the viewer may read. A view
/// no screen shows is not decided here.
#[test]
fn a_screens_view_is_read_only_as_its_screen_is_served() {
    let mut world = world();
    installed(&mut world, &with_staff_screen());
    let tenant = tickets_public(&world);
    let access = |principal: Principal, signed_in: bool, view: &str| {
        screen_view_access(
            &Viewer {
                tenant: &tenant,
                principal: &principal,
                signed_in,
                agent: None,
            },
            &ViewId::new(view).unwrap(),
        )
    };
    assert_eq!(
        access(Principal::Anonymous, false, "ticket_desk__staff"),
        Some(None)
    );
    assert_eq!(
        access(Principal::Anonymous, false, "ticket_desk__board"),
        Some(None),
        "the board is for signed-in people"
    );
    assert_eq!(
        access(Principal::Anonymous, false, "ticket_desk__public"),
        Some(Some(["open".to_string()].into()))
    );
    assert_eq!(
        access(admin(), true, "ticket_desk__staff"),
        Some(Some(["notes".to_string()].into()))
    );
    assert_eq!(access(admin(), true, "no_screen_shows_it"), None);
}

/// read-desk-view and its siblings: the capability is decided on the address as the router reads
/// it, so an empty segment does not get past it.
#[test]
fn a_platform_views_capability_is_decided_on_the_matched_segments() {
    for (path, wanted) in [
        ("/desk", Some("content-draft-read")),
        ("//desk", Some("content-draft-read")),
        ("/desk//edit/7", Some("content-draft-read")),
        ("/desk/edit/:slug", Some("content-draft-read")),
        ("//lab/", Some("content-draft-read")),
        ("/reports?x=1", Some("content-draft-read")),
        ("/desk/settings", Some("site-configure")),
        ("//desk//settings", Some("site-configure")),
        ("/settings", Some("setting-read")),
        ("/posts/desk", None),
        ("/", None),
    ] {
        assert_eq!(view_capability(path), wanted, "{path}");
    }
}
