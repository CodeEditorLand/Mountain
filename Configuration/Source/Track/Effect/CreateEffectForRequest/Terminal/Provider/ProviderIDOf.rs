//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Provider::ProviderIDOf: provider id reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: reads the provider id from a named
//!   `providerId`/`id`/`provider_id` field (string or numeric handle), a
//!   `handle`/`providerHandle` field, or positional index `0`.
//!
//! ## Limits
//!
//! - Returns an empty string when no id field or positional value is present.

/// Reads the provider id from a named `providerId`/`id`/`provider_id` field
/// (string or numeric handle), a `handle`/`providerHandle` field, or
/// positional index `0`. One helper serves both the registration arms and the
/// provider-callback arms so the named/positional shapes stay in lockstep.
pub(crate) fn Fn(Parameters:&Value) -> String {

	for Key in ["providerId", "id", "provider_id"] {
		if let Some(Raw) = Parameters.get(Key) {
			if let Some(Text) = Raw.as_str() {
				return Text.to_string();
			}

			if let Some(Number) = Raw.as_u64() {
				return Number.to_string();
			}
		}
	}

	if let Some(Handle) = Parameters
		.get("handle")
		.or_else(|| Parameters.get("providerHandle"))
		.and_then(Value::as_u64)

	{
		return Handle.to_string();
	}

	match Parameters.get(0) {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Number(Number)) => Number.to_string(),

		_ => String::new(),
	}
}

use serde_json::Value;
