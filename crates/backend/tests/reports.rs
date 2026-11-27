//! The Reports screen's routes (Demo 1, D-8707): the state of a maintained summary and its recount
//! are for the readers it is served to. A reader outside its audience, a schema manager among them,
//! learns the declaration and nothing more, and may not recount; nor may anyone once the audience is
//! no longer eligible.

use serde_json::{json, Value as Json};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use strata_backend::app::Config;
use strata_kernel::{
    Action, AggregateDef, AggregateId, AggregateKind, CmpOp, Context, ExistingData, Expr, FieldId,
    Intent, ObjectTypeId, PolicyDef, PolicyId, Principal, PrincipalId, QueryDef, QueryId, Resource,
    RoleId, SchemaChange, Scope, SummaryDecl, TenantId, Timestamp, Value,
};
use strata_protocol::api::{HEADER_CORRELATION, HEADER_SERVICE, HEADER_SESSION, HEADER_SITE};
use strata_storage_api::execute;
use strata_storage_api::memory::MemoryStore;

const TOKEN: &str = "test-service-token-0123456789abcdef";
const SITE: &str = "fieldnotes";

struct Backend {
    base: String,
    http: reqwest::Client,
}

async fn start_on(store: Arc<MemoryStore>) -> Backend {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(strata_backend::run(
        config(addr),
        store,
        listener,
        std::future::pending(),
    ));
    let backend = Backend {
        base: format!("http://{addr}"),
        http: reqwest::Client::new(),
    };
    for _ in 0..200 {
        if backend
            .http
            .get(format!("{}/internal/health", backend.base))
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
        {
            return backend;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("backend did not start");
}

fn config(addr: std::net::SocketAddr) -> Config {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    Config {
        addr,
        service_token: TOKEN.into(),
        dev: true,
        tenants_dir: root.join("tenants"),
        lean_dir: root.join("lean"),
        session_ttl_ms: 3_600_000,
        session_idle_ms: 3_600_000,
        throttle: Default::default(),
        passkey_challenge_ttl_ms: 300_000,
        link_ttl_ms: 900_000,
        mail: Arc::new(strata_backend::mail::DevSink::memory()),
        federation: Arc::new(strata_backend::signin::oidc::Federation::none()),
        factors: Default::default(),
        limits: Default::default(),
    }
}

impl Backend {
    async fn call(&self, session: Option<&str>, path: &str, body: Json) -> (u16, Json) {
        let mut request = self
            .http
            .post(format!("{}{path}", self.base))
            .header(HEADER_SERVICE, TOKEN)
            .header(HEADER_SITE, SITE)
            .header(HEADER_CORRELATION, "t-reports-1")
            .json(&body);
        if let Some(token) = session {
            request = request.header(HEADER_SESSION, token);
        }
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or(Json::Null))
    }

    async fn login(&self, login: &str) -> String {
        let (status, body) = self
            .call(
                None,
                "/internal/session/login",
                json!({ "login": login, "password": format!("strata-dev-{login}") }),
            )
            .await;
        assert_eq!(status, 200, "{body}");
        body["token"].as_str().unwrap().to_string()
    }
}

fn context(principal: Principal) -> Context {
    Context {
        tenant: TenantId::new(SITE).unwrap(),
        principal,
        session: None,
        now: Timestamp(2_000_000_000_000),
        correlation: "t-reports".into(),
        verified_address: None,
        idempotency_key: None,
        language: None,
        hop: None,
        agent: None,
    }
}

fn change(store: &MemoryStore, changes: Vec<SchemaChange>) {
    let intent = Intent::ChangeSchema {
        changes,
        expected_version: None,
        existing: ExistingData::Reject,
    };
    let owner = Principal::User(PrincipalId::new("user:admin").unwrap());
    execute(store, &intent, &context(owner)).unwrap_or_else(|e| panic!("refused: {e}"));
}

fn policy(
    id: &str,
    role: &str,
    resource: Resource,
    action: Action,
    condition: Option<Expr>,
) -> SchemaChange {
    SchemaChange::DefinePolicy(PolicyDef {
        id: PolicyId::new(id).unwrap(),
        role: RoleId::new(role).unwrap(),
        resource,
        actions: BTreeSet::from([action]),
        condition,
    })
}

/// Posts by status, kept for the editors; and authors may change the schema, though they read only
/// published posts and their own drafts.
fn define(store: &MemoryStore) {
    let by_status = AggregateDef {
        id: AggregateId::new("by_status").unwrap(),
        kind: AggregateKind::Count,
        field: None,
        group_by: Some(FieldId::new("status").unwrap()),
        group_by_second: None,
        n: None,
        descending: false,
        scan_bound: 1_000,
        bucket: None,
        maintained: Some(SummaryDecl {
            audience: BTreeSet::from([RoleId::new("editor").unwrap()]),
            fan_out: None,
        }),
    };
    change(
        store,
        vec![
            SchemaChange::DefineQuery(QueryDef {
                id: QueryId::new("post_kept").unwrap(),
                object: ObjectTypeId::new("post").unwrap(),
                filter: None,
                params: Default::default(),
                order: vec![],
                limit: None,
                aggregates: Some(vec![by_status]),
                declared_fields: Some(vec![FieldId::new("status").unwrap()]),
                tree: None,
            }),
            policy(
                "authors_manage_schema",
                "author",
                Resource::Schema,
                Action::Manage,
                None,
            ),
        ],
    );
}

fn row(overview: &Json) -> &Json {
    overview["summaries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["aggregate"] == "by_status")
        .expect("the summary is listed")
}

const NAMED: fn() -> Json = || json!({ "query": "post_kept", "aggregate": "by_status" });

#[tokio::test]
async fn only_the_audience_sees_a_summary_and_may_recount_it() {
    let store = Arc::new(MemoryStore::new());
    let backend = start_on(store.clone()).await;
    define(&store);
    let editor = backend.login("ines").await;
    let author = backend.login("tomasz").await;

    let (status, seen) = backend
        .call(Some(&editor), "/internal/summaries/overview", json!({}))
        .await;
    assert_eq!(status, 200, "{seen}");
    assert_eq!(row(&seen)["ready"], true);
    assert!(row(&seen)["groups"].as_u64().unwrap() >= 2, "{seen}");

    // The author may change the schema but reads only some posts: the declaration, nothing more.
    let (status, hidden) = backend
        .call(Some(&author), "/internal/summaries/overview", json!({}))
        .await;
    assert_eq!(status, 200, "{hidden}");
    let r = row(&hidden);
    assert_eq!(r["audience"], json!(["editor"]));
    for field in ["ready", "held", "groups", "version"] {
        assert_eq!(r[field], Json::Null, "{field} is not shown: {r}");
    }
    let (status, refused) = backend
        .call(Some(&author), "/internal/summaries/recount", NAMED())
        .await;
    assert_eq!(status, 403, "{refused}");

    let (status, recount) = backend
        .call(Some(&editor), "/internal/summaries/recount", NAMED())
        .await;
    assert_eq!(status, 200, "{recount}");
    assert_eq!(recount["equal"], true, "{recount}");
    assert_eq!(recount["independent"], 0, "{recount}");

    // A condition on the editors' reads makes the audience ineligible: nobody recounts it.
    change(
        &store,
        vec![policy(
            "editors_run_posts",
            "editor",
            Resource::Object(ObjectTypeId::new("post").unwrap()),
            Action::Read,
            Some(Expr::Cmp(
                CmpOp::Eq,
                Box::new(Expr::Var(Scope::Record, "status".into())),
                Box::new(Expr::Lit(Value::Str("published".into()))),
            )),
        )],
    );
    let (status, refused) = backend
        .call(Some(&editor), "/internal/summaries/recount", NAMED())
        .await;
    assert_eq!(status, 403, "{refused}");
}

/// The system holds no role of the audience: the Reports routes answer it from the records, show it
/// no state of the summary and refuse it a recount.
#[tokio::test]
async fn the_system_is_answered_from_the_records() {
    let store = Arc::new(MemoryStore::new());
    let backend = start_on(store.clone()).await;
    define(&store);
    let editor = backend.login("ines").await;
    let (status, kept) = backend
        .call(Some(&editor), "/internal/summaries/run", NAMED())
        .await;
    assert_eq!(status, 200, "{kept}");
    assert_eq!(kept["result"]["maintained"], true, "the editor: {kept}");
    // The editor is in the audience, so the plan carries explain-query's chosen plan (ST-4).
    let planner = |plan: &Json| -> Vec<String> {
        plan.as_array()
            .into_iter()
            .flatten()
            .filter_map(|line| line.as_str())
            .filter(|line| line.starts_with("planner: "))
            .map(str::to_string)
            .collect()
    };
    let chosen = planner(&kept["plan"]);
    assert_eq!(chosen.len(), 1, "{kept}");
    assert!(chosen[0].contains("estimate"), "{chosen:?}");

    let app = strata_backend::app::App::new(config("127.0.0.1:0".parse().unwrap()), store);
    let system = strata_backend::auth::Identity {
        tenant: TenantId::new(SITE).unwrap(),
        principal: Principal::System,
        session: None,
        state: strata_protocol::ws::SessionState::Anonymous,
        correlation: "t-reports-system".into(),
        verified_address: None,
        idempotency_key: None,
        agent: None,
    };
    let named = strata_backend::reports::Named {
        query: "post_kept".into(),
        aggregate: "by_status".into(),
    };
    let ran = strata_backend::reports::run(&app, &system, &named).expect("answered");
    assert_ne!(
        ran["result"]["maintained"], true,
        "not from the summary: {ran}"
    );
    assert_eq!(ran["ok"], true, "{ran}");
    assert!(
        planner(&ran["plan"]).is_empty(),
        "no planner statement outside the audience: {ran}"
    );
    assert_ne!(
        ran["result"]["groups"], kept["result"]["groups"],
        "the system reads no post through a policy, unlike the editor: {ran}"
    );
    let seen = strata_backend::reports::overview(&app, &system).expect("the overview");
    let r = row(&seen);
    assert_eq!(r["sees"], false, "{r}");
    assert_eq!(r["ready"], Json::Null, "{r}");
    let refused = strata_backend::reports::recount(&app, &system, &named)
        .expect_err("the system may not recount");
    assert_eq!(refused.0.code, strata_protocol::api::ErrorCode::Forbidden);
}
