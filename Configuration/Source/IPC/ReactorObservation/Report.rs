//! # LibraryMountain::IPC::ReactorObservation::Report: native outcome aggregate
//!
//! ## Contract
//!
//! - `Report` is an immutable snapshot of the routing ledger counters (`total`,
//!   `delivered`, `degraded`, `failed`, `gaps`, `evicted`, `surfaces`), the
//!   native-only `notifications` counter, the native failure gap ring counters
//!   (`failure_gaps`, `failure_evicted`) and the retained `failures`.
//! - With `ReactorParity` enabled the ledger fields come from the shared
//!   `ReactorParity::Runtime::Snapshot()` and therefore also include coverage
//!   fallback observations; otherwise they come from the module-local ledger.
//!
//! ## Limits
//!
//! - Snapshot copies the retained surfaces and failures; bounded by 256
//!   surfaces and 64 failures.

use Reactor::Routing::SurfaceStats;

use super::Failure::Failure;

/// Aggregated native IPC observation counters and retained details.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// Cumulative observations recorded in the routing ledger.
	pub total:u64,

	/// Normally delivered observations in the routing ledger.
	pub delivered:u64,

	/// Degraded observations in the routing ledger.
	pub degraded:u64,

	/// Failed observations in the routing ledger.
	pub failed:u64,

	/// Structured gap observations in the routing ledger.
	pub gaps:u64,

	/// Surfaces evicted from the bounded routing ledger.
	pub evicted:u64,

	/// Native observations classified as notifications.
	pub notifications:u64,

	/// Cumulative records in the native failure gap ring.
	pub failure_gaps:u64,

	/// Native failure gap ring entries evicted at capacity.
	pub failure_evicted:u64,

	/// Retained per-surface statistics, sorted by surface name.
	pub surfaces:Vec<(String, SurfaceStats)>,

	/// Retained recent failures, oldest first (bounded to 64).
	pub failures:Vec<Failure>,
}
