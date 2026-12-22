//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions: scanned extension metadata
//!
//! ## Contract
//!
//! - `ScannedExtensionCollection`: holds scanned extension metadata keyed by
//!   identifier.
//! - `GetAll`/`Get`/`AddOrUpdate`/`Remove`/`Clear`/`Count`/`Contains`: read,
//!   mutate and query the scanned extension map.
//! - `SetAll(<extensions>) -> ()`: replaces every entry with `<extensions>`.
//!
//! ## Limits
//!
//! - A missing identifier yields `None`; removing an absent identifier is a
//!   no-op.
//! - `SetAll` and `Clear` remove keys one at a time through the shared map.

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

		Extension:ExtensionDescriptionStateDTO,
	) {
		let _ = self.ScannedExtensions.insert(identifier, Extension);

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
