//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Parameters::DynamicProviderArgs: dynamic-provider argument reader

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt;

/// Reads the dynamic-provider arguments `(providerId, clientId)` from named
/// fields or positional indices `0` and `1`.
pub(in super::super) fn Fn(Parameters:&Value) -> (String, String) {
	let ProviderID = Parameters
		.get("providerId")
		.or_else(|| Parameters.get("authProviderId"))
		.or_else(|| Parameters.get("id"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 0));

	let ClientID = Parameters
		.get("clientId")
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 1));

	(ProviderID, ClientID)
}
