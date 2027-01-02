//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::State: locked proactor state
//!
//! ## Contract
//!
//! - `State::new(config)` MUST create empty lanes, a gap ring bounded to
//!   `config.gap_capacity` and zeroed counters.
//! - `record_gap` MUST increment the saturating gap sequence, push the new gap
//!   into the bounded ring (evicting the oldest when full) and return the
//!   recorded gap.
//! - `pending` MUST sum the retained jobs across every lane.
//!
//! ## Limits
//!
//! - Internal state only; all access is serialized by the proactor's mutex.

use ::Reactor::Ring::Ring;

use super::{Configuration, Gap, GapKind, Lane::Lane};

/// The proactor state protected by one mutex.
pub(super) struct State {
	/// Per-sidecar lanes keyed by sidecar identifier.
	pub lanes: BBTreeMap<String, Lane>,

	/// Bounded ring of recent gaps, oldest-first.
	pub gaps: Ring<Gap>,

	/// Monotonic gap sequence assigned on each record.
	pub gap_sequence: u64,

	/// Jobs accepted into a lane.
	pub submitted: u64,

	/// Jobs delivered successfully.
	pub delivered: u64,

	/// Jobs handed to the offline queue.
	pub queued_offline: u64,

	/// Extra delivery attempts after a first failure.
	pub retried: u64,

	/// Jobs evicted by lane overflow.
	pub dropped: u64,

	/// Jobs that exhausted their attempts.
	pub failed: u64,

	/// Submissions refused before enqueue.
	pub degraded: u64,
}

impl State {
	/// Build empty state for `config`.
	pub(super) fn new(config: Configuration) -> Self {
		Self {
			lanes: BBTreeMap::new(),

			gaps: Ring::new(config.gap_capacity),

			gap_sequence: 0,

			submitted: 0,

			delivered: 0,

			queued_offline: 0,

			retried: 0,

			dropped: 0,

			failed: 0,

			degraded: 0,
		}
	}

	/// Record a bounded gap entry and return it.
	pub(super) fn record_gap(
		&mut self,

		kind: GapKind,

		sidecar: &str,

		method: &str,

		detail: String,

		attempts: u32,
	) -> Gap {
		self.gap_sequence = self.gap_sequence.saturating_add(1);

		let gap = Gap::new(
			kind,
			sidecar,
			method,
			detail,
			attempts,
			self.gap_sequence,
		);

		self.gaps.push(gap.clone());

		gap
	}

	/// The number of jobs currently retained across all lanes.
	pub(super) fn pending(&self) -> usize {
		self.lanes.values().map(|lane| lane.queue.len()).sum()
	}
}

use bbtree::unsync::BBTreeMap;