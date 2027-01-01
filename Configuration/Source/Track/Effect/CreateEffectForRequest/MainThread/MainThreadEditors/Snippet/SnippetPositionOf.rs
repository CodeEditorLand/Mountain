//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::SnippetPositionOf: snippet position reader

/// Reads one line/column field: a 1-based `Name` on the range or a 0-based
/// `Pointer` path that is converted to 1-based.
pub fn Fn(Range: &Value, Name: &str, Pointer: &str) -> Option<i64> {
	if let Some(Value) = Range.get(Name).and_then(Value::as_i64) {
		return Some(Value);
	}

	Range.pointer(Pointer).and_then(Value::as_i64).map(|Each| Each + 1)
}

use serde_json::Value;
