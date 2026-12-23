//! # LibraryMountain::Environment::StatusBarProvider::EntryManagement: status-bar entry creation and disposal
//!
//! ## Contract
//!
//! - `SetStatusBarEntryImpl(<Env>, <Entry>) -> Result<(), Error_Common::Enum>`:
//!   inserts `Entry` into `ActiveStatusBarItems` keyed by `EntryIdentifier` and
//!   emits `StatusBarSetEntry` with the wire payload, then sends the entry as a
//!   `StatusBarItemDto` to Cocoon through
//!   `ExtHostStatusBar$acceptStaticEntries` so the ext host's static-entry map
//!   mirrors the workbench entry (matching `mainThreadStatusBar.ts`).
//! - `ReplayStatusBarEntries(<Env>)`: sends every entry currently in
//!   `ActiveStatusBarItems` as one `ExtHostStatusBar$acceptStaticEntries` batch
//!   so a freshly connected extension host learns the entries that already
//!   exist (matching `mainThreadStatusBar.ts`'s startup `getEntries()` replay).
//!   Called once when the Cocoon sidecar connects, then retried across the
//!   ext-host handshake window by the caller (accepting the same rows is
//!   idempotent because the ext-host map is keyed by `entryId`).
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
//! - The `$acceptStaticEntries` send is best-effort (a failed send is ignored)
//!   and is repeated on overwrite; the ext-host map is keyed by `entryId`, so a
//!   repeat updates the same row. Dispose does not remove the ext-host row
//!   because this ext-host protocol exposes no static-entry removal method
//!   (upstream `mainThreadStatusBar.ts` ignores `removed` events for the same
//!   reason; `ExtHostStatusBar.$acceptStaticEntries` only inserts). Mountain's
//!   own `ActiveStatusBarItems` map does remove the disposed entry.
//! - Only a string `tooltip` and a string/`{ id }` `command` are forwarded;
//!   markdown tooltips and other command shapes are omitted from the DTO.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	StatusBar::DTO::Struct,
};
use serde_json::{Value, json};
use tauri::Emitter;

use super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Builds the `StatusBarItemDto` the ext host's static-entry map stores.
fn StaticEntryDTOOf(entry:&Struct) -> Value {
	let mut StatusBarItem = json!({
		"accessibilityInformation": entry.AccessibilityInformation.clone(),
		"alignLeft": entry.IsAlignedLeft,
		"command": CommandIDOf(&entry.Command),
		"entryId": entry.EntryIdentifier.clone(),
		"name": entry.Name.clone().unwrap_or_default(),
		"priority": entry.Priority,
		"text": entry.Text.clone(),
		"tooltip": TooltipTextOf(&entry.Tooltip),
	});

	if let Some(Object) = StatusBarItem.as_object_mut() {
		Object.retain(|_, Value_| !Value_.is_null());
	}

	StatusBarItem
}

/// Sends one `$acceptStaticEntries` batch to Cocoon; best-effort.
async fn SendStaticEntries(
	env:&MountainEnvironment,

	Items:Vec<Value>,
) {
	if Items.is_empty() {
		return;
	}

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = env.Require();

	let _ = IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			format!(
				"{}$acceptStaticEntries",
				Target::Enum::ExtHostStatusBar.GetTargetPrefix()
			),

			json!([Items]),
		)
		.await;
}

/// Replays every active status bar entry to the extension host.
pub(crate) async fn ReplayStatusBarEntries(env:&MountainEnvironment) {
	let Items:Vec<Value> = env
		.ApplicationState
		.Feature
		.Markers
		.GetStatusBarItems()
		.values()
		.map(StaticEntryDTOOf)
		.collect();

	SendStaticEntries(env, Items).await;
}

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

	let StatusBarItem = StaticEntryDTOOf(&entry);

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
		})?;

	SendStaticEntries(env, vec![StatusBarItem]).await;

	Ok(())
}

/// Reads the command id from a string or `{ id }` command value.
fn CommandIDOf(Command:&Option<Value>) -> Option<String> {
	match Command {
		Some(Value::String(Text)) => Some(Text.clone()),

		Some(Value::Object(Object)) => Object
			.get("id")
			.and_then(Value::as_str)
			.map(str::to_string),

		_ => None,
	}
}

/// Reads a plain-string tooltip; markdown tooltips are omitted.
fn TooltipTextOf(Tooltip:&Option<Value>) -> Option<String> {
	match Tooltip {
		Some(Value::String(Text)) => Some(Text.clone()),

		_ => None,
	}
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
