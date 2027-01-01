//! # CreateEffectForRequest::Configuration::Overrides::OverridesOf: serialized overrides parser

/// Parses a serialized `Overrides::DTOOverrides` from an optional wire value.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Configuration) fn Fn(
	Value:Option<&Value>,
) -> Overrides::DTOOverrides {

	match Value {
		Some(Raw) if Raw.is_object() => {
			serde_json::from_value(Raw.clone()).unwrap_or_default()
		},

		Some(Raw) if Raw.is_string() => {
			Overrides::DTOOverrides {
				OverrideIdentifier:Raw.as_str().map(|Each| Each.to_string()),

				..Default::default()
			}
		},

		_ => Overrides::DTOOverrides::default(),
	}
}

use Common::Configuration::DTO::Overrides;

use serde_json::Value;
