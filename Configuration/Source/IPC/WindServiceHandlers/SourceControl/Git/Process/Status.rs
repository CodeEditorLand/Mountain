//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Status: immutable status snapshot of the git process actor
//!
//! ## Contract
//!
//! - `Status` is published through `Reactor::Latest` after every command, so
//!   readers observe a coherent `Arc<Status>` without taking a lock.
//! - `Metrics` counters saturate; `Ledger` is the bounded recent-outcome ring;
//!   `Entries` is ordered by arrival sequence.
//!
//! ## Limits
//!
//! - Status is observational: stdout/stderr and process handles live only in
//!   the worker that owns the child.

use std::collections::VecDeque;

/// Lifecycle state of one tracked invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryState {
	/// Waiting in the bounded FIFO queue for a concurrency slot.
	Queued,

	/// Admitted; the worker may be spawning or waiting for the child.
	Running,

	/// Cancellation was requested; the entry stays until the worker reports
	/// its terminal outcome.
	Cancelling,
}

/// Per-invocation summary exposed in the actor status snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryStatus {
	/// Actor token supplied by the handle (never reused).
	pub Token: u64,

	/// Per-invocation generation minted by the actor.
	pub Generation: u64,

	/// Wire operation id (`git:cancel` names this id).
	pub OperationID: String,

	/// Working directory text the invocation was started for, if any.
	pub Repo: Option<String>,

	/// Current lifecycle state.
	pub State: EntryState,

	/// Spawned PID once the worker reported it.
	pub PID: Option<u32>,

	/// Arrival sequence within the actor.
	pub Arrival: u64,
}

/// Saturating lifecycle counters owned by the git process actor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metrics {
	/// `Begin` commands received (including later refusals).
	pub Submitted: u64,

	/// Invocations admitted to a concurrency slot.
	pub Admitted: u64,

	/// Invocations appended to the queue.
	pub Queued: u64,

	/// Queued invocations admitted when a slot freed.
	pub Promoted: u64,

	/// Spawned PIDs recorded.
	pub Started: u64,

	/// Terminal settlements applied (all classes).
	pub Completed: u64,

	/// Settled with an exit code (zero or non-zero).
	pub Finished: u64,

	/// Settled as timed out.
	pub TimedOut: u64,

	/// Settled as cancelled (queued, running or abandoned after cancel).
	pub Cancelled: u64,

	/// Settled as spawn failed.
	pub SpawnFailed: u64,

	/// Settled as wait failed.
	pub WaitFailed: u64,

	/// Refused because the concurrency slots and queue were full.
	pub RejectedOverloaded: u64,

	/// Commands refused after shutdown.
	pub RefusedClosed: u64,

	/// Completion or PID reports rejected as stale/unknown.
	pub StaleCompletions: u64,

	/// Admitted invocations abandoned because their caller disappeared.
	pub Abandoned: u64,

	/// Cancellation commands that matched at least one invocation.
	pub CancelRequests: u64,

	/// Queued invocations cancelled before they started.
	pub QueuedCancelled: u64,

	/// Duplicate actor tokens refused.
	pub DuplicateTokens: u64,

	/// Snapshot commands served.
	pub Snapshots: u64,

	/// Shutdown transitions applied.
	pub Shutdowns: u64,
}

/// Closed vocabulary of recorded actor outcomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerKind {
	/// Admitted with a free slot.
	Admitted,

	/// Appended to the FIFO queue at `Depth`.
	Queued { Depth: usize },

	/// Promoted from the queue to a free slot.
	Promoted,

	/// Refused because the queue was full.
	RejectedOverloaded,

	/// Refused because the actor is closed.
	RefusedClosed,

	/// Spawned PID recorded.
	Started { PID: u32 },

	/// Settled with an exit code.
	Finished { ExitCode: i32 },

	/// Settled as timed out.
	TimedOut,

	/// Settled as cancelled; `Queued` is true when it never started.
	Cancelled { Queued: bool },

	/// Settled as spawn failed.
	SpawnFailed,

	/// Settled as wait failed.
	WaitFailed,

	/// Completion or PID report rejected as stale/unknown.
	StaleCompletion,

	/// Admitted invocation abandoned because its caller disappeared.
	Abandoned,

	/// Cancellation requested for a tracked token.
	CancelRequested { Token: u64 },

	/// Cancellation by wire operation id matched `Matched` invocations.
	CancelByID { Matched: usize, QueuedCancelled: usize },

	/// Duplicate actor token refused.
	DuplicateToken,

	/// A snapshot of `Entries` invocations was taken.
	SnapshotTaken { Entries: usize },

	/// The actor shut down, cancelling `Cancelled` and closing `Queued`.
	Shutdown { Cancelled: usize, Queued: usize },
}

/// One entry of the bounded recent-outcome ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
	/// Monotonic ledger sequence minted by the actor.
	pub Sequence: u64,

	/// Actor token the outcome belongs to, or `None` for global commands.
	pub Token: Option<u64>,

	/// Generation the outcome belongs to, or `0` for global commands.
	pub Generation: u64,

	/// Outcome class.
	pub Kind: LedgerKind,
}

/// Immutable status snapshot published through `Reactor::Latest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
	/// Tracked invocations ordered by arrival.
	pub Entries: Vec<EntryStatus>,

	/// Number of admitted invocations that have not settled yet.
	pub InFlight: usize,

	/// Number of queued invocations.
	pub Queued: usize,

	/// Saturating lifecycle counters.
	pub Metrics: Metrics,

	/// Bounded recent-outcome ring, oldest first.
	pub Ledger: VecDeque<LedgerEntry>,

	/// Whether the actor has been shut down.
	pub Closed: bool,

	/// Monotonic epoch advanced by shutdown.
	pub Epoch: u64,

	/// Sequence number of the most recent ledger entry.
	pub LastSequence: u64,
}
