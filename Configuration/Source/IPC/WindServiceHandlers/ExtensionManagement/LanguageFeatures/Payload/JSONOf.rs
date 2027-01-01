//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Payload::JSONOf::Fn: JSONOf

/// Serialises a provider outcome; errors become `null` after a warning.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn<
	T:Serialize,

>(
	Outcome:Result<Option<T>, Error_Common::ErrorCommon>,
) -> Result<Value, String> {

	match Outcome {
		Ok(Some(Value_)) => {
			serde_json::to_value(Value_).map_err(|Error| Error.to_string())
		},

		Ok(None) => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"LanguageFeatures:NoValue",
				),
			)
		},

		Err(Error) => {
			dev_log!(
				"language",

				"warn: language feature provider error: {}",

				Error
			);

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"LanguageFeatures:ProviderError",
				),
			)
		},
	}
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
