//! # CreateEffectForRequest::Configuration::Request::InspectRequestOf: inspect request parser

/// Parses an inspect request (`config.get` / `Configuration.Inspect`) from the
/// object `{ key | section, overrides? }` or positional `[key, overrides?]`
/// shape.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(Parameters:&Value) -> (String, Overrides::Struct) {
	if let Some(Object) = Parameters.as_object() {
		let Key = Object
			.get("key")
			.or_else(|| Object.get("section"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Overrides = Object
			.get("overrides")
			.or_else(|| Object.get("scope"))
			.map(|Value| OverridesOf(Some(Value)))
			.unwrap_or_default();

		return (Key, Overrides);
	}

	(StringAt(Parameters, 0), OverridesOf(Parameters.get(1)))
}

use Common::Configuration::DTO::Overrides;
use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt;

use super::super::Overrides::OverridesOf::Fn as OverridesOf;
