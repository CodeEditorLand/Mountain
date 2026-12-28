//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Metrics: proactor counters
//!
//! ## Contract
//!
//! - `Metrics` combines the underlying `Reactor::Operation::MetricsSnapshot`
//!   with the proactor owner's cumulative counters.
//! - Every counter is monotonically non-decreasing and read under the
//!   coordinator lock except `operations`, which is a point-in-time copy of the
//!   operation runtime's relaxed atomics; the combined value is not a
//!   transactional snapshot across counters.
//!
//! ## Limits
//!
//! - Fixed-size integer counters only; no per-key state accumulates here.

use Reactor::Operation::MetricsSnapshot;

/// Point-in-time counters of one extension install/download proactor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metrics {

	/// Underlying operation runtime counters (submitted, active, completed,
	/// failed, degraded, timed_out, cancelled, rejected, stale_completions,
	/// retries).
	pub operations:MetricsSnapshot,

	/// New flights accepted (admitted or queued); duplicate callers are
	/// counted as `coalesced`, not as new submissions.
	pub submitted:u64,

	/// Duplicate callers coalesced onto an active or queued flight.
	pub coalesced:u64,

	/// Flights placed in the bounded FIFO queue.
	pub queued:u64,

	/// Flights admitted to the prepare/download operation pool.
	pub admitted:u64,

	/// Settlements with `Outcome::Delivered`.
	pub completed:u64,

	/// Settlements with `Outcome::Failed`.
	pub failed:u64,

	/// Settlements with `Outcome::Degraded`.
	pub degraded:u64,

	/// Settlements with `Outcome::Gap` (for example a queued flight that could
	/// not be admitted because the runtime closed).
	pub gaps:u64,

	/// Settlements with `Outcome::Cancelled`.
	pub cancelled:u64,

	/// Settlements with `Outcome::TimedOut`.
	pub timed_out:u64,

	/// Completions rejected by the owner as stale (unknown or already
	/// settled request key).
	pub stale:u64,

	/// Submissions refused because the prepare pool and queue were full.
	pub rejected_queue_full:u64,

	/// Duplicate callers refused because the per-flight waiter bound was
	/// reached.
	pub rejected_waiters:u64,

	/// Submissions refused because the runtime was closed.
	pub rejected_closed:u64,

	/// Submissions refused by `Operations` admission itself (defensive; the
	/// permit pool is sized for the prepare and commit bounds together).
	pub rejected_admission:u64,

	/// Commit operations admitted after a successful prepare.
	pub commits_started:u64,

	/// Commits that could not be admitted or returned an unexpected payload.
	pub commit_failures:u64,

	/// Cancellation requests that arrived while a commit was already running
	/// and were therefore deferred to the running commit.
	pub deferred_cancels:u64,

	/// Ledger entries evicted because the bounded ring was full.
	pub ledger_dropped:u64,
}
