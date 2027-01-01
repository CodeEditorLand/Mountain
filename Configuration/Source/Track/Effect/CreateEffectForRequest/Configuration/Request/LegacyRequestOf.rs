//! # CreateEffectForRequest::Configuration::Request::LegacyRequestOf: legacy request parser

/// Parses the legacy `config.update` / `Configuration.Update` shapes.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(
	Parameters: &Value,
) -> ConfigurationRequest {
	match Parameters.as_object() {
		Some(Object) => {
			let Value_ = Object.get("value").cloned().unwrap_or(Value::Null);

			ConfigurationRequest {
				Key: Object
					.get("key")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Overrides: OverridesOf(Object.get("overrides")),

				ScopeToLanguage: ScopeToLanguageOf(
					Object.get("scopeToLanguage"),
				),

				Target: LegacyTargetOf(Object.get("target")),

				Value: Value_,
			}
		},

		None => {
			ConfigurationRequest {
				Key: StringAt(Parameters, 0),

				Overrides: OverridesOf(Parameters.get(3)),

				ScopeToLanguage: ScopeToLanguageOf(Parameters.get(4)),

				Target: LegacyTargetOf(Parameters.get(2)),

				Value: ValAt(Parameters, 1),
			}
		},
	}
}

use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::{
	Text::StringAt::Fn as StringAt,
	Value::ValAt::Fn as ValAt,
};
use super::{
	super::{
		Overrides::{
			OverridesOf::Fn as OverridesOf,
			ScopeToLanguageOf::Fn as ScopeToLanguageOf,
		},
		Target::LegacyTargetOf::Fn as LegacyTargetOf,
	},
	ConfigurationRequest::RequestConfigurationRequest as ConfigurationRequest,
};
