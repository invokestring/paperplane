use std::fmt::Debug;

use serde::Serialize;
use serde::de::DeserializeOwned;

fn round_trip<T: DeserializeOwned + Serialize + PartialEq + Debug + Clone>(source: &str) -> T {
    let value: T = serde_json::from_str(source).unwrap();
    let serialized = serde_json::to_value(&value).unwrap();
    assert_eq!(serde_json::to_value(value.clone()).unwrap(), serialized);
    let reparsed: T = serde_json::from_value(serialized).unwrap();
    assert_eq!(value, reparsed);
    value
}

fn preserves_keys<T: Serialize>(value: &T, source: &str) {
    fn compare(expected: &serde_json::Value, actual: &serde_json::Value, path: &str) {
        match (expected, actual) {
            (serde_json::Value::Object(expected), serde_json::Value::Object(actual)) => {
                assert_eq!(
                    expected.keys().collect::<Vec<_>>(),
                    actual.keys().collect::<Vec<_>>(),
                    "{path}"
                );
                for (key, expected) in expected {
                    compare(expected, &actual[key], &format!("{path}.{key}"));
                }
            }
            (serde_json::Value::Array(expected), serde_json::Value::Array(actual)) => {
                assert_eq!(expected.len(), actual.len(), "{path}");
                for (index, (expected, actual)) in expected.iter().zip(actual).enumerate() {
                    compare(expected, actual, &format!("{path}[{index}]"));
                }
            }
            _ => assert_eq!(expected, actual, "{path}"),
        }
    }
    compare(
        &serde_json::from_str(source).unwrap(),
        &serde_json::to_value(value).unwrap(),
        "$",
    );
}
