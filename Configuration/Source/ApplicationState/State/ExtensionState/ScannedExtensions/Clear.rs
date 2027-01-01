//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Clear: Clear

impl ExtensionStateScannedExtensionsRow {

	/// Clears all scanned extensions.
	///
	/// Default mode only: removes every key from the shared map one at a time.
	#[cfg(not(feature = "ReactorExtensionState"))]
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

	/// Clears all scanned extensions through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `Clear` command to the scanned extensions reactor and awaits the reply
	/// sent after the empty immutable snapshot is published. The default mode
	/// signature is the synchronous map clear.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn Clear(&self) {
		self.ScannedExtensions.Clear().await;

		dev_log!("extensions", "[ScannedExtensions] All extensions cleared");
	}
}

use std::sync::Arc;


use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
	},
	dev_log,
};
