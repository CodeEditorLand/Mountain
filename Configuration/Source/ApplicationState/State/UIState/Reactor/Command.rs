//! # LibraryMountain::ApplicationState::State::UIState::Reactor::Command: Command

/// Typed commands accepted by the UIState pending-request reactor.
pub enum Command {
	/// Stores `sender` under `id`, replacing and dropping any previous sender.
	Add {
		/// Request id the sender is registered under.
		id: String,

		/// Reply channel transferred into the actor's pending map.
		sender: oneshot::Sender<Result<Value, Error_Common::ErrorCommon>>,

		/// Completes after the new id snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes `id` and replies with its sender, or `None` when absent.
	Remove {
		/// Request id to take out of the pending map.
		id: String,

		/// Carries the removed sender back to the caller.
		reply: oneshot::Sender<
			Option<oneshot::Sender<Result<Value, Error_Common::ErrorCommon>>>,
		>,
	},

	/// Drops every pending sender and publishes an empty id snapshot.
	ClearAll {
		/// Completes after every sender has been dropped.
		reply: oneshot::Sender<()>,
	},
}

use serde_json::Value;
use tokio::sync::oneshot;
use Common::Error::Common as Error_Common;
