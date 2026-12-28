//! # LibraryMountain::RunTime::Execute::ReactorLanes::Metrics: lane admission snapshots
//!
//! ## Contract
//!
//! - `LaneSnapshot` carries `Capacity`, `Active` (held permits), `Waiting`
//!   (callers awaiting admission), `Submitted`, `Completed`, `Panicked`,
//!   `Dropped`, `Rejected` and `Blocking` counters for one lane.
//! - `Snapshot` carries the three lane snapshots, `Tracked` (admitted tasks
//!   currently in flight) and `Direct` (owned spawns since handle creation).
//! - Both types are re-exported from `Hosted::Execution::Metrics`; there is no
//!   second metric owner.
//!
//! ## Limits
//!
//! - Metrics are observability only; no admission decision reads them.
//! - Counters are relaxed atomics: monotonic totals are exact per counter, but
//!   a snapshot is not a single linearizable instant across lanes.

pub use Hosted::Execution::Metrics::{LaneSnapshot, Snapshot};
