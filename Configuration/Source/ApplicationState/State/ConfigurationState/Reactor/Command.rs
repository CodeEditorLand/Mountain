//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::Command: Command

/// Typed commands accepted by one configuration scope's reactor.
pub enum Command {
	/// Replaces the actor-owned tree and publishes a new immutable snapshot.
	Replace {
		/// Complete replacement tree for the scope.
		value: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}

use serde_json::Value;
use tokio::sync::oneshot;
