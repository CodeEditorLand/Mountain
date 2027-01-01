//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetExtensionScanPaths: GetExtensionScanPaths

impl ExtensionStateExtensionRegistryRow {
	/// Gets all extension scan paths.
	///
	/// Synchronous in both modes. Default mode clones out of the locked vector;
	/// reactor mode clones out of the latest immutable registry snapshot.
	pub fn GetExtensionScanPaths(&self) -> Vec<PathBuf> {
		#[cfg(feature = "ReactorRegistry")]
		{
			self.State.Read(|Snapshot| Snapshot.ExtensionScanPaths.clone())
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			self.ExtensionScanPaths.lock().clone()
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

use parking_lot::Mutex;
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
	dev_log,
};
