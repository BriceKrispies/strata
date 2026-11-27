//! Typed projections, reports and the warehouse feed through the backend (D-8709, D-8710,
//! D-8711): commits made through the kernel's path (`ops::run_intent`) are applied to an in-commit
//! projection in that path, a commit made off it is caught up before the next answer, the report
//! routes run and fetch as the caller (H-057, H-058), and the feed is pumped with the tenant's
//! subject keys through the sealed store, each commit labelled with its own schema and an erasure
//! a tombstone (H-059).

use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_backend::app::{App, Config, Shared};
use strata_backend::auth::Identity;
use strata_backend::erasure::erase_subject;
use strata_backend::mail::DevSink;
use strata_backend::{ops, projections};
use strata_kernel::{
    Action, Context, DataSubject, ExistingData, FieldDef, FieldId, FieldType, Intent, ObjectTypeId,
    PersonalDeclaration, PersonalKind, PolicyDef, PolicyId, Principal, PrincipalId, Record,
    Resource, RetentionRule, RetentionStart, RoleDef, RoleId, SchemaChange, SessionId, TenantId,
    Timestamp, Value,
};
use strata_projections::feed::{Consumer, FeedBody, MemorySink};
use strata_projections::projection::{BuildProgress, ProjectionDef};
use strata_projections::report::{Measure, MeasureKind, ReportDef, Source, Window};
use strata_projections::typed::Shape;
use strata_projections::{Mode, Stamp};
use strata_protocol::api::ErrorCode;
use strata_protocol::ws::SessionState;
use strata_storage_api::sealed::FieldCipher;
use strata_storage_api::{execute, SessionRecord};
use strata_storage_sqlite::SqliteStore;

const DAY: i64 = 24 * 60 * 60 * 1000;

fn site() -> TenantId {
    TenantId::new("alpha").expect("tenant id")
}

fn who(name: &str) -> PrincipalId {
    PrincipalId::new(name).expect("principal id")
}

fn field(name: &str) -> FieldId {
    FieldId::new(name).expect("field id")
}

fn profile() -> ObjectTypeId {
    ObjectTypeId::new("profile").expect("object id")
}

fn analyst() -> RoleId {
    RoleId::new("analyst").expect("role id")
}

fn app() -> Shared {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cfg = Config {
        addr: "127.0.0.1:0".parse().expect("address"),
        service_token: "test-service-token-0123456789abcdef".into(),
        dev: true,
        tenants_dir: root.join("tenants"),
        lean_dir: root.join("lean"),
        session_ttl_ms: 3_600_000,
        session_idle_ms: 3_600_000,
        throttle: Default::default(),
        passkey_challenge_ttl_ms: 300_000,
        link_ttl_ms: 900_000,
        mail: Arc::new(DevSink::memory()),
        federation: Arc::new(strata_backend::signin::oidc::Federation::none()),
        factors: Default::default(),
        limits: Default::default(),
    };
    let store = SqliteStore::open_in_memory(Timestamp(1_000)).expect("a store");
    App::new(cfg, Arc::new(store))
}

/// A signed-in identity of `principal`.
fn identity(app: &App, principal: &str) -> Identity {
    let principal = who(principal);
    let now = app.now().0;
    Identity {
        tenant: site(),
        principal: Principal::User(principal.clone()),
        session: Some(SessionRecord {
            id: SessionId::new(format!("s-{}", principal.as_str())).expect("session id"),
            token_hash: "hash-of-the-session-token".into(),
            csrf_token: "csrf-token-value".into(),
            tenant: site(),
            principal,
            display_name: "someone".into(),
            created_at: Timestamp(now),
            last_seen_at: Timestamp(now),
            expires_at: Timestamp(i64::MAX),
            revoked_at: None,
            authenticated_at: Timestamp(now),
            network: None,
        }),
        state: SessionState::Active,
        correlation: "t-projections".into(),
        verified_address: None,
        idempotency_key: None,
        agent: None,
    }
}

fn run(app: &App, as_who: &str, intent: Intent) {
    let id = identity(app, as_who);
    ops::run_intent(app, &id.context(app), &intent, false).expect("accepted");
}

fn def(name: &str, personal: bool) -> FieldDef {
    FieldDef {
        id: field(name),
        label: name.to_string(),
        ty: FieldType::Str,
        required: false,
        unique: false,
        default: None,
        read: None,
        personal: personal.then(|| PersonalDeclaration {
            kind: PersonalKind::Other,
            subject: DataSubject::Field {
                field: field("person"),
            },
            searchable: false,
        }),
        normalise: None,
        computed: None,
    }
}

/// The tenant `alpha` with a `profile` of `person`, a personal `name` and a `plan`, and the role
/// `analyst` that reads profiles, held by `alpha:ann`. Made through the kernel's path.
fn tenant(app: &App) {
    execute(
        app.store.as_ref(),
        &Intent::CreateTenant {
            name: "alpha".into(),
            owner: who("alpha:owner"),
        },
        &Context {
            tenant: site(),
            principal: Principal::System,
            session: None,
            now: app.now(),
            correlation: "found".into(),
            verified_address: None,
            idempotency_key: None,
            language: None,
            hop: None,
            agent: None,
        },
    )
    .expect("the tenant is created");
    let mut changes = vec![
        SchemaChange::DefineObject {
            id: profile(),
            label: "Profile".into(),
        },
        SchemaChange::DefineRole(RoleDef {
            id: analyst(),
            label: "Analyst".into(),
        }),
    ];
    for f in [def("person", false), def("name", true), def("plan", false)] {
        changes.push(SchemaChange::DefineField {
            object: profile(),
            field: f,
        });
    }
    changes.push(SchemaChange::SetRetention {
        object: profile(),
        retention: RetentionRule {
            days: 30,
            from: RetentionStart::Created,
        },
    });
    changes.push(SchemaChange::DefinePolicy(PolicyDef {
        id: PolicyId::new("analysts_read").expect("policy id"),
        role: analyst(),
        resource: Resource::Object(profile()),
        actions: [Action::Read].into_iter().collect(),
        condition: None,
    }));
    run(
        app,
        "alpha:owner",
        Intent::ChangeSchema {
            changes,
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    run(
        app,
        "alpha:owner",
        Intent::AssignRole {
            principal: who("alpha:ann"),
            role: analyst(),
        },
    );
}

fn new_profile(person: &str, name: &str, plan: &str) -> Intent {
    Intent::CreateRecord {
        object: profile(),
        fields: BTreeMap::from([
            (field("person"), Value::Str(person.into())),
            (field("name"), Value::Str(name.into())),
            (field("plan"), Value::Str(plan.into())),
        ]),
    }
}

fn head(app: &App) -> Stamp {
    let loaded = app.store.load_at(&site(), &[]).expect("load");
    Stamp {
        nonce: loaded.generation.expect("generation").nonce,
        revision: loaded.state.tenant.expect("tenant").revision,
    }
}

/// The typed rows of every profile as the store holds them, opened.
fn expected(app: &App) -> Vec<Vec<strata_projections::typed::Cell>> {
    let state = app
        .store
        .load_complete(&site())
        .expect("load")
        .tenant
        .expect("tenant");
    let shape = Shape::of(&state.schema.objects[&profile()]);
    state
        .records
        .get(&profile())
        .map(|m| m.values().map(|r| shape.row(r)).collect())
        .unwrap_or_default()
}

/// The tenant with the in-commit projection `profiles` ready.
fn ready() -> Shared {
    let app = app();
    tenant(&app);
    run(&app, "alpha:owner", new_profile("alpha:ada", "Ada", "free"));
    let db = app
        .projections
        .of(&site())
        .expect("the projection database");
    let db = db.lock().unwrap();
    db.define(&ProjectionDef {
        name: "profiles".into(),
        object: profile(),
        mode: Mode::InCommit,
        indexes: vec![],
    })
    .expect("define");
    let now = app.now().0;
    db.begin_build(app.store.as_ref(), "profiles", now)
        .expect("begin");
    let p = db
        .build_to_ready(app.store.as_ref(), "profiles", now, 100)
        .expect("build");
    assert!(matches!(p, BuildProgress::Ready { .. }), "{p:?}");
    drop(db);
    app
}

#[test]
fn a_commit_through_the_kernels_path_is_applied_to_an_in_commit_projection_in_that_path() {
    let app = ready();
    let db = app.projections.of(&site()).unwrap();
    for (i, name) in ["Grace", "Edsger", "Barbara"].iter().enumerate() {
        run(
            &app,
            "alpha:owner",
            new_profile(&format!("alpha:p{i}"), name, "pro"),
        );
        // Before any read: the build was moved to the head by the commit path itself.
        let db = db.lock().unwrap();
        let build = db.active("profiles").unwrap().expect("a build in service");
        assert_eq!(build.stamp, head(&app));
        assert_eq!(db.rows("profiles").unwrap(), expected(&app));
    }
    // A commit made off the kernel's path leaves the build behind; a read catches it up.
    let behind = head(&app);
    execute(
        app.store.as_ref(),
        &new_profile("alpha:p9", "Off Path", "free"),
        &identity(&app, "alpha:owner").context(&app),
    )
    .expect("committed");
    let db = db.lock().unwrap();
    assert_eq!(db.active("profiles").unwrap().unwrap().stamp, behind);
    let now = app.now().0;
    let served = db.serving(app.store.as_ref(), "profiles", now).unwrap();
    assert_eq!(served.stamp, head(&app));
    assert_eq!(db.rows("profiles").unwrap(), expected(&app));
}

fn by_plan() -> ReportDef {
    ReportDef {
        id: "by-plan".into(),
        source: Source::Projection("profiles".into()),
        joins: vec![],
        fan_out: None,
        filters: vec![],
        group_by: vec!["plan".into()],
        measures: vec![Measure {
            kind: MeasureKind::Count,
            column: None,
        }],
        window: Some(Window {
            column: "$created_at".into(),
            start: 0,
            end: 300 * DAY,
        }),
        readers: vec![analyst()],
        retention_ms: DAY,
        page_rows: Some(2),
    }
}

/// Verifies: SCL-034, SCL-051
#[test]
fn the_report_routes_run_and_fetch_as_the_caller() {
    let app = ready();
    for (i, plan) in ["pro", "pro", "free"].iter().enumerate() {
        run(
            &app,
            "alpha:owner",
            new_profile(&format!("alpha:p{i}"), &format!("P{i}"), plan),
        );
    }
    let mut def = by_plan();
    let now = app.now().0;
    def.window = Some(Window {
        column: "$created_at".into(),
        start: now - DAY,
        end: now + DAY,
    });
    app.projections
        .of(&site())
        .unwrap()
        .lock()
        .unwrap()
        .define_report(&def)
        .unwrap();
    let ann = identity(&app, "alpha:ann");
    let started = projections::run_report(&app, &ann, &json!({ "report": "by-plan" })).unwrap();
    assert_eq!(started["pin-revision"], json!(head(&app).revision.0));
    let run_id = started["run"].clone();
    // Committed after the pin: the result is the aggregate at the pin.
    run(
        &app,
        "alpha:owner",
        new_profile("alpha:late", "Late", "pro"),
    );
    let got = projections::fetch_report(&app, &ann, &json!({ "run": run_id })).unwrap();
    assert_eq!(
        got["rows"],
        json!([
            { "group": ["free"], "measures": [2] },
            { "group": ["pro"], "measures": [2] },
        ])
    );
    assert_eq!(got["csv"], json!("plan,count\r\nfree,2\r\npro,2\r\n"));
    // Someone without the role is refused; the owner reads no result cut for another.
    let bob = identity(&app, "alpha:bob");
    let e = projections::run_report(&app, &bob, &json!({ "report": "by-plan" })).unwrap_err();
    assert_eq!(e.0.code, ErrorCode::Forbidden);
    let e = projections::fetch_report(&app, &bob, &json!({ "run": run_id })).unwrap_err();
    assert_eq!(e.0.code, ErrorCode::Forbidden);
    let e = projections::run_report(&app, &ann, &json!({ "report": "nothing" })).unwrap_err();
    assert_eq!(e.0.code, ErrorCode::NotFound);
    // An erasure after the pin removes the result.
    let owner = identity(&app, "alpha:owner");
    erase_subject(&app, &owner.context(&app), &who("alpha:p0")).expect("erased");
    let e = projections::fetch_report(&app, &ann, &json!({ "run": run_id })).unwrap_err();
    assert_eq!(e.0.code, ErrorCode::NotFound);
    assert_eq!(e.0.kind.as_deref(), Some("result-removed"));
}

/// Verifies: SCL-037, SCL-038
#[test]
fn the_feed_is_pumped_with_the_tenants_subject_keys_and_labels_each_commit() {
    let app = ready();
    let mut sink = MemorySink::default();
    let first = projections::pump(&app, &site(), &mut sink, 1_000).unwrap();
    assert!(!first.is_empty());
    run(
        &app,
        "alpha:owner",
        new_profile("alpha:grace", "Grace Hopper", "pro"),
    );
    // The schema changes between two commits the next pump publishes.
    run(
        &app,
        "alpha:owner",
        Intent::ChangeSchema {
            changes: vec![SchemaChange::DefineField {
                object: profile(),
                field: def("team", false),
            }],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    run(
        &app,
        "alpha:owner",
        new_profile("alpha:edsger", "Edsger", "free"),
    );
    let rows = projections::pump(&app, &site(), &mut sink, 1_000).unwrap();
    // Every commit was seen in the commit path: no new epoch, one row per created profile, each
    // labelled with the schema of its own commit.
    assert!(rows.iter().all(|r| r.seq.epoch == 1), "{rows:?}");
    let upserts: Vec<_> = rows
        .iter()
        .filter(|r| matches!(r.body, FeedBody::Upsert { .. }))
        .collect();
    assert_eq!(upserts.len(), 2);
    assert_eq!(upserts[1].tenant_schema, upserts[0].tenant_schema + 1);
    let text = serde_json::to_string(&sink.batches).unwrap();
    assert!(
        !text.contains("Grace Hopper"),
        "a personal value in the clear"
    );
    let stored = app.sealed.inner().as_ref();
    let alpha = site();
    let mut keys = app.keys.session(stored, &alpha);
    let mut c = Consumer::default();
    c.apply_all(sink.batches.concat().iter()).unwrap();
    let names = |c: &Consumer, keys: &mut dyn strata_storage_api::sealed::CipherSession| {
        c.opened(keys)
            .unwrap()
            .into_values()
            .map(|r: Record| r.fields.get(&field("name")).cloned())
            .collect::<Vec<_>>()
    };
    let opened = names(&c, keys.as_mut());
    assert!(opened.contains(&Some(Value::Str("Grace Hopper".into()))));
    assert!(opened.contains(&Some(Value::Str("Edsger".into()))));
    // The erasure is a tombstone, and the value reads as nothing in the consumer's copy.
    let owner = identity(&app, "alpha:owner");
    erase_subject(&app, &owner.context(&app), &who("alpha:grace")).expect("erased");
    let rows = projections::pump(&app, &site(), &mut sink, 1_000).unwrap();
    assert!(rows
        .iter()
        .any(|r| matches!(r.body, FeedBody::Tombstone { .. })));
    c.apply_all(rows.iter()).unwrap();
    let mut keys = app.keys.session(stored, &alpha);
    assert!(!names(&c, keys.as_mut()).contains(&Some(Value::Str("Grace Hopper".into()))));
    // The status route: the owner may read settings, an analyst may not.
    let status = projections::feed_status(&app, &owner).unwrap();
    assert_eq!(status["epoch"], json!(1));
    assert_eq!(status["pending"], json!(0));
    assert_eq!(status["head"], json!(head(&app).revision.0));
    let e = projections::feed_status(&app, &identity(&app, "alpha:ann")).unwrap_err();
    assert_eq!(e.0.code, ErrorCode::Forbidden);
}
