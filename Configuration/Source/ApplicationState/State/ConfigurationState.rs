//! # LibraryMountain::ApplicationState::State::ConfigurationState: configuration and memento state
//!
//! ## Contract
//!
//! - `State`: holds merged global and workspace configuration JSON, the
//!   in-memory `Memory` target layer, and global and workspace memento maps
//!   behind `Arc`.
//! - `SetGlobalValue(<path>, <value>) -> ()`: writes a dot-separated path via
//!   `MergedConfigurationStateDTO::SetValue`, creating nested objects and
//!   storing the value under the final segment of its parent.
//! - `MUST` mutate the locked configuration tree in place: the tree is moved
//!   into the DTO and put back, never cloned (mechanism: `std::mem::take`).
//! - Refuses an empty path or a path deeper than 50 dots in `SetGlobalValue`:
//!   logs a warning and leaves the configuration unchanged (mechanism: `match`
//!   on `Result`).
//! - `with_memory<R>(<closure>) -> R` / `GetMemoryConfiguration` /
//!   `SetMemoryConfiguration`: expose the locked in-memory configuration layer
//!   written by `ConfigurationTarget.Memory`; `Loading::Fn` merges it on top
//!   of the disk layers so a memory override survives every later disk write
//!   or re-merge.
//! - `MUST` expose global and workspace configuration, memento get/set/clear
//!   and whole-map replace helpers.
//! - `with_global<R>(<closure>) -> R` / `with_workspace<R>(<closure>) -> R`:
//!   run the closure with the locked configuration tree and no clone;
//!   `GetGlobalConfiguration`/`GetWorkSpaceConfiguration` clone out through
//!   them, and hot paths read through the closure instead of cloning the whole
//!   tree.
//!
//! ## Limits
//!
//! - `GetGlobalValue` looks up a literal top-level key, not a dot path.
//! - `MemoryConfiguration` is process-local and is not persisted; it is
//!   cleared only when the process exits.
//!
//! Implementation detail: `ReplaceMemento` is a private helper used only by the
//! `State` memento methods in this file.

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

	/// In-memory configuration overrides written with the `Memory` target.
	/// Merged on top of the disk layers on every re-merge and read.
	pub MemoryConfiguration:Arc<Mutex<serde_json::Value>>,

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

			MementoGlobalStorage:Arc::new(BBTreeMap::new()),

			MementoWorkSpaceStorage:Arc::new(BBTreeMap::new()),

			MemoryConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),

			WorkspaceConfiguration:Arc::new(Mutex::new(
				serde_json::Value::Object(serde_json::Map::new()),
			)),
		}
	}
}

impl State {
	/// Runs `Access` with the locked global configuration tree (no clone).
	pub fn with_global<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		let Guard = self.GlobalConfiguration.lock();

		Access(&Guard)
	}

	/// Runs `Access` with the locked workspace configuration tree (no clone).
	pub fn with_workspace<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		let Guard = self.WorkspaceConfiguration.lock();

		Access(&Guard)
	}

	/// Runs `Access` with the locked in-memory configuration layer (no clone).
	pub fn with_memory<R>(
		&self,

		Access:impl FnOnce(&serde_json::Value) -> R,
	) -> R {
		let Guard = self.MemoryConfiguration.lock();

		Access(&Guard)
	}

	/// Gets the global configuration.
	pub fn GetGlobalConfiguration(&self) -> serde_json::Value {
		self.with_global(|Value| Value.clone())
	}

	/// Sets the global configuration.
	pub fn SetGlobalConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.GlobalConfiguration.lock();

			*guard = config;
		}

		dev_log!("config", "[ConfigurationState] Global configuration updated");
	}

	/// Gets the workspace configuration.
	pub fn GetWorkSpaceConfiguration(&self) -> serde_json::Value {
		self.with_workspace(|Value| Value.clone())
	}

	/// Sets the workspace configuration.
	pub fn SetWorkSpaceConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.WorkspaceConfiguration.lock();

			*guard = config;
		}

		dev_log!(
			"config",
			"[ConfigurationState] Workspace configuration updated"
		);
	}

	/// Gets the in-memory configuration layer.
	pub fn GetMemoryConfiguration(&self) -> serde_json::Value {
		self.with_memory(|Value| Value.clone())
	}

	/// Sets the in-memory configuration layer.
	pub fn SetMemoryConfiguration(&self, config:serde_json::Value) {
		{
			let mut guard = self.MemoryConfiguration.lock();

			*guard = config;
		}

		dev_log!(
			"config",
			"[ConfigurationState] In-memory configuration updated"
		);
	}

	/// Gets a top-level value from the global configuration by key.
	pub fn GetGlobalValue(&self, path:&str) -> Option<serde_json::Value> {
		self.with_global(|Value| Value.get(path).cloned())
	}

	/// Sets a value in the global configuration at a dot-separated path,
	/// creating nested objects as needed.
	pub fn SetGlobalValue(&self, path:&str, value:serde_json::Value) {
		let mut config_guard = self.GlobalConfiguration.lock();

		// Move the tree into the DTO instead of cloning it: `SetValue` refuses
		// a too-deep path before mutating, so an error restores the original.
		let mut dto = MergedConfigurationStateDTO {
			Data:std::mem::take(&mut *config_guard),
		};

		let Outcome = dto.SetValue(path, value);

		*config_guard = dto.Data;

		drop(config_guard);

		match Outcome {
			Ok(()) => {
				dev_log!(
					"config",
					"[ConfigurationState] Global configuration value updated \
					 at: {}",
					path
				);
			},

			Err(e) => {
				dev_log!(
					"config",
					"warn: [ConfigurationState] Failed to set value at path \
					 '{}': {}",
					path,
					e
				);
			},
		}
	}

	/// Gets all global memento storage.
	pub fn GetGlobalMemento(&self) -> HashMap<String, serde_json::Value> {
		self.MementoGlobalStorage.range_cloned::<String, _>(..).collect()
	}

	/// Sets all global memento storage.
	pub fn SetGlobalMemento(&self, storage:HashMap<String, serde_json::Value>) {
		let Count = storage.len();

		ReplaceMemento(&self.MementoGlobalStorage, storage);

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
		let Count = storage.len();

		ReplaceMemento(&self.MementoWorkSpaceStorage, storage);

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
