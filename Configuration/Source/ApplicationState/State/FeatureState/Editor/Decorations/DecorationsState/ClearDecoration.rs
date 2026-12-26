//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::ClearDecoration: ClearDecoration

impl Struct {

	/// Remove the decoration for a URI.
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn ClearDecoration(&self, URI:&str) {
		self.Entries.remove(URI);

		dev_log!(
			"decorations",

			"[DecorationsState] Decoration cleared for: {}",

			URI
		);
	}

	/// Remove the decoration for a URI through the owning entries reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDecorations` this is an `async fn` that awaits the typed
	/// `ClearDecoration` command's reply after the new snapshot is published.
	/// The default mode signature is the synchronous map removal.
	#[cfg(feature = "ReactorDecorations")]
	pub async fn ClearDecoration(&self, URI:&str) {
		self.Entries.ClearDecoration(URI).await;

		dev_log!(
			"decorations",

			"[DecorationsState] Decoration cleared for: {}",

			URI
		);
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;
