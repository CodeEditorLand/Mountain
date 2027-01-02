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

/// Point-in-time counters of one extension install/download proactor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
	/// Underlying operation runtime counters (submitted, active, completed,
	/// failed, degraded, timed_out, cancelled, rejected, stale_completions,
	/// retries).
	pub operations: MetricsSnapshot,

	/// New flights accepted (admitted or queued); duplicate callers are
	/// counted as `coalesced`, not as new submissions.
	pub submitted: Common::Notice::ContainerCount,

	/// Duplicate callers coalesced onto an active or queued flight.
	pub coalesced: Common::Notice::ContainerCount,

	/// Flights placed in the bounded FIFO queue.
	pub queued: Common::Notice::ContainerCount,

	/// Flights admitted to the prepare/download operation pool.
	pub admitted: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Delivered`.
	pub completed: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Failed`.
	pub failed: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Degraded`.
	pub degraded: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Gap` (for example a queued flight that could
	/// not be admitted because the runtime closed).
	pub gaps: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::Cancelled`.
	pub cancelled: Common::Notice::ContainerCount,

	/// Settlements with `Outcome::TimedOut`.
	pub timed_out: Common::Notice::ContainerCount,

	/// Completions rejected by the owner as stale (unknown or already
	/// settled request key).
	pub stale: Common::Notice::ContainerCount,

	/// Submissions refused because the prepare pool and queue were full.
	pub rejected_queue_full: Common::Notice::ContainerCount,

	/// Duplicate callers refused because the per-flight waiter bound was
	/// reached.
	pub rejected_waiters: Common::Notice::ContainerCount,

	/// Submissions refused because the runtime was closed.
	pub rejected_closed: Common::Notice::ContainerCount,

	/// Submissions refused by `Operations` admission itself (defensive; the
	/// permit pool is sized for the prepare and commit bounds together).
	pub rejected_admission: Common::Notice::ContainerCount,

	/// Commit operations admitted after a successful prepare.
	pub commits_started: Common::Notice::ContainerCount,

	/// Commits that could not be admitted or returned an unexpected payload.
	pub commit_failures: Common::Notice::ContainerCount,

	/// Cancellation requests that arrived while a commit was already running
	/// and were therefore deferred to the running commit.
	pub deferred_cancels: Common::Notice::ContainerCount,

	/// Ledger entries evicted because the bounded ring was full.
	pub ledger_dropped: Common::Notice::ContainerCount,
}

use Reactor::Operation::MetricsSnapshot::MetricsSnapshot;
