//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingCommand: PendingCommand

use serde_json::Value;
use tokio::sync::oneshot;

/// Typed commands accepted by the pending DAP request reactor.
pub enum PendingCommand {
	/// Allocates the next DAP request sequence number and replies with it.
	NextSequence {
		/// Carries the allocated sequence back to the caller.
		reply: oneshot::Sender<u64>,
	},

	/// Moves `sender` into the actor's pending map under `seq`, replacing
	/// and dropping any previous sender for the same sequence.
	Register {
		/// Request sequence the sender is registered under.
		seq: u64,

		/// Reply channel transferred into the actor's pending map.
		sender: oneshot::Sender<Value>,

		/// Completes after the new pending-id snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the pending request for `seq` and sends `message` to its
	/// waiter, replying whether a waiter existed and accepted the value.
	Resolve {
		/// Request sequence to complete.
		seq: u64,

		/// Response value delivered to the waiting receiver.
		message: Value,

		/// Carries whether the send succeeded.
		reply: oneshot::Sender<bool>,
	},

	/// Removes the pending request for `seq` and drops its sender.
	Cancel {
		/// Request sequence to abandon.
		seq: u64,

		/// Completes after the new pending-id snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
