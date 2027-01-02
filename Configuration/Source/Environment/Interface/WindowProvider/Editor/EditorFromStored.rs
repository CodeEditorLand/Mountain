//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::EditorFromStored: builds a `TextEditor` DTO from a stored editor record, or `None` when the record carries no usable URI

/// Builds a `TextEditor` DTO from a stored editor record, or `None` when the
/// record carries no usable URI.
pub(crate) fn Fn(
	Stored: &Value,
) -> Option<Window::DTO::Editor::TextEditor::EditorTextEditor> {
	let Text = Stored
		.get("uri")
		.or_else(|| Stored.get("documentURI"))
		.and_then(URIText)?;

	let ViewColumn =
		Stored.get("viewColumn").and_then(Value::as_u64).unwrap_or(1) as u32;

	let IsActive =
		Stored.get("active").and_then(Value::as_bool).unwrap_or(false);

	let IsVisible =
		Stored.get("visible").and_then(Value::as_bool).unwrap_or(true);

	let Selections = Stored
		.get("selections")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Options = Stored.get("options").cloned().unwrap_or_else(|| json!({}));

	let VisibleRanges = Stored
		.get("visibleRanges")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	Some(Window::DTO::Editor::TextEditor::EditorTextEditor {
		DocumentURI: ParseURI::Fn(&Text).ok()?,
		ViewColumn,
		IsActive,
		IsVisible,
		Selections,
		Options,
		VisibleRanges,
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

use super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	ParseURI,
	Session::URIText::Fn as URIText,
};
