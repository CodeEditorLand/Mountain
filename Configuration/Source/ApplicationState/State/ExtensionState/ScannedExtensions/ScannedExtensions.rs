//! # ScannedExtensions Module (ApplicationState)
//!
//! ## RESPONSIBILITIES
//! Manages scanned extensions metadata state including extension descriptions,
//! capabilities, and identifiers.
//!
//! ## ARCHITECTURAL ROLE
//! ScannedExtensions is part of the **ExtensionState** module, representing
//! discovered extensions metadata state.
//!
//! ## KEY COMPONENTS
//! - Extensions: Main struct containing scanned extensions map
//! - Default: Initialization implementation
//! - Helper methods: Extension manipulation utilities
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
//!
//! ## TODO
//! - [ ] Add extension validation invariants
//! - [ ] Implement extension discovery events
//! - [ ] Add extension metrics collection

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
	dev_log,
};

/// Scanned extensions containing discovered extension metadata.
#[derive(Clone)]
pub struct ScannedExtensionCollection {
	/// Scanned extensions by identifier.
	pub ScannedExtensions:Arc<BBTreeMap<String, ExtensionDescriptionStateDTO>>,
}

impl Default for ScannedExtensionCollection {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ScannedExtensions] Initializing default scanned extensions..."
		);

		Self { ScannedExtensions:Arc::new(BBTreeMap::new()) }
	}
}

impl ScannedExtensionCollection {
	/// Gets all scanned extensions.
	pub fn GetAll(&self) -> HashMap<String, ExtensionDescriptionStateDTO> {
		self.ScannedExtensions.range_cloned::<String, _>(..).collect()
	}

	/// Gets an extension by its identifier.
	pub fn Get(&self, identifier:&str) -> Option<ExtensionDescriptionStateDTO> {
		self.ScannedExtensions
			.read(identifier, |_, Extension| Extension.clone())
	}

	/// Sets all scanned extensions.
	pub fn SetAll(
		&self,

		extensions:HashMap<String, ExtensionDescriptionStateDTO>,
	) {
		let mut Keys = Vec::new();

		let _ = self.ScannedExtensions.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			self.ScannedExtensions.remove(&Key);
		}

		for (Key, Extension) in extensions {
			let _ = self.ScannedExtensions.insert(Key, Extension);
		}

		let mut Count = 0usize;

		let _ = self.ScannedExtensions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",
			"[ScannedExtensions] Scanned extensions updated ({} extensions)",
			Count
		);
	}

	/// Adds or updates an extension.
	pub fn AddOrUpdate(
		&self,

		identifier:String,

		extension:ExtensionDescriptionStateDTO,
	) {
		let _ = self.ScannedExtensions.insert(identifier, extension);

		dev_log!("extensions", "[ScannedExtensions] Extension added/updated");
	}

	/// Removes an extension by its identifier.
	pub fn Remove(&self, identifier:&str) {
		self.ScannedExtensions.remove(identifier);

		dev_log!(
			"extensions",
			"[ScannedExtensions] Extension removed: {}",
			identifier
		);
	}

	/// Clears all scanned extensions.
	pub fn Clear(&self) {
		let mut Keys = Vec::new();

		let _ = self.ScannedExtensions.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			self.ScannedExtensions.remove(&Key);
		}

		dev_log!("extensions", "[ScannedExtensions] All extensions cleared");
	}

	/// Gets the count of scanned extensions.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ScannedExtensions.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if an extension exists.
	pub fn Contains(&self, identifier:&str) -> bool {
		self.ScannedExtensions.contains_key(identifier)
	}
}
