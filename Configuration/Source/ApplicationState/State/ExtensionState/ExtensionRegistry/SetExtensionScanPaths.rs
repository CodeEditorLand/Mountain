//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::SetExtensionScanPaths: SetExtensionScanPaths

impl Struct {
	/// Sets the extension scan paths.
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

use std::{
	collections::HashMap,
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
	ApplicationState::State::ExtensionState::ExtensionRegistry::Struct,
	Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler,
	dev_log,
};
