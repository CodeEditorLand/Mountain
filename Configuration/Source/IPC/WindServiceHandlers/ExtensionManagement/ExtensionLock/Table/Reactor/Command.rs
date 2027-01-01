//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Command: typed lock commands

use tokio::sync::oneshot;

/// Outcome delivered to an acquire handler when the extension lock is granted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grant {
	/// The requesting `(window, request)` now holds the extension lock.
	Granted,
}

/// Typed commands accepted by one extension's lock reactor.
pub enum Command {
	/// Grants the lock immediately when free, otherwise queues the request in
	/// arrival order.
	Acquire {
		/// Window that owns the request, when the proxy supplied one.
		window: Option<String>,

		/// Request id supplied by the window.
		request: String,

		/// Extension id whose actor receives this command.
		extension: String,

		/// Fulfilled when the lock is granted, or dropped when the request is
		/// cancelled, released or its window closes.
		reply: oneshot::Sender<Grant>,
	},

	/// Releases `request` from the queue and, when it holds the lock, hands the
	/// lock to the next live waiter.
	Release {
		/// Request id to release.
		request: String,

		/// Fulfilled after this actor has applied the release.
		reply: oneshot::Sender<()>,
	},

	/// Releases every lock and waiter owned by one window.
	ReleaseWindow {
		/// Window id whose locks and waiters are released.
		window: String,
	},

	/// Synchronous cleanup sent by a dropped acquire guard: removes `request`
	/// from the waiter queue and releases the lock if `request` holds it.
	DropWaiterOrRelease {
		/// Extension id whose actor is addressed.
		extension: String,

		/// Request id to dequeue or release.
		request: String,
	},
}
