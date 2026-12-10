//! Exact JSON comparison.

use serde_json::{Map, Value};
use thiserror::Error;

/// The first exact difference between two JSON values.
#[derive(Debug, Clone, PartialEq, Error)]
#[error("difference at {path}: expected {expected}, actual {actual}")]
pub struct Difference {
    /// JSON path of the difference.
    pub path: String,

    /// Expected value.
    pub expected: Value,

    /// Actual value.
    pub actual: Value,
}

/// Compares two JSON values exactly, reporting the first difference.
pub fn compare_exact(expected: &Value, actual: &Value) -> Result<(), Difference> {
    compare_at("$", expected, actual)
}

fn compare_at(path: &str, expected: &Value, actual: &Value) -> Result<(), Difference> {
    match (expected, actual) {
        (Value::Object(expected_map), Value::Object(actual_map)) => {
            compare_objects(path, expected_map, actual_map)
        }
        (Value::Array(expected_items), Value::Array(actual_items)) => {
            compare_arrays(path, expected_items, actual_items)
        }
        _ if expected == actual => Ok(()),
        _ => Err(diff(path.to_owned(), expected, actual)),
    }
}

fn compare_objects(
    path: &str,
    expected: &Map<String, Value>,
    actual: &Map<String, Value>,
) -> Result<(), Difference> {
    for (key, expected_value) in expected {
        let child = format!("{path}.{key}");
        let Some(actual_value) = actual.get(key) else {
            return Err(diff(child, expected_value, &Value::Null));
        };
        compare_at(&child, expected_value, actual_value)?;
    }
    for (key, actual_value) in actual {
        if !expected.contains_key(key) {
            return Err(diff(format!("{path}.{key}"), &Value::Null, actual_value));
        }
    }

    Ok(())
}

fn compare_arrays(path: &str, expected: &[Value], actual: &[Value]) -> Result<(), Difference> {
    if expected.len() != actual.len() {
        return Err(diff(
            format!("{path}.length"),
            &Value::from(expected.len()),
            &Value::from(actual.len()),
        ));
    }
    for (index, (expected_value, actual_value)) in expected.iter().zip(actual).enumerate() {
        compare_at(&format!("{path}[{index}]"), expected_value, actual_value)?;
    }

    Ok(())
}

fn diff(path: String, expected: &Value, actual: &Value) -> Difference {
    Difference {
        path,
        expected: expected.clone(),
        actual: actual.clone(),
    }
}
