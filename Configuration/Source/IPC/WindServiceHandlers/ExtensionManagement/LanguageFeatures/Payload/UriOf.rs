//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures::Payload::UriOf::Fn: UriOf
//!

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::Trait as _,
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
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

/// Reads the payload URI from `uri` or `resource`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures) fn Fn(Payload:&Value) -> Option<Url> {
	let Raw = Payload.get("uri").or_else(|| Payload.get("resource"))?;

	let Text = match Raw {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)
			{
				Value_.to_string()
			} else {
				let Scheme = Object
					.get("scheme")
					.and_then(Value::as_str)
					.unwrap_or("file");

				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}
