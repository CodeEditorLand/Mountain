//! # LibraryMountain::Environment::Runtime::TestProvider::Helpers::URITextOf: extracts a URI string from a string, `{ external }`, or URI components

/// Extracts a URI string from a string, `{ external }`, or URI components.
pub(crate) fn Fn(Value: &Value) -> Option<String> {
	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				if !External.is_empty() {
					return Some(External.to_string());
				}
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				if !Text.is_empty() {
					return Some(Text.to_string());
				}
			}

			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			if Authority.is_empty() {
				Some(format!("{}:{}", Scheme, Path))
			} else {
				Some(format!("{}://{}{}", Scheme, Authority, Path))
			}
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	Testing,
	Testing::QualityTesting as _,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};

use crate::{
	Environment::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
