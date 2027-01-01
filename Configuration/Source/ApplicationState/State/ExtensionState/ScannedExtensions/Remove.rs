//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Remove: Remove

impl ExtensionStateScannedExtensionsRow {

	/// Removes an extension by its identifier.
	///
	/// Default mode only: synchronous in-place removal; an absent identifier is
	/// a no-op.
	#[cfg(not(feature = "ReactorExtensionState"))]
	pub fn Remove(&self, identifier:&str) {
		self.ScannedExtensions.remove(identifier);

		dev_log!(
			"extensions",

			"[ScannedExtensions] Extension removed: {}",

			identifier
		);
	}

	/// Removes an extension by its identifier through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `Remove` command to the scanned extensions reactor and awaits the reply
	/// sent after the new immutable snapshot is published. Removing an absent
	/// identifier is still a no-op. The default mode signature is the
	/// synchronous removal.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn Remove(&self, identifier:&str) {
		self.ScannedExtensions.Remove(identifier).await;

		dev_log!(
			"extensions",

			"[ScannedExtensions] Extension removed: {}",

			identifier
		);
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
