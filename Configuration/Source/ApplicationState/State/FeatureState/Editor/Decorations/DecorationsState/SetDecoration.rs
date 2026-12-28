//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::SetDecoration: SetDecoration

impl Struct {

	/// Store or overwrite the decoration for a URI.
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn SetDecoration(&self, URI:&str, Decoration:Value) {
		let _ = self.Entries.insert(URI.to_owned(), Decoration);

		dev_log!(
			"decorations",

			"[DecorationsState] Decoration set for: {}",

			URI
		);
	}

	/// Store or overwrite the decoration for a URI through the owning entries
	/// reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDecorations` this is an `async fn` that awaits the typed
	/// `SetDecoration` command's reply after the new snapshot is published.
	/// The default mode signature is the synchronous map insert.
	#[cfg(feature = "ReactorDecorations")]
	pub async fn SetDecoration(&self, URI:&str, Decoration:Value) {
		self.Entries.SetDecoration(URI, Decoration).await;

		dev_log!(
			"decorations",

			"[DecorationsState] Decoration set for: {}",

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
