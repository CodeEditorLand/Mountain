//! # LibraryMountain::Environment::Interface::WindowProvider::Editor::TabFromStored: builds a tab DTO from a stored tab record

/// Builds a tab DTO from a stored tab record.
pub(crate) fn Fn(Key: &str, Stored: &Value) -> Window::DTO::Tab::Tab::TabTab {
	let InputKind = match Stored
		.get("inputKind")
		.and_then(Value::as_u64)
		.unwrap_or(1) as u8
	{
		0 => Window::DTO::Tab::TabInputKind::TabTabInputKind::UnknownInput,

		1 => Window::DTO::Tab::TabInputKind::TabTabInputKind::TextInput,

		2 => Window::DTO::Tab::TabInputKind::TabTabInputKind::TextDiffInput,

		3 => Window::DTO::Tab::TabInputKind::TabTabInputKind::TextMergeInput,

		4 => Window::DTO::Tab::TabInputKind::TabTabInputKind::NotebookInput,

		5 => Window::DTO::Tab::TabInputKind::TabTabInputKind::NotebookDiffInput,

		6 => Window::DTO::Tab::TabInputKind::TabTabInputKind::CustomEditorInput,

		7 => Window::DTO::Tab::TabInputKind::TabTabInputKind::WebviewEditorInput,

		8 => Window::DTO::Tab::TabInputKind::TabTabInputKind::TerminalEditorInput,

		9 => Window::DTO::Tab::TabInputKind::TabTabInputKind::InteractiveEditorInput,

		10 => Window::DTO::Tab::TabInputKind::TabTabInputKind::ChatEditorInput,

		11 => Window::DTO::Tab::TabInputKind::TabTabInputKind::MultiDiffInput,

		_ => Window::DTO::Tab::TabInputKind::TabTabInputKind::UnknownInput,
	};

	let Input = Stored.get("input").cloned().unwrap_or_else(
		|| json!({ "uri": Stored.get("uri").cloned().unwrap_or(Value::Null) }),
	);

	Window::DTO::Tab::Tab::TabTab {
		Label: TextField::Fn(Stored, &["label"])
			.unwrap_or_else(|| Key.to_string()),

		IsActive: Stored
			.get("active")
			.or_else(|| Stored.get("isActive"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsDirty: Stored
			.get("dirty")
			.or_else(|| Stored.get("isDirty"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsPinned: Stored
			.get("pinned")
			.or_else(|| Stored.get("isPinned"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsPreview: Stored
			.get("preview")
			.or_else(|| Stored.get("isPreview"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsGroupActive: Stored
			.get("groupActive")
			.or_else(|| Stored.get("isGroupActive"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		InputKind,

		Input,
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

use super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	TextField,
};
