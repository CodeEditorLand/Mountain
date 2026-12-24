//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Clear: Clear

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;

impl Struct {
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
}
