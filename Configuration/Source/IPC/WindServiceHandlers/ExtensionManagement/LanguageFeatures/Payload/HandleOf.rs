//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Payload::HandleOf::Fn: HandleOf

/// Reads the provider handle from `handle` or the item's `_providerHandle`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(
	Payload:&Value,

	ItemField:&str,
) -> Option<u32> {

	Some(
		Payload
			.get("handle")
			.or_else(|| {
				Payload
					.get(ItemField)
					.and_then(|Item| Item.get("_providerHandle"))
			})
			.or_else(|| Payload.get("_providerHandle"))
			.and_then(Value::as_u64)? as u32,
	)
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
