//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Payload::PreviousResultIDOf::Fn: PreviousResultIDOf

/// Reads an optional semantic-token previous result id as a string.
///
/// The renderer sends the extHost adapter result id as a string; numeric
/// values and `{ previousResultId | resultId | id }` DTOs are accepted for the
/// MainThread and legacy senders.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(
	Payload:&Value,
) -> Option<String> {

	fn TextOf(Value:&Value) -> Option<String> {
		match Value {
			Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

			Value::Number(Number) => {
				Number.as_u64().map(|Value_| Value_.to_string())
			},

			Value::Object(Object) => {
				Object
					.get("previousResultId")
					.or_else(|| Object.get("resultId"))
					.or_else(|| Object.get("id"))
					.and_then(TextOf)
			},

			_ => None,
		}
	}

	Payload
		.get("previousResultId")
		.or_else(|| Payload.get("previous_result_id"))
		.and_then(TextOf)
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::ContractRegistryTrait as _,
	},
};

use serde::Serialize;

use serde_json::{Value, json};

use url::Url;

use crate::{
	Environment::Language::LanguageFeatureProvider::{
		FeatureMethods::Dispatch::{Forward, Resolve, Wire},
		ProviderLookup::Lookup::ProvideRawValue::Fn as ProvideRawValue,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
