//! # ExtensionRegistry Module (ApplicationState)
//!
//! ## RESPONSIBILITIES
//! Manages extension registry including command registry and provider handle
//! management. Tracks extension scan paths and enabled proposed APIs.
//!
//! ## ARCHITECTURAL ROLE
//! ExtensionRegistry is part of the **ExtensionState** module, representing
//! the command registry and provider handle management.
//!
//! ## KEY COMPONENTS
//! - Registry: Main struct containing command registry and provider state
//! - Default: Initialization implementation
//! - Helper methods: Registry manipulation utilities
//!
//! ## ERROR HANDLING
//! - Thread-safe access via `Arc<Mutex<...>>`
//! - Proper lock error handling with `MapLockError` helpers
//!
//! ## LOGGING
//! State changes are logged at appropriate levels (debug, info, warn, error).
//!
//! ## PERFORMANCE CONSIDERATIONS
//! - Lock mutexes briefly and release immediately
//! - Avoid nested locks to prevent deadlocks
//! - Use Arc for shared ownership across threads
//! - Use AtomicU32 for unique provider handles
//!
//! ## TODO
//! - [ ] Add command validation invariants
//! - [ ] Implement command discovery events
//! - [ ] Add command metrics collection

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

use crate::{Environment::CommandProvider::CommandHandler, dev_log};

/// Extension registry containing command registry and provider handle state.
#[derive(Clone)]
pub struct Registry {
	/// Registered CLI commands.
	pub CommandRegistry:Arc<BBTreeMap<String, CommandHandler<Wry>>>,

	/// Counter for generating unique provider handles.
	pub NextProviderHandle:Arc<AtomicU32>,

	/// Paths to scan for extensions.
	pub ExtensionScanPaths:Arc<Mutex<Vec<PathBuf>>>,

	/// Enabled proposed APIs for extensions.
	pub EnabledProposedAPIs:Arc<BBTreeMap<String, Vec<String>>>,
}

impl Default for Registry {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ExtensionRegistry] Initializing default extension registry..."
		);

		Self {
			CommandRegistry:Arc::new(BBTreeMap::new()),

			NextProviderHandle:Arc::new(AtomicU32::new(1)),

			ExtensionScanPaths:Arc::new(Mutex::new(Vec::new())),

			EnabledProposedAPIs:Arc::new(BBTreeMap::new()),
		}
	}
}

impl Registry {
	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		let current = self.NextProviderHandle.load(AtomicOrdering::Relaxed);

		if current > u32::MAX / 2 {
			dev_log!(
				"extensions",
				"warn: [ExtensionRegistry] GetNextProviderHandle near \
				 overflow ({}); wrap is about to degenerate IDs",
				current
			);
		}

		self.NextProviderHandle.fetch_add(1, AtomicOrdering::Relaxed)
	}

	/// Executes a closure with access to the command registry.
	pub fn WithCommands<F, T>(&self, f:F) -> T
	where
		F: FnOnce(&BBTreeMap<String, CommandHandler<Wry>>) -> T, {
		f(&self.CommandRegistry)
	}

	/// Gets all registered commands.
	pub fn GetCommands(&self) -> HashMap<String, CommandHandler<Wry>> {
		self.WithCommands(|commands| {
			commands.range_cloned::<String, _>(..).collect()
		})
	}

	/// Registers a command.
	pub fn RegisterCommand(&self, name:String, handler:CommandHandler<Wry>) {
		let name_for_log = name.clone();

		let _ = self.CommandRegistry.insert(name, handler);

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Command registered: {}",
			name_for_log
		);
	}

	/// Unregisters a command.
	pub fn UnregisterCommand(&self, name:&str) {
		self.CommandRegistry.remove(name);

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Command unregistered: {}",
			name
		);
	}

	/// Gets all extension scan paths.
	pub fn GetExtensionScanPaths(&self) -> Vec<PathBuf> {
		self.ExtensionScanPaths.lock().clone()
	}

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

	/// Gets all enabled proposed APIs.
	pub fn GetEnabledProposedAPIs(&self) -> HashMap<String, Vec<String>> {
		self.EnabledProposedAPIs.range_cloned::<String, _>(..).collect()
	}

	/// Sets the enabled proposed APIs.
	pub fn SetEnabledProposedAPIs(&self, apis:HashMap<String, Vec<String>>) {
		let mut Keys = Vec::new();

		let _ = self.EnabledProposedAPIs.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			self.EnabledProposedAPIs.remove(&Key);
		}

		for (Key, Value) in apis {
			let _ = self.EnabledProposedAPIs.insert(Key, Value);
		}

		let mut Count = 0usize;

		let _ = self.EnabledProposedAPIs.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Enabled proposed APIs updated ({} entries)",
			Count
		);
	}

	/// Enables a proposed API for an extension.
	pub fn EnableProposedAPI(&self, extension_id:String, api_name:String) {
		let _ = self.EnabledProposedAPIs.update_or_insert(
			extension_id,
			Vec::new(),
			|_, List, _| {
				List.push(api_name);
			},
		);

		dev_log!("extensions", "[ExtensionRegistry] Proposed API enabled");
	}
}
