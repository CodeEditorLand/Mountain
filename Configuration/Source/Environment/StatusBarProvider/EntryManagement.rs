//! # LibraryMountain::Environment::StatusBarProvider::EntryManagement: status-bar entry creation and disposal
//!
//! ## Contract
//!
//! - `SetStatusBarEntryImpl(<Env>, <Entry>) -> Result<(), Error_Common::Enum>`:
//!   inserts `Entry` into `ActiveStatusBarItems` keyed by `EntryIdentifier` and
//!   emits `StatusBarSetEntry` with the wire payload.
//! - `DisposeStatusBarEntryImpl(<Env>, <EntryID>) -> Result<(),
//!   Error_Common::Enum>`: removes the entry and emits `StatusBarDisposeEntry`.
//! - Refuses emit failures with `Error_Common::Enum::UserInterfaceInteraction`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `SetStatusBarEntryImpl` emits even when it overwrites an existing entry;
//!   create and update are not distinguished.
//! - `DisposeStatusBarEntryImpl` ignores the removal result and emits even for
//!   an unknown entry.

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	StatusBar::DTO::Struct,
};

use serde_json::json;

use tauri::Emitter;

use super::super::{MountainEnvironment::MountainEnvironment, Utility};

use crate::dev_log;

/// Inserts or updates a status bar entry and emits `StatusBarSetEntry`.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(super) async fn SetStatusBarEntryImpl(
	env:&MountainEnvironment,

	entry:Struct,
) -> Result<(), Error_Common::Enum> {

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
		"accessibilityInformation": entry.AccessibilityInformation,
		"alignment": if entry.IsAlignedLeft { 0 } else { 1 },
		"backgroundColor": entry.BackgroundColor,
		"color": entry.Color,
		"command": entry.Command,
		"extensionId": entry.ExtensionIdentifier,
		"id": entry.EntryIdentifier,
		"itemId": entry.ItemIdentifier,
		"name": entry.Name,
		"priority": entry.Priority,
		"text": entry.Text,
		"tooltip": entry.Tooltip,
	});

	env.ApplicationHandle
		.emit(SkyEvent::Enum::StatusBarSetEntry.AsStr(), payload)
		.map_err(|error| {
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:error.to_string(),
			}
		})
}

/// Removes a status bar entry and emits `StatusBarDisposeEntry`.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(super) async fn DisposeStatusBarEntryImpl(
	env:&MountainEnvironment,

	entry_identifier:String,
) -> Result<(), Error_Common::Enum> {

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
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:error.to_string(),
			}
		})
}
