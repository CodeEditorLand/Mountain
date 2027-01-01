//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::RegisterCommand: RegisterCommand

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {
	/// Registers a command.
	///
	/// Default mode only: synchronous in-place insert. Under `ReactorRegistry`
	/// this is the `async fn` below, which awaits the command actor's reply
	/// sent after the new snapshot is published.
	pub fn RegisterCommand(&self, name: String, handler: CommandHandler<Wry>) {
		let name_for_log = name.clone();

		let _ = self.CommandRegistry.insert(name, handler);

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Command registered: {}",
			name_for_log
		);
	}
}

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {
	/// Registers a command.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `RegisterCommand` command to the command reactor and awaits the reply
	/// sent after the new immutable map snapshot is published. The default
	/// mode signature is the synchronous insert.
	pub async fn RegisterCommand(
		&self,

		name: String,

		handler: CommandHandler<Wry>,
	) {
		let name_for_log = name.clone();

		self.CommandRegistry.RegisterCommand(name, handler).await;

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Command registered: {}",
			name_for_log
		);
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
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
	dev_log,
};
