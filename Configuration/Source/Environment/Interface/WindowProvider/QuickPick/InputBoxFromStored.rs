//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick::InputBoxFromStored: rebuilds an input-box session DTO from its stored snapshot

/// Rebuilds an input-box session DTO from its stored snapshot.
pub(crate) fn Fn(
	SessionID: u32,

	Stored: &Value,
) -> Window::DTO::Session::InputBoxSession::SessionInputBoxSession {
	Window::DTO::Session::InputBoxSession::SessionInputBoxSession {
		ID: Stored.get("id").and_then(Value::as_u64).unwrap_or(SessionID as u64)
			as u32,

		Value: Stored
			.get("value")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		Title: Stored.get("title").and_then(Value::as_str).map(str::to_string),

		PlaceHolder: Stored
			.get("placeHolder")
			.or_else(|| Stored.get("placeholder"))
			.and_then(Value::as_str)
			.map(str::to_string),

		Prompt: Stored
			.get("prompt")
			.and_then(Value::as_str)
			.map(str::to_string),

		Password: Stored
			.get("password")
			.and_then(Value::as_bool)
			.unwrap_or(false),

		ValidationMessage: Stored
			.get("validationMessage")
			.and_then(Value::as_str)
			.map(str::to_string),

		Severity: Stored
			.get("severity")
			.and_then(Value::as_u64)
			.map(|Number| Number as u8),

		ValueSelection: Stored.get("valueSelection").and_then(|Pair| {
			let Pair = Pair.as_array()?;

			if Pair.len() != 2 {
				return None;
			}

			let Start = u32::try_from(Pair[0].as_u64()?).ok()?;

			Some((Start, u32::try_from(Pair[1].as_u64()?).ok()?))
		}),

		Busy: Stored.get("busy").and_then(Value::as_bool),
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
