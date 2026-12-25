//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::AddExtensionScanPath: AddExtensionScanPath

impl Struct {
	/// Adds an extension scan path.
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
