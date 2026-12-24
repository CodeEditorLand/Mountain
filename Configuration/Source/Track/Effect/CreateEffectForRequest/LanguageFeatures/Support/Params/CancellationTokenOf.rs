//! # CreateEffectForRequest::LanguageFeatures::Support::Params::CancellationTokenOf: cancellation-token reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<String>`: extracts the cancellation token (renderer
//!   request id) from a `$provide*` / `$prepare*` wire's positional array or
//!   named object.
//!
//! ## Limits
//!
//! - Requires at least `[handle, argument, token]` so a two-argument call is
//!   not mistaken for a cancellation token.

use serde_json::Value;

/// Extracts the cancellation token (renderer request id) from a `$provide*` /
/// `$prepare*` wire's positional array or named object. The token is the last
/// positional argument; a string is the request id and an object may carry
/// `requestId` / `requestID` / `id`.
pub fn Fn(Parameters:&Value) -> Option<String> {
	let Candidate = match Parameters {
		// Require at least `[handle, argument, token]` so a two-argument call
		// whose second argument is a string (for example the workspace-symbol
		// query) is not mistaken for a cancellation token.
		Value::Array(Items) if Items.len() >= 3 => Items.last(),

		Value::Array(_) => None,

		Value::Object(Object) => {
			Object
				.get("cancellationToken")
				.or_else(|| Object.get("token"))
				.or_else(|| Object.get("requestId"))
		},

		_ => None,
	};

	let Candidate = Candidate?;

	match Candidate {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("requestId")
				.or_else(|| Object.get("requestID"))
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}
