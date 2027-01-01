//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorRegistry"))]
impl Default for ExtensionStateExtensionRegistryRow {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ExtensionRegistry] Initializing default extension registry..."
		);

		Self {
			CommandRegistry: Arc::new(BBTreeMap::new()),

			EnabledProposedAPIs: Arc::new(BBTreeMap::new()),

			ExtensionScanPaths: Arc::new(Mutex::new(Vec::new())),

			NextProviderHandle: Arc::new(AtomicU32::new(1)),
		}
	}
}

/// `ReactorRegistry` mode: each reactor area gets its own handle with an
/// initial empty snapshot. No task is spawned here, so `default()` stays valid
/// outside a Tokio runtime; each actor starts lazily on the first async write
/// through its handle.
#[cfg(feature = "ReactorRegistry")]
impl Default for ExtensionStateExtensionRegistryRow {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ExtensionRegistry] Initializing default extension registry..."
		);

		Self {
			CommandRegistry:super::Reactor::CommandRegistryHandle::CommandRegistryHandle::new(),

			State:super::Reactor::StateHandle::StateHandle::new(),
		}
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
use bbtree::BBTreeMap;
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
