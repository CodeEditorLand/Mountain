//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::UnregisterCommand: UnregisterCommand

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {

	/// Unregisters a command.
	///
	/// Default mode only: synchronous in-place removal. Under `ReactorRegistry`
	/// this is the `async fn` below, which awaits the command actor's reply
	/// sent after the new snapshot is published.
	pub fn UnregisterCommand(&self, name:&str) {
		self.CommandRegistry.remove(name);

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Command unregistered: {}",

			name
		);
	}
}

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {

	/// Unregisters a command.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `UnregisterCommand` command to the command reactor and awaits the reply
	/// sent after the new immutable map snapshot is published. Removing an
	/// absent command is a no-op. The default mode signature is the
	/// synchronous removal.
	pub async fn UnregisterCommand(&self, name:&str) {
		self.CommandRegistry.UnregisterCommand(name).await;

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Command unregistered: {}",

			name
		);
	}
}

#[cfg(not(feature = "ReactorRegistry"))]
use std::{path::PathBuf, sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	}};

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
