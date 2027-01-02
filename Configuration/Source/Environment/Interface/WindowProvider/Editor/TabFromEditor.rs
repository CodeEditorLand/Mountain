//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::TabFromEditor: derives a text tab from an editor when no tab record exists

/// Derives a text tab from an editor when no tab record exists.
pub(crate) fn Fn(
	Editor: &Window::DTO::Editor::TextEditor::EditorTextEditor,
) -> Window::DTO::Tab::Tab::TabTab {
	let Label = Editor
		.DocumentURI
		.path()
		.rsplit('/')
		.next()
		.filter(|Name| !Name.is_empty())
		.unwrap_or("Untitled")
		.to_string();

	Window::DTO::Tab::Tab::TabTab {
		Label,

		IsActive: Editor.IsActive,

		IsDirty: false,

		IsPinned: false,

		IsPreview: false,

		IsGroupActive: Editor.IsActive,

		InputKind: Window::DTO::Tab::TabInputKind::TabTabInputKind::TextInput,

		Input: json!({ "uri": Editor.DocumentURI.to_string() }),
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
