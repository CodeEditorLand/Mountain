//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::SetExtensionScanPaths: SetExtensionScanPaths

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {

	/// Sets the extension scan paths.
	///
	/// Default mode only: synchronous locked replacement. Under
	/// `ReactorRegistry` this is the `async fn` below, which awaits the state
	/// actor's reply sent after the new snapshot is published.
	pub fn SetExtensionScanPaths(&self, paths:Vec<PathBuf>) {
		let mut guard = self.ExtensionScanPaths.lock();

		*guard = paths;
		dev_log!(
			"extensions",

			"[ExtensionRegistry] Extension scan paths updated ({} paths)",

			guard.len()
		);
	}
}

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {

	/// Sets the extension scan paths.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `SetExtensionScanPaths` command to the state reactor, which replaces its
	/// owned vector, publishes a new immutable snapshot and replies. The
	/// default mode signature is the synchronous locked replacement.
	pub async fn SetExtensionScanPaths(&self, paths:Vec<PathBuf>) {
		let Count = paths.len();

		self.State.SetExtensionScanPaths(paths).await;

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Extension scan paths updated ({} paths)",

			Count
		);
	}
}

#[cfg(not(feature = "ReactorRegistry"))]
use std::{path::PathBuf, sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	}};

#[cfg(feature = "ReactorRegistry")]
use std::path::PathBuf;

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
