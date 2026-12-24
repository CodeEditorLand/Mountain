//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Uri::UriOpenerPriorityOf: opener priority reader

use serde_json::Value;

/// Reads an optional numeric priority from an opener `options` object.
pub(crate) fn Fn(Options:&Value) -> Option<i64> {
	Options.get("priority").and_then(Value::as_i64).or_else(|| {
		Options
			.get("priority")
			.and_then(Value::as_f64)
			.map(|Number| Number as i64)
	})
}
