//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Lane: one sidecar's bounded FIFO lane
//!
//! ## Contract
//!
//! - `Lane::new(capacity)` MUST build an empty `Reactor::Ring<Job>` bounded to
//!   `capacity` and mark the worker inactive.
//! - `queue` MUST retain jobs oldest-first and evict the oldest on overflow;
//!   `worker_active` MUST be true while exactly one worker task owns draining
//!   this lane.
//!
//! ## Limits
//!
//! - Internal state only; callers hold the proactor state lock around it.

/// One sidecar's bounded FIFO queue and worker-ownership flag.
pub(super) struct Lane {
	/// Jobs retained for this sidecar, oldest-first.
	pub queue: Ring<Job>,

	/// Whether a worker task is currently draining this lane.
	pub worker_active: bool,
}

impl Lane {
	/// Build an empty lane bounded to `capacity`.
	pub(super) fn new(capacity: usize) -> Self {
		Self { queue: Ring::new(capacity), worker_active: false }
	}
}

use ::Reactor::Ring::Ring;

use super::Job;
