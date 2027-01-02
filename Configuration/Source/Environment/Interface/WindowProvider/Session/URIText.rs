//! # LibraryMountain::Environment::Interface::WindowProvider::Session::URIText: reads a URI-shaped JSON value into its string form

/// Reads a URI-shaped JSON value into its string form.
pub(crate) fn Fn(Value_: &Value) -> Option<String> {
	match Value_ {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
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
