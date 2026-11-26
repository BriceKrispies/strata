//! The bridge to the Lean project: correspondence fixtures, the model executable, the axiom
//! audit, and the report that puts them together.
//!
//! # Correspondence
//!
//! The Lean model and the Rust kernel are different programs. To check that they agree where
//! they are meant to, both are run on the same generated scenarios and must print the same
//! text: one line per operation (`ok` or `err <kind>`) and the final state of both tenants.
//!
//! The mapping, which is also `docs/verification.md`:
//!
//! | Lean model | Rust kernel in these fixtures |
//! |---|---|
//! | tenant `n` | tenant `t<n>` with one object type `item` |
//! | fields 0 to 8 | `f0: list of ref item, restrict`, `f1: string, required`, `f2: int`, `f3: bool`, `f4: ref item, set-null`, `f5: ref item, restrict`, `f6: int, default 7`, `f7: list of string`, `f8: list of ref item, set-null` |
//! | owner, editors, writers | the `owner` role; an `editor` role allowed everything on `item`; a `writer` role allowed to create, and to update or delete where `record.$created_by == principal` |
//! | `create fs` | `CreateRecord` |
//! | `update id [v=n] fs` | `UpdateRecord` naming fields `f0` to `f8`, absent ones as `null` |
//! | `patch id [v=n] fs` | `UpdateRecord` naming only the fields given, `n` removing one |
//! | `delete id [v=n]` | `DeleteRecord` |
//! | `setRequired f strict` | `ChangeSchema [DefineField f required]` with `Reject` or `Grandfather` |
//! | `Err.danglingReference`, `Err.stillReferenced` | `DanglingReference`, `StillReferenced` |
//! | `Err.invalid` | `TypeMismatch`, `MissingRequired`, `UnknownField` |
//! | `Err.versionConflict`, `Err.limitExceeded` | `VersionConflict`, `LimitExceeded` |
//!
//! # The Main.lean protocol
//!
//! `lean/Main.lean` takes one argument, the path of a scenario file, and prints one result text
//! for all of it. A file holds any number of scenarios, so one process runs a whole batch:
//!
//! ```text
//! scenario <name>              starts a scenario from the initial world
//! op <tenant> <principal> <intent> [args]
//!                              one intent, as `create f=v ..`, `update <id> [v=n] f=v ..`,
//!                              `patch <id> [v=n] f=v ..`, `delete <id> [v=n]`,
//!                              `require <field> strict|lax`
//! op <tenant> <principal> query <name> [size=<n>] [cursor=prev|<cursor>] [<param>=<value>]..
//!                              a named query read; `prev` is the previous read's next cursor
//! op <tenant> <principal> plan <name>
//!                              the plan of a fixture query: `window`, `scan` or `index ..`
//! op <tenant> <principal> fill <count> f=v ..
//!                              `count` creates of the same fields, to reach the read bounds
//! end                          prints the final state and returns to the initial world
//! ```
//!
//! A read prints `read [<row>; <row>..] next=<cursor>`, each row as a state line without
//! `record`, the cursor as `none`, `after:<id>`, `offset:<n>` or `at:<value>@<id>`; a refusal
//! prints `err no_tenant|unknown_query|invalid|limit_exceeded`; a fill prints `filled <n>`. The
//! fixture's queries are `fixture_queries` here and `fixtureQueries` in `Main.lean`; a viewer
//! (`n*100+4`) reads the records whose field 3 is true, and fields 6 and 7 are shown only to their creator.
//! The same files run through the stores (`Engine`, and `strata-storage-api`'s
//! `conformance::read_differential`).
//!
//! A value is `n`, `i:<int>`, `s:<text>`, `s*<count>:<text>` (the text repeated), `b:1`, `b:0`,
//! `r:<id>`, or a list: `l:<element>,<element>,..` (`l:` is empty) or `l*<count>:<element>`.
//!
//! Output: `scenario <name>`, then `ok` or `err <kind>` per op (`unparsed <line>` for a line it
//! cannot read), then `state`, the state lines and `end`. A new intent is a new `op` arm in
//! `parseOp`; `crate::lean_diff` generates every such intent (and a test fails if one is missing).
//! The differential harness is `crate::lean_diff`.
//!
//! Agreement on these scenarios is evidence of correspondence on the modelled fragment. It is
//! not a proof, and it says nothing about what the model leaves out: constraints, workflows,
//! uniqueness, events, aggregates, and queries beyond the fixture's fragment.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use strata_kernel::*;

/// A linear congruential generator: enough to make varied scenarios, and trivially repeatable.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }
}

fn value_token(rng: &mut Lcg, field: u64) -> String {
    // Mostly the right type for the field, sometimes the wrong one, sometimes absent.
    let kind = match (rng.below(10), field) {
        (0, _) => 3,
        (1, _) => rng.below(3),
        (_, 1) => 0,
        (_, 2) => 1,
        _ => 2,
    };
    match kind {
        0 => format!("s:{}", rng.pick(&["oak", "ash", "elm", "fir", "yew"])),
        1 => format!("i:{}", rng.below(40) as i64 - 5),
        2 => format!("b:{}", rng.below(2)),
        _ => "n".to_string(),
    }
}

fn field_tokens(rng: &mut Lcg) -> String {
    let mut tokens = Vec::new();
    for field in [1u64, 2, 3] {
        // Field 1 is required, so it is usually given.
        let include = if field == 1 {
            rng.below(8) != 0
        } else {
            rng.below(2) == 0
        };
        if include {
            tokens.push(format!("{field}={}", value_token(rng, field)));
        }
    }
    if rng.below(25) == 0 {
        tokens.push("9=i:1".to_string());
    }
    tokens.join(" ")
}

/// The scenario file both sides run. Deterministic in `seed`.
pub fn scenarios(seed: u64, count: usize) -> String {
    let mut rng = Lcg(seed);
    let mut out = String::new();
    for n in 0..count {
        out.push_str(&format!("scenario s{n}\n"));
        for _ in 0..(10 + rng.below(16)) {
            let tenant = match rng.below(12) {
                0 => 3,
                1 | 2 => 2,
                _ => 1,
            };
            let home = if tenant == 2 { 200 } else { 100 };
            let principal = match rng.below(14) {
                0 => 999,
                1 => {
                    if home == 100 {
                        201
                    } else {
                        101
                    }
                }
                2 | 3 => home,
                4 | 5 => home + 1,
                6..=9 => home + 2,
                _ => home + 3,
            };
            let op = match rng.below(20) {
                0..=7 => format!("create {}", field_tokens(&mut rng)),
                8..=13 => format!("update {} {}", 1 + rng.below(6), field_tokens(&mut rng)),
                14..=16 => format!("delete {}", 1 + rng.below(6)),
                17 => format!("require {} strict", 1 + rng.below(3)),
                _ => format!("require {} lax", 1 + rng.below(3)),
            };
            // Schema changes are mostly attempted by the owner, so that both strict outcomes occur.
            let principal = if op.starts_with("require") && rng.below(4) != 0 {
                home
            } else {
                principal
            };
            out.push_str(format!("op {tenant} {principal} {op}").trim_end());
            out.push('\n');
            if rng.below(3) == 0 {
                let reader = if rng.below(3) == 0 {
                    home + 4
                } else {
                    home + rng.below(4)
                };
                let (name, args) = crate::lean_diff::read_tokens(&mut |n| rng.below(n));
                let line = format!("op {tenant} {reader} query {name} {}", args.join(" "));
                out.push_str(line.trim_end());
                out.push('\n');
            }
        }
        out.push_str("end\n");
    }
    out
}

fn id<T: TryFrom<String>>(text: String) -> T
where
    T::Error: std::fmt::Debug,
{
    T::try_from(text).expect("fixture identifiers are valid")
}

/// The fixture's one object type.
pub fn item() -> ObjectTypeId {
    id("item".to_string())
}

fn field_id(n: u64) -> FieldId {
    id(format!("f{n}"))
}

fn field_type(n: u64) -> FieldType {
    let reference = |on_delete| FieldType::Ref {
        target: item(),
        on_delete,
    };
    match n {
        0 => FieldType::List(Box::new(reference(OnDelete::Restrict))),
        1 => FieldType::Str,
        2 | 6 => FieldType::Int,
        3 => FieldType::Bool,
        // Field 4 clears itself when its target is deleted; field 5 refuses the delete.
        4 => reference(OnDelete::SetNull),
        5 => reference(OnDelete::Restrict),
        7 => FieldType::List(Box::new(FieldType::Str)),
        // Field 8 loses an element when that element's record is deleted.
        8 => FieldType::List(Box::new(reference(OnDelete::SetNull))),
        _ => FieldType::Bool,
    }
}

fn field_def(n: u64, required: bool) -> FieldDef {
    FieldDef {
        id: field_id(n),
        label: format!("f{n}"),
        ty: field_type(n),
        required,
        unique: false,
        // Field 6 has the constant default 7.
        default: (n == 6).then_some(Expr::Lit(Value::Int(7))),
        read: (n == 6 || n == 7).then(created_by_reader),
        personal: None,
        normalise: None,
        computed: None,
    }
}

/// `record.$created_by == principal`.
fn created_by_reader() -> Expr {
    Expr::Cmp(
        CmpOp::Eq,
        Box::new(Expr::Var(Scope::Record, "$created_by".into())),
        Box::new(Expr::Principal),
    )
}

/// The named queries of the fixture, the model's `fixtureQueries`: each plan the kernel makes.
fn fixture_queries() -> Vec<QueryDef> {
    let var = |n: u64| Expr::Var(Scope::Record, format!("f{n}"));
    let param = |name: &str| Expr::Param(name.into());
    let cmp = |op: CmpOp, a: Expr, b: Expr| Expr::Cmp(op, Box::new(a), Box::new(b));
    let key = |n: u64, descending: bool| OrderKey {
        field: format!("f{n}"),
        descending,
    };
    let q = |name: &str,
             filter: Option<Expr>,
             order: Vec<OrderKey>,
             params: &[&str],
             limit: Option<u32>| {
        QueryDef {
            id: id(name.to_string()),
            object: item(),
            filter,
            params: params.iter().map(|p| p.to_string()).collect(),
            order,
            limit,
            aggregates: None,
            declared_fields: None,
            tree: None,
        }
    };
    let in_ = |a: Expr, b: Expr| Expr::In(Box::new(a), Box::new(b));
    vec![
        q("all", None, vec![], &[], None),
        q("lim3", None, vec![], &[], Some(3)),
        q("by2", None, vec![key(2, false)], &[], None),
        q(
            "eq",
            Some(cmp(CmpOp::Eq, var(2), param("a"))),
            vec![],
            &["a"],
            None,
        ),
        q("in", Some(in_(var(2), param("vs"))), vec![], &["vs"], None),
        q(
            "range",
            Some(Expr::And(vec![
                cmp(CmpOp::Ge, var(2), param("lo")),
                cmp(CmpOp::Lt, var(2), param("hi")),
            ])),
            vec![key(2, false)],
            &["lo", "hi"],
            None,
        ),
        q(
            "rdesc",
            Some(cmp(CmpOp::Gt, var(2), param("lo"))),
            vec![key(2, true)],
            &["lo"],
            None,
        ),
        q(
            "pair",
            Some(cmp(CmpOp::Eq, var(3), param("b"))),
            vec![key(2, true)],
            &["b"],
            None,
        ),
        q(
            "pstr",
            Some(cmp(CmpOp::Eq, var(1), param("s"))),
            vec![key(2, false)],
            &["s"],
            None,
        ),
        q(
            "gt",
            Some(cmp(CmpOp::Gt, var(2), param("lo"))),
            vec![],
            &["lo"],
            None,
        ),
        q(
            "iddesc",
            Some(cmp(CmpOp::Eq, var(3), param("b"))),
            vec![OrderKey {
                field: "$id".into(),
                descending: true,
            }],
            &["b"],
            None,
        ),
        q("two", None, vec![key(2, false), key(1, true)], &[], None),
        q(
            "lit",
            Some(cmp(CmpOp::Eq, var(3), Expr::Lit(Value::Bool(true)))),
            vec![],
            &[],
            None,
        ),
        q(
            "inlit",
            Some(in_(
                var(2),
                Expr::Lit(Value::List(vec![Value::Int(1), Value::Int(2), Value::Null])),
            )),
            vec![key(2, false)],
            &[],
            None,
        ),
        // Field 6 is shown only to its creator: the filter and the order see it redacted.
        q(
            "eq6",
            Some(cmp(CmpOp::Eq, var(6), param("a"))),
            vec![],
            &["a"],
            None,
        ),
        q("by6", None, vec![key(6, false)], &[], None),
        q(
            "pin",
            Some(in_(
                var(3),
                Expr::Lit(Value::List(vec![Value::Bool(true), Value::Bool(false)])),
            )),
            vec![key(2, false)],
            &[],
            None,
        ),
        q(
            "eqf",
            Some(cmp(CmpOp::Eq, var(2), param("a"))),
            vec![key(2, false)],
            &["a"],
            None,
        ),
        q(
            "lo2",
            Some(Expr::And(vec![
                cmp(CmpOp::Gt, var(2), param("lo")),
                cmp(CmpOp::Ge, var(2), param("a")),
            ])),
            vec![key(2, false)],
            &["lo", "a"],
            None,
        ),
    ]
}

fn principal(n: u64) -> Principal {
    Principal::User(id(format!("p{n}")))
}

/// The kernel world that corresponds to the model's `initialWorld`.
fn initial_world() -> World {
    fixture_setup()
        .iter()
        .fold(World::default(), |world, (ctx, intent)| {
            world
                .step(intent, ctx)
                .expect("the fixture world installs")
                .0
        })
}

/// The intents that build the model's `initialWorld`, in order, each with its context: what an
/// engine runs before every scenario.
pub fn fixture_setup() -> Vec<(Context, Intent)> {
    let mut steps = Vec::new();
    let mut at = 0;
    for n in [1u64, 2] {
        let tenant: TenantId = id(format!("t{n}"));
        let owner = n * 100;
        let mut run = |steps: &mut Vec<(Context, Intent)>, who: Principal, intent: Intent| {
            at += 1;
            let ctx = Context {
                tenant: tenant.clone(),
                principal: who,
                session: None,
                now: Timestamp(at),
                correlation: "fixture".into(),
                verified_address: None,
                idempotency_key: None,
                language: None,
                hop: None,
                agent: None,
            };
            steps.push((ctx, intent));
        };
        run(
            &mut steps,
            Principal::System,
            Intent::CreateTenant {
                name: format!("t{n}"),
                owner: id(format!("p{owner}")),
            },
        );
        let role = |name: &str| RoleDef {
            id: id(name.to_string()),
            label: name.to_string(),
        };
        let policy = |name: &str, role: &str, actions: &[Action], condition: Option<Expr>| {
            SchemaChange::DefinePolicy(PolicyDef {
                id: id(name.to_string()),
                role: id(role.to_string()),
                resource: Resource::Object(item()),
                actions: actions.iter().copied().collect(),
                condition,
            })
        };
        let own = Expr::Cmp(
            CmpOp::Eq,
            Box::new(Expr::Var(Scope::Record, "$created_by".into())),
            Box::new(Expr::Principal),
        );
        let changes = vec![
            SchemaChange::DefineRole(role("editor")),
            SchemaChange::DefineRole(role("writer")),
            SchemaChange::DefineRole(role("viewer")),
            SchemaChange::DefineObject {
                id: item(),
                label: "Item".into(),
            },
            SchemaChange::DefineField {
                object: item(),
                field: field_def(1, true),
            },
        ];
        let mut changes = changes;
        changes.extend(
            [0u64, 2, 3, 4, 5, 6, 7, 8].map(|n| SchemaChange::DefineField {
                object: item(),
                field: field_def(n, false),
            }),
        );
        changes.extend([
            policy(
                "editors_all",
                "editor",
                &[Action::Read, Action::Create, Action::Update, Action::Delete],
                None,
            ),
            policy(
                "writers_create",
                "writer",
                &[Action::Read, Action::Create],
                None,
            ),
            policy(
                "writers_own",
                "writer",
                &[Action::Update, Action::Delete],
                Some(own),
            ),
            // A viewer reads a record whose field 3 is true.
            policy(
                "viewers_flagged",
                "viewer",
                &[Action::Read],
                Some(Expr::Cmp(
                    CmpOp::Eq,
                    Box::new(Expr::Var(Scope::Record, "f3".into())),
                    Box::new(Expr::Lit(Value::Bool(true))),
                )),
            ),
        ]);
        changes.extend(fixture_queries().into_iter().map(SchemaChange::DefineQuery));
        run(
            &mut steps,
            principal(owner),
            Intent::ChangeSchema {
                changes,
                expected_version: None,
                existing: ExistingData::Reject,
            },
        );
        for (member, role_name) in [
            (owner + 1, "editor"),
            (owner + 2, "writer"),
            (owner + 3, "writer"),
            (owner + 4, "viewer"),
        ] {
            run(
                &mut steps,
                principal(owner),
                Intent::AssignRole {
                    principal: id(format!("p{member}")),
                    role: id(role_name.to_string()),
                },
            );
        }
    }
    steps
}

/// A scalar, reference or `n`: the element of a list, or a whole value. Garbage reads as `null`,
/// which the generator never writes.
fn parse_elem(token: &str) -> Value {
    if let Some(rest) = token.strip_prefix("s*") {
        if let Some((count, text)) = rest.split_once(':') {
            return Value::Str(text.repeat(count.parse().expect("fixture count")));
        }
    }
    match token.split_once(':') {
        Some(("i", n)) => Value::Int(n.parse().expect("fixture integer")),
        Some(("s", s)) => Value::Str(s.to_string()),
        Some(("b", b)) => Value::Bool(b == "1"),
        Some(("r", r)) => Value::Ref(RecordId(r.parse().expect("fixture record id"))),
        _ => Value::Null,
    }
}

/// A value: an element, or a list: `l:` and elements separated by commas (`l:` is the empty
/// list), or `l*<count>:<element>`.
fn parse_value(token: &str) -> Value {
    if let Some(rest) = token.strip_prefix("l*") {
        if let Some((count, element)) = rest.split_once(':') {
            let n: usize = count.parse().expect("fixture count");
            return Value::List(vec![parse_elem(element); n]);
        }
    }
    if let Some(body) = token.strip_prefix("l:") {
        return Value::List(if body.is_empty() {
            Vec::new()
        } else {
            body.split(',').map(parse_elem).collect()
        });
    }
    parse_elem(token)
}

fn parse_fields(tokens: &[&str]) -> BTreeMap<FieldId, Value> {
    tokens
        .iter()
        .filter_map(|token| token.split_once('='))
        .map(|(field, value)| {
            (
                field_id(field.parse().expect("fixture field")),
                parse_value(value),
            )
        })
        .collect()
}

/// The optional `v=<n>` at the head of the tokens after a record id, and the tokens after it.
fn split_expected_version<'a, 'b>(tokens: &'b [&'a str]) -> (Option<u64>, &'b [&'a str]) {
    match tokens.split_first() {
        Some((first, rest)) => match first.strip_prefix("v=") {
            Some(n) => (Some(n.parse().expect("fixture version")), rest),
            None => (None, tokens),
        },
        None => (None, tokens),
    }
}

/// A string of at least 100 characters that repeats one character prints as `s*<count>:<c>`.
fn show_str(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) if s.chars().count() >= 100 && chars.all(|c| c == first) => {
            format!("s*{}:{first}", s.chars().count())
        }
        _ => format!("s:{s}"),
    }
}

fn show_value(value: &Value) -> String {
    match value {
        Value::Int(i) => format!("i:{i}"),
        Value::Str(s) => show_str(s),
        Value::Bool(b) => format!("b:{}", u8::from(*b)),
        Value::Ref(r) => format!("r:{}", r.0),
        // At least 100 equal elements print as `l*<count>:<element>`.
        Value::List(items) => match items.split_first() {
            Some((first, rest)) if items.len() >= 100 && rest.iter().all(|v| v == first) => {
                format!("l*{}:{}", items.len(), show_value(first))
            }
            _ => format!(
                "l:{}",
                items.iter().map(show_value).collect::<Vec<_>>().join(",")
            ),
        },
        _ => "n".to_string(),
    }
}

fn show_error(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::TenantNotFound => "no_tenant",
        ErrorKind::Unauthorized => "unauthorized",
        ErrorKind::UnknownRecord => "not_found",
        ErrorKind::TypeMismatch | ErrorKind::MissingRequired | ErrorKind::UnknownField => "invalid",
        ErrorKind::MigrationRejected => "migration_rejected",
        ErrorKind::DanglingReference => "dangling_reference",
        ErrorKind::StillReferenced => "still_referenced",
        ErrorKind::VersionConflict => "version_conflict",
        ErrorKind::LimitExceeded => "limit_exceeded",
        _ => "unmodelled",
    }
}

fn show_world(world: &World) -> Vec<String> {
    [1u64, 2]
        .iter()
        .flat_map(|n| show_tenant(*n, world.tenants.get(&fixture_tenant(*n)).map(|t| &**t)))
        .collect()
}

/// The tenant id of the model's tenant `n`.
pub fn fixture_tenant(n: u64) -> TenantId {
    id(format!("t{n}"))
}

/// The state lines of the model's tenant `n`.
pub fn show_tenant(n: u64, tenant: Option<&TenantState>) -> Vec<String> {
    let mut out = Vec::new();
    {
        let Some(tenant) = tenant else {
            out.push(format!("tenant {n} absent"));
            return out;
        };
        let required: Vec<String> = tenant.schema.objects[&item()]
            .fields
            .values()
            .filter(|f| f.required)
            .map(|f| f.id.as_str()[1..].to_string())
            .collect();
        out.push(format!(
            "tenant {n} next={} required={}",
            tenant.next_record,
            required.join(",")
        ));
        for record in tenant.records_of(&item()) {
            out.push(format!("record {}", show_record(record)));
        }
    }
    out
}

/// `<id> owner=<n> v=<n> <field>=<value> ..`, a state line without `record`, and a read row.
fn show_record(record: &Record) -> String {
    let owner = record
        .created_by
        .as_ref()
        .map_or("0", |p| &p.as_str()[1..])
        .to_string();
    let fields: Vec<String> = record
        .fields
        .iter()
        .map(|(field, value)| format!("{}={}", &field.as_str()[1..], show_value(value)))
        .collect();
    format!(
        "{} owner={owner} v={} {}",
        record.id,
        record.version,
        fields.join(" ")
    )
    .trim_end()
    .to_string()
}

fn show_cursor(cursor: Option<&PageCursor>) -> String {
    match cursor {
        None => "none".into(),
        Some(PageCursor::After(id)) => format!("after:{}", id.0),
        Some(PageCursor::Offset(n)) => format!("offset:{n}"),
        Some(PageCursor::At(p)) => format!("at:{}@{}", show_value(&p.value), p.id.0),
    }
}

fn show_read_error(kind: ErrorKind) -> String {
    match kind {
        ErrorKind::TenantNotFound => "no_tenant".into(),
        ErrorKind::UnknownQuery => "unknown_query".into(),
        ErrorKind::InvalidIntent => "invalid".into(),
        ErrorKind::LimitExceeded => "limit_exceeded".into(),
        other => format!("unmodelled {other:?}"),
    }
}

/// `after:<id>`, `offset:<n>` or `at:<value>@<id>`.
fn parse_cursor(token: &str) -> Option<PageCursor> {
    if let Some(id) = token.strip_prefix("after:") {
        return id.parse().ok().map(|n| PageCursor::After(RecordId(n)));
    }
    if let Some(n) = token.strip_prefix("offset:") {
        return n.parse().ok().map(PageCursor::Offset);
    }
    let (value, id) = token.strip_prefix("at:")?.rsplit_once('@')?;
    Some(PageCursor::At(strata_kernel::query_plan::IndexPosition {
        value: parse_value(value),
        id: RecordId(id.parse().ok()?),
    }))
}

/// The tokens after `query <name>`, as the model's `parseRead` reads them.
#[allow(clippy::type_complexity)]
fn parse_read(
    tokens: &[&str],
    prev: Option<&PageCursor>,
) -> Option<(Option<u32>, Option<PageCursor>, BTreeMap<String, Value>)> {
    let (mut size, mut cursor, mut params) = (None, None, BTreeMap::new());
    for token in tokens {
        match token.split_once('=')? {
            ("size", n) => size = Some(n.parse().ok()?),
            ("cursor", "prev") => cursor = prev.cloned(),
            ("cursor", c) => cursor = Some(parse_cursor(c)?),
            (name, v) => {
                params.insert(name.to_string(), parse_value(v));
            }
        }
    }
    Some((size, cursor, params))
}

fn context(tenant: &str, who: &str, at: i64) -> Context {
    Context {
        tenant: id(format!("t{tenant}")),
        principal: principal(who.parse().expect("fixture principal")),
        session: None,
        now: Timestamp(at),
        correlation: "fixture".into(),
        verified_address: None,
        idempotency_key: None,
        language: None,
        hop: None,
        agent: None,
    }
}

/// What runs the scenarios on the Rust side: the kernel's `World`, or a store behind it
/// (`strata-storage-sqlite`'s and `strata-storage-postgres`'s read differentials).
pub trait Engine {
    /// Return to the fixture world (`fixture_setup` applied to an empty engine).
    fn reset(&mut self);
    /// Decide and apply an intent.
    fn step(&mut self, intent: &Intent, ctx: &Context) -> Result<(), ErrorKind>;
    /// Answer a read.
    fn read(&mut self, request: &ReadRequest, ctx: &Context) -> Result<ReadResult, ErrorKind>;
    /// The state lines of the model's tenants 1 and 2.
    fn state(&mut self) -> Vec<String>;
    /// The schema of a tenant, for the plan of a query.
    fn schema(&mut self, tenant: &TenantId) -> Option<TenantSchema>;
}

/// The model's `showPlan` of the kernel's plan.
fn show_plan(plan: &strata_kernel::query_plan::QueryPlan) -> String {
    use strata_kernel::query_plan::{PlanOrder, Probe, QueryPlan};
    let dir = |d: bool| if d { "desc" } else { "asc" };
    match plan {
        QueryPlan::Window => "window".into(),
        QueryPlan::Scan(_) => "scan".into(),
        QueryPlan::Index(p) => {
            let probe = match &p.probe {
                Probe::Eq(_) => "eq",
                Probe::InList(_) => "inlist",
                Probe::InParam(_) => "inparam",
                Probe::Range(_) => "range",
            };
            let order = match &p.order {
                PlanOrder::Id => "id".to_string(),
                PlanOrder::Field { descending } => dir(*descending).to_string(),
                PlanOrder::By {
                    attribute,
                    descending,
                } => format!("by:{attribute}:{}", dir(*descending)),
            };
            format!("index {} {probe} {order}", p.field)
        }
    }
}

/// The kernel alone: a pure `World`.
pub struct Kernel {
    initial: World,
    world: World,
}

impl Kernel {
    pub fn new() -> Self {
        let initial = initial_world();
        Kernel {
            world: initial.clone(),
            initial,
        }
    }
}

impl Default for Kernel {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine for Kernel {
    fn reset(&mut self) {
        self.world = self.initial.clone();
    }
    fn step(&mut self, intent: &Intent, ctx: &Context) -> Result<(), ErrorKind> {
        let (next, _) = self.world.step(intent, ctx).map_err(|e| e.kind)?;
        self.world = next;
        Ok(())
    }
    fn read(&mut self, request: &ReadRequest, ctx: &Context) -> Result<ReadResult, ErrorKind> {
        self.world.read(request, ctx).map_err(|e| e.kind)
    }
    fn state(&mut self) -> Vec<String> {
        show_world(&self.world)
    }
    fn schema(&mut self, tenant: &TenantId) -> Option<TenantSchema> {
        self.world
            .tenants
            .get(tenant)
            .map(|t| TenantSchema::clone(&t.schema))
    }
}

/// Run a scenario file through the Rust kernel and print what the Lean program prints.
pub fn kernel_output(scenarios: &str) -> String {
    engine_output(&mut Kernel::new(), scenarios)
}

/// The intent of an `op` line after its tenant and principal, or `None` when it does not parse.
fn line_intent(rest: &[&str]) -> Option<Intent> {
    Some(match rest {
        ["create", fields @ ..] => Intent::CreateRecord {
            object: item(),
            fields: parse_fields(fields),
        },
        ["update", record, after_id @ ..] => {
            // The model replaces a record; a patch that names every field does too.
            let (expected_version, fields) = split_expected_version(after_id);
            let mut all: BTreeMap<FieldId, Value> =
                (0..=8).map(|n| (field_id(n), Value::Null)).collect();
            all.extend(parse_fields(fields));
            Intent::UpdateRecord {
                object: item(),
                id: RecordId(record.parse().ok()?),
                fields: all,
                expected_version,
            }
        }
        ["patch", record, after_id @ ..] => {
            let (expected_version, fields) = split_expected_version(after_id);
            Intent::UpdateRecord {
                object: item(),
                id: RecordId(record.parse().ok()?),
                fields: parse_fields(fields),
                expected_version,
            }
        }
        ["delete", record, after_id @ ..] => {
            let (expected_version, more) = split_expected_version(after_id);
            if !more.is_empty() {
                return None;
            }
            Intent::DeleteRecord {
                object: item(),
                id: RecordId(record.parse().ok()?),
                expected_version,
            }
        }
        ["require", field, mode] => Intent::ChangeSchema {
            changes: vec![SchemaChange::DefineField {
                object: item(),
                field: field_def(field.parse().ok()?, true),
            }],
            expected_version: None,
            existing: if *mode == "strict" {
                ExistingData::Reject
            } else {
                ExistingData::Grandfather
            },
        },
        _ => return None,
    })
}

/// The model's `seqToken`: `f=seq:<start>:<step>` is `f=i:<start + i*step>` for record `i` of a fill.
fn seq_tokens(tokens: &[&str], i: u64) -> Vec<String> {
    tokens
        .iter()
        .map(|token| {
            let seq = token.split_once('=').and_then(|(f, v)| {
                let (a, b) = v.strip_prefix("seq:")?.split_once(':')?;
                let (a, b): (i64, i64) = (a.parse().ok()?, b.parse().ok()?);
                Some(format!("{f}=i:{}", a + i as i64 * b))
            });
            seq.unwrap_or_else(|| token.to_string())
        })
        .collect()
}

/// Run a scenario file through an engine and print what the Lean program prints.
pub fn engine_output(engine: &mut dyn Engine, scenarios: &str) -> String {
    engine.reset();
    let mut out = Vec::new();
    let mut at = 1_000;
    let mut prev: Option<PageCursor> = None;
    for line in scenarios.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            [] => {}
            ["scenario", name @ ..] => {
                engine.reset();
                prev = None;
                out.push(format!("scenario {}", name.join(" ")));
            }
            ["end"] => {
                out.push("state".to_string());
                out.extend(engine.state());
                out.push("end".to_string());
                engine.reset();
                prev = None;
            }
            ["op", tenant, who, "query", name, args @ ..] => {
                at += 1;
                let ctx = context(tenant, who, at);
                let Some((page_size, cursor, params)) = parse_read(args, prev.as_ref()) else {
                    out.push(format!("unparsed {line}"));
                    continue;
                };
                let request = ReadRequest::Named {
                    query: id(name.to_string()),
                    params,
                    page_size,
                    cursor,
                };
                match engine.read(&request, &ctx) {
                    Ok(result) => {
                        let rows: Vec<String> =
                            result.rows.iter().map(|r| show_record(r)).collect();
                        out.push(format!(
                            "read [{}] next={}",
                            rows.join("; "),
                            show_cursor(result.next.as_ref())
                        ));
                        prev = result.next;
                    }
                    Err(kind) => out.push(format!("err {}", show_read_error(kind))),
                }
            }
            ["op", tenant, _, "plan", name] => {
                let tenant = id::<TenantId>(format!("t{tenant}"));
                out.push(match engine.schema(&tenant) {
                    None => "err no_tenant".into(),
                    Some(schema) => match schema.queries.get(&id::<QueryId>(name.to_string())) {
                        None => "err unknown_query".into(),
                        Some(def) => format!(
                            "plan {}",
                            show_plan(&strata_kernel::query_plan::plan_query(&schema, def))
                        ),
                    },
                });
            }
            ["op", tenant, who, "fill", count, fields @ ..] => {
                let Ok(count) = count.parse::<u64>() else {
                    out.push(format!("unparsed {line}"));
                    continue;
                };
                let mut made = 0;
                for i in 0..count {
                    at += 1;
                    let tokens = seq_tokens(fields, i);
                    let tokens: Vec<&str> = tokens.iter().map(String::as_str).collect();
                    let intent = Intent::CreateRecord {
                        object: item(),
                        fields: parse_fields(&tokens),
                    };
                    if engine.step(&intent, &context(tenant, who, at)).is_ok() {
                        made += 1;
                    }
                }
                out.push(format!("filled {made}"));
            }
            ["op", tenant, who, "redefine"] => {
                at += 1;
                let intent = Intent::ChangeSchema {
                    changes: fixture_queries()
                        .into_iter()
                        .map(SchemaChange::DefineQuery)
                        .collect(),
                    expected_version: None,
                    existing: ExistingData::Reject,
                };
                match engine.step(&intent, &context(tenant, who, at)) {
                    Ok(()) => out.push("ok".to_string()),
                    Err(kind) => out.push(format!("err {}", show_error(kind))),
                }
            }
            ["op", tenant, who, rest @ ..] => {
                at += 1;
                let Some(intent) = line_intent(rest) else {
                    out.push(format!("unparsed {line}"));
                    continue;
                };
                match engine.step(&intent, &context(tenant, who, at)) {
                    Ok(()) => out.push("ok".to_string()),
                    Err(kind) => out.push(format!("err {}", show_error(kind))),
                }
            }
            _ => out.push(format!("unparsed {line}")),
        }
    }
    let mut text = out.join("\n");
    text.push('\n');
    text
}

fn lake(lean_dir: &Path, args: &[&str]) -> Result<(bool, String), String> {
    let output = Command::new("lake")
        .args(args)
        .current_dir(lean_dir)
        .output()
        .map_err(|e| format!("could not run lake (is Lean installed and on PATH?): {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok((output.status.success(), text.replace("\r\n", "\n")))
}

/// Build the Lean model executable on its own (see `model_output` for why).
pub fn build_model(lean_dir: &Path) -> Result<(), String> {
    let (built, log) = lake(lean_dir, &["build", "strata_model"])?;
    if built {
        Ok(())
    } else {
        Err(format!(
            "the Lean model failed to build:
{log}"
        ))
    }
}

/// Run the already built model on a scenario file (a path `lake exe` can open from `lean_dir`:
/// relative to it, or absolute) and return what it prints.
pub fn run_model(lean_dir: &Path, fixture: &str) -> Result<String, String> {
    let (ok, text) = lake(lean_dir, &["exe", "strata_model", fixture])?;
    if ok {
        Ok(text)
    } else {
        Err(format!(
            "the Lean model failed to run:
{text}"
        ))
    }
}

/// Run the Lean model on a scenario file inside `lean_dir` and return what it prints.
pub fn model_output(lean_dir: &Path, relative_fixture: &str) -> Result<String, String> {
    // Build first, on its own: on a cold build `lake exe` prints Lake's progress lines
    // ("Built Strata.Model") into the same output as the program, and those lines would
    // be compared with the kernel's output as if the model had written them.
    build_model(lean_dir)?;
    run_model(lean_dir, relative_fixture)
}

/// One theorem as the audit found it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checked {
    pub theorem: String,
    pub axioms: Vec<String>,
    /// Checked by Lean with no `sorry` and no axiom beyond Lean's standard three.
    pub clean: bool,
}

const STANDARD_AXIOMS: [&str; 3] = ["propext", "Classical.choice", "Quot.sound"];

/// Parse the output of `lake env lean Audit.lean`: its `AXIOMS {"name", "axioms"}` line for every
/// theorem of a Strata module.
pub fn parse_audit(output: &str) -> Vec<Checked> {
    #[derive(Deserialize)]
    struct Row {
        name: String,
        axioms: Vec<String>,
    }
    output
        .lines()
        .filter_map(|line| {
            let row: Row = serde_json::from_str(line.strip_prefix("AXIOMS ")?).ok()?;
            let (name, axioms) = (row.name, row.axioms);
            let clean = axioms
                .iter()
                .all(|axiom| STANDARD_AXIOMS.contains(&axiom.as_str()));
            Some(Checked {
                theorem: name,
                axioms,
                clean,
            })
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Correspondence {
    pub scenarios: usize,
    pub operations: usize,
    pub agree: bool,
    /// The first line on which the two outputs differ: `(line, lean, rust)`.
    pub first_difference: Option<(usize, String, String)>,
}

/// Compare two outputs line by line.
pub fn compare_outputs(scenarios: &str, lean: &str, rust: &str) -> Correspondence {
    let (a, b): (Vec<&str>, Vec<&str>) = (lean.lines().collect(), rust.lines().collect());
    let first_difference = (0..a.len().max(b.len()))
        .find(|i| a.get(*i) != b.get(*i))
        .map(|i| {
            (
                i + 1,
                a.get(i).unwrap_or(&"<missing>").to_string(),
                b.get(i).unwrap_or(&"<missing>").to_string(),
            )
        });
    Correspondence {
        scenarios: scenarios
            .lines()
            .filter(|l| l.starts_with("scenario"))
            .count(),
        operations: scenarios.lines().filter(|l| l.starts_with("op ")).count(),
        agree: first_difference.is_none(),
        first_difference,
    }
}

/// The verification report: what Lean checked, with which axioms, and whether the model and the
/// kernel agree on the fixtures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub checked_at: i64,
    pub lean_version: String,
    pub build_ok: bool,
    pub build_log_tail: String,
    pub theorems: Vec<Checked>,
    /// Theorems the obligations table names that the audit did not find.
    pub missing: Vec<String>,
    pub correspondence: Option<Correspondence>,
    pub obligations: Vec<crate::obligations::Obligation>,
    pub assumptions: Vec<String>,
    /// Everything built, every obligation's theorem is present and clean, and the fixtures agree.
    pub all_checked: bool,
    pub problem: Option<String>,
}

/// The hand-written scenarios of a committed fixture file: everything from its first scenario
/// named `h-...`. The generator writes the scenarios before them.
pub fn hand_written(file: &str) -> &str {
    if file.starts_with("scenario h-") {
        return file;
    }
    file.find("\nscenario h-").map_or("", |at| &file[at + 1..])
}

/// The seed and size of the generated part of the committed fixture file `lean/fixtures/scenarios.txt`.
pub const FIXTURE_SEED: u64 = 20_261_118;
pub const FIXTURE_COUNT: usize = 60;

/// Build the Lean project, audit its theorems and run the correspondence fixtures.
///
/// Slow (it runs the Lean toolchain) and never on a request path. `checked_at` is supplied by
/// the caller; this crate does not read the clock.
pub fn verify(lean_dir: &Path, checked_at: i64) -> Report {
    let obligations = crate::obligations::all();
    let assumptions = crate::obligations::assumptions()
        .into_iter()
        .map(str::to_string)
        .collect();
    let mut report = Report {
        checked_at,
        lean_version: String::new(),
        build_ok: false,
        build_log_tail: String::new(),
        theorems: Vec::new(),
        missing: Vec::new(),
        correspondence: None,
        obligations,
        assumptions,
        all_checked: false,
        problem: None,
    };
    let run = (|| -> Result<(), String> {
        let (_, version) = lake(lean_dir, &["env", "lean", "--version"])?;
        report.lean_version = version.lines().next().unwrap_or("").trim().to_string();
        let (built, log) = lake(lean_dir, &["build"])?;
        report.build_ok = built;
        let lines: Vec<&str> = log.lines().collect();
        report.build_log_tail = lines[lines.len().saturating_sub(12)..].join("\n");
        if !built {
            return Err("the Lean project does not build".into());
        }
        let (audited, audit) = lake(lean_dir, &["env", "lean", "Audit.lean"])?;
        if !audited {
            return Err(format!("the axiom audit failed:\n{audit}"));
        }
        report.theorems = parse_audit(&audit);
        let found: BTreeSet<&str> = report.theorems.iter().map(|t| t.theorem.as_str()).collect();
        report.missing = report
            .obligations
            .iter()
            .flat_map(|o| o.theorems.iter())
            .filter(|name| !found.contains(name.as_str()))
            .cloned()
            .collect();
        let text = std::fs::read_to_string(lean_dir.join("fixtures/scenarios.txt"))
            .map_err(|e| format!("cannot read fixtures/scenarios.txt: {e}"))?
            .replace("\r\n", "\n");
        let lean = model_output(lean_dir, "fixtures/scenarios.txt")?;
        report.correspondence = Some(compare_outputs(&text, &lean, &kernel_output(&text)));
        Ok(())
    })();
    report.problem = run.err();
    report.all_checked = report.problem.is_none()
        && report.build_ok
        && report.missing.is_empty()
        && !report.theorems.is_empty()
        && report.theorems.iter().all(|t| t.clean)
        && report.correspondence.as_ref().is_some_and(|c| c.agree);
    report
}
