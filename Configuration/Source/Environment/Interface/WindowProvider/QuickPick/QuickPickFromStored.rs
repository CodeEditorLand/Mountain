//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick::QuickPickFromStored: fn

/// Rebuilds a quick-pick session DTO from its stored snapshot.
pub(crate) fn Fn(
	SessionID:u32,

	Stored:&Value,
) -> Window::DTO::Session::QuickPickSession::Struct {
	Window::DTO::Session::QuickPickSession::Struct {
		ID:Stored.get("id").and_then(Value::as_u64).unwrap_or(SessionID as u64)
			as u32,

		Items:Stored
			.get("items")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default(),

		ActiveItems:IdentifierList(Stored.get("activeItems")),

		SelectedItems:IdentifierList(Stored.get("selectedItems")),

		Value:Stored
			.get("value")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		Title:Stored.get("title").and_then(Value::as_str).map(str::to_string),

		PlaceHolder:Stored
			.get("placeHolder")
			.or_else(|| Stored.get("placeholder"))
			.and_then(Value::as_str)
			.map(str::to_string),

		CanSelectMany:Stored
			.get("canSelectMany")
			.or_else(|| Stored.get("canPickMany"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		ValidationMessage:Stored
			.get("validationMessage")
			.and_then(Value::as_str)
			.map(str::to_string),

		Severity:Stored
			.get("severity")
			.and_then(Value::as_u64)
			.map(|Number| Number as u8),
	}
}

use std::collections::BTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use super::super::IdentifierList::Fn as IdentifierList;
