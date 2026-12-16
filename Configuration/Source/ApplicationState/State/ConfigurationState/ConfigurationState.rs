//! # ConfigurationState Module (ApplicationState)
//!
//! ## RESPONSIBILITIES
//!
//! Manages configuration and storage state including global configuration,
//! workspace configuration, and memento storage buffers.
//!
//! ## ARCHITECTURAL ROLE
//!
//! ConfigurationState is part of the **state organization layer**, representing
//! all configuration and storage-related state in the application. This
//! includes:
//! - Global configuration (merged from all sources)
//! - Workspace configuration
//! - Global memento storage (for crash recovery)
//! - Workspace memento storage
//!
//! ## KEY COMPONENTS
//! - State: Main struct containing configuration and storage fields
//! - Default: Initialization implementation
//! - Helper methods: Configuration and storage manipulation utilities
//!
//! ## ERROR HANDLING
//!
//! - Thread-safe access via `Arc<Mutex<...>>`
//! - Proper lock error handling with `MapLockError` helpers
//!
//! ## LOGGING
//!
//! State changes are logged at appropriate levels (debug, info, warn, error).
//!
//! ## PERFORMANCE CONSIDERATIONS
//!
//! - Lock mutexes briefly and release immediately
//! - Avoid nested locks to prevent deadlocks
//! - Use Arc for shared ownership across threads
//!
//! ## TODO
//! - [ ] Add configuration validation invariants
//! - [ ] Implement configuration change events
//! - [ ] Add configuration diffing

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::MergedConfigurationStateDTO::MergedConfigurationStateDTO,
	dev_log,
};

/// Configuration and storage state.
#[derive(Clone)]
pub struct State {
	/// Merged global configuration from all sources.
	pub GlobalConfiguration:Arc<Mutex<serde_json::Value>>,

	/// Merged workspace configuration from all sources.
	pub WorkspaceConfiguration:Arc<Mutex<serde_json::Value>>,

	/// Global memento storage for crash recovery.
	pub MementoGlobalStorage:Arc<BBTreeMap<String, serde_json::Value>>,

	/// Workspace memento storage for crash recovery.
	pub MementoWorkSpaceStorage:Arc<BBTreeMap<String, serde_json::Value>>,
}

impl Default for State {
	fn default() -> Self {
		dev_log!(
			"config",
			"[ConfigurationState] Initializing default configuration state..."
		);

		Self {
			GlobalConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			WorkspaceConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			MementoGlobalStorage:Arc::new(BBTreeMap::new()),

			MementoWorkSpaceStorage:Arc::new(BBTreeMap::new()),
		}
	}
}

impl State {
	/// Gets the global configuration.
	pub fn GetGlobalConfiguration(&self) -> serde_json::Value {
		self.GlobalConfiguration.lock().clone()
	}

	/// Sets the global configuration.
	pub fn SetGlobalConfiguration(&self, config:serde_json::Value) {
		let mut guard = self.GlobalConfiguration.lock();

		*guard = config;
		dev_log!("config", "[ConfigurationState] Global configuration updated");
	}

	/// Gets the workspace configuration.
	pub fn GetWorkSpaceConfiguration(&self) -> serde_json::Value {
		self.WorkspaceConfiguration.lock().clone()
	}

	/// Sets the workspace configuration.
	pub fn SetWorkSpaceConfiguration(&self, config:serde_json::Value) {
		let mut guard = self.WorkspaceConfiguration.lock();

		*guard = config;
		dev_log!(
			"config",
			"[ConfigurationState] Workspace configuration updated"
		);
	}

	/// Gets a value from global configuration at a specific path.
	pub fn GetGlobalValue(&self, path:&str) -> Option<serde_json::Value> {
		self.GetGlobalConfiguration().get(path).cloned()
	}

	/// Sets a value in global configuration at a specific path.
	/// This implementation uses the MergedConfigurationStateDTO's SetValue
	/// method which properly handles nested object creation and value
	/// assignment.
	pub fn SetGlobalValue(&self, path:&str, value:serde_json::Value) {
		let mut config_guard = self.GlobalConfiguration.lock();

		// Clone the current config for manipulation
		let current_config = (*config_guard).clone();

		// Create DTO to leverage its SetValue method
		let mut dto = MergedConfigurationStateDTO { Data:current_config };

		// Use the DTO's SetValue method which handles nested paths properly
		match dto.SetValue(path, value) {
			Ok(()) => {},

			Err(e) => {
				dev_log!(
					"config",
					"warn: [ConfigurationState] Failed to set value at path \
					 '{}': {}",
					path,
					e
				);

				return;
			},
		}

		// Write the updated data back
		*config_guard = dto.Data;

		dev_log!(
			"config",
			"[ConfigurationState] Global configuration value updated at: {}",
			path
		);
	}

	/// Gets all global memento storage.
	pub fn GetGlobalMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoGlobalStorage.range_cloned::<String, _>(..).collect()
	}

	/// Sets all global memento storage.
	pub fn SetGlobalMemento(&self, storage:HashMap<String, serde_json::Value>) {
		ReplaceMemento(&self.MementoGlobalStorage, storage);

		let mut Count = 0usize;

		let _ = self.MementoGlobalStorage.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"config",
			"[ConfigurationState] Global memento storage updated ({} keys)",
			Count
		);
	}

	/// Gets a value from global memento storage.
	pub fn GetGlobalMementoValue(&self, key:&str) -> Option<serde_json::Value> {
		self.MementoGlobalStorage.read(key, |_, Value| Value.clone())
	}

	/// Sets a value in global memento storage.
	pub fn SetGlobalMementoValue(&self, key:String, value:serde_json::Value) {
		let _ = self.MementoGlobalStorage.insert(key.clone(), value);

		dev_log!(
			"config",
			"[ConfigurationState] Global memento value updated for key: {}",
			key
		);
	}

	/// Gets all workspace memento storage.
	pub fn GetWorkSpaceMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoWorkSpaceStorage.range_cloned::<String, _>(..).collect()
	}

	/// Sets all workspace memento storage.
	pub fn SetWorkSpaceMemento(
		&self,

		storage:HashMap<String, serde_json::Value>,
	) {
		ReplaceMemento(&self.MementoWorkSpaceStorage, storage);

		let mut Count = 0usize;

		let _ = self.MementoWorkSpaceStorage.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento storage updated ({} keys)",
			Count
		);
	}

	/// Gets a value from workspace memento storage.
	pub fn GetWorkSpaceMementoValue(
		&self,

		key:&str,
	) -> Option<serde_json::Value> {
		self.MementoWorkSpaceStorage.read(key, |_, Value| Value.clone())
	}

	/// Sets a value in workspace memento storage.
	pub fn SetWorkSpaceMementoValue(
		&self,

		key:String,

		value:serde_json::Value,
	) {
		let _ = self.MementoWorkSpaceStorage.insert(key.clone(), value);

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento value updated for key: {}",
			key
		);
	}

	/// Clears a value from workspace memento storage.
	pub fn ClearWorkSpaceMementoValue(&self, key:&str) {
		self.MementoWorkSpaceStorage.remove(key);

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento value removed for key: {}",
			key
		);
	}

	/// Clears global memento storage.
	pub fn ClearGlobalMemento(&self) {
		ReplaceMemento(&self.MementoGlobalStorage, HashMap::new());

		dev_log!(
			"config",
			"[ConfigurationState] Global memento storage cleared"
		);
	}

	/// Clears workspace memento storage.
	pub fn ClearWorkSpaceMemento(&self) {
		ReplaceMemento(&self.MementoWorkSpaceStorage, HashMap::new());

		dev_log!(
			"config",
			"[ConfigurationState] Workspace memento storage cleared"
		);
	}
}

/// Replaces every entry in `Map` with the entries of `Storage`.
fn ReplaceMemento(
	Map:&BBTreeMap<String, serde_json::Value>,

	Storage:HashMap<String, serde_json::Value>,
) {
	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		std::ops::ControlFlow::Continue(())
	});

	for Key in Keys {
		Map.remove(&Key);
	}

	for (Key, Value) in Storage {
		let _ = Map.insert(Key, Value);
	}
}
