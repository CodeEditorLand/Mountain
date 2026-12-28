//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::TabFromEditor: fn

/// Derives a text tab from an editor when no tab record exists.
pub(crate) fn Fn(
	Editor:&Window::DTO::Editor::TextEditor::Struct,
) -> Window::DTO::Tab::Tab::Struct {

	let Label = Editor
		.DocumentURI
		.path()
		.rsplit('/')
		.next()
		.filter(|Name| !Name.is_empty())
		.unwrap_or("Untitled")
		.to_string();

	Window::DTO::Tab::Tab::Struct {
		Label,

		IsActive:Editor.IsActive,

		IsDirty:false,

		IsPinned:false,

		IsPreview:false,

		IsGroupActive:Editor.IsActive,

		InputKind:Window::DTO::Tab::TabInputKind::Enum::TextInput,

		Input:json!({ "uri": Editor.DocumentURI.to_string() }),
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

use super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
