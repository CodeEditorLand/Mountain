//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Values::EstimateTokens: token estimate

/// Estimates a token count from the serialized size of a value.
pub(in super::super) fn Fn(Value:&Value) -> u64 {

	let Length = match Value {
		Value::String(Text) => Text.len(),

		_ => Value.to_string().len(),
	};

	((Length / 4) as u64).max(1)
}

use serde_json::Value;
