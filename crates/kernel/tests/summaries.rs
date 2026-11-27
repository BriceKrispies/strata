//! Maintained summaries (D-8707, D-8708): a summary kept by the deltas of the commits equals the
//! recount over the records after any run of writes (SCL-022), on the served answer as well as on
//! the stored groups; a summary for an audience whose read policies or field rules have conditions
//! is refused (SCL-049) or, when a later change brings one in, dropped in that commit (SCL-029); a
//! stale delta leaves the summary not ready (SCL-024); deleting the minimum leaves the next one
//! (SCL-025); the fan-out cap of a roll-up is the only refusal a summary adds (SCL-023, SCL-027).

use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use strata_kernel::summary::{self, Recount};
use strata_kernel::summary_check::Verify;
use strata_kernel::testkit::*;
use strata_kernel::*;

fn owner() -> Principal {
    user("alpha:owner")
}
fn writer() -> Principal {
    user("alpha:writer1")
}

const DAY: i64 = 86_400_000;

fn agg(
    id: &str,
    kind: AggregateKind,
    measure: Option<&str>,
    groups: (Option<&str>, Option<&str>),
    bucket: Option<TimeBucketUnit>,
    maintained: Option<SummaryDecl>,
) -> AggregateDef {
    AggregateDef {
        id: AggregateId::new(id).unwrap(),
        kind,
        field: measure.map(field),
        group_by: groups.0.map(field),
        group_by_second: groups.1.map(field),
        n: None,
        descending: false,
        scan_bound: 10_000,
        bucket: bucket.map(|unit| TimeBucket {
            unit,
            offset_minutes: Some(60),
            week_start: Some(0),
        }),
        maintained,
    }
}

fn audience(roles: &[&str], fan_out: Option<u32>) -> Option<SummaryDecl> {
    Some(SummaryDecl {
        audience: roles.iter().map(|r| role(r)).collect(),
        fan_out,
    })
}

/// Each maintained aggregate of `report`, and its twin computed from the records.
fn pairs() -> Vec<(AggregateDef, AggregateDef)> {
    use AggregateKind::*;
    let shapes: Vec<(
        &str,
        AggregateKind,
        Option<&str>,
        (Option<&str>, Option<&str>),
        Option<TimeBucketUnit>,
    )> = vec![
        ("count_all", Count, None, (None, None), None),
        ("count_team", Count, None, (Some("team"), None), None),
        (
            "sum_team_kind",
            Sum,
            Some("amount"),
            (Some("team"), Some("kind")),
            None,
        ),
        ("avg_amount", Average, Some("amount"), (None, None), None),
        (
            "min_team",
            Minimum,
            Some("amount"),
            (Some("team"), None),
            None,
        ),
        ("max_amount", Maximum, Some("amount"), (None, None), None),
        (
            "sum_month",
            Sum,
            Some("amount"),
            (Some("at"), None),
            Some(TimeBucketUnit::Month),
        ),
        (
            "count_week",
            Count,
            None,
            (Some("at"), None),
            Some(TimeBucketUnit::Week),
        ),
        (
            "count_day",
            Count,
            None,
            (Some("at"), None),
            Some(TimeBucketUnit::Day),
        ),
    ];
    shapes
        .into_iter()
        .map(|(id, kind, measure, groups, bucket)| {
            (
                agg(
                    id,
                    kind,
                    measure,
                    groups,
                    bucket,
                    audience(&["writer"], None),
                ),
                agg(&format!("{id}_live"), kind, measure, groups, bucket, None),
            )
        })
        .collect()
}

/// The roll-up of amounts to the people a note names, at most two of them. A list group field is a
/// roll-up's alone, so it has no twin computed from the records.
fn rollup() -> AggregateDef {
    agg(
        "rollup",
        AggregateKind::Sum,
        Some("amount"),
        (Some("parents"), None),
        None,
        audience(&["writer"], Some(2)),
    )
}

fn report_query() -> QueryDef {
    let mut aggregates = Vec::new();
    for (kept, live) in pairs() {
        aggregates.push(kept);
        aggregates.push(live);
    }
    aggregates.push(rollup());
    QueryDef {
        id: QueryId::new("report").unwrap(),
        object: object("note"),
        // A filter on the record alone: notes with an amount of at least -1000.
        filter: Some(Expr::Or(vec![
            Expr::IsNull(Box::new(var(Scope::Record, "amount"))),
            Expr::Cmp(
                CmpOp::Ge,
                Box::new(var(Scope::Record, "amount")),
                Box::new(Expr::Lit(Value::Int(-1000))),
            ),
        ])),
        params: BTreeSet::new(),
        order: vec![],
        limit: None,
        aggregates: Some(aggregates),
        declared_fields: Some(
            ["team", "kind", "amount", "at", "parents"]
                .iter()
                .map(|f| field(f))
                .collect(),
        ),
        tree: None,
    }
}

fn fields_changes() -> Vec<SchemaChange> {
    vec![
        SchemaChange::DefineField {
            object: object("note"),
            field: field_def("team", FieldType::Str, false),
        },
        SchemaChange::DefineField {
            object: object("note"),
            field: field_def("kind", FieldType::Str, false),
        },
        SchemaChange::DefineField {
            object: object("note"),
            field: field_def("amount", FieldType::Int, false),
        },
        SchemaChange::DefineField {
            object: object("note"),
            field: field_def("at", FieldType::Time, false),
        },
        SchemaChange::DefineField {
            object: object("note"),
            field: field_def(
                "parents",
                FieldType::List(Box::new(FieldType::Ref {
                    target: object("person"),
                    on_delete: OnDelete::SetNull,
                })),
                false,
            ),
        },
    ]
}

fn change(world: &World, changes: Vec<SchemaChange>) -> Result<World, DomainError> {
    world
        .step(
            &Intent::ChangeSchema {
                changes,
                expected_version: None,
                existing: ExistingData::Reject,
            },
            &ctx("alpha", owner(), 3_000),
        )
        .map(|(w, _)| w)
}

/// The notes world with the fields and three people to roll up to.
fn fielded() -> (World, Vec<RecordId>) {
    let mut world = change(&notes_world(), fields_changes()).expect("fields");
    let mut people = Vec::new();
    for name in ["ann", "bo", "cy"] {
        let (next, done) = world
            .step(
                &Intent::CreateRecord {
                    object: object("person"),
                    fields: BTreeMap::from([(field("name"), text(name))]),
                },
                &ctx("alpha", owner(), 3_100),
            )
            .expect("person");
        world = next;
        let Output::Record { id, .. } = done.output else {
            panic!("a record")
        };
        people.push(id);
    }
    (world, people)
}

fn with_report(world: &World) -> World {
    change(world, vec![SchemaChange::DefineQuery(report_query())]).expect("report is accepted")
}

fn tenant(world: &World) -> Arc<TenantState> {
    world.tenants[&tenant_id("alpha")].clone()
}

fn request(name: &str) -> AggregateRequest {
    AggregateRequest {
        query: QueryId::new("report").unwrap(),
        aggregate: AggregateId::new(name).unwrap(),
        params: BTreeMap::new(),
        filter: BTreeMap::new(),
    }
}

fn run_as(world: &World, who: Principal, name: &str) -> Result<AggregateResult, DomainError> {
    aggregates::run(
        &world.state(&tenant_id("alpha")),
        &request(name),
        &ctx("alpha", who, 9_000),
    )
}

/// Every maintained summary equals its recount, and is served with the answer of its twin.
/// Every summary of `report` is ready and equals its recount.
fn check_held(world: &World) {
    let t = tenant(world);
    let mut kept: Vec<AggregateDef> = pairs().into_iter().map(|(k, _)| k).collect();
    kept.push(rollup());
    for agg in kept {
        let key = summary::key("report", agg.id.as_str());
        let held = &t.summaries.as_ref().expect("summaries")[&key];
        assert!(held.ready, "{key} is ready");
        let mut recount = Recount::new(&t.schema, &key).expect("declared");
        recount.add(
            t.records
                .get(&object("note"))
                .into_iter()
                .flat_map(|m| m.values()),
        );
        assert!(
            summary::same_groups(held, &recount.finish(t.schema.version)),
            "{key}"
        );
    }
}

fn check_all(world: &World) {
    let t = tenant(world);
    let roll = rollup();
    let mut checked: Vec<(AggregateDef, Option<AggregateDef>)> =
        pairs().into_iter().map(|(k, l)| (k, Some(l))).collect();
    checked.push((roll, None));
    for (kept, live) in checked {
        let key = summary::key("report", kept.id.as_str());
        let held = t
            .summaries
            .as_ref()
            .and_then(|s| s.get(&key))
            .unwrap_or_else(|| panic!("{key} is held"));
        assert!(held.ready, "{key} is ready");
        let mut recount = Recount::new(&t.schema, &key).expect("declared");
        recount.add(
            t.records
                .get(&object("note"))
                .into_iter()
                .flat_map(|m| m.values()),
        );
        let recounted = recount.finish(t.schema.version);
        assert!(
            summary::same_groups(held, &recounted),
            "{key} differs from its recount on {:?}",
            summary::differences(held, &recounted)
        );
        let mut verify = Verify::new(&t.schema, &key).expect("declared");
        verify.add(
            t.records
                .get(&object("note"))
                .into_iter()
                .flat_map(|m| m.values()),
        );
        assert_eq!(
            verify.compare(Some(held)),
            vec![],
            "{key}: the independent recount"
        );
        let Some(live) = live else { continue };
        for who in [writer(), owner()] {
            let served = run_as(world, who.clone(), kept.id.as_str());
            // The owner reads every note, as every reader of the audience does.
            let computed = run_as(world, owner(), live.id.as_str());
            match (served, computed) {
                (Ok(s), Ok(c)) => {
                    assert_eq!(s.maintained, Some(true), "{key} served from the summary");
                    assert_eq!(s.groups, c.groups, "{key} as {who:?}");
                }
                (Err(s), Err(c)) => assert_eq!(s.kind, c.kind, "{key}: the same refusal"),
                (s, c) => panic!("{key}: served {s:?} but computed {c:?}"),
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Op {
    Create {
        team: u8,
        kind: u8,
        amount: Option<i64>,
        at: i64,
        parents: Vec<u8>,
    },
    Update {
        pick: usize,
        amount: Option<i64>,
        team: u8,
        parents: Vec<u8>,
    },
    Delete {
        pick: usize,
    },
}

fn op() -> impl Strategy<Value = Op> {
    let amount = prop_oneof![
        3 => (-2000i64..2000).prop_map(Some),
        1 => Just(None),
        1 => prop_oneof![Just(Some(i64::MAX)), Just(Some(i64::MIN))],
    ];
    let parents = proptest::collection::vec(0u8..3, 0..3);
    prop_oneof![
        4 => (0u8..3, 0u8..2, amount.clone(), 0i64..(90 * DAY), parents.clone())
            .prop_map(|(team, kind, amount, at, parents)| Op::Create { team, kind, amount, at, parents }),
        2 => (0usize..64, amount, 0u8..3, parents)
            .prop_map(|(pick, amount, team, parents)| Op::Update { pick, amount, team, parents }),
        1 => (0usize..64).prop_map(|pick| Op::Delete { pick }),
    ]
}

fn note_fields(
    team: u8,
    amount: Option<i64>,
    parents: &[u8],
    people: &[RecordId],
) -> BTreeMap<FieldId, Value> {
    let mut fields = BTreeMap::from([
        (
            field("team"),
            text(["red", "blue", "green"][team as usize % 3]),
        ),
        (
            field("parents"),
            Value::List(
                parents
                    .iter()
                    .map(|p| Value::Ref(people[*p as usize % people.len()]))
                    .collect(),
            ),
        ),
    ]);
    fields.insert(field("amount"), amount.map_or(Value::Null, Value::Int));
    fields
}

fn apply(world: &World, people: &[RecordId], ops: &[Op]) -> World {
    let mut world = world.clone();
    let mut ids: Vec<RecordId> = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        let now = 5_000 + i as i64;
        let intent = match op {
            Op::Create {
                team,
                kind,
                amount,
                at,
                parents,
            } => {
                let mut fields = note_fields(*team, *amount, parents, people);
                fields.insert(field("title"), text(&format!("n{i}")));
                fields.insert(field("slug"), text(&format!("n{i}")));
                fields.insert(field("kind"), text(["a", "b"][*kind as usize]));
                fields.insert(field("at"), Value::Time(*at));
                if fields[&field("amount")].is_null() {
                    fields.remove(&field("amount"));
                }
                Intent::CreateRecord {
                    object: object("note"),
                    fields,
                }
            }
            Op::Update {
                pick,
                amount,
                team,
                parents,
            } if !ids.is_empty() => Intent::UpdateRecord {
                object: object("note"),
                id: ids[pick % ids.len()],
                fields: note_fields(*team, *amount, parents, people),
                expected_version: None,
            },
            Op::Delete { pick } if !ids.is_empty() => {
                let id = ids.remove(pick % ids.len());
                Intent::DeleteRecord {
                    object: object("note"),
                    id,
                    expected_version: None,
                }
            }
            _ => continue,
        };
        match world.step(&intent, &ctx("alpha", owner(), now)) {
            Ok((next, done)) => {
                world = next;
                if let Output::Record { id, .. } = done.output {
                    if matches!(op, Op::Create { .. }) {
                        ids.push(id);
                    }
                }
            }
            // A roll-up over the fan-out cap: the only refusal a summary adds.
            Err(error) => {
                assert!(
                    error
                        .evidence
                        .iter()
                        .any(|c| c.rule == summary::FAN_OUT_EXCEEDED),
                    "unexpected refusal {}",
                    error.describe()
                );
            }
        }
    }
    world
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// SCL-022: after any run of creates, updates and deletes, every maintained summary equals the
    /// aggregate recomputed without a bound, and serves the same answer as its twin computed from
    /// the records.
    #[test]
    fn summaries_equal_their_recount(ops in proptest::collection::vec(op(), 1..40)) {
        let (world, people) = fielded();
        let world = apply(&with_report(&world), &people, &ops);
        check_all(&world);
    }

    /// SCL-023: the decisions with the summaries declared are the decisions without them, except
    /// a refusal for the fan-out cap.
    #[test]
    fn summaries_change_no_decision(ops in proptest::collection::vec(op(), 1..30)) {
        let (plain, people) = fielded();
        let mut twin = report_query();
        twin.aggregates = Some(pairs().into_iter().map(|(_, live)| live).collect());
        let without = change(&plain, vec![SchemaChange::DefineQuery(twin)]).expect("twin");
        let with = with_report(&plain);
        let a = apply(&with, &people, &ops);
        let b = apply(&without, &people, &ops);
        let records = |w: &World| tenant(w).records.get(&object("note")).cloned().unwrap_or_default();
        let capped = ops.iter().any(|op| match op {
            Op::Create { parents, .. } | Op::Update { parents, .. } => {
                parents.iter().collect::<BTreeSet<_>>().len() > 2
            }
            Op::Delete { .. } => false,
        });
        if !capped {
            prop_assert_eq!(records(&a), records(&b));
        }
    }
}

#[test]
fn a_summary_declared_over_records_is_built_in_its_commit() {
    let (world, people) = fielded();
    let ops: Vec<Op> = (0..12)
        .map(|i| Op::Create {
            team: (i % 3) as u8,
            kind: (i % 2) as u8,
            amount: Some(i * 7 - 20),
            at: i * DAY * 5,
            parents: vec![(i % 3) as u8],
        })
        .collect();
    // Records first, then the summaries.
    let mut plain = report_query();
    plain.aggregates = Some(pairs().into_iter().map(|(_, live)| live).collect());
    let before = change(&world, vec![SchemaChange::DefineQuery(plain)]).expect("plain");
    let filled = apply(&before, &people, &ops);
    let declared =
        change(&filled, vec![SchemaChange::DefineQuery(report_query())]).expect("report");
    check_all(&declared);
}

fn refused(world: &World, query: QueryDef) -> String {
    let error = change(world, vec![SchemaChange::DefineQuery(query)]).expect_err("refused");
    assert!(
        error
            .evidence
            .iter()
            .any(|c| c.rule == summary::NOT_ELIGIBLE),
        "refused for eligibility: {}",
        error.describe()
    );
    error.describe()
}

fn one_maintained(decl: Option<SummaryDecl>, measure: &str) -> QueryDef {
    let mut q = report_query();
    q.aggregates = Some(vec![agg(
        "kept",
        AggregateKind::Sum,
        Some(measure),
        (None, None),
        None,
        decl,
    )]);
    q
}

/// SCL-049: the public role reads notes only where they are published, a condition: refused.
#[test]
fn a_summary_for_a_class_with_a_conditional_read_policy_is_refused() {
    let (world, _) = fielded();
    let why = refused(
        &world,
        one_maintained(audience(&["public"], None), "amount"),
    );
    assert!(why.contains("public_reads_published"), "{why}");
}

/// SCL-049: a measure whose read rule has a condition is refused, even for a class that reads the
/// records.
#[test]
fn a_summary_of_a_field_with_a_read_rule_is_refused() {
    let (world, _) = fielded();
    let world = change(
        &world,
        vec![SchemaChange::DefineField {
            object: object("note"),
            field: FieldDef {
                read: Some(Expr::HasRole(role("editor"))),
                ..field_def("secret", FieldType::Int, false)
            },
        }],
    )
    .expect("secret");
    let mut q = one_maintained(audience(&["writer"], None), "secret");
    q.declared_fields.as_mut().unwrap().push(field("secret"));
    let why = refused(&world, q);
    assert!(why.contains("secret"), "{why}");
}

/// A filter that names the reader or the clock is not decided on the record alone: refused.
#[test]
fn a_summary_whose_filter_names_the_reader_is_refused() {
    let (world, _) = fielded();
    let mut q = one_maintained(audience(&["writer"], None), "amount");
    q.filter = Some(eq(var(Scope::Record, "$created_by"), Expr::Principal));
    refused(&world, q.clone());
    q.filter = Some(Expr::Cmp(
        CmpOp::Lt,
        Box::new(var(Scope::Record, "at")),
        Box::new(Expr::Now),
    ));
    refused(&world, q);
}

/// A role that may not read every note (a stranger role with no policy) is refused.
#[test]
fn a_summary_for_a_role_that_cannot_read_the_type_is_refused() {
    let (world, _) = fielded();
    let world = change(
        &world,
        vec![SchemaChange::DefineRole(RoleDef {
            id: role("guest"),
            label: "Guest".into(),
        })],
    )
    .expect("guest");
    refused(&world, one_maintained(audience(&["guest"], None), "amount"));
}

/// SCL-029: a later policy with a condition for the audience drops the summary in the same commit,
/// and the aggregate is answered from the records again.
#[test]
fn a_conditional_policy_added_later_drops_the_summary() {
    let (world, people) = fielded();
    let world = apply(
        &with_report(&world),
        &people,
        &[Op::Create {
            team: 0,
            kind: 0,
            amount: Some(5),
            at: 0,
            parents: vec![],
        }],
    );
    assert!(tenant(&world).summaries.is_some());
    let world = change(
        &world,
        vec![SchemaChange::DefinePolicy(PolicyDef {
            id: PolicyId::new("writers_read_red").unwrap(),
            role: role("writer"),
            resource: Resource::Object(object("note")),
            actions: BTreeSet::from([Action::Read]),
            condition: Some(eq(var(Scope::Record, "team"), lit("red"))),
        })],
    )
    .expect("the policy change is accepted");
    assert!(tenant(&world).summaries.is_none(), "every summary dropped");
    let answer = run_as(&world, writer(), "count_all").expect("answered");
    assert_eq!(answer.maintained, None, "answered from the records");
    assert_eq!(answer.groups[0].value, Some(Value::Int(1)));
}

/// SCL-025: deleting the record that holds the minimum leaves the next minimum, from the counted
/// multiset, without a rescan.
#[test]
fn deleting_the_minimum_leaves_the_next() {
    let (world, people) = fielded();
    let ops: Vec<Op> = [9, 3, 7, 3]
        .iter()
        .map(|a| Op::Create {
            team: 0,
            kind: 0,
            amount: Some(*a),
            at: 0,
            parents: vec![],
        })
        .collect();
    let world = apply(&with_report(&world), &people, &ops);
    let min = |w: &World| {
        run_as(w, writer(), "min_team").unwrap().groups[0]
            .value
            .clone()
    };
    assert_eq!(min(&world), Some(Value::Int(3)));
    let notes: Vec<RecordId> = tenant(&world).records[&object("note")]
        .keys()
        .copied()
        .collect();
    let delete = |w: &World, id: RecordId| {
        w.step(
            &Intent::DeleteRecord {
                object: object("note"),
                id,
                expected_version: None,
            },
            &ctx("alpha", owner(), 8_000),
        )
        .unwrap()
        .0
    };
    let world = delete(&world, notes[1]);
    assert_eq!(min(&world), Some(Value::Int(3)), "the other 3 remains");
    let world = delete(&world, notes[3]);
    assert_eq!(min(&world), Some(Value::Int(7)));
    check_all(&world);
}

/// SCL-024: a change of groups computed under another schema version leaves the summary not ready,
/// and it is answered from the records until it is built again.
#[test]
fn a_stale_delta_leaves_the_summary_not_ready() {
    let (world, people) = fielded();
    let world = apply(
        &with_report(&world),
        &people,
        &[Op::Create {
            team: 0,
            kind: 0,
            amount: Some(5),
            at: 0,
            parents: vec![],
        }],
    );
    let t = tenant(&world);
    let key = summary::key("report", "count_all");
    let stale = StateDelta {
        tenant: t.id.clone(),
        base_revision: Some(t.revision),
        new_revision: StateRevision(t.revision.0 + 1),
        next_record: t.next_record,
        event_seq: t.event_seq,
        ops: vec![DeltaOp::Summary(SummaryDelta {
            summary: key.clone(),
            version: SchemaVersion(t.schema.version.0 - 1),
            change: SummaryChange::Groups(vec![SummaryGroup {
                key: vec![],
                count: 1,
                valued: 0,
                sum: "0".into(),
                values: vec![],
            }]),
        })],
    };
    let next = apply_delta(Some(&t), &stale).expect("applied");
    let held = &next.summaries.as_ref().unwrap()[&key];
    assert!(!held.ready);
    assert_eq!(
        held.groups.values().next().unwrap().count,
        1,
        "the change was dropped"
    );
    let mut tenants = world.tenants.clone();
    tenants.insert(t.id.clone(), Arc::new(next));
    let world = World { tenants };
    let answer = run_as(&world, writer(), "count_all").expect("answered");
    assert_eq!(answer.maintained, None);

    // The next schema change rebuilds it from the records.
    let world = change(
        &world,
        vec![SchemaChange::DefineRole(RoleDef {
            id: role("guest"),
            label: "Guest".into(),
        })],
    )
    .expect("an unrelated change");
    check_all(&world);
}

/// SCL-027: a record that counts toward more parents than the cap is refused; one within it counts
/// toward each.
#[test]
fn a_roll_up_over_its_fan_out_cap_is_refused() {
    let (world, people) = fielded();
    let world = with_report(&world);
    let create = |parents: Vec<Value>| Intent::CreateRecord {
        object: object("note"),
        fields: BTreeMap::from([
            (field("title"), text("t")),
            (field("slug"), text(&format!("s{}", parents.len()))),
            (field("amount"), Value::Int(10)),
            (field("parents"), Value::List(parents)),
        ]),
    };
    let three: Vec<Value> = people.iter().map(|p| Value::Ref(*p)).collect();
    let error = world
        .step(&create(three.clone()), &ctx("alpha", owner(), 6_000))
        .expect_err("over the cap");
    assert!(error
        .evidence
        .iter()
        .any(|c| c.rule == summary::FAN_OUT_EXCEEDED));
    let (world, _) = world
        .step(&create(three[..2].to_vec()), &ctx("alpha", owner(), 6_001))
        .expect("within the cap");
    let answer = run_as(&world, writer(), "rollup").unwrap();
    let sums: Vec<_> = answer
        .groups
        .iter()
        .map(|g| (g.key.clone(), g.value.clone()))
        .collect();
    assert_eq!(
        sums,
        vec![
            (Some(Value::Ref(people[0])), Some(Value::Int(10))),
            (Some(Value::Ref(people[1])), Some(Value::Int(10))),
        ]
    );
}

/// The reader must hold a role of the audience: the public is answered from the records.
#[test]
fn a_reader_outside_the_audience_is_answered_from_the_records() {
    let (world, people) = fielded();
    let world = apply(
        &with_report(&world),
        &people,
        &[Op::Create {
            team: 0,
            kind: 0,
            amount: Some(5),
            at: 0,
            parents: vec![],
        }],
    );
    let answer = run_as(&world, Principal::Anonymous, "count_all").expect("answered");
    assert_eq!(answer.maintained, None);
    assert_eq!(
        answer.groups[0].value,
        Some(Value::Int(0)),
        "the draft is hidden from the public"
    );
}

#[test]
fn buckets_start_at_the_local_day_week_and_month() {
    let bucket = |unit, offset| TimeBucket {
        unit,
        offset_minutes: Some(offset),
        week_start: Some(0),
    };
    // 2026-03-15T23:30Z is a Sunday.
    let t = 1_773_617_400_000;
    assert_eq!(
        summary::bucket_start(&bucket(TimeBucketUnit::Day, 0), t),
        1_773_532_800_000
    );
    // At UTC+1 it is already Monday the 16th.
    assert_eq!(
        summary::bucket_start(&bucket(TimeBucketUnit::Day, 60), t),
        1_773_615_600_000
    );
    assert_eq!(
        summary::bucket_start(&bucket(TimeBucketUnit::Week, 0), t),
        1_773_014_400_000
    );
    assert_eq!(
        summary::bucket_start(&bucket(TimeBucketUnit::Week, 60), t),
        1_773_615_600_000
    );
    assert_eq!(
        summary::bucket_start(&bucket(TimeBucketUnit::Month, 0), t),
        1_772_323_200_000
    );
    // Before the epoch.
    assert_eq!(
        summary::bucket_start(&bucket(TimeBucketUnit::Day, 0), -1),
        -DAY
    );
}

/// Put a change into the tenant's schema directly, as a fixture of data accepted earlier.
fn with_schema(world: &World, edit: impl FnOnce(&mut TenantSchema)) -> World {
    let alpha = tenant_id("alpha");
    let mut state = TenantState::clone(&world.tenants[&alpha]);
    let mut schema = TenantSchema::clone(&state.schema);
    edit(&mut schema);
    state.schema = Arc::new(schema);
    let mut tenants = world.tenants.clone();
    tenants.insert(alpha, Arc::new(state));
    World { tenants }
}

fn set_cap(schema: &mut TenantSchema, cap: u32) {
    let query = schema
        .queries
        .get_mut(&QueryId::new("report").unwrap())
        .unwrap();
    for agg in query.aggregates.as_mut().unwrap() {
        if agg.id.as_str() == "rollup" {
            agg.maintained.as_mut().unwrap().fan_out = Some(cap);
        }
    }
}

fn note_with_parents(parents: Vec<Value>, slug: &str) -> Intent {
    Intent::CreateRecord {
        object: object("note"),
        fields: BTreeMap::from([
            (field("title"), text("t")),
            (field("slug"), text(slug)),
            (field("amount"), Value::Int(10)),
            (field("parents"), Value::List(parents)),
        ]),
    }
}

/// SCL-027: lowering the cap below the fan-out of a record already counted is refused, so no record
/// is left that the cap would forbid writing again.
#[test]
fn lowering_the_fan_out_cap_below_a_record_is_refused() {
    let (world, people) = fielded();
    let world = with_report(&world);
    let two: Vec<Value> = people[..2].iter().map(|p| Value::Ref(*p)).collect();
    let (world, _) = world
        .step(
            &note_with_parents(two, "two"),
            &ctx("alpha", owner(), 6_000),
        )
        .expect("within the cap");
    let mut q = report_query();
    for agg in q.aggregates.as_mut().unwrap() {
        if agg.id.as_str() == "rollup" {
            agg.maintained.as_mut().unwrap().fan_out = Some(1);
        }
    }
    let error = change(&world, vec![SchemaChange::DefineQuery(q)]).expect_err("refused");
    assert!(
        error
            .evidence
            .iter()
            .any(|c| c.rule == summary::FAN_OUT_EXCEEDED),
        "{}",
        error.describe()
    );
}

/// SCL-023: a record over the cap (accepted under a wider one) can still be updated without raising
/// its fan-out, and erased; only a write that raises it is refused.
#[test]
fn a_record_over_the_cap_can_be_updated_and_erased() {
    let (world, people) = fielded();
    let world = with_schema(&with_report(&world), |schema| {
        set_cap(schema, 3);
        let note = schema.objects.get_mut(&object("note")).unwrap();
        note.retention = Some(RetentionRule {
            days: 30,
            from: RetentionStart::Created,
        });
        let mut mood = field_def("mood", FieldType::Str, false);
        mood.personal = Some(PersonalDeclaration {
            kind: PersonalKind::FreeText,
            subject: DataSubject::Creator,
            searchable: false,
        });
        note.fields.insert(field("mood"), mood);
    });
    let three: Vec<Value> = people.iter().map(|p| Value::Ref(*p)).collect();
    let mut create = note_with_parents(three.clone(), "three");
    if let Intent::CreateRecord { fields, .. } = &mut create {
        fields.insert(field("mood"), text("glum"));
    }
    let (world, done) = world
        .step(&create, &ctx("alpha", writer(), 6_000))
        .expect("within a cap of three");
    let Output::Record { id, .. } = done.output else {
        panic!("a record")
    };
    let world = with_schema(&world, |schema| set_cap(schema, 2));
    let (world, _) = world
        .step(
            &Intent::UpdateRecord {
                object: object("note"),
                id,
                fields: BTreeMap::from([(field("amount"), Value::Int(11))]),
                expected_version: None,
            },
            &ctx("alpha", owner(), 6_100),
        )
        .expect("an update that keeps the fan-out");
    let (world, _) = world
        .step(
            &Intent::EraseSubject {
                subject: principal_id("alpha:writer1"),
                resume_object: None,
                resume_after: None,
                held_objects: Vec::new(),
                addressed_invitations: Vec::new(),
            },
            &ctx("alpha", owner(), 6_200),
        )
        .expect("the erasure is not blocked by the cap");
    let note = &tenant(&world).records[&object("note")][&id];
    assert!(note.get(&field("mood")).is_null(), "the mood was erased");
    // A new record over the cap is still refused.
    let error = world
        .step(
            &note_with_parents(three, "four"),
            &ctx("alpha", owner(), 6_300),
        )
        .expect_err("over the cap");
    assert!(error
        .evidence
        .iter()
        .any(|c| c.rule == summary::FAN_OUT_EXCEEDED));
    // The erased subject lost its role, so the held groups are checked, not the served answer.
    check_held(&world);
}

/// A group key or a minimum or maximum of a personal field is refused, with the reason; a sum of
/// one is kept (erasure subtracts it). Marking a grouped field personal later drops the summary.
#[test]
fn a_summary_keeping_a_personal_value_is_refused() {
    let (world, _) = fielded();
    // A type with a personal field declares retention, which a schema change cannot.
    let world = with_schema(&world, |s| {
        s.objects.get_mut(&object("note")).unwrap().retention = Some(RetentionRule {
            days: 30,
            from: RetentionStart::Created,
        });
    });
    let personal = |schema: &mut TenantSchema, name: &str| {
        let note = schema.objects.get_mut(&object("note")).unwrap();
        note.fields.get_mut(&field(name)).unwrap().personal = Some(PersonalDeclaration {
            kind: PersonalKind::Financial,
            subject: DataSubject::Creator,
            searchable: false,
        });
    };
    let marked = with_schema(&world, |s| {
        personal(s, "team");
        personal(s, "amount");
    });
    let mut grouped = report_query();
    grouped.aggregates = Some(vec![agg(
        "by_team",
        AggregateKind::Count,
        None,
        (Some("team"), None),
        None,
        audience(&["writer"], None),
    )]);
    let why = refused(&marked, grouped.clone());
    assert!(why.contains("team is personal"), "{why}");
    let mut least = report_query();
    least.aggregates = Some(vec![agg(
        "least",
        AggregateKind::Minimum,
        Some("amount"),
        (None, None),
        None,
        audience(&["writer"], None),
    )]);
    let why = refused(&marked, least);
    assert!(why.contains("amount is personal"), "{why}");
    change(
        &marked,
        vec![SchemaChange::DefineQuery(one_maintained(
            audience(&["writer"], None),
            "amount",
        ))],
    )
    .expect("a sum of a personal field is kept");

    // Declared while plain, then the field is marked personal: the summary is dropped.
    let declared = change(&world, vec![SchemaChange::DefineQuery(grouped)]).expect("plain");
    assert!(tenant(&declared).summaries.is_some());
    let mut team = tenant(&declared).schema.objects[&object("note")].fields[&field("team")].clone();
    team.personal = Some(PersonalDeclaration {
        kind: PersonalKind::Financial,
        subject: DataSubject::Creator,
        searchable: false,
    });
    let after = change(
        &declared,
        vec![SchemaChange::DefineField {
            object: object("note"),
            field: team,
        }],
    )
    .expect("the field change is accepted");
    assert!(tenant(&after).summaries.is_none(), "the summary is dropped");
}

/// The Verify recount derives keys apart from `maintain`. A summary kept under a planted key bug (a
/// record on the last local day of a month counted in the next month) agrees with a recount built on
/// the same keys, as the old shared path would, but not with Verify.
#[test]
fn the_verify_recount_catches_a_planted_key_derivation_bug() {
    let (world, people) = fielded();
    let bucket = TimeBucket {
        unit: TimeBucketUnit::Month,
        offset_minutes: Some(60),
        week_start: Some(0),
    };
    // Noon on the last day of a month, the first of the next, and mid-month.
    let feb = summary::bucket_start(&bucket, 40 * DAY);
    let times = [feb - DAY / 2, feb + DAY / 2, feb + 14 * DAY, feb - 10 * DAY];
    let ops: Vec<Op> = times
        .iter()
        .enumerate()
        .map(|(i, at)| Op::Create {
            team: 0,
            kind: 0,
            amount: Some(10 + i as i64),
            at: *at,
            parents: vec![],
        })
        .collect();
    let world = apply(&with_report(&world), &people, &ops);
    let t = tenant(&world);
    let key = summary::key("report", "sum_month");
    let held = t.summaries.as_ref().unwrap()[&key].clone();
    let notes: Vec<Arc<Record>> = t.records[&object("note")].values().cloned().collect();
    let verify = |state: &SummaryState| {
        let mut v = Verify::new(&t.schema, &key).unwrap();
        v.add(notes.iter());
        v.compare(Some(state))
    };
    assert_eq!(verify(&held), vec![], "the summary as maintained");

    let buggy_key = |at: i64| {
        let next = summary::bucket_start(&bucket, at + DAY);
        if next != summary::bucket_start(&bucket, at) {
            next
        } else {
            summary::bucket_start(&bucket, at)
        }
    };
    let planted = |records: &[Arc<Record>]| {
        let mut state = SummaryState {
            version: held.version,
            ready: true,
            groups: BTreeMap::new(),
        };
        let changes: Vec<SummaryGroup> = records
            .iter()
            .map(|r| {
                let Value::Time(at) = r.get(&field("at")).clone() else {
                    panic!("a time")
                };
                let Value::Int(amount) = r.get(&field("amount")).clone() else {
                    panic!("an amount")
                };
                SummaryGroup {
                    key: vec![Value::Time(buggy_key(at))],
                    count: 1,
                    valued: 1,
                    sum: amount.to_string(),
                    values: vec![],
                }
            })
            .collect();
        summary::merge(&mut state, &changes);
        state
    };
    let kept = planted(&notes);
    let shared = planted(&notes);
    assert!(
        summary::same_groups(&kept, &shared),
        "a shared path agrees with itself"
    );
    assert!(
        !verify(&kept).is_empty(),
        "the independent recount finds the bug"
    );
}
