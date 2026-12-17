//! # Mountain::Environment::StatusBarProvider::EntryManagement
//!
//! ## What this is
//!
//! Status-bar entry creation and disposal for `MountainEnvironment`:
//! `set_status_bar_entry_impl` inserts into `ActiveStatusBarItems` and emits
//! `StatusBarSetEntry`, `dispose_status_bar_entry_impl` removes and emits
//! `StatusBarDisposeEntry`.
//!
//! ## What it refuses
//!
//! - Emission failures: `Common::Enum::UserInterfaceInteraction`.

use CommonLibrary::{
	Error::Common,
	IPC::SkyEvent,
	StatusBar::DTO::Entry::Struct,
};
use serde_json::json;
use tauri::Emitter;

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Entry management operations implementation for MountainEnvironment
pub(super) async fn set_status_bar_entry_impl(
	env:&MountainEnvironment,

	entry:Struct,
) -> Result<(), Common::Enum> {
	dev_log!(
		"lifecycle",
		"[StatusBarProvider] Setting entry: {}",
		entry.EntryIdentifier
	);

	let _ = env
		.ApplicationState
		.Feature
		.Markers
		.ActiveStatusBarItems
		.insert(entry.EntryIdentifier.clone(), entry.clone());

	let payload = json!({
		"id": entry.EntryIdentifier,
		"itemId": entry.ItemIdentifier,
		"extensionId": entry.ExtensionIdentifier,
		"name": entry.Name,
		"text": entry.Text,
		"tooltip": entry.Tooltip,
		"command": entry.Command,
		"color": entry.Color,
		"backgroundColor": entry.BackgroundColor,
		"alignment": if entry.IsAlignedLeft { 0 } else { 1 },
		"priority": entry.Priority,
		"accessibilityInformation": entry.AccessibilityInformation,
	});

	env.ApplicationHandle
		.emit(SkyEvent::Enum::StatusBarSetEntry.AsStr(), payload)
		.map_err(|error| {
			Common::Enum::UserInterfaceInteraction { Reason:error.to_string() }
		})
}

/// Removes a status bar item from the UI.
pub(super) async fn dispose_status_bar_entry_impl(
	env:&MountainEnvironment,

	entry_identifier:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"lifecycle",
		"[StatusBarProvider] Disposing entry: {}",
		entry_identifier
	);

	env.ApplicationState
		.Feature
		.Markers
		.ActiveStatusBarItems
		.remove(&entry_identifier);

	env.ApplicationHandle
		.emit(
			SkyEvent::Enum::StatusBarDisposeEntry.AsStr(),
			json!({ "id": entry_identifier }),
		)
		.map_err(|error| {
			Common::Enum::UserInterfaceInteraction { Reason:error.to_string() }
		})
}
