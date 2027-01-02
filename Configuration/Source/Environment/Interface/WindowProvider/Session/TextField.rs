//! # LibraryMountain::Environment::Interface::WindowProvider::Session::TextField: reads a string field from a stored JSON record, trying each alias

/// Reads a string field from a stored JSON record, trying each alias.
pub(crate) fn Fn(Stored: &Value, Names: &[&str]) -> Option<String> {
	let Object = Stored.as_object()?;

	for Name in Names {
		if let Some(Text) = Object.get(*Name).and_then(Value::as_str) {
			return Some(Text.to_string());
		}
	}

	None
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
