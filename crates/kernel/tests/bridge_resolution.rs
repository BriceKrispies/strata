//! The borrowed results of swapped functions (docs/design/noema-swap-in.md, "Borrowed results and
//! generic parameters"): the Noema code computes the value, and the bridge returns a reference to a
//! place of the arguments (or a constant of the body) holding that value. Each case pins the place
//! as well as the value: a reference outside the arguments, or to an unequal place, fails here.

use strata_kernel::blocks::ValueType;
use strata_kernel::bulk::BulkKind;
use strata_kernel::query_plan::stat_values;
use strata_kernel::settings::{
    write_capability, SETTING_WRITE_PERSON, SETTING_WRITE_TEAM, SETTING_WRITE_TENANT,
};
use strata_kernel::types::{SettingLevel, Value};

#[test]
fn a_static_text_resolves_to_the_constant_or_literal_of_its_body() {
    assert_eq!(write_capability(SettingLevel::Platform), None);
    assert_eq!(
        write_capability(SettingLevel::Tenant),
        Some(SETTING_WRITE_TENANT)
    );
    assert_eq!(
        write_capability(SettingLevel::Team),
        Some(SETTING_WRITE_TEAM)
    );
    assert_eq!(
        write_capability(SettingLevel::Person),
        Some(SETTING_WRITE_PERSON)
    );
    for (t, text) in [
        (ValueType::Str, "str"),
        (ValueType::Int, "int"),
        (ValueType::Bool, "bool"),
        (ValueType::Time, "time"),
    ] {
        assert_eq!(t.as_str(), text);
        assert_eq!(ValueType::parse(t.as_str()), Some(t));
    }
    let names: Vec<&'static str> = [BulkKind::Load, BulkKind::Update, BulkKind::Delete]
        .into_iter()
        .map(BulkKind::name)
        .collect();
    assert_eq!(names, ["load", "update", "delete"]);
}

#[test]
fn a_borrowed_element_is_a_place_of_the_argument() {
    let list = Value::List(vec![
        Value::Int(1),
        Value::Str("a".into()),
        Value::Int(2),
        Value::Int(1),
    ]);
    let Value::List(items) = &list else {
        unreachable!()
    };
    let got = stat_values(Some(&list)).expect("a list has values");
    assert_eq!(got.len(), items.len());
    for (k, g) in got.iter().enumerate() {
        assert_eq!(*g, &items[k]);
        // A place of the argument: equal values may resolve to either of their places.
        assert!(
            items.iter().any(|i| std::ptr::eq(*g, i)),
            "item {k} is not a place of the argument"
        );
    }
    for k in 1..3 {
        assert!(
            std::ptr::eq(got[k], &items[k]),
            "a value held once resolves to its own place"
        );
    }
    let scalar = Value::Str("x".into());
    let got = stat_values(Some(&scalar)).expect("a scalar is one value");
    assert!(got.len() == 1 && std::ptr::eq(got[0], &scalar));
    assert_eq!(stat_values(Some(&Value::Null)), None);
    assert_eq!(stat_values(None), None);
}
