//! Unit tests of field values.
use serde_json::json;

use super::*;
use crate::tasks::fields::model::FieldKind;

#[test]
fn values_are_parsed_by_kind() {
    let id = Uuid::now_v7();
    assert_eq!(
        FieldValue::parse(FieldKind::Number, &json!(2.5)),
        Ok(FieldValue::Number(2.5))
    );
    assert_eq!(
        FieldValue::parse(FieldKind::Checkbox, &json!(true)),
        Ok(FieldValue::Checkbox(true))
    );
    assert_eq!(
        FieldValue::parse(FieldKind::Dropdown, &json!(id.to_string())),
        Ok(FieldValue::Dropdown(id))
    );
    assert!(FieldValue::parse(FieldKind::Number, &json!("2")).is_err());
    assert!(FieldValue::parse(FieldKind::Text, &json!("  ")).is_err());
    assert!(FieldValue::parse(FieldKind::Date, &json!("2026-02-30")).is_err());
    assert!(FieldValue::parse(FieldKind::Url, &json!("javascript:alert(1)")).is_err());
    assert!(FieldValue::parse(FieldKind::Url, &json!("https://")).is_err());
    assert!(FieldValue::parse(FieldKind::Url, &json!("https://example.com/a b")).is_err());
    assert!(FieldValue::parse(FieldKind::Email, &json!("not an email")).is_err());
    let labels = json!([id.to_string(), id.to_string()]);
    assert!(FieldValue::parse(FieldKind::Labels, &labels).is_err());
    assert!(FieldValue::parse(FieldKind::Labels, &json!([])).is_err());
}

#[test]
fn number_sort_keys_keep_the_order_of_the_numbers() {
    let numbers = [-1e300, -2.5, -1.0, -0.001, 0.0, 0.001, 1.0, 2.5, 1e300];
    let keys: Vec<i64> = numbers
        .iter()
        .map(|number| number_sort_key(*number))
        .collect();
    assert!(keys.windows(2).all(|pair| pair[0] < pair[1]), "{keys:?}");
    assert!(keys.iter().all(|key| *key < i64::MAX));
}

#[test]
fn match_keys_are_canonical() {
    let text = FieldValue::parse(FieldKind::Email, &json!("Ana@Example.com")).unwrap();
    assert_eq!(text.match_key(), Some("ana@example.com".into()));
    let date = FieldValue::parse(FieldKind::Date, &json!("2026-11-19")).unwrap();
    assert_eq!(date.match_key(), Some("2026-11-19".into()));
}
