//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Parameters::ProviderIDOf: provider id reader

/// Reads the provider id from a named `id`/`providerId` field or positional
/// index `0`.
pub(in super::super) fn Fn(Parameters: &Value) -> String {
	Parameters
		.get("providerId")
		.or_else(|| Parameters.get("id"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 0))
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt;
