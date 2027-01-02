//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::SetStatusBarEntryImpl: inserts or updates a status bar entry and emits `StatusBarSetEntry` through `IPC::SkyEmit::LogSkyEmit` (main-targeted, logged and accounted)

/// Inserts or updates a status bar entry and emits `StatusBarSetEntry`
/// through `IPC::SkyEmit::LogSkyEmit` (main-targeted, logged and accounted).
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	env: &MountainEnvironment,

	entry: StatusBarDTORow,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"lifecycle",
		"[StatusBarProvider] Setting entry: {}",
		entry.EntryIdentifier
	);

	// One object, one owner: record the status item id in the per-object
	// ownership ledger (upsert policy) before the payload map is updated. A
	// duplicate attempt is logged and counted by the helper while the payload
	// map keeps its existing last-writer behavior.
	crate::Environment::Core::ObjectOwnership::Upsert_Status_Item(
		&entry.EntryIdentifier,
		&entry.ExtensionIdentifier,
	);

	#[cfg(not(feature = "ReactorDiagnostics"))]
	let _ = env
		.ApplicationState
		.Feature
		.Markers
		.ActiveStatusBarItems
		.insert(entry.EntryIdentifier.clone(), entry.clone());

	#[cfg(feature = "ReactorDiagnostics")]
	env.ApplicationState
		.Feature
		.Markers
		.Handle
		.AddOrUpdateStatusBarItem(entry.EntryIdentifier.clone(), entry.clone())
		.await;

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

	LogSkyEmit(
		&env.ApplicationHandle,
		SkyEvent::Enum::StatusBarSetEntry.AsStr(),
		payload,
	)
	.map_err(|error| {
		Error_Common::ErrorCommon::UserInterfaceInteraction { Reason: error }
	})?;

	SendStaticEntries::Fn(env, vec![StatusBarItem]).await;

	Ok(())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
	StatusBar::DTO::StatusBarDTORow,
};
use serde_json::{Value, json};

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	SendStaticEntries,
	StaticEntryDTOOf,
};
use crate::{IPC::SkyEmit::LogSkyEmit, dev_log};
