//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Payload::FieldOf::Fn: FieldOf

/// Reads one named payload field with a `null` fallback.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(
	Payload:&Value,

	Name:&str,
) -> Value {

	Payload.get(Name).cloned().unwrap_or(Value::Null)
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
