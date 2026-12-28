//! # LibraryMountain::RPC::ReactorRPC::Snapshot: inbound diagnostics snapshot
//!
//! ## Contract
//!
//! - `DiagnosticsSnapshot` MUST expose the request and notification
//!   `Reactor::Routing::ObservationReport`s, the retained gap entries and the
//!   gap ring's cumulative total, evicted count and capacity, plus each
//!   direction's ledger capacity.
//! - `Fn()` MUST return the process-wide snapshot from `Observe::Shared()`.
//! - `gap_count(method)` MUST return the retained repeat count for `method`, or
//!   zero when it has been evicted or never recorded.
//!
//! ## Limits
//!
//! - Snapshots are in-process copies; they never reset or mutate the ledgers.

use Reactor::{Coverage::GapEntry, Routing::ObservationReport};

/// Bounded diagnostics snapshot for inbound RPC/notification observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsSnapshot {

	/// Request outcomes retained by the request ledger and its cumulative
	/// counters.
	pub requests:ObservationReport,

	/// Notification outcomes retained by the notification ledger and its
	/// cumulative counters.
	pub notifications:ObservationReport,

	/// Gap methods retained oldest-first by the shared gap ring.
	pub gaps:Vec<GapEntry>,

	/// Cumulative gap records, including evicted methods.
	pub gap_total:u64,

	/// Cumulative gap entries evicted from the retained window.
	pub gap_evicted:u64,

	/// Fixed maximum distinct gap methods retained.
	pub gap_capacity:usize,

	/// Fixed maximum distinct request surfaces retained.
	pub request_capacity:usize,

	/// Fixed maximum distinct notification surfaces retained.
	pub notification_capacity:usize,
}

impl DiagnosticsSnapshot {

	/// Retained repeat count for one gap method, or zero when not retained.
	pub fn gap_count(&self, method:&str) -> u64 {
		self.gaps
			.iter()
			.find(|entry| entry.method == method)
			.map(|entry| entry.count)
			.unwrap_or(0)
	}
}

/// The process-wide inbound diagnostics snapshot.
pub fn Fn() -> DiagnosticsSnapshot { super::Observe::Shared().snapshot() }
