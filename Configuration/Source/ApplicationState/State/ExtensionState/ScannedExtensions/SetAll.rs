//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::SetAll: SetAll

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;

impl Struct {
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
}
