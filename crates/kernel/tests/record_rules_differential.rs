//! The page refuses a draft only where the kernel refuses it (CMS-2992).
//!
//! A seeded generator writes drafts of creates and updates of one object type whose fields have
//! defaults (a literal, arithmetic, the principal), normalised text (NFC, emoji), limits, a list
//! and constraints. Each draft is stepped through the kernel, and the record rules the kernel
//! sends the editor for the same reader and time are written beside it with the kernel's verdict.
//! `record-rules-cases.mjs` runs the page's own check (`web/src/kernel/record-rules.js`) on every
//! case under node and fails on any draft the page refuses and the kernel accepts, and on any
//! refusal of the kernel's that the page's own `disagreement` says the page should have foreseen. A page that
//! refuses wrongly sends nothing, so no disagreement at run time can show it: this table is where
//! such a flaw is caught.
//!
//! The run needs `node`; it fails naming it when node is missing, unless
//! `STRATA_SKIP_NODE_TESTS=1` says to skip it knowingly.

use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use strata_kernel::editor_rules::record_rules;
use strata_kernel::rules::{roles_of, Lookup};
use strata_kernel::testkit::*;
use strata_kernel::*;

const CASES: usize = 600;
const SEED: u64 = 0x5eed_2992;

/// A fixed-seed xorshift generator, so a failing case is the same on every run.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn rule(text: &str) -> Expr {
    strata_model_core::tenant_rule_language::parse(text).expect("rule parses")
}

/// The notes tenant with an object type `probe` whose fields exercise what a create completes.
fn world() -> World {
    let probe = object("probe");
    let fields = vec![
        FieldDef {
            normalise: Some(Normalisation::Nfc),
            ..field_def("title", FieldType::Str, true)
        },
        FieldDef {
            default: Some(rule("'draft'")),
            ..field_def("status", FieldType::Str, true)
        },
        FieldDef {
            default: Some(rule("1 + 1")),
            ..field_def("count", FieldType::Int, false)
        },
        FieldDef {
            default: Some(Expr::Principal),
            ..field_def("owner", FieldType::Str, true)
        },
        field_def("tags", FieldType::List(Box::new(FieldType::Str)), false),
        FieldDef {
            normalise: Some(Normalisation::Emoji),
            ..field_def("mood", FieldType::Str, false)
        },
    ];
    let mut changes = vec![SchemaChange::DefineObject {
        id: probe.clone(),
        label: "Probe".into(),
    }];
    for field in fields {
        changes.push(SchemaChange::DefineField {
            object: probe.clone(),
            field,
        });
    }
    for (id, text, message) in [
        (
            "title_short",
            "len(new.title) <= 4",
            "A title has at most 4 characters",
        ),
        ("count_small", "new.count < 5", "A count is below 5"),
    ] {
        changes.push(SchemaChange::DefineConstraint {
            object: probe.clone(),
            constraint: ConstraintDef {
                id: ConstraintId::new(id).expect("id"),
                expr: rule(text),
                message: message.into(),
            },
        });
    }
    let intent = Intent::ChangeSchema {
        changes,
        expected_version: None,
        existing: ExistingData::Reject,
    };
    notes_world()
        .step(&intent, &ctx("alpha", user("alpha:owner"), 9_000))
        .expect("the owner defines the probe type")
        .0
}

/// A value of a field, or null, or absent (`None`), drawn so that limits, normalisation and
/// defaults are each reached.
fn draw(rng: &mut Seeded, id: &str) -> Option<Value> {
    match rng.below(5) {
        0 => return None,
        1 => return Some(Value::Null),
        _ => {}
    }
    let pick = rng.below(4);
    Some(match id {
        // NFC turns "e" + U+0301 (3 bytes) into "é" (2 bytes): over the limit raw, under it stored.
        "title" => match pick {
            0 => text("ab"),
            1 => text(&"e\u{301}".repeat(1 + rng.below(6) as usize)),
            2 => text(&"e\u{301}".repeat(30_000)),
            _ => text(&"x".repeat(70_000)),
        },
        "status" => text(["draft", "", "published", "x"][pick as usize]),
        "count" => Value::Int([0, 4, 5, 9][pick as usize]),
        "owner" => text(["alpha:owner", "someone", "", "o"][pick as usize]),
        "tags" => Value::List(match pick {
            0 => vec![],
            1 => vec![text("a"), text("b")],
            2 => (0..1_001).map(|_| text("t")).collect(),
            _ => vec![text(&"e\u{301}".repeat(30_000))],
        }),
        _ => match pick {
            0 => text("\u{263a}"),
            1 => text("calm"),
            2 => text(&"\u{263a}".repeat(21_845)),
            _ => text(&"e\u{301}".repeat(30_000)),
        },
    })
}

/// A value in the records endpoint's wire form.
fn wire(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Str(s) => json!(s),
        Value::Int(n) => json!(n),
        Value::Bool(b) => json!(b),
        Value::List(items) => Json::Array(items.iter().map(wire).collect()),
        other => panic!("no wire form in this test for {other:?}"),
    }
}

fn wire_fields(fields: &BTreeMap<FieldId, Value>) -> Json {
    Json::Object(
        fields
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), wire(v)))
            .collect(),
    )
}

const FIELDS: [&str; 6] = ["title", "status", "count", "owner", "tags", "mood"];

/// Verifies: CMS-2992, CMS-2993, CMS-2994, CMS-2995
#[test]
fn the_page_refuses_only_drafts_the_kernel_refuses() {
    let world = world();
    let alpha = tenant_id("alpha");
    let probe = object("probe");
    let principal = user("alpha:owner");
    let now = 9_100;
    let context = ctx("alpha", principal.clone(), now);

    // A stored record for the updates.
    let seed: BTreeMap<FieldId, Value> = [(field("title"), text("abc"))].into_iter().collect();
    let (world, _) = world
        .step(
            &Intent::CreateRecord {
                object: probe.clone(),
                fields: seed,
            },
            &context,
        )
        .expect("the seed record is created");
    let tenant = world.tenants.get(&alpha).expect("alpha").clone();
    let def = tenant.schema.objects.get(&probe).expect("probe").clone();
    let stored = tenant
        .records_of(&probe)
        .next()
        .map(|record| record.clone())
        .expect("the seed record");
    let lookup = Lookup {
        tenant: &tenant,
        coverage: &Coverage::Complete,
    };
    let roles: Vec<String> = roles_of(&tenant, &principal)
        .iter()
        .map(|r| r.as_str().to_string())
        .collect();

    let mut rng = Seeded(SEED);
    let mut cases = Vec::new();
    for index in 0..CASES {
        let update = rng.below(3) == 0;
        let mut fields = BTreeMap::new();
        for id in FIELDS {
            if let Some(value) = draw(&mut rng, id) {
                fields.insert(field(id), value);
            }
        }
        let request = wire_fields(&fields);
        let intent = if update {
            Intent::UpdateRecord {
                object: probe.clone(),
                id: stored.id,
                fields,
                expected_version: None,
            }
        } else {
            Intent::CreateRecord {
                object: probe.clone(),
                fields,
            }
        };
        let outcome = world.step(&intent, &context);
        let rules = record_rules(
            lookup,
            &principal,
            Timestamp(now),
            &def,
            update.then_some(&stored),
        )
        .expect("the kernel describes probe to its owner");
        cases.push(json!({
            "index": index,
            "rules": rules,
            "request": request,
            "old": if update { wire_fields(&stored.fields) } else { Json::Null },
            "principal": "alpha:owner",
            "roles": roles,
            "now": now,
            "kernel": match &outcome {
                Ok(_) => json!({ "accepted": true }),
                Err(e) => json!({
                    "accepted": false,
                    "kind": format!("{:?}", e.kind),
                    "message": e.message,
                    "failed": e.evidence.iter().filter(|c| !c.passed).map(|c| json!({ "rule": c.rule, "detail": c.detail })).collect::<Vec<_>>(),
                }),
            },
        }));
    }
    let accepted = cases
        .iter()
        .filter(|c| c["kernel"]["accepted"] == true)
        .count();
    assert!(
        accepted > 20 && accepted < CASES - 20,
        "the table is not vacuous: {accepted} of {CASES} accepted"
    );

    if std::env::var("STRATA_SKIP_NODE_TESTS").as_deref() == Ok("1") {
        eprintln!("skipped knowingly: STRATA_SKIP_NODE_TESTS=1");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir =
        std::env::temp_dir().join(format!("record-rules-differential-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let table = dir.join("cases.json");
    std::fs::write(&table, serde_json::to_vec(&cases).expect("json")).expect("write cases");
    let run = Command::new("node")
        .arg(root.join("crates/kernel/tests/record-rules-cases.mjs"))
        .arg(root.join("web/src/kernel/record-rules.js"))
        .arg(&table)
        .output()
        .unwrap_or_else(|e| panic!("this test needs node on the PATH ({e}); set STRATA_SKIP_NODE_TESTS=1 to skip it knowingly"));
    let _ = std::fs::remove_dir_all(&dir);
    let out = String::from_utf8_lossy(&run.stdout);
    let err = String::from_utf8_lossy(&run.stderr);
    assert!(
        run.status.success(),
        "the page and the kernel disagree:\n{out}\n{err}"
    );
    eprintln!("{}", out.trim());
}
