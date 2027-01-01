//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::AddOrUpdate: AddOrUpdate

impl ExtensionStateScannedExtensionsRow {
	/// Adds or updates an extension.
	///
	/// Default mode only: synchronous in-place insert under the identifier.
	#[cfg(not(feature = "ReactorExtensionState"))]
	pub fn AddOrUpdate(
		&self,

		identifier: String,

		Extension: ExtensionDescriptionStateDTO,
	) {
		let _ = self.ScannedExtensions.insert(identifier, Extension);

		dev_log!("extensions", "[ScannedExtensions] Extension added/updated");
	}

	/// Adds or updates an extension through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `AddOrUpdate` command to the scanned extensions reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The default
	/// mode signature is the synchronous insert.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn AddOrUpdate(
		&self,

		identifier: String,

		Extension: ExtensionDescriptionStateDTO,
	) {
		self.ScannedExtensions.AddOrUpdate(identifier, Extension).await;

		dev_log!("extensions", "[ScannedExtensions] Extension added/updated");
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
