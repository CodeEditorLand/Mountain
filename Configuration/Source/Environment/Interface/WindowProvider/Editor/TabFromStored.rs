//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::TabFromStored: fn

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
use super::super::TextField;

/// Builds a tab DTO from a stored tab record.
pub(super) fn Fn(Key:&str, Stored:&Value) -> Window::DTO::Tab {
	let Kind =
		Stored.get("inputKind").and_then(Value::as_u64).unwrap_or(1) as u8;

	let InputKind = match Kind {
		0 => Window::DTO::TabInputKind::UnknownInput,

		1 => Window::DTO::TabInputKind::TextInput,

		2 => Window::DTO::TabInputKind::TextDiffInput,

		3 => Window::DTO::TabInputKind::TextMergeInput,

		4 => Window::DTO::TabInputKind::NotebookInput,

		5 => Window::DTO::TabInputKind::NotebookDiffInput,

		6 => Window::DTO::TabInputKind::CustomEditorInput,

		7 => Window::DTO::TabInputKind::WebviewEditorInput,

		8 => Window::DTO::TabInputKind::TerminalEditorInput,

		9 => Window::DTO::TabInputKind::InteractiveEditorInput,

		10 => Window::DTO::TabInputKind::ChatEditorInput,

		11 => Window::DTO::TabInputKind::MultiDiffInput,

		_ => Window::DTO::TabInputKind::UnknownInput,
	};

	let Label =
		TextField::Fn(Stored, &["label"]).unwrap_or_else(|| Key.to_string());

	let Input = Stored.get("input").cloned().unwrap_or_else(
		|| json!({ "uri": Stored.get("uri").cloned().unwrap_or(Value::Null) }),
	);

	Window::DTO::Tab {
		Label,

		IsActive:Stored
			.get("active")
			.or_else(|| Stored.get("isActive"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsDirty:Stored
			.get("dirty")
			.or_else(|| Stored.get("isDirty"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsPinned:Stored
			.get("pinned")
			.or_else(|| Stored.get("isPinned"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsPreview:Stored
			.get("preview")
			.or_else(|| Stored.get("isPreview"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsGroupActive:Stored
			.get("groupActive")
			.or_else(|| Stored.get("isGroupActive"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		InputKind,

		Input,
	}
}
