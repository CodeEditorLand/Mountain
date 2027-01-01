//! # CreateEffectForRequest::MainThread::Utilities::HandleValue: stored handle to numeric value

/// Converts an ext-host registry key to the numeric handle the vanilla RPC
/// expects, keeping the raw text for non-numeric keys.
pub fn Fn(Text:&str) -> Value {

	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

use serde_json::{Value, json};
