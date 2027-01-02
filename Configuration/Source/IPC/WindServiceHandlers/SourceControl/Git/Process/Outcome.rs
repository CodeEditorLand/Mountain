//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Process::Outcome: typed outcomes for the git process actor
//!
//! ## Contract
//!
//! - `BeginOutcome` reports the admission result for one `git` invocation. A
//!   queued invocation is answered later through the same reply channel once a
//!   concurrency slot frees, so callers never receive a bare "queued" value.
//! - `StartedOutcome` reports whether the worker's spawned PID was recorded,
//!   whether cancellation was already requested before the PID arrived
//!   (`CancelNow`, the worker must kill the child immediately), or whether the
//!   token/generation is no longer tracked (`Stale`).
//! - `WorkerOutcome` is the worker's terminal report; `TerminalOutcome` is the
//!   actor's applied classification after cancellation priority is resolved.
//! - `CompleteOutcome` reports whether a terminal report was applied or
//!   rejected as stale.
//! - `CancelOutcome` / `CancelTokenOutcome` report cancellation by wire
//!   operation id (every generation sharing the id) or by one actor token.
//! - `ShutdownOutcome` reports whether the actor closed now or was already
//!   closed.
//!
//! ## Limits
//!
//! - Outcomes are plain values except `BeginOutcome::Admitted`, which carries
//!   the oneshot cancellation receiver the worker selects on. No outcome
//!   carries a process handle.

/// Admission result for one `git` invocation.
pub enum BeginOutcome {
	/// Admitted with a unique token, a per-invocation generation and the
	/// cancellation receiver the worker selects on.
	Admitted { Token: u64, Generation: u64, Cancel: oneshot::Receiver<()> },

	/// Cancelled while still queued; the process never started.
	Cancelled { Queued: bool },

	/// Refused because the actor was shut down.
	Closed,

	/// Refused because the caller reused an actor token that is still tracked.
	Duplicate,

	/// Refused because every concurrency slot was busy and the bounded queue
	/// was full.
	Overloaded { MaxInFlight: usize, MaxQueue: usize },
}

/// Result of registering a spawned PID with the actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartedOutcome {
	/// PID recorded; the invocation is running.
	Recorded,

	/// Cancellation was requested before the PID arrived; the worker must kill
	/// the child immediately and report `Cancelled`.
	CancelNow,

	/// The token/generation is no longer tracked; the worker must kill the
	/// child and report nothing useful.
	Stale,
}

/// Terminal report sent by the worker that ran the subprocess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerOutcome {
	/// The child exited with `ExitCode` (exit codes are reported verbatim;
	/// non-zero exits are not actor failures).
	Exited { ExitCode: i32 },

	/// The invocation exceeded its deadline; the child was killed on drop.
	TimedOut,

	/// Cancellation was requested; the child was killed on drop.
	Cancelled,

	/// The `git` executable could not be spawned.
	SpawnFailed,

	/// Waiting for the child failed.
	WaitFailed,
}

/// Classification the actor applied to a settled invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalOutcome {
	/// The child exited with `ExitCode`.
	Finished { ExitCode: i32 },

	/// The invocation exceeded its deadline.
	TimedOut,

	/// Cancellation was requested before or during the run.
	Cancelled,

	/// The `git` executable could not be spawned.
	SpawnFailed,

	/// Waiting for the child failed.
	WaitFailed,
}

/// Result of reporting one worker completion to the actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteOutcome {
	/// The completion matched a tracked token and generation and settled it.
	Applied { Token: u64, Generation: u64, Terminal: TerminalOutcome },

	/// The token was already settled, abandoned or unknown, or the generation
	/// did not match; nothing was applied.
	Stale { Token: u64, Generation: u64 },
}

/// Result of cancelling every tracked invocation that shares a wire operation
/// id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelOutcome {
	/// Tracked invocations that matched the id (queued, running or already
	/// cancelling).
	pub Matched: usize,

	/// PIDs the caller must terminate (Unix `SIGTERM` / Windows `taskkill`).
	pub PIDs: Vec<u32>,

	/// Queued invocations removed before they started.
	pub QueuedCancelled: usize,

	/// Running invocations that were already marked cancelling.
	pub AlreadyCancelling: usize,
}

/// Result of cancelling one actor token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelTokenOutcome {
	/// The token was settled as cancelling (or removed when it was still
	/// queued). `PID` is the child to terminate when one was already recorded.
	Cancelled { Queued: bool, PID: Option<u32> },

	/// The invocation was already marked cancelling.
	AlreadyCancelling { PID: Option<u32> },

	/// No tracked invocation has this token.
	Unknown,
}

/// Result of closing the actor to new invocations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownOutcome {
	/// The actor signalled `Cancelled` running invocations and closed `Queued`
	/// queued invocations; further `Begin` commands are refused.
	Closed { Cancelled: usize, Queued: usize },

	/// The actor had already been shut down.
	AlreadyClosed,
}

use tokio::sync::oneshot;
