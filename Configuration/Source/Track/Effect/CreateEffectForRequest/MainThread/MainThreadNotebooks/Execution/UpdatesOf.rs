//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Execution::UpdatesOf: execution update extractor

/// Extracts the update array from a bare array or a `{ value: [...] }`
/// serializable-buffer envelope.
pub(in super::super) fn Fn(Raw:&Value) -> Vec<Value> {

	Raw.get("value")
		.and_then(Value::as_array)
		.cloned()
		.or_else(|| Raw.as_array().cloned())
		.unwrap_or_default()
}

use serde_json::Value;
