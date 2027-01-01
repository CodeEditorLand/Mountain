//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Command: Command

use tokio::sync::oneshot;

/// Typed commands accepted by the dirty working-copy reactor.
pub enum Command {
	/// Marks `uri` dirty or clean and publishes a new immutable snapshot.
	SetDirty {
		/// Document URI whose dirty flag is being written.
		uri: String,

		/// `true` to insert the URI into the dirty set, `false` to remove it.
		dirty: bool,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
