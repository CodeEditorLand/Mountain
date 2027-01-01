//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::URI::URIOpenerPriorityOf: opener priority reader

/// Reads an optional numeric priority from an opener `options` object.
pub(crate) fn Fn(Options: &Value) -> Option<i64> {
	Options.get("priority").and_then(Value::as_i64).or_else(|| {
		Options
			.get("priority")
			.and_then(Value::as_f64)
			.map(|Number| Number as i64)
	})
}

use serde_json::Value;
