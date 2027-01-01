//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::AddExtensionScanPath: AddExtensionScanPath

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {

	/// Adds an extension scan path.
	///
	/// Default mode only: synchronous locked append. Under `ReactorRegistry`
	/// this is the `async fn` below, which awaits the state actor's reply sent
	/// after the new snapshot is published.
	pub fn AddExtensionScanPath(&self, path:PathBuf) {
		let mut guard = self.ExtensionScanPaths.lock();

		guard.push(path.clone());

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Extension scan path added: {:?}",

			path
		);
	}
}

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {

	/// Adds an extension scan path.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `AddExtensionScanPath` command to the state reactor, which appends to
	/// its owned vector, publishes a new immutable snapshot and replies. The
	/// default mode signature is the synchronous locked append.
	pub async fn AddExtensionScanPath(&self, path:PathBuf) {
		let PathForLog = path.clone();

		self.State.AddExtensionScanPath(path).await;

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Extension scan path added: {:?}",

			PathForLog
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
