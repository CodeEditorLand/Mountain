//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::SetStatusBarEntryImpl: fn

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
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
use super::SendStaticEntries;
use super::StaticEntryDTOOf;

/// Inserts or updates a status bar entry and emits `StatusBarSetEntry`.
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(in crate::Environment::Interface::StatusBarProvider) async fn Fn(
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

	let StatusBarItem = StaticEntryDTOOf::Fn(&entry);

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

	SendStaticEntries::Fn(env, vec![StatusBarItem]).await;

	Ok(())
}
