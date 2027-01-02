//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::EntryCommand: EntryCommand

/// Typed commands accepted by the decoration entries reactor.
pub enum Command {
	/// Stores or overwrites the decoration for `uri` and publishes a new
	/// immutable snapshot.
	SetDecoration {
		/// Document URI whose decoration is being written.
		uri: String,

		/// Complete JSON decoration value to store.
		decoration: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the decoration for `uri` when present and publishes a new
	/// immutable snapshot.
	ClearDecoration {
		/// Document URI whose decoration is being removed.
		uri: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use serde_json::Value;
use tokio::sync::oneshot;
