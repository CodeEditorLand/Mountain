//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ExtensionRegistry] Initializing default extension registry..."
		);

		Self {
			CommandRegistry:Arc::new(BBTreeMap::new()),

			EnabledProposedAPIs:Arc::new(BBTreeMap::new()),

			ExtensionScanPaths:Arc::new(Mutex::new(Vec::new())),

			NextProviderHandle:Arc::new(AtomicU32::new(1)),
		}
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
