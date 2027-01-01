//! # CreateEffectForRequest::Configuration::Request::MainThreadRequestOf: MainThread request parser

/// Parses the MainThreadConfiguration positional shape.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(
	Parameters: &Value,

	Remove: bool,
) -> ConfigurationRequest {
	if let Some(Object) = Parameters.as_object() {
		let Key =
			Object.get("key").and_then(Value::as_str).unwrap_or("").to_string();

		let Value_ = if Remove {
			Value::Null
		} else {
			Object.get("value").cloned().unwrap_or(Value::Null)
		};

		return ConfigurationRequest {
			Key,

			Overrides: OverridesOf(Object.get("overrides")),

			ScopeToLanguage: ScopeToLanguageOf(Object.get("scopeToLanguage")),

			Target: TargetFromInternal(
				Object.get("target").and_then(Value::as_u64),
			),

			Value: Value_,
		};
	}

	let Target = TargetFromInternal(Parameters.get(0).and_then(Value::as_u64));

	let Key = StringAt(Parameters, 1);

	if Remove {
		ConfigurationRequest {
			Key,

			Overrides: OverridesOf(Parameters.get(2)),

			ScopeToLanguage: ScopeToLanguageOf(Parameters.get(3)),

			Target,

			Value: Value::Null,
		}
	} else {
		ConfigurationRequest {
			Key,

			Overrides: OverridesOf(Parameters.get(3)),

			ScopeToLanguage: ScopeToLanguageOf(Parameters.get(4)),

			Target,

			Value: ValAt(Parameters, 2),
		}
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
		Target::TargetFromInternal::Fn as TargetFromInternal,
	},
	ConfigurationRequest::RequestConfigurationRequest as ConfigurationRequest,
};
