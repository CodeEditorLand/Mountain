//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Values::ArrayOf: array payload reader

/// Extracts an array from a bare array or a `{ value: [...] }` envelope.
pub(in super::super) fn Fn(Raw: &Value) -> Vec<Value> {
	Raw.get("value")
		.and_then(Value::as_array)
		.cloned()
		.or_else(|| Raw.as_array().cloned())
		.unwrap_or_default()
}

use serde_json::Value;
