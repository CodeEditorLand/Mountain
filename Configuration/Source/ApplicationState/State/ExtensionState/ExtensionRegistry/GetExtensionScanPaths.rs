//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetExtensionScanPaths: GetExtensionScanPaths

impl Struct {
	/// Gets all extension scan paths.
	pub fn GetExtensionScanPaths(&self) -> Vec<PathBuf> {
		self.ExtensionScanPaths.lock().clone()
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
