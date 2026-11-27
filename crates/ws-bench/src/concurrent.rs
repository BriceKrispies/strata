//! Writers on real threads at once (ST-4): each writer creates records of one object type in one
//! tenant, every type with a unique field so that a writer's decision reads its own type. Writers
//! of different types never retry; writers of one type may (SCL-017).

use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Barrier;
use std::time::Instant;
use strata_kernel::testkit::{ctx, field, field_def, object, role, tenant_id, text, user};
use strata_kernel::{
    Action, ExistingData, FieldDef, FieldType, Intent, PolicyDef, PolicyId, Principal, Resource,
    RoleDef, SchemaChange,
};
use strata_storage_api::{execute, Store};

/// What the concurrent writers did.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ConcurrentReport {
    pub writers: usize,
    /// Object types written: writer `i` writes type `i % types`.
    pub types: usize,
    pub commits: u64,
    /// Decisions made again after a conflict (`Executed::conflicts`).
    pub retries: u64,
    /// Commits the store decided again on its counters (`Executed::rebased`).
    pub rebased: u64,
    /// Writers' commits refused for good.
    pub failed: u64,
    pub wall_ms: f64,
}

const TENANT: &str = "concurrent";

fn schema(types: usize) -> Vec<SchemaChange> {
    let mut changes = vec![SchemaChange::DefineRole(RoleDef {
        id: role("writer"),
        label: "Writer".into(),
    })];
    for t in 0..types {
        let name = format!("kind{t}");
        changes.push(SchemaChange::DefineObject {
            id: object(&name),
            label: name.clone(),
        });
        changes.push(SchemaChange::DefineField {
            object: object(&name),
            field: FieldDef {
                unique: true,
                ..field_def("code", FieldType::Str, true)
            },
        });
        changes.push(SchemaChange::DefinePolicy(PolicyDef {
            id: PolicyId::new(format!("writers_{name}")).expect("policy id"),
            role: role("writer"),
            resource: Resource::Object(object(&name)),
            actions: [Action::Read, Action::Create].into_iter().collect(),
            condition: None,
        }));
    }
    changes
}

/// Create the tenant and run `writers` threads of `each` creates, started together.
pub fn writers(
    store: &dyn Store,
    writers: usize,
    types: usize,
    each: usize,
) -> Result<ConcurrentReport, String> {
    let types = types.max(1);
    let tenant = tenant_id(TENANT);
    let owner = strata_kernel::testkit::principal_id(&format!("{TENANT}:owner"));
    let setup = [
        (
            Principal::System,
            Intent::CreateTenant {
                name: TENANT.into(),
                owner: owner.clone(),
            },
        ),
        (
            Principal::User(owner.clone()),
            Intent::ChangeSchema {
                changes: schema(types),
                expected_version: None,
                existing: ExistingData::Reject,
            },
        ),
    ];
    let mut now = 1;
    if store
        .load(&tenant, &[])
        .map_err(|e| e.to_string())?
        .tenant
        .is_none()
    {
        for (principal, intent) in setup {
            now += 1;
            execute(store, &intent, &ctx(TENANT, principal, now))
                .map_err(|e| format!("setup: {e}"))?;
        }
    }
    for w in 0..writers {
        now += 1;
        let intent = Intent::AssignRole {
            principal: strata_kernel::testkit::principal_id(&format!("{TENANT}:w{w}")),
            role: role("writer"),
        };
        execute(
            store,
            &intent,
            &ctx(TENANT, Principal::User(owner.clone()), now),
        )
        .map_err(|e| format!("setup: {e}"))?;
    }
    let barrier = Barrier::new(writers);
    let started = Instant::now();
    let outcomes: Vec<(u64, u64, u64, u64)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..writers)
            .map(|w| {
                let barrier = &barrier;
                s.spawn(move || {
                    barrier.wait();
                    let mut totals = (0, 0, 0, 0);
                    for j in 0..each {
                        let intent = Intent::CreateRecord {
                            object: object(&format!("kind{}", w % types)),
                            fields: BTreeMap::from([(field("code"), text(&format!("w{w}-{j}")))]),
                        };
                        let at = 1_000 + (w * each + j) as i64;
                        match execute(
                            store,
                            &intent,
                            &ctx(TENANT, user(&format!("{TENANT}:w{w}")), at),
                        ) {
                            Ok(done) => {
                                totals.0 += 1;
                                totals.1 += done.conflicts as u64;
                                totals.2 += done.rebased as u64;
                            }
                            Err(_) => totals.3 += 1,
                        }
                    }
                    totals
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut report = ConcurrentReport {
        writers,
        types,
        wall_ms: started.elapsed().as_secs_f64() * 1e3,
        ..ConcurrentReport::default()
    };
    for (commits, retries, rebased, failed) in outcomes {
        report.commits += commits;
        report.retries += retries;
        report.rebased += rebased;
        report.failed += failed;
    }
    Ok(report)
}
