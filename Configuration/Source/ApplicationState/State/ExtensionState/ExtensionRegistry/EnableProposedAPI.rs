//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::EnableProposedAPI: EnableProposedAPI

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {
	/// Appends a proposed API name to an extension's enabled list.
	///
	/// Default mode only: synchronous in-place update. Under `ReactorRegistry`
	/// this is the `async fn` below, which awaits the state actor's reply sent
	/// after the new snapshot is published.
	pub fn EnableProposedAPI(&self, extension_id: String, api_name: String) {
		let _ = self.EnabledProposedAPIs.update_or_insert(
			extension_id,
			Vec::new(),
			|_, List, _| {
				List.push(api_name);
			},
		);

		dev_log!("extensions", "[ExtensionRegistry] Proposed API enabled");
	}
}

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {
	/// Appends a proposed API name to an extension's enabled list.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `EnableProposedAPI` command to the state reactor, which appends to the
	/// extension's list (creating it when absent), publishes a new immutable
	/// snapshot and replies. The default mode signature is the synchronous
	/// in-place update.
	pub async fn EnableProposedAPI(
		&self,

		extension_id: String,

		api_name: String,
	) {
		self.State.EnableProposedAPI(extension_id, api_name).await;

		dev_log!("extensions", "[ExtensionRegistry] Proposed API enabled");
	}
}

#[cfg(not(feature = "ReactorRegistry"))]
use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

#[cfg(not(feature = "ReactorRegistry"))]
#[cfg(not(feature = "ReactorRegistry"))]
use parking_lot::Mutex;
#[cfg(not(feature = "ReactorRegistry"))]
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow,
	dev_log,
};
#[cfg(not(feature = "ReactorRegistry"))]
use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;
