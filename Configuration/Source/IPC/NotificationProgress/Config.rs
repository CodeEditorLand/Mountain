//! # LibraryMountain::IPC::NotificationProgress::Config: tuning for the notification/progress actor
//!
//! ## Contract
//!
//! - `Window` is the coalescing window: the first update for an active id arms
//!   one flush timer; later updates for that id within the window merge into
//!   the pending update (increments sum, latest message wins).
//! - `TtlMs` is the lazy expiry horizon measured in monotonic milliseconds;
//!   overdue items are ended with a typed `Expired` outcome on the next command
//!   or timer flush.
//! - `MaxActive` bounds the tracked active items (oldest is evicted with an end
//!   event and an `Evicted` history row), `MaxHistory` bounds the
//!   completed-item history ring, and `CommandCapacity` bounds the mailbox.
//!
//! ## Limits
//!
//! - Pure value type: no timers, state or I/O live here.
//!   `NotificationProgressActor::new` clamps every non-duration ceiling to at
//!   least one.

use std::time::Duration;

/// Bounds and coalescing policy for `NotificationProgressActor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration {
	/// Coalescing window between the first pending update and its flush.
	pub Window: Duration,

	/// Lazy expiry horizon in monotonic milliseconds.
	pub TtlMs: u64,

	/// Maximum tracked active progress items.
	pub MaxActive: usize,

	/// Maximum completed-item history entries kept in `Status`.
	pub MaxHistory: usize,

	/// Bounded command mailbox capacity used by `Handle`.
	pub CommandCapacity: usize,
}

impl Default for Configuration {
	fn default() -> Self {
		Self {
			Window: Duration::from_millis(16),

			TtlMs: 10 * 60 * 1000,

			MaxActive: 1024,

			MaxHistory: 256,

			CommandCapacity: 256,
		}
	}
}
