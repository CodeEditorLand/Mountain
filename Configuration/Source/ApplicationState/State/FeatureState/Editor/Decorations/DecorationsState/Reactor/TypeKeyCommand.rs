//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::TypeKeyCommand: TypeKeyCommand

/// Typed commands accepted by the decoration type-key reactor.
pub enum Command {
	/// Marks `key` as registered when absent and publishes a new immutable
	/// snapshot.
	RegisterTypeKey {
		/// Decoration type key being registered.
		key: String,

		/// Sends `true` only when the key was not already known, after the new
		/// snapshot has been published.
		reply: oneshot::Sender<bool>,
	},
}

use tokio::sync::oneshot;
