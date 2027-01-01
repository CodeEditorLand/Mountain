//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::WithCommands: WithCommands

impl ExtensionStateExtensionRegistryRow {
	/// Executes a closure with access to the command registry.
	///
	/// Synchronous in both modes. Default mode passes the shared map; reactor
	/// mode passes the latest immutable map snapshot borrowed from the command
	/// reactor's handle without taking a mutex.
	pub fn WithCommands<F, T>(&self, f: F) -> T
	where
		F: FnOnce(&BBTreeMap<String, CommandHandler<Wry>>) -> T, {
		#[cfg(feature = "ReactorRegistry")]
		{
			self.CommandRegistry.With(f)
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			f(&self.CommandRegistry)
		}
	}
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
	dev_log,
};
