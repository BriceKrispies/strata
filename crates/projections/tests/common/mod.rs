//! A notes tenant in a memory store, driven through the kernel, with the projections beside it.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::Arc;
use strata_kernel::testkit::*;
use strata_kernel::*;
use strata_projections::projection::{IndexSpec, ProjectionDef};
use strata_projections::typed::{Row, Shape};
use strata_projections::{Mode, ProjectionDb};
use strata_storage_api::memory::MemoryStore;
use strata_storage_api::{Commit, JournalEntry, Receipt, SeededNonces, Store};

pub const T: &str = "alpha";

pub struct Fixture {
    pub store: MemoryStore,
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
        let store = MemoryStore::with_nonces(Arc::new(SeededNonces::new(7)));
        let mut f = Fixture {
            store,
            db,
            now: 10_000,
        };
        let owner_id = principal_id(&format!("{T}:owner"));
        f.step_as(
            Principal::System,
            Intent::CreateTenant {
                name: T.into(),
                owner: owner_id,
            },
        );
        f.step_as(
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
            f.step_as(
                owner(),
                Intent::AssignRole {
                    principal: principal_id(&format!("{T}:{name}")),
                    role: role(r),
                },
            );
        }
        f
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
        let loaded = self.store.load_complete_at(&tenant()).expect("load");
        let context = ctx(T, who, self.now);
        let decided = transition(&loaded.state, &intent, &context)?;
        let commit = Commit::of(&intent, &context, &decided, loaded.generation);
        let receipt = self.store.commit(&commit).expect("commit");
        self.db.apply_commit(&commit, &receipt).expect("apply");
        Ok((commit, receipt, decided))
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
        let loaded = self.store.load_at(&tenant(), &[]).expect("load");
        let t = loaded.state.tenant.expect("tenant");
        let intent = Intent::ChangeSchema {
            changes: vec![],
            expected_version: None,
            existing: ExistingData::Reject,
        };
        self.now += 1;
        let context = ctx(T, owner(), self.now);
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
        let receipt = self.store.commit(&commit).expect("put schema");
        self.db.apply_commit(&commit, &receipt).expect("apply");
    }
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
