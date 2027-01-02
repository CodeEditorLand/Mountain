//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::StoredEditors: collects the tracked text editors, marking the one matching `ActiveURI` as active

/// Collects the tracked text editors, marking the one matching `ActiveURI` as
/// active.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	ActiveURI: Option<&str>,
) -> Vec<Window::DTO::Editor::TextEditor::EditorTextEditor> {
	let Registry =
		&Environment.ApplicationState.Feature.MainThread.Editors.TextEditors;

	let mut Editors = Vec::new();

	for Key in Registry.Keys() {
		let Some(Stored) = Registry.Get(&Key) else {
			continue;
		};

		let Some(mut Editor) = EditorFromStored::Fn(&Stored) else {
			continue;
		};

		if !Editor.IsActive {
			if let Some(Active) = ActiveURI {
				if ParseURI::Fn(Active)
					.map(|Parsed| Parsed == Editor.DocumentURI)
					.unwrap_or(false)
				{
					Editor.IsActive = true;
				}
			}
		}

		Editors.push(Editor);
	}

	Editors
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
	EditorFromStored,
	ParseURI,
};
