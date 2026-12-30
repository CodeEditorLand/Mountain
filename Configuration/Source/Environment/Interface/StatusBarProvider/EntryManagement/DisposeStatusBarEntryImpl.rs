//! # LibraryMountain::Environment::Interface::StatusBarProvider::EntryManagement::DisposeStatusBarEntryImpl: fn

/// Removes a status bar entry and emits `StatusBarDisposeEntry` through
/// `IPC::SkyEmit::LogSkyEmit` (main-targeted, logged and accounted).
///
/// # Errors
///
/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
pub(crate) async fn Fn(
	env:&MountainEnvironment,

	entry_identifier:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"lifecycle",
		"[StatusBarProvider] Disposing entry: {}",
		entry_identifier
	);

	// The recorded owner is the entry's extension identifier when the payload
	// entry is still present; an entry created before the ledger existed has no
	// record and disposal is a no-op for the ledger.
	let ExistingOwner = env
		.ApplicationState
		.Feature
		.Markers
		.GetStatusBarItems()
		.get(&entry_identifier)
		.map(|Entry| Entry.ExtensionIdentifier.clone());

	#[cfg(not(feature = "ReactorDiagnostics"))]
	env.ApplicationState
		.Feature
		.Markers
		.ActiveStatusBarItems
		.remove(&entry_identifier);

	#[cfg(feature = "ReactorDiagnostics")]
	env.ApplicationState
		.Feature
		.Markers
		.Handle
		.RemoveStatusBarItem(&entry_identifier)
		.await;

	crate::Environment::Core::ObjectOwnership::Dispose_Status_Item(
		&entry_identifier,
		ExistingOwner.as_deref(),
	);

	LogSkyEmit(
		&env.ApplicationHandle,
		SkyEvent::Enum::StatusBarDisposeEntry.AsStr(),
		json!({ "id": entry_identifier }),
	)
	.map_err(|error| {
		Error_Common::Enum::UserInterfaceInteraction { Reason:error }
	})
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
	StatusBar::DTO::Struct,
};
use serde_json::{Value, json};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::{IPC::SkyEmit::LogSkyEmit, dev_log};
