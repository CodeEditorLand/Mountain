//! # LibraryMountain::IPC::NotificationProgress::Outcome: typed outcomes for the notification/progress actor
//!
//! ## Contract
//!
//! - `BeginOutcome`, `UpdateOutcome`, `EndOutcome`, `CancelOutcome` and
//!   `ShutdownOutcome` form a closed vocabulary for every command the actor
//!   accepts.
//! - `Passthrough` is the explicit degraded outcome: the actor does not own the
//!   item (unknown id or actor closed), so the caller keeps the legacy inline
//!   emit path and no event is lost.
//!
//! ## Limits
//!
//! - Outcomes carry no payloads; emitted payloads travel on `Event::Emit`.

/// Result of beginning one notification progress item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeginOutcome {
	/// A new active item was created with `Generation`.
	Started {
		Generation: u64,

		/// Whether the oldest active item was evicted to make room.
		Evicted: bool,
	},

	/// An existing active item with the same id was restarted with a fresh
	/// `Generation`; the old pending update was flushed first.
	Restarted { Generation: u64 },

	/// The actor is closed; the caller emits the begin event inline.
	Passthrough,
}

/// Result of reporting progress for an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateOutcome {
	/// The update became the pending update and armed the coalescing timer.
	Queued { Generation: u64 },

	/// The update merged into an already pending update (increments summed,
	/// latest message wins).
	Merged { Generation: u64 },

	/// The update matched the last emitted message with zero increment and
	/// was suppressed.
	Deduped { Generation: u64 },

	/// The id is not owned by the actor (unknown or closed); the caller emits
	/// the update inline.
	Passthrough,
}

/// Result of ending one progress item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndOutcome {
	/// The item ended; any pending coalesced update was flushed first.
	Ended {
		Generation: u64,

		/// Whether a pending update was emitted before the end event.
		Flushed: bool,
	},

	/// The id is not owned by the actor (unknown or closed); the caller emits
	/// the end event inline.
	Passthrough,
}

/// Result of cancelling one progress item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelOutcome {
	/// The item was cancelled; any pending update was flushed first and an end
	/// event carrying `EmitKind::Cancelled` was emitted.
	Cancelled { Generation: u64 },

	/// The id is not owned by the actor (unknown or closed); no event was
	/// emitted.
	Passthrough,
}

/// Result of closing the actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownOutcome {
	/// The actor cleared `Active` items (of which `Pending` had a pending
	/// update) and refuses further writes.
	Closed { Active: usize, Pending: usize },

	/// The actor had already been closed.
	AlreadyClosed,
}
