//! # CreateEffectForRequest::FileWatcher::Handle::HandleOf: handle-shaped value reader

/// Reads a handle-shaped value (string or number) into its string form.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Value:&Value,
) -> String {

	match Value {
		Value::String(S) => S.clone(),

		Value::Number(N) => N.to_string(),

		_ => String::new(),
	}
}

use serde_json::Value;
