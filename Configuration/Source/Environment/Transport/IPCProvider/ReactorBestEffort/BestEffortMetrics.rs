//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::BestEffortMetrics: diagnostic snapshot
//!
//! ## Contract
//!
//! - `submitted` MUST count jobs accepted into a lane; `delivered` successful
//!   sends; `queued_offline` jobs handed to the existing offline queue;
//!   `retried` extra attempts after a first failure; `dropped` jobs evicted by
//!   lane overflow; `failed` jobs that exhausted their attempts; `degraded`
//!   submissions refused before enqueue (no Tokio runtime).
//! - `pending` MUST be the number of jobs currently retained across lanes;
//!   `gaps_evicted` MUST be the cumulative number of gap entries evicted from
//!   the bounded gap ring; `last_gaps` MUST hold the retained gap entries
//!   oldest-first.
//! - The snapshot MUST be an owned copy independent of the proactor locks.
//!
//! ## Limits
//!
//! - Counters are cumulative for the process lifetime and never reset.
//! - `last_gaps` holds at most the configured gap capacity (default 64).
//! - A snapshot is not atomic across lanes and counters; it is a point-in-time
//!   diagnostic view taken under the state lock.

use super::Gap;

/// Owned diagnostic snapshot of the best-effort notification proactor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BestEffortMetrics {
	/// Jobs accepted into a sidecar lane.
	pub submitted: Common::Notice::ContainerCount,

	/// Jobs delivered successfully to a connected sidecar.
	pub delivered: Common::Notice::ContainerCount,

	/// Jobs handed to the existing offline notification queue.
	pub queued_offline: Common::Notice::ContainerCount,

	/// Extra delivery attempts spent after a first failure.
	pub retried: Common::Notice::ContainerCount,

	/// Jobs evicted by per-sidecar lane overflow (drop-oldest).
	pub dropped: Common::Notice::ContainerCount,

	/// Jobs that exhausted their bounded delivery attempts.
	pub failed: Common::Notice::ContainerCount,

	/// Submissions refused before enqueue because no Tokio runtime exists.
	pub degraded: Common::Notice::ContainerCount,

	/// Jobs currently retained across all lanes.
	pub pending: Common::Notice::ContainerCount,

	/// Gap entries evicted from the bounded gap ring.
	pub gaps_evicted: Common::Notice::ContainerCount,

	/// Retained gap entries, oldest-first.
	pub last_gaps: Vec<Gap>,
}
