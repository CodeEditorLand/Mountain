//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::TabFromEditor: fn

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

/// Derives a text tab from an editor when no tab record exists.
pub(super) fn Fn(Editor:&Window::DTO::TextEditor) -> Window::DTO::Tab {
	let Label = Editor
		.DocumentURI
		.path()
		.rsplit('/')
		.next()
		.filter(|Name| !Name.is_empty())
		.unwrap_or("Untitled")
		.to_string();

	Window::DTO::Tab {
		Label,

		IsActive:Editor.IsActive,

		IsDirty:false,

		IsPinned:false,

		IsPreview:false,

		IsGroupActive:Editor.IsActive,

		InputKind:Window::DTO::TabInputKind::TextInput,

		Input:json!({ "uri": Editor.DocumentURI.to_string() }),
	}
}
