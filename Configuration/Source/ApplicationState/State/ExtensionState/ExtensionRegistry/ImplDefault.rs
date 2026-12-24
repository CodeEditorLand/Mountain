//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::ImplDefault: ImplDefault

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
