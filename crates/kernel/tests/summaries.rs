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

/// The offset and week start of the report's time buckets.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    offset: Option<i64>,
    week: Option<u32>,
}

const SHAPE: Shape = Shape {
    offset: Some(60),
    week: Some(0),
};

fn agg(
    id: &str,
    kind: AggregateKind,
    measure: Option<&str>,
    groups: (Option<&str>, Option<&str>),
    bucket: Option<TimeBucketUnit>,
    maintained: Option<SummaryDecl>,
) -> AggregateDef {
    agg_in(SHAPE, id, kind, measure, groups, bucket, maintained)
}

fn agg_in(
    shape: Shape,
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
            offset_minutes: shape.offset,
            week_start: shape.week,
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
    pairs_in(SHAPE)
}

fn pairs_in(shape: Shape) -> Vec<(AggregateDef, AggregateDef)> {
    use AggregateKind::*;
    let shapes: Vec<(
        &str,
        AggregateKind,
        Option<&str>,
        (Option<&str>, Option<&str>),
        Option<TimeBucketUnit>,
    )> = vec![
        ("count_all", Count, None, (None, None), None),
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
        // A sum of a personal field by team: erasure takes the blanked values out. (A query holds
        // at most 20 aggregates, so it stands in for a count by team.)
        ("sum_tip", Sum, Some("tip"), (Some("team"), None), None),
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
                agg_in(
                    shape,
                    id,
                    kind,
                    measure,
                    groups,
                    bucket,
                    audience(&["writer"], None),
                ),
                agg_in(
                    shape,
                    &format!("{id}_live"),
                    kind,
                    measure,
                    groups,
                    bucket,
                    None,
                ),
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
    report_query_in(SHAPE, true)
}

/// The report with buckets of `shape`: its summaries and their twins, or the twins alone.
fn report_query_in(shape: Shape, maintained: bool) -> QueryDef {
    let mut aggregates = Vec::new();
    for (kept, live) in pairs_in(shape) {
        if maintained {
            aggregates.push(kept);
        }
        aggregates.push(live);
    }
    if maintained {
        aggregates.push(rollup());
    }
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
            ["team", "kind", "amount", "at", "parents", "tip"]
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
            field: field_def("tip", FieldType::Int, false),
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

/// The notes world with the fields and three people to roll up to. The tip is personal to the
/// note's creator; a type with a personal field declares retention, which a schema change cannot.
fn fielded() -> (World, Vec<RecordId>) {
    let world = change(&notes_world(), fields_changes()).expect("fields");
    let mut world = with_schema(&world, |schema| {
        let note = schema.objects.get_mut(&object("note")).unwrap();
        note.retention = Some(RetentionRule {
            days: 30,
            from: RetentionStart::Created,
        });
        note.fields.get_mut(&field("tip")).unwrap().personal = Some(PersonalDeclaration {
            kind: PersonalKind::Financial,
            subject: DataSubject::Creator,
            searchable: false,
        });
    });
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
        let decl = kept.maintained.as_ref().expect("maintained");
        for who in [writer(), owner(), Principal::System, Principal::Anonymous] {
            let served = run_as(world, who.clone(), kept.id.as_str());
            // The owner reads every note, as every reader of the audience does; any other reader,
            // the system included, is answered from the records it may read.
            let audience = summary::in_audience(&t, decl, &who);
            let reader = if audience { owner() } else { who.clone() };
            let computed = run_as(world, reader, live.id.as_str());
            match (served, computed) {
                (Ok(s), Ok(c)) => {
                    assert_eq!(
                        s.maintained,
                        audience.then_some(true),
                        "{key} as {who:?}: from the summary only for its audience"
                    );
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
    /// A note with a personal tip, created by the writer (its subject) or the owner.
    Tipped {
        team: u8,
        kind: u8,
        tip: i64,
        at: i64,
        by_writer: bool,
    },
    /// `kind` and `at` move the note to another second-key group or time bucket.
    Update {
        pick: usize,
        amount: Option<i64>,
        team: u8,
        parents: Vec<u8>,
        kind: Option<u8>,
        at: Option<i64>,
        tip: Option<i64>,
    },
    Delete {
        pick: usize,
    },
    /// Redefine the report with other buckets: every bucketed summary is rebuilt in the commit.
    Reshape(Shape),
    Snapshot,
    /// Put back the tenant as the last snapshot (or the start) held it, as a store restores.
    Restore,
    /// Erase the writer: their tips are blanked and they lose their role.
    Erase,
}

fn shapes() -> impl Strategy<Value = Shape> {
    (
        prop_oneof![
            1 => Just(None),
            3 => (-1440i64..=1440).prop_map(Some),
            // Past a day either way: the bucket clamps it.
            1 => prop_oneof![-3000i64..-1440, 1441i64..3000].prop_map(Some),
        ],
        prop_oneof![1 => Just(None), 3 => (0u32..7).prop_map(Some), 1 => (7u32..10).prop_map(Some)],
    )
        .prop_map(|(offset, week)| Shape { offset, week })
}

/// Days from 1970-01-01 to the first of month `m` (1-based) of year `y`.
fn first_of_month(y: i64, m: usize) -> i64 {
    let leap = |y: i64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let len = |y: i64| if leap(y) { 366 } else { 365 };
    let mut day: i64 = if y >= 1970 {
        (1970..y).map(len).sum()
    } else {
        -(y..1970).map(len).sum::<i64>()
    };
    let feb = if leap(y) { 29 } else { 28 };
    let months = [31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    day += months[..m - 1].iter().sum::<i64>();
    day
}

/// The local midnight offset of a shape, in milliseconds, as a bucket clamps it.
fn local_ms(shape: Shape) -> i64 {
    shape.offset.unwrap_or(0).clamp(-1440, 1440) * 60_000
}

/// Times on both sides of the epoch, many within a millisecond or half a day of a local day or
/// month edge.
fn time(shape: Shape) -> BoxedStrategy<i64> {
    let local = local_ms(shape);
    let near = || prop_oneof![Just(-1i64), Just(0), Just(1), Just(-DAY / 2), Just(DAY - 1)];
    prop_oneof![
        3 => (-400 * DAY)..(400 * DAY),
        2 => (-400i64..400, near()).prop_map(move |(d, e)| d * DAY - local + e),
        2 => (1968i64..1972, 1usize..13, near())
            .prop_map(move |(y, m, e)| first_of_month(y, m) * DAY - local + e),
        1 => -2i64..2,
        1 => (-60 * 365 * DAY)..(60 * 365 * DAY),
    ]
    .boxed()
}

fn op(shape: Shape) -> impl Strategy<Value = Op> {
    let amount = prop_oneof![
        3 => (-2000i64..2000).prop_map(Some),
        1 => Just(None),
        1 => prop_oneof![Just(Some(i64::MAX)), Just(Some(i64::MIN))],
    ];
    let parents = proptest::collection::vec(0u8..3, 0..3);
    prop_oneof![
        8 => (0u8..3, 0u8..2, amount.clone(), time(shape), parents.clone())
            .prop_map(|(team, kind, amount, at, parents)| Op::Create { team, kind, amount, at, parents }),
        3 => (0u8..3, 0u8..2, 0i64..500, time(shape), any::<bool>())
            .prop_map(|(team, kind, tip, at, by_writer)| Op::Tipped { team, kind, tip, at, by_writer }),
        6 => (
            0usize..64,
            amount,
            0u8..3,
            parents,
            proptest::option::of(0u8..2),
            proptest::option::of(time(shape)),
            proptest::option::of(0i64..500),
        )
            .prop_map(|(pick, amount, team, parents, kind, at, tip)| Op::Update {
                pick,
                amount,
                team,
                parents,
                kind,
                at,
                tip,
            }),
        2 => (0usize..64).prop_map(|pick| Op::Delete { pick }),
        1 => shapes().prop_map(Op::Reshape),
        1 => Just(Op::Snapshot),
        1 => Just(Op::Restore),
        1 => Just(Op::Erase),
    ]
}

/// A random bucket shape for the report, and a run of operations whose times target its edges.
fn case(len: std::ops::Range<usize>) -> impl Strategy<Value = (Shape, Vec<Op>)> {
    shapes().prop_flat_map(move |s| (Just(s), proptest::collection::vec(op(s), len.clone())))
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

/// One world run through the operations, with what the run needs to address its notes.
struct Lane {
    world: World,
    ids: Vec<RecordId>,
    erased: bool,
    saved: (Arc<TenantState>, Vec<RecordId>, bool),
    /// Whether the report this lane redefines keeps its summaries, or only their twins.
    maintained: bool,
}

impl Lane {
    fn new(world: &World, maintained: bool) -> Lane {
        Lane {
            world: world.clone(),
            ids: Vec::new(),
            erased: false,
            saved: (tenant(world), Vec::new(), false),
            maintained,
        }
    }

    /// The intent of an operation and who asks it, or `None` when it has nothing to act on.
    fn plan(&self, i: usize, op: &Op, people: &[RecordId]) -> Option<(Intent, Principal)> {
        let create = |fields: BTreeMap<FieldId, Value>| Intent::CreateRecord {
            object: object("note"),
            fields,
        };
        let titled = |fields: &mut BTreeMap<FieldId, Value>, kind: u8, at: i64| {
            fields.insert(field("title"), text(&format!("n{i}")));
            fields.insert(field("slug"), text(&format!("n{i}")));
            fields.insert(field("kind"), text(["a", "b"][kind as usize]));
            fields.insert(field("at"), Value::Time(at));
        };
        Some(match op {
            Op::Create {
                team,
                kind,
                amount,
                at,
                parents,
            } => {
                let mut fields = note_fields(*team, *amount, parents, people);
                titled(&mut fields, *kind, *at);
                if fields[&field("amount")].is_null() {
                    fields.remove(&field("amount"));
                }
                (create(fields), owner())
            }
            Op::Tipped {
                team,
                kind,
                tip,
                at,
                by_writer,
            } => {
                if *by_writer && self.erased {
                    return None;
                }
                let mut fields = BTreeMap::from([
                    (
                        field("team"),
                        text(["red", "blue", "green"][*team as usize % 3]),
                    ),
                    (field("tip"), Value::Int(*tip)),
                ]);
                titled(&mut fields, *kind, *at);
                (create(fields), if *by_writer { writer() } else { owner() })
            }
            Op::Update {
                pick,
                amount,
                team,
                parents,
                kind,
                at,
                tip,
            } if !self.ids.is_empty() => {
                let mut fields = note_fields(*team, *amount, parents, people);
                if let Some(kind) = kind {
                    fields.insert(field("kind"), text(["a", "b"][*kind as usize]));
                }
                if let Some(at) = at {
                    fields.insert(field("at"), Value::Time(*at));
                }
                if let Some(tip) = tip {
                    fields.insert(field("tip"), Value::Int(*tip));
                }
                (
                    Intent::UpdateRecord {
                        object: object("note"),
                        id: self.ids[pick % self.ids.len()],
                        fields,
                        expected_version: None,
                    },
                    owner(),
                )
            }
            Op::Delete { pick } if !self.ids.is_empty() => (
                Intent::DeleteRecord {
                    object: object("note"),
                    id: self.ids[pick % self.ids.len()],
                    expected_version: None,
                },
                owner(),
            ),
            Op::Reshape(shape) => (
                Intent::ChangeSchema {
                    changes: vec![SchemaChange::DefineQuery(report_query_in(
                        *shape,
                        self.maintained,
                    ))],
                    expected_version: None,
                    existing: ExistingData::Reject,
                },
                owner(),
            ),
            Op::Erase if !self.erased => (
                Intent::EraseSubject {
                    subject: principal_id("alpha:writer1"),
                    resume_object: None,
                    resume_after: None,
                    held_objects: Vec::new(),
                    addressed_invitations: Vec::new(),
                },
                owner(),
            ),
            _ => return None,
        })
    }

    /// Take an accepted step.
    fn take(&mut self, op: &Op, next: World, output: &Output) {
        self.world = next;
        match op {
            Op::Create { .. } | Op::Tipped { .. } => {
                if let Output::Record { id, .. } = output {
                    self.ids.push(*id);
                }
            }
            Op::Delete { pick } => {
                self.ids.remove(pick % self.ids.len());
            }
            Op::Erase => self.erased = true,
            _ => {}
        }
    }

    /// A snapshot or a restore, done here as a store does them: the restored tenant keeps
    /// numbering its events on. `false` for any other operation.
    fn keep(&mut self, op: &Op) -> bool {
        match op {
            Op::Snapshot => {
                self.saved = (tenant(&self.world), self.ids.clone(), self.erased);
            }
            Op::Restore => {
                let seq = tenant(&self.world).event_seq;
                let mut back = self.saved.0.clone();
                Arc::make_mut(&mut back).event_seq = seq;
                self.world.tenants.insert(tenant_id("alpha"), back);
                self.ids = self.saved.1.clone();
                self.erased = self.saved.2;
            }
            _ => return false,
        }
        true
    }
}

fn is_cap(error: &DomainError) -> bool {
    error
        .evidence
        .iter()
        .any(|c| c.rule == summary::FAN_OUT_EXCEEDED)
}

fn apply(world: &World, people: &[RecordId], ops: &[Op]) -> World {
    let mut lane = Lane::new(world, true);
    for (i, op) in ops.iter().enumerate() {
        if lane.keep(op) {
            continue;
        }
        let Some((intent, who)) = lane.plan(i, op, people) else {
            continue;
        };
        match lane
            .world
            .step(&intent, &ctx("alpha", who, 5_000 + i as i64))
        {
            Ok((next, done)) => lane.take(op, next, &done.output),
            // A roll-up over the fan-out cap: the only refusal a summary adds.
            Err(error) => assert!(is_cap(&error), "unexpected refusal {}", error.describe()),
        }
    }
    lane.world
}

fn notes_of(world: &World) -> BTreeMap<RecordId, Arc<Record>> {
    tenant(world)
        .records
        .get(&object("note"))
        .cloned()
        .unwrap_or_default()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// SCL-022: after any run of creates, updates that move notes between buckets and groups,
    /// deletes, schema changes, restores and erasures, every maintained summary equals the
    /// aggregate recomputed without a bound, and serves the same answer as its twin computed from
    /// the records.
    #[test]
    fn summaries_equal_their_recount((shape, ops) in case(1..40)) {
        let (world, people) = fielded();
        let report = change(&world, vec![SchemaChange::DefineQuery(report_query_in(shape, true))])
            .expect("report");
        let world = apply(&report, &people, &ops);
        check_all(&world);
    }

    /// SCL-023: the decisions with the summaries declared are the decisions without them, except
    /// a refusal for the fan-out cap. Both worlds take every operation side by side; one the cap
    /// refuses is left out of both, and every other decision and the records after it are compared.
    #[test]
    fn summaries_change_no_decision((shape, ops) in case(1..30)) {
        let (plain, people) = fielded();
        let defined = |maintained| {
            change(&plain, vec![SchemaChange::DefineQuery(report_query_in(shape, maintained))])
                .expect("report")
        };
        let mut with = Lane::new(&defined(true), true);
        let mut without = Lane::new(&defined(false), false);
        for (i, op) in ops.iter().enumerate() {
            if with.keep(op) {
                prop_assert!(without.keep(op));
                continue;
            }
            let (a, b) = (with.plan(i, op, &people), without.plan(i, op, &people));
            let (Some((ia, wa)), Some((ib, wb))) = (a.clone(), b.clone()) else {
                prop_assert!(a.is_none() && b.is_none(), "both have nothing to act on");
                continue;
            };
            let now = 5_000 + i as i64;
            match (with.world.step(&ia, &ctx("alpha", wa, now)), without.world.step(&ib, &ctx("alpha", wb, now))) {
                (Ok((na, da)), Ok((nb, db))) => {
                    prop_assert_eq!(&da.output, &db.output);
                    with.take(op, na, &da.output);
                    without.take(op, nb, &db.output);
                }
                (Err(e), Ok(_)) if is_cap(&e) => {}
                (Err(x), Err(y)) => prop_assert_eq!(x.kind, y.kind),
                (x, y) => prop_assert!(false, "with summaries {:?}, without {:?}", x.err(), y.err()),
            }
            prop_assert_eq!(notes_of(&with.world), notes_of(&without.world));
        }
    }
}

/// The generator reaches every kind of operation and every edge it is meant to: printed with
/// `--nocapture`, from 48 cases drawn as the properties draw them.
#[test]
fn the_generator_reaches_every_kind() {
    use proptest::strategy::ValueTree;
    use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
    let mut runner = TestRunner::new_with_rng(
        Config::default(),
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );
    let strategy = case(1..40);
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut add = |kind: &'static str| *counts.entry(kind).or_default() += 1;
    for _ in 0..48 {
        let (shape, ops) = strategy.new_tree(&mut runner).unwrap().current();
        let local = local_ms(shape);
        if shape.offset.is_none() {
            add("shape: no offset");
        }
        if shape.offset.is_some_and(|o| o.abs() > 1440) {
            add("shape: offset clamped to a day");
        }
        if shape.offset.is_some_and(|o| o < 0) {
            add("shape: negative offset");
        }
        if shape.week.is_none() {
            add("shape: no week start");
        }
        if shape.week.is_some_and(|w| w > 6) {
            add("shape: week start past Sunday");
        }
        let edges = |at: i64| {
            let mut found = Vec::new();
            if at < 0 {
                found.push("time: before the epoch");
            }
            if [0, 1, DAY - 1].contains(&(at + local).rem_euclid(DAY)) {
                found.push("time: within 1 ms of a local midnight");
            }
            found
        };
        for op in &ops {
            match op {
                Op::Create { at, .. } => {
                    add("create");
                    edges(*at).into_iter().for_each(&mut add);
                }
                Op::Tipped { at, by_writer, .. } => {
                    add(if *by_writer {
                        "create with a tip, by its subject"
                    } else {
                        "create with a tip, by the owner"
                    });
                    edges(*at).into_iter().for_each(&mut add);
                }
                Op::Update { at, kind, .. } => {
                    add("update");
                    if let Some(at) = at {
                        add("update: moves the time");
                        edges(*at).into_iter().for_each(&mut add);
                    }
                    if kind.is_some() {
                        add("update: moves the second key");
                    }
                }
                Op::Delete { .. } => add("delete"),
                Op::Reshape(_) => add("schema change: rebucket"),
                Op::Snapshot => add("snapshot"),
                Op::Restore => add("restore"),
                Op::Erase => add("erasure"),
            }
        }
    }
    eprintln!("generator counts over 48 cases: {counts:#?}");
    for (kind, n) in &counts {
        assert!(*n >= 5, "{kind} drawn only {n} times");
    }
    assert_eq!(counts.len(), 18, "every kind is drawn: {counts:#?}");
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
    let mut second = report_query();
    second.aggregates = Some(vec![agg(
        "by_kind_team",
        AggregateKind::Count,
        None,
        (Some("kind"), Some("team")),
        None,
        audience(&["writer"], None),
    )]);
    let why = refused(&marked, second);
    assert!(why.contains("team is personal"), "as the second key: {why}");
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

/// Leave summary `key` not ready, as a change of groups computed under an older schema does.
fn left_stale(world: &World, key: &str) -> World {
    let t = tenant(world);
    let stale = StateDelta {
        tenant: t.id.clone(),
        base_revision: Some(t.revision),
        new_revision: StateRevision(t.revision.0 + 1),
        next_record: t.next_record,
        event_seq: t.event_seq,
        ops: vec![DeltaOp::Summary(SummaryDelta {
            summary: key.to_string(),
            version: SchemaVersion(t.schema.version.0 - 1),
            change: SummaryChange::Groups(vec![]),
        })],
    };
    let next = apply_delta(Some(&t), &stale).expect("applied");
    assert!(!next.summaries.as_ref().unwrap()[key].ready);
    let mut tenants = world.tenants.clone();
    tenants.insert(t.id.clone(), Arc::new(next));
    World { tenants }
}

/// SCL-024: an ordinary commit that holds a summary left not ready and its whole type (the kernel's
/// world holds everything) rebuilds it, whether or not it writes the summary's type.
#[test]
fn an_ordinary_commit_rebuilds_a_summary_left_not_ready() {
    let (world, people) = fielded();
    let one = |amount: i64, at: i64| Op::Create {
        team: 1,
        kind: 1,
        amount: Some(amount),
        at,
        parents: vec![],
    };
    let world = apply(
        &with_report(&world),
        &people,
        &[one(5, 0), one(8, 40 * DAY)],
    );
    let key = summary::key("report", "sum_month");
    let world = left_stale(&world, &key);
    // Slugs are numbered by position: the first two keep this note's apart from the earlier ones.
    let world = apply(
        &world,
        &people,
        &[Op::Snapshot, Op::Snapshot, one(13, 70 * DAY)],
    );
    check_all(&world);
    // A commit that writes no note rebuilds it too.
    let world = left_stale(&world, &key);
    let (world, _) = world
        .step(
            &Intent::UpdateRecord {
                object: object("person"),
                id: people[0],
                fields: BTreeMap::from([(field("name"), text("ann b"))]),
                expected_version: None,
            },
            &ctx("alpha", owner(), 9_500),
        )
        .expect("a person renamed");
    check_all(&world);
}

/// The system reads records by the policies like any reader and holds no role of the audience:
/// it is answered from the records, never from the summary.
#[test]
fn the_system_is_answered_from_the_records() {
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
    for name in ["count_all", "sum_team_kind", "sum_month"] {
        let served = run_as(&world, Principal::System, name);
        let computed = run_as(&world, Principal::System, &format!("{name}_live"));
        match (served, computed) {
            (Ok(s), Ok(c)) => {
                assert_eq!(s.maintained, None, "{name}: from the records");
                assert_eq!(s.groups, c.groups, "{name}");
            }
            (Err(s), Err(c)) => assert_eq!(s.kind, c.kind, "{name}"),
            (s, c) => panic!("{name}: served {s:?} but computed {c:?}"),
        }
    }
    let t = tenant(&world);
    let why = summary::may_see(&t, &summary::key("report", "count_all"), &Principal::System)
        .expect_err("the system does not see the state");
    assert!(why.contains("only the audience"), "{why}");
}

/// A filter that tests a role of the reader, or follows a reference to another record, is not
/// decided on the record alone: refused (SCL-049).
#[test]
fn a_summary_whose_filter_tests_a_role_or_follows_a_reference_is_refused() {
    let (world, people) = fielded();
    let world = change(
        &world,
        vec![SchemaChange::DefineField {
            object: object("note"),
            field: field_def(
                "up",
                FieldType::Ref {
                    target: object("note"),
                    on_delete: OnDelete::SetNull,
                },
                false,
            ),
        }],
    )
    .expect("a note above");
    let mut q = one_maintained(audience(&["writer"], None), "amount");
    q.filter = Some(Expr::HasRole(role("editor")));
    let why = refused(&world, q.clone());
    assert!(why.contains("tests a role"), "{why}");
    q.filter = Some(eq(
        Expr::Through(Scope::Record, "author".into(), "name".into()),
        lit("ann"),
    ));
    let why = refused(&world, q.clone());
    assert!(why.contains("follows a reference"), "{why}");
    q.filter = Some(Expr::AncestorOf(
        Box::new(Expr::Lit(Value::Ref(people[0]))),
        Box::new(var(Scope::Record, "$id")),
        Box::new(lit("note")),
        Box::new(lit("up")),
    ));
    let why = refused(&world, q);
    assert!(why.contains("follows a reference"), "{why}");
}

/// Clears the planted key bug even when the test fails.
struct Planted;

impl Planted {
    fn new() -> Planted {
        summary::plant_key_bug(true);
        Planted
    }
}

impl Drop for Planted {
    fn drop(&mut self) {
        summary::plant_key_bug(false);
    }
}

/// The planted key bug crosses into the Noema-emitted kernel (noema/core/kernel/planted): a swapped
/// function that reaches `keyed_time` answers from the planted emission while the bug is planted,
/// as the Rust it replaced did, and from the translation otherwise. `World::aggregate` is swapped;
/// `aggregates::run` is its Rust twin.
#[test]
fn a_swapped_function_carries_the_planted_key_bug() {
    let (world, people) = fielded();
    let world = with_report(&world);
    let bucket = TimeBucket {
        unit: TimeBucketUnit::Month,
        offset_minutes: Some(60),
        week_start: Some(0),
    };
    let feb = summary::bucket_start(&bucket, 40 * DAY);
    let ops: Vec<Op> = [feb - DAY / 2, feb + DAY / 2, feb + 14 * DAY, feb - 10 * DAY]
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
    let world = apply(&world, &people, &ops);
    let through_world = |world: &World| {
        world
            .aggregate(&request("sum_month_live"), &ctx("alpha", owner(), 9_000))
            .unwrap()
            .groups
    };
    let clean = through_world(&world);
    assert_eq!(
        clean,
        run_as(&world, owner(), "sum_month_live").unwrap().groups
    );
    let planted = Planted::new();
    let buggy = through_world(&world);
    let buggy_rust = run_as(&world, owner(), "sum_month_live").unwrap().groups;
    drop(planted);
    assert_eq!(buggy, buggy_rust, "the planted emission carries the bug");
    assert_ne!(buggy, clean, "the bug moves a record into the next month");
    assert_eq!(through_world(&world), clean, "and only while it is planted");
}

/// Verify derives its keys apart from `summary::group_keys`: with a bug planted in group_keys
/// itself (a time on the last local day of a month counted in the next), the summary kept by the
/// commits agrees with every path that shares group_keys, the recount and the twin computed from
/// the records, and Verify alone finds it.
#[test]
fn the_verify_recount_does_not_share_group_keys() {
    let (world, people) = fielded();
    let world = with_report(&world);
    let bucket = TimeBucket {
        unit: TimeBucketUnit::Month,
        offset_minutes: Some(60),
        week_start: Some(0),
    };
    let feb = summary::bucket_start(&bucket, 40 * DAY);
    let ops: Vec<Op> = [feb - DAY / 2, feb + DAY / 2, feb + 14 * DAY, feb - 10 * DAY]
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
    let key = summary::key("report", "sum_month");
    let planted = Planted::new();
    let world = apply(&world, &people, &ops);
    let t = tenant(&world);
    let held = t.summaries.as_ref().unwrap()[&key].clone();
    let notes: Vec<Arc<Record>> = t.records[&object("note")].values().cloned().collect();
    let mut recount = Recount::new(&t.schema, &key).unwrap();
    recount.add(notes.iter());
    let shared = summary::same_groups(&held, &recount.finish(t.schema.version));
    let served = run_as(&world, writer(), "sum_month").unwrap().groups;
    let computed = run_as(&world, owner(), "sum_month_live").unwrap().groups;
    let mut verify = Verify::new(&t.schema, &key).unwrap();
    verify.add(notes.iter());
    let found = verify.compare(Some(&held));
    drop(planted);
    assert!(
        shared,
        "the recount shares group_keys and agrees with the bug"
    );
    assert_eq!(
        served, computed,
        "so does the twin computed from the records"
    );
    assert!(!found.is_empty(), "Verify finds the planted bug");
    // Without the bug the same records agree everywhere.
    let mut clean = Verify::new(&t.schema, &key).unwrap();
    clean.add(notes.iter());
    let mut fixed = Recount::new(&t.schema, &key).unwrap();
    fixed.add(notes.iter());
    assert_eq!(clean.compare(Some(&fixed.finish(t.schema.version))), vec![]);
}
