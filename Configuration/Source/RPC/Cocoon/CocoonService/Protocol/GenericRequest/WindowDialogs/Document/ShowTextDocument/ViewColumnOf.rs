//! # WindowDialogs::Document::ShowTextDocument::ViewColumnOf: view-column reader

/// Reads the view column from the normalized object, its nested `options`, or
/// the positional options object. An explicit `viewColumn` wins over a 0-based
/// `position`.
pub(super) fn Fn(Options: &Value, Nested: &Value) -> Option<i64> {
	if let Some(Column) = Options.get("viewColumn").and_then(Value::as_i64) {
		return Some(Column);
	}

	if let Some(Position) = Options.get("position").and_then(Value::as_i64) {
		return super::ViewColumnFromPosition::Fn(Position);
	}

	if let Some(Column) = Nested.get("viewColumn").and_then(Value::as_i64) {
		return Some(Column);
	}

	if let Some(Position) = Nested.get("position").and_then(Value::as_i64) {
		return super::ViewColumnFromPosition::Fn(Position);
	}

	None
}

use serde_json::Value;
