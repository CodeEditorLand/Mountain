//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::SetAll: SetAll

impl ExtensionStateScannedExtensionsRow {

	/// Sets all scanned extensions.
	///
	/// Default mode only: removes every existing key one at a time, then
	/// inserts the supplied entries into the shared map.
	#[cfg(not(feature = "ReactorExtensionState"))]
	pub fn SetAll(
		&self,

		extensions:BBTreeMap<String, ExtensionDescriptionStateDTO>,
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

	/// Sets all scanned extensions through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorExtensionState` this is an `async fn`: it sends the typed
	/// `SetAll` command to the scanned extensions reactor, which replaces its
	/// owned table with `extensions`, publishes the replacement immutable
	/// snapshot and replies. The final key set matches the default clear-then-
	/// insert implementation. The default mode signature is the synchronous
	/// replacement.
	#[cfg(feature = "ReactorExtensionState")]
	pub async fn SetAll(
		&self,

		extensions:BBTreeMap<String, ExtensionDescriptionStateDTO>,
	) {
		let Count = extensions.len();

		self.ScannedExtensions.SetAll(extensions).await;

		dev_log!(
			"extensions",

			"[ScannedExtensions] Scanned extensions updated ({} extensions)",

			Count
		);
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
	},
	dev_log,
};
