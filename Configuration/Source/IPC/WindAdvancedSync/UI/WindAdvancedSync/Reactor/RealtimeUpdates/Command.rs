//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates::Command: Command

use tokio::sync::oneshot;

use crate::IPC::WindAdvancedSync::UI::RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate;

/// Typed commands accepted by the real-time updates reactor.
pub enum Command {
	/// Appends `subscriber` to `target`'s subscriber list.
	SubscribeToUpdates {
		/// Target name subscribers register under.
		target: String,

		/// Subscriber name to append.
		subscriber: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Pushes `update` onto `UpdateQueue` and stamps `LastBroadcast` in
	/// seconds.
	QueueUpdate {
		/// Update to enqueue.
		update: RealTimeUpdate,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Drains `UpdateQueue` and replies with the drained updates in queue
	/// order.
	TakePendingUpdates {
		/// Completes with the drained updates after the new snapshot has been
		/// published.
		reply: oneshot::Sender<Vec<RealTimeUpdate>>,
	},
}
