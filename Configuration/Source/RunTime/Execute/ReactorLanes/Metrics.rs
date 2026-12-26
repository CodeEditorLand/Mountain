//! # LibraryMountain::RunTime::Execute::ReactorLanes::Metrics: lane admission snapshots
//!
//! ## Contract
//!
//! - `LaneSnapshot` carries `Capacity`, `Active` (held permits), `Waiting`
//!   (callers awaiting admission), `Submitted`, `Completed`, `Panicked` and
//!   `Dropped` counters for one lane.
//! - `Snapshot::Of(Lane)` returns the lane's snapshot; `Tracked` is the number
//!   of tasks currently registered in the `Reactor::RequestSlab`.
//! - Counters are relaxed atomics: monotonic totals are exact per counter, but
//!   a snapshot is not a single linearizable instant across lanes.
//!
//! ## Limits
//!
//! - Metrics are observability only; no admission decision reads them.
//! - `Completed`, `Panicked` and `Dropped` count task settlement once each;
//!   `Dropped` means the task future was dropped without completing or
//!   panicking (for example, runtime shutdown or an abort).

/// Admission and settlement metrics for one lane.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LaneSnapshot {

	/// Permits configured for this lane.
	pub Capacity:usize,

	/// Permits currently held by admitted tasks.
	pub Active:usize,

	/// Callers currently awaiting a permit for this lane.
	pub Waiting:usize,

	/// Tasks admitted to this lane since handle creation.
	pub Submitted:u64,

	/// Admitted tasks that completed normally.
	pub Completed:u64,

	/// Admitted tasks whose future unwound with a panic.
	pub Panicked:u64,

	/// Admitted tasks whose future was dropped without completing.
	pub Dropped:u64,
}

/// Metrics snapshot across all three lanes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {

	/// `Interactive` lane metrics.
	pub Interactive:LaneSnapshot,

	/// `Normal` lane metrics.
	pub Normal:LaneSnapshot,

	/// `Background` lane metrics.
	pub Background:LaneSnapshot,

	/// Tasks currently registered in the in-flight `RequestSlab`.
	pub Tracked:usize,
}

impl Snapshot {

	/// Returns the snapshot for `Lane`.
	pub fn Of(&self, Lane:Lane) -> LaneSnapshot {
		match Lane {
			Lane::Interactive => self.Interactive,

			Lane::Normal => self.Normal,

			Lane::Background => self.Background,
		}
	}
}

use super::Lane::Enum as Lane;
