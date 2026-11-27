//! A notes tenant in a memory store, driven through the kernel, with the projections beside it.

#![allow(dead_code)]

pub mod hooked;

use hooked::Hooked;
use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::projection::{IndexSpec, ProjectionDef};
use strata_projections::typed::{Row, Shape};
use strata_projections::{Mode, ProjectionDb};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::sealed::CipherSession;
use strata_storage_api::{Commit, JournalEntry, Receipt, SeededNonces, Store, StoreResult};

pub const T: &str = "alpha";

pub struct Fixture {
    /// A memory store behind a hook a test may set.
    pub store: Hooked,
    pub db: ProjectionDb,
    pub now: i64,
}

pub fn tenant() -> TenantId {
    tenant_id(T)
}

pub fn editor() -> Principal {
    user(&format!("{T}:editor"))
}

pub fn owner() -> Principal {
    user(&format!("{T}:owner"))
}

impl Fixture {
    /// The notes tenant with its members and no records; no projection defined.
    pub fn new() -> Fixture {
        Self::with_db(ProjectionDb::in_memory(tenant()).expect("projection db"))
    }

    pub fn with_db(db: ProjectionDb) -> Fixture {
        let store = Hooked::new(Arc::new(MemoryStore::with_nonces(Arc::new(
            SeededNonces::new(7),
        ))));
        let mut now = 10_000;
        setup_tenant(&store, &db, &mut now);
        Fixture { store, db, now }
    }

    /// Decide `intent` as `who` against the whole tenant, commit it, and apply it to the
    /// in-commit projections. Panics if refused.
    pub fn step_as(&mut self, who: Principal, intent: Intent) -> (Commit, Receipt, Transition) {
        self.try_step(who, intent).expect("accepted")
    }

    pub fn try_step(
        &mut self,
        who: Principal,
        intent: Intent,
    ) -> Result<(Commit, Receipt, Transition), DomainError> {
        self.now += 1;
        step_into(&self.store, &self.db, self.now, who, intent)
    }

    /// Commit without applying to the projections: a crash between the store's commit and the
    /// projection's.
    pub fn step_unapplied(&mut self, who: Principal, intent: Intent) -> Receipt {
        self.now += 1;
        let loaded = self.store.load_complete_at(&tenant()).expect("load");
        let context = ctx(T, who, self.now);
        let decided = transition(&loaded.state, &intent, &context).expect("accepted");
        let commit = Commit::of(&intent, &context, &decided, loaded.generation);
        self.store.commit(&commit).expect("commit")
    }

    pub fn person(&mut self, name: &str) -> RecordId {
        let (_, _, t) = self.step_as(
            editor(),
            Intent::CreateRecord {
                object: object("person"),
                fields: BTreeMap::from([(field("name"), text(name))]),
            },
        );
        created_id(&t)
    }

    /// A note with a rank, an author and a publication time.
    pub fn note(
        &mut self,
        slug: &str,
        rank: i64,
        author: Option<RecordId>,
        at: Option<i64>,
    ) -> RecordId {
        let mut fields = BTreeMap::from([
            (field("title"), text(slug)),
            (field("slug"), text(slug)),
            (field("rank"), Value::Int(rank)),
        ]);
        if let Some(a) = author {
            fields.insert(field("author"), Value::Ref(a));
        }
        if let Some(at) = at {
            fields.insert(field("published_at"), Value::Time(at));
        }
        if self.state().schema.objects[&object("note")]
            .fields
            .contains_key(&field("secret"))
        {
            fields.insert(field("secret"), Value::Str(format!("s{rank}")));
        }
        let (_, _, t) = self.step_as(
            editor(),
            Intent::CreateRecord {
                object: object("note"),
                fields,
            },
        );
        created_id(&t)
    }

    pub fn update_rank(&mut self, id: RecordId, rank: i64) {
        let version = self.record("note", id).version;
        self.step_as(
            editor(),
            Intent::UpdateRecord {
                object: object("note"),
                id,
                expected_version: Some(version),
                fields: BTreeMap::from([(field("rank"), Value::Int(rank))]),
            },
        );
    }

    pub fn delete(&mut self, object_name: &str, id: RecordId) {
        let version = self.record(object_name, id).version;
        self.step_as(
            editor(),
            Intent::DeleteRecord {
                object: object(object_name),
                id,
                expected_version: Some(version),
            },
        );
    }

    pub fn record(&self, object_name: &str, id: RecordId) -> Arc<Record> {
        let s = self.store.load_complete(&tenant()).expect("load");
        s.tenant.expect("tenant").records[&object(object_name)][&id].clone()
    }

    pub fn state(&self) -> Arc<TenantState> {
        self.store
            .load_complete(&tenant())
            .expect("load")
            .tenant
            .expect("tenant")
    }

    /// The typed mapping of every record of a type now (SCL-031's right-hand side).
    pub fn expected(&self, object_name: &str) -> Vec<Row> {
        let state = self.state();
        let shape = Shape::of(&state.schema.objects[&object(object_name)]);
        state
            .records
            .get(&object(object_name))
            .map(|m| m.values().map(|r| shape.row(r)).collect())
            .unwrap_or_default()
    }

    pub fn define(&self, name: &str, object_name: &str, mode: Mode) {
        self.db
            .define(&ProjectionDef {
                name: name.into(),
                object: object(object_name),
                mode,
                indexes: vec![IndexSpec {
                    fields: vec!["author".into(), "rank".into()],
                }]
                .into_iter()
                .filter(|_| object_name == "note")
                .collect(),
            })
            .expect("define");
    }

    /// Define, build and ready a projection.
    pub fn ready(&self, name: &str, object_name: &str, mode: Mode) {
        self.define(name, object_name, mode);
        self.db
            .begin_build(&self.store, name, self.now)
            .expect("begin");
        let p = self
            .db
            .build_to_ready(&self.store, name, self.now, 10_000)
            .expect("build");
        assert!(
            matches!(
                p,
                strata_projections::projection::BuildProgress::Ready { .. }
            ),
            "{p:?}"
        );
    }

    /// Put a schema into the store directly, as the kernel's own erasure tests do for the
    /// declarations a schema change cannot make.
    pub fn put_schema(&mut self, schema: TenantSchema) {
        self.now += 1;
        put_schema_into(&self.store, &self.db, self.now, schema);
    }
}

/// Decide `intent` as `who` against the whole tenant in `store`, commit it, and apply it to `db`.
pub fn step_into(
    store: &dyn Store,
    db: &ProjectionDb,
    now: i64,
    who: Principal,
    intent: Intent,
) -> Result<(Commit, Receipt, Transition), DomainError> {
    let loaded = store.load_complete_at(&tenant()).expect("load");
    let context = ctx(T, who, now);
    let decided = transition(&loaded.state, &intent, &context)?;
    let commit = Commit::of(&intent, &context, &decided, loaded.generation);
    let receipt = store.commit(&commit).expect("commit");
    db.apply_commit(&commit, &receipt).expect("apply");
    Ok((commit, receipt, decided))
}

/// The notes tenant with its members, in `store`.
pub fn setup_tenant(store: &dyn Store, db: &ProjectionDb, now: &mut i64) {
    let mut step = |who: Principal, intent: Intent| {
        *now += 1;
        step_into(store, db, *now, who, intent).expect("accepted");
    };
    step(
        Principal::System,
        Intent::CreateTenant {
            name: T.into(),
            owner: principal_id(&format!("{T}:owner")),
        },
    );
    step(
        owner(),
        Intent::ChangeSchema {
            changes: notes_schema(),
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    for (name, r) in [
        ("editor", "editor"),
        ("writer1", "writer"),
        ("writer2", "writer"),
    ] {
        step(
            owner(),
            Intent::AssignRole {
                principal: principal_id(&format!("{T}:{name}")),
                role: role(r),
            },
        );
    }
}

/// [`Fixture::put_schema`] for any store.
pub fn put_schema_into(store: &dyn Store, db: &ProjectionDb, now: i64, schema: TenantSchema) {
    let loaded = store.load_at(&tenant(), &[]).expect("load");
    let t = loaded.state.tenant.expect("tenant");
    let intent = Intent::ChangeSchema {
        changes: vec![],
        expected_version: None,
        existing: ExistingData::Reject,
    };
    let context = ctx(T, owner(), now);
    let delta = StateDelta {
        tenant: tenant(),
        base_revision: Some(t.revision),
        new_revision: StateRevision(t.revision.0 + 1),
        next_record: t.next_record,
        event_seq: t.event_seq,
        ops: vec![DeltaOp::PutSchema(Arc::new(schema))],
    };
    let commit = Commit {
        journal: JournalEntry {
            tenant: tenant(),
            base_revision: delta.base_revision,
            revision: delta.new_revision,
            kernel_version: KERNEL_VERSION.into(),
            intent,
            context,
            delta_hash: canon::hash_of(&delta),
            events_hash: canon::hash_of(&Vec::<DomainEvent>::new()),
        },
        delta,
        events: vec![],
        revoke_sessions: vec![],
        idempotency: None,
        jobs: vec![],
        exceptions: vec![],
        audit: vec![],
        expected_generation: loaded.generation,
    };
    let receipt = store.commit(&commit).expect("put schema");
    db.apply_commit(&commit, &receipt).expect("apply");
}

pub fn created_id(t: &Transition) -> RecordId {
    t.events
        .iter()
        .find_map(|e| match &e.body {
            EventBody::RecordCreated { record } => Some(record.id),
            _ => None,
        })
        .expect("a record was created")
}

/// Subject keys for the feed tests, standing in for the key service. Not cryptography: a value
/// is masked with its key's byte, and a destroyed key opens nothing. As the sealed store does on
/// write, a test makes a subject's key ([`TestKeys::ensure`]) when it writes the subject's record.
#[derive(Default)]
pub struct TestKeys {
    live: BTreeMap<String, String>,
    secrets: BTreeMap<String, u8>,
    next: u8,
}

impl TestKeys {
    /// The subject's live key, made if it has none (again after a destruction).
    pub fn ensure(&mut self, subject: &str) -> String {
        if let Some(k) = self.live.get(subject) {
            return k.clone();
        }
        self.next = self.next.wrapping_add(1);
        let id = format!("k{}", self.next);
        self.secrets
            .insert(id.clone(), self.next.wrapping_mul(37) | 1);
        self.live.insert(subject.to_string(), id.clone());
        id
    }

    pub fn is_live(&self, subject: &str) -> bool {
        self.live.contains_key(subject)
    }

    /// Destroy the subject's key, as an erasure does.
    pub fn destroy(&mut self, subject: &str) {
        if let Some(k) = self.live.remove(subject) {
            self.secrets.remove(&k);
        }
    }

    fn mask(secret: u8, text: &str) -> Vec<u8> {
        text.bytes().map(|b| b ^ secret).collect()
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

impl CipherSession for TestKeys {
    fn seal_one(
        &mut self,
        subject: &PrincipalId,
        scope: &str,
        name: &str,
        plain: &str,
        _blinds: &str,
        create: bool,
    ) -> StoreResult<Option<(String, String)>> {
        let key = match self.live.get(subject.as_str()) {
            Some(k) => k.clone(),
            None if create => self.ensure(subject.as_str()),
            None => return Ok(None),
        };
        let secret = self.secrets[&key];
        let bound = format!("{scope}\0{name}\0{plain}");
        Ok(Some((key, hex(&Self::mask(secret, &bound)))))
    }

    fn open_one(
        &mut self,
        scope: &str,
        name: &str,
        key_id: &str,
        _blinds: &str,
        payload: &str,
    ) -> StoreResult<Option<String>> {
        let Some(secret) = self.secrets.get(key_id) else {
            return Ok(None);
        };
        let Some(bytes) = unhex(payload) else {
            return Ok(None);
        };
        let Ok(text) = String::from_utf8(bytes.iter().map(|b| b ^ secret).collect()) else {
            return Ok(None);
        };
        Ok(text
            .strip_prefix(&format!("{scope}\0{name}\0"))
            .map(|s| s.to_string()))
    }

    fn blind(
        &mut self,
        scope: &str,
        name: &str,
        plain: &str,
        _create: bool,
    ) -> StoreResult<Option<String>> {
        Ok(Some(
            canon::hash_bytes(format!("tenant-key\0{scope}\0{name}\0{plain}").as_bytes())[..16]
                .to_string(),
        ))
    }
}
/// Commit `count` notes in raw deltas of `batch`, with their events, as a bulk load would.
pub fn bulk_notes(f: &mut Fixture, count: u64, batch: u64) {
    bulk_notes_with(f, count, batch, true)
}

/// [`bulk_notes`], applying each commit to the projections only when `apply`.
pub fn bulk_notes_with(f: &mut Fixture, count: u64, batch: u64, apply: bool) {
    let mut done = 0;
    while done < count {
        let loaded = f.store.load_at(&tenant(), &[]).unwrap();
        let t = loaded.state.tenant.unwrap();
        let k = batch.min(count - done);
        f.now += 1;
        let mut ops = Vec::new();
        let mut events = Vec::new();
        for j in 0..k {
            let id = RecordId(t.next_record + j);
            let rec = Arc::new(Record {
                id,
                object: object("note"),
                version: 1,
                created_by: None,
                created_at: Timestamp(f.now),
                updated_at: Timestamp(f.now),
                fields: BTreeMap::from([
                    (field("title"), text("t")),
                    (field("slug"), Value::Str(format!("b{}", id.0))),
                    (field("rank"), Value::Int((id.0 % 97) as i64)),
                    (field("status"), text("draft")),
                ]),
            });
            ops.push(DeltaOp::PutRecord(rec.clone()));
            events.push(DomainEvent {
                tenant: tenant(),
                seq: t.event_seq + j + 1,
                revision: StateRevision(t.revision.0 + 1),
                at: Timestamp(f.now),
                principal: Principal::System,
                correlation: "bulk".into(),
                body: EventBody::RecordCreated { record: rec },
            });
        }
        let delta = StateDelta {
            tenant: tenant(),
            base_revision: Some(t.revision),
            new_revision: StateRevision(t.revision.0 + 1),
            next_record: t.next_record + k,
            event_seq: t.event_seq + k,
            ops,
        };
        let commit = Commit {
            journal: JournalEntry {
                tenant: tenant(),
                base_revision: delta.base_revision,
                revision: delta.new_revision,
                kernel_version: KERNEL_VERSION.into(),
                intent: Intent::ChangeSchema {
                    changes: vec![],
                    expected_version: None,
                    existing: ExistingData::Reject,
                },
                context: ctx(T, Principal::System, f.now),
                delta_hash: canon::hash_of(&delta),
                events_hash: canon::hash_of(&events),
            },
            delta,
            events,
            revoke_sessions: vec![],
            idempotency: None,
            jobs: vec![],
            exceptions: vec![],
            audit: vec![],
            expected_generation: loaded.generation,
        };
        let receipt = f.store.commit(&commit).unwrap();
        if apply {
            f.db.apply_commit(&commit, &receipt).unwrap();
        }
        done += k;
    }
}

pub const SYS: Principal = Principal::System;

/// The notes tenant with a `viewer` role that reads notes of rank 5 or more and people, a
/// `secret` field of notes only editors may read, and `alpha:viewer1` holding the role. Every
/// note written by [`Fixture::note`] gets the secret `s<rank>`.
pub fn viewer_fixture() -> Fixture {
    let mut f = Fixture::new();
    let viewer = role("viewer");
    let read = |id: &str, obj: &str, condition: Option<Expr>| {
        SchemaChange::DefinePolicy(PolicyDef {
            id: PolicyId::new(id).unwrap(),
            role: role("viewer"),
            resource: Resource::Object(object(obj)),
            actions: [Action::Read].into_iter().collect(),
            condition,
        })
    };
    let mut secret = field_def("secret", FieldType::Str, false);
    secret.read = Some(Expr::HasRole(role("editor")));
    f.step_as(
        owner(),
        Intent::ChangeSchema {
            changes: vec![
                SchemaChange::DefineRole(RoleDef {
                    id: viewer.clone(),
                    label: "Viewer".into(),
                }),
                SchemaChange::DefineField {
                    object: object("note"),
                    field: secret,
                },
                read(
                    "viewers_read_high",
                    "note",
                    Some(Expr::Cmp(
                        CmpOp::Ge,
                        Box::new(var(Scope::Record, "rank")),
                        Box::new(Expr::Lit(Value::Int(5))),
                    )),
                ),
                read("viewers_read_people", "person", None),
            ],
            expected_version: None,
            existing: ExistingData::Reject,
        },
    );
    f.step_as(
        owner(),
        Intent::AssignRole {
            principal: principal_id(&format!("{T}:viewer1")),
            role: viewer,
        },
    );
    f
}

/// [`TestKeys`] shared by a sealed store and the feed; each call takes the lock only briefly.
#[derive(Clone, Default)]
pub struct SharedKeys(pub std::sync::Arc<std::sync::Mutex<TestKeys>>);

impl CipherSession for SharedKeys {
    fn seal_one(
        &mut self,
        subject: &PrincipalId,
        scope: &str,
        name: &str,
        plain: &str,
        blinds: &str,
        create: bool,
    ) -> StoreResult<Option<(String, String)>> {
        let mut k = self.0.lock().unwrap();
        k.seal_one(subject, scope, name, plain, blinds, create)
    }

    fn open_one(
        &mut self,
        scope: &str,
        name: &str,
        key_id: &str,
        blinds: &str,
        payload: &str,
    ) -> StoreResult<Option<String>> {
        let mut k = self.0.lock().unwrap();
        k.open_one(scope, name, key_id, blinds, payload)
    }

    fn blind(
        &mut self,
        scope: &str,
        name: &str,
        plain: &str,
        create: bool,
    ) -> StoreResult<Option<String>> {
        let mut k = self.0.lock().unwrap();
        k.blind(scope, name, plain, create)
    }
}

impl strata_storage_api::sealed::FieldCipher for SharedKeys {
    fn session<'a>(
        &'a self,
        _store: &'a dyn Store,
        _tenant: &'a TenantId,
    ) -> Box<dyn CipherSession + 'a> {
        Box::new(self.clone())
    }
}
