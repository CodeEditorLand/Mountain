//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Parameters::SessionOptionsOf: session options reader

/// Reads the `AuthenticationGetSessionOptions` object from positional index
/// `4` (`MainThreadAuthenticationShape.$getSession(providerId, scopes,
/// extensionId, extensionName, options)`) or a named `options` field.
pub(in super::super) fn Fn(Parameters: &Value) -> Option<Value> {
	Parameters
		.get(4)
		.or_else(|| Parameters.get("options"))
		.filter(|Each| Each.is_object())
		.cloned()
}

use serde_json::Value;
