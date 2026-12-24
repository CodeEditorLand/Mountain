//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetExtensionScanPaths: GetExtensionScanPaths

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use tauri::Wry;
use crate::Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ExtensionRegistry::Struct;

impl Struct {
	/// Gets all extension scan paths.
	pub fn GetExtensionScanPaths(&self) -> Vec<PathBuf> {
		self.ExtensionScanPaths.lock().clone()
	}
}
