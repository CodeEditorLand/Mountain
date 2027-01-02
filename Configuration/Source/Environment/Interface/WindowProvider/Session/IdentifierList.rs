//! # LibraryMountain::Environment::Interface::WindowProvider::Session::IdentifierList: normalises a list of opaque item values to identifier strings

/// Normalises a list of opaque item values to identifier strings.
pub(crate) fn Fn(Value_: Option<&Value>) -> Vec<String> {
	let mut Out = Vec::new();

	if let Some(Value::Array(Items)) = Value_ {
		for Item in Items {
			match Item {
				Value::String(Text) => Out.push(Text.clone()),

				Value::Number(Number) => Out.push(Number.to_string()),

				Value::Object(Object) => {
					if let Some(Text) = Object
						.get("id")
						.or_else(|| Object.get("label"))
						.or_else(|| Object.get("handle"))
						.and_then(Value::as_str)
					{
						Out.push(Text.to_string());
					}
				},

				_ => {},
			}
		}
	}

	Out
}

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
