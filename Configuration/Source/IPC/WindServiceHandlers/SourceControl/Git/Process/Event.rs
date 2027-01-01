//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Event: typed events emitted by the git process actor
//!
//! ## Contract
//!
//! - Events are emitted through `Reactor::Actor::Outbox` in command order.
//! - Each event names the actor token and generation so a sink can observe
//!   admission, queueing, process lifecycle, cancellation and stale rejection
//!   without reading the actor's private state.
//!
//! ## Limits
//!
//! - Events are observational; they never carry stdout/stderr payloads or
//!   process handles.

use super::Outcome::TerminalOutcome;

/// Typed events emitted by `GitProcessActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
	/// The invocation was admitted with a free concurrency slot.
	Admitted { Token: u64, Generation: u64 },

	/// The invocation was appended to the bounded FIFO queue.
	Queued { Token: u64, Generation: u64, Depth: usize },

	/// A queued invocation was admitted when a slot freed.
	Promoted { Token: u64, Generation: u64 },

	/// The invocation was refused because the queue was full.
	RejectedOverloaded { Token: u64, Generation: u64 },

	/// The invocation was refused because its actor token is already tracked.
	DuplicateToken { Token: u64 },

	/// A command was refused because the actor is closed.
	RefusedClosed { Token: Option<u64> },

	/// The worker registered the spawned PID.
	Started { Token: u64, Generation: u64, PID: u32 },

	/// The invocation settled with the applied terminal classification.
	Completed {
		Token: u64,

		Generation: u64,

		Terminal: TerminalOutcome,

		PID: Option<u32>,
	},

	/// A queued invocation was cancelled before it started.
	Cancelled { Token: u64, Generation: u64, Queued: bool },

	/// Cancellation was requested for a running invocation.
	CancelRequested { Token: u64, Generation: u64, PID: Option<u32> },

	/// A wire operation id cancellation was processed.
	CancelByID { OperationID: String, Matched: usize, QueuedCancelled: usize },

	/// A completion or PID report did not match a tracked token/generation.
	StaleCompletion { Token: u64, Generation: u64 },

	/// An admitted invocation was abandoned because its caller disappeared
	/// before a worker could take ownership.
	Abandoned { Token: u64, Generation: u64 },

	/// A snapshot of `Entries` tracked invocations was taken.
	SnapshotTaken { Entries: usize },

	/// The actor closed to new invocations and signalled tracked work.
	Shutdown { Cancelled: usize, Queued: usize },
}
