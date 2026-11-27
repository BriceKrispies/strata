//! Composite index keys over folded strings (D-8706): the field-count limit, the key limit after
//! folding at its boundary, the pinned fold, and that the byte order of keys is the order of the
//! folded tuples.

use strata_kernel::composite::{self, MAX_COMPOSITE_FIELDS};
use strata_kernel::query_plan::INDEX_KEY_BYTES;
use strata_kernel::testkit::*;
use strata_kernel::*;

fn s(text: &str) -> Value {
    Value::Str(text.to_string())
}

/// A composite index of four fields is accepted and one of five refused with `limit-exceeded`.
// Verifies: SCL-021
#[test]
fn a_composite_index_holds_four_fields_and_not_five() {
    let names: Vec<FieldId> = ["a", "b", "c", "d", "e"].iter().map(|n| field(n)).collect();
    assert_eq!(MAX_COMPOSITE_FIELDS, 4);
    assert!(composite::check_fields(&names[..4]).is_ok());
    let refused = composite::check_fields(&names).unwrap_err();
    assert_eq!(refused.kind, ErrorKind::LimitExceeded);
    assert!(composite::check_fields(&[]).is_err());
    assert!(composite::check_fields(&[field("a"), field("a")]).is_err());
}

/// The key limit applies after folding, at its boundary: a string whose key is exactly the limit
/// has a key, one byte more has none (a marker row), and a string that fits unfolded but grows
/// past the limit when folded has none.
// SCL-019 (found through a marker row on every store) waits for composite indexes in the stores.
#[test]
fn the_key_limit_applies_after_folding_at_its_boundary() {
    // One kind byte and a two-byte terminator around the folded bytes.
    let fits = "a".repeat(INDEX_KEY_BYTES - 3);
    assert_eq!(
        composite::key(&[s(&fits)]).map(|k| k.len()),
        Some(INDEX_KEY_BYTES)
    );
    let over = "a".repeat(INDEX_KEY_BYTES - 2);
    assert_eq!(composite::key(&[s(&over)]), None);
    // U+023A is two bytes and folds to U+2C65, three bytes.
    let grows = format!("{}a", "\u{23A}".repeat((INDEX_KEY_BYTES - 4) / 2));
    assert_eq!(grows.len(), INDEX_KEY_BYTES - 3, "it would fit unfolded");
    assert!(composite::fold(&grows).len() > grows.len());
    assert_eq!(
        composite::key(&[s(&grows)]),
        None,
        "folded, it is over the limit"
    );
    // Over the four fields, the limit is on the whole key.
    let quarter = "b".repeat(INDEX_KEY_BYTES / 4 - 3);
    let four: Vec<Value> = (0..4).map(|_| s(&quarter)).collect();
    assert_eq!(
        composite::key(&four).map(|k| k.len()),
        Some(INDEX_KEY_BYTES)
    );
    let mut five_more = four.clone();
    five_more[3] = s(&format!("{quarter}b"));
    assert_eq!(composite::key(&five_more), None);
}

/// The pinned fold: the Unicode simple case fold. `Bob` and `bob` share a key; capital sharp s
/// folds to `ß`, never `ss`; dotted capital I stays itself; long s folds to `s`; final sigma and
/// capital sigma fold to `σ`.
// Verifies: SCL-020
#[test]
fn the_fold_is_pinned() {
    assert_eq!(composite::key(&[s("Bob")]), composite::key(&[s("bob")]));
    assert_eq!(composite::fold("STRASSE ẞ"), "strasse ß");
    assert_eq!(composite::fold("İstanbul"), "İstanbul");
    assert_eq!(composite::fold("ſtraße"), "straße");
    assert_eq!(composite::fold("ΟΔΟΣ οδος"), "οδοσ οδοσ");
    assert_eq!(composite::key(&[s("ſ")]), composite::key(&[s("S")]));
    assert_ne!(composite::key(&[s("ß")]), composite::key(&[s("ss")]));
    // "Bob" orders after "alice" by bytes, and before it is folded order says nothing else.
    assert!(composite::key(&[s("alice")]) < composite::key(&[s("Bob")]));
}

struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

fn random_value(rng: &mut Lcg, depth: u32) -> Value {
    const WORDS: [&str; 8] = ["", "a", "A", "ab", "a\u{0}", "Ⱥ", "ß", "İ"];
    match rng.below(if depth > 0 { 6 } else { 7 }) {
        0 => Value::Null,
        1 => Value::Bool(rng.below(2) == 0),
        2 => Value::Int(match rng.below(4) {
            0 => i64::MIN,
            1 => i64::MAX,
            _ => rng.below(9) as i64 - 4,
        }),
        3 => {
            let parts = rng.below(3);
            Value::Str((0..parts).map(|_| WORDS[rng.below(8) as usize]).collect())
        }
        4 => Value::Time(rng.below(5) as i64 - 2),
        5 => Value::Ref(RecordId(rng.below(4))),
        _ => Value::List(
            (0..rng.below(3))
                .map(|_| random_value(rng, depth + 1))
                .collect(),
        ),
    }
}

fn folded(value: &Value) -> Value {
    match value {
        Value::Str(text) => Value::Str(composite::fold(text)),
        Value::List(items) => Value::List(items.iter().map(folded).collect()),
        other => other.clone(),
    }
}

/// Keys compared as bytes order like the tuples of folded values: the order every store must keep.
// Verifies: SCL-020
#[test]
fn keys_order_as_the_folded_tuples() {
    let mut rng = Lcg(0x0620);
    for _ in 0..20_000 {
        let n = 1 + rng.below(4) as usize;
        let a: Vec<Value> = (0..n).map(|_| random_value(&mut rng, 0)).collect();
        let b: Vec<Value> = (0..n).map(|_| random_value(&mut rng, 0)).collect();
        let (ka, kb) = (composite::key(&a).unwrap(), composite::key(&b).unwrap());
        let fa: Vec<Value> = a.iter().map(folded).collect();
        let fb: Vec<Value> = b.iter().map(folded).collect();
        assert_eq!(ka.cmp(&kb), fa.cmp(&fb), "{a:?} vs {b:?}");
    }
}

/// A folded prefix is a run of keys: every key with the prefix lies between the prefix and its end.
#[test]
fn a_folded_prefix_is_a_run_of_keys() {
    let lead = [s("team")];
    let start = composite::string_prefix(&lead, "BO").unwrap();
    let end = composite::prefix_end(&start).unwrap();
    for (name, inside) in [
        ("Bob", true),
        ("bonnie", true),
        ("bo", true),
        ("alice", false),
        ("bp", false),
    ] {
        let k = composite::key(&[s("team"), s(name)]).unwrap();
        assert_eq!(k >= start && k < end, inside, "{name}");
    }
}

/// The fold is exactly the simple case fold of the Unicode data file, for every code point: each
/// mapping of status C or S, and every other code point to itself. The table is generated from
/// the file (`scripts/gen-case-fold.mjs`); this reads the file again.
// Verifies: SCL-020
#[test]
fn the_fold_is_the_simple_case_fold_of_unicode_16() {
    let data = include_str!("../data/CaseFolding-16.0.0.txt");
    let mut expected = std::collections::BTreeMap::new();
    for line in data.lines() {
        let body = line.split('#').next().unwrap().trim();
        if body.is_empty() {
            continue;
        }
        let parts: Vec<&str> = body.split(';').map(str::trim).collect();
        if parts[1] == "C" || parts[1] == "S" {
            let from = u32::from_str_radix(parts[0], 16).unwrap();
            let to = u32::from_str_radix(parts[2], 16).unwrap();
            expected.insert(from, to);
        }
    }
    assert_eq!(expected.len(), 1484);
    let mut folded = 0;
    for code in 0..=0x10FFFFu32 {
        let Some(c) = char::from_u32(code) else {
            continue;
        };
        let want = expected.get(&code).copied().unwrap_or(code);
        assert_eq!(composite::fold_char(c) as u32, want, "U+{code:04X}");
        folded += usize::from(want != code);
    }
    assert_eq!(folded, 1484);
}
