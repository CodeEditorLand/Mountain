//! # LibraryMountain::Environment::Interface::WindowProvider::Convert::BrowserTabFromStored: builds a browser-tab DTO from its stored record

/// Builds a browser-tab DTO from its stored record.
pub(crate) fn Fn(
	Stored: &Value,
) -> Option<Window::DTO::Session::BrowserTab::SessionBrowserTab> {
	let URL =
		Stored.get("url").and_then(Value::as_str).unwrap_or("").to_string();

	let Title = Stored
		.get("title")
		.and_then(Value::as_str)
		.unwrap_or(URL.as_str())
		.to_string();

	let ViewColumn = Stored
		.get("viewColumn")
		.and_then(Value::as_u64)
		.map(|Number| Number as u32);

	let Active = Stored.get("active").and_then(Value::as_bool).unwrap_or(false);

	Some(Window::DTO::Session::BrowserTab::SessionBrowserTab {
		ID: Stored.get("id").and_then(Value::as_str)?.to_string(),
		URL,
		Title,
		ViewColumn,
		Active,
		State: Stored.get("state").filter(|Value_| !Value_.is_null()).cloned(),
	})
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
