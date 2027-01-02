//! # LibraryMountain::RPC::ReactorRPC::Snapshot: inbound diagnostics snapshot
//!
//! ## Contract
//!
//! - `DiagnosticsSnapshot = Container<RpcDiagnosticsSnapshotKind>`
//!   (`Row<RpcDiagnosticsSnapshotKind>`): one canonical snapshot row whose
//!   `Body` (`DiagnosticsSnapshotFields`) carries the request and notification
//!   `Reactor::Routing::ObservationReport`s, the retained gap entries and the
//!   gap ring's cumulative total/evicted count/capacity plus each direction's
//!   ledger capacity, all counts as `ContainerCount` (1 Container = 1 C).
//! - `Of(...)` builds one snapshot row from the bounded registry counters;
//!   `Gap_Count(Row, method)` returns the retained repeat count for `method`,
//!   or zero when it has been evicted or never recorded;
//!   `DiagnosticsSnapshotQuery` exposes `gap_count(method)` on the row.
//! - `Fn()` MUST return the process-wide snapshot from `Observe::Shared()`.
//!
//! ## Limits
//!
//! - Snapshots are in-process copies; they never reset or mutate the ledgers.

/// Typed body of one inbound RPC diagnostics snapshot row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsSnapshotFields {
	/// Request outcomes retained by the request ledger and its cumulative
	/// counters.
	pub requests: ObservationReport,

	/// Notification outcomes retained by the notification ledger and its
	/// cumulative counters.
	pub notifications: ObservationReport,

	/// Gap methods retained oldest-first by the shared gap ring.
	pub gaps: Vec<GapEntry>,

	/// Cumulative gap records, including evicted methods.
	pub gap_total: Common::Notice::ContainerCount,

	/// Cumulative gap entries evicted from the retained window.
	pub gap_evicted: Common::Notice::ContainerCount,

	/// Fixed maximum distinct gap methods retained.
	pub gap_capacity: Common::Notice::ContainerCount,

	/// Fixed maximum distinct request surfaces retained.
	pub request_capacity: Common::Notice::ContainerCount,

	/// Fixed maximum distinct notification surfaces retained.
	pub notification_capacity: Common::Notice::ContainerCount,
}

/// Canonical Container subject kind for one inbound RPC diagnostics snapshot
/// row.
Common::Define_Notice_Kind!(
	RpcDiagnosticsSnapshotKind,
	"RpcDiagnosticsSnapshot",
	DiagnosticsSnapshotFields
);

/// Bounded diagnostics snapshot for inbound RPC/notification observation:
/// canonical `Container<RpcDiagnosticsSnapshotKind>` row.
pub type DiagnosticsSnapshot = Common::Notice::Row<RpcDiagnosticsSnapshotKind>;

/// Builds one canonical diagnostics snapshot row from the bounded registry
/// counters.
#[allow(clippy::too_many_arguments)]
pub fn Of(
	requests: ObservationReport,

	notifications: ObservationReport,

	gaps: Vec<GapEntry>,

	gap_total: u64,

	gap_evicted: u64,

	gap_capacity: usize,

	request_capacity: usize,

	notification_capacity: usize,
) -> DiagnosticsSnapshot {
	DiagnosticsSnapshot::From_Body(
		String::from("RpcDiagnosticsSnapshot"),
		DiagnosticsSnapshotFields {
			requests,
			notifications,
			gaps,
			gap_total: Common::Notice::ContainerCount::New(gap_total),
			gap_evicted: Common::Notice::ContainerCount::New(gap_evicted),
			gap_capacity: Common::Notice::ContainerCount::New(
				gap_capacity as u64,
			),
			request_capacity: Common::Notice::ContainerCount::New(
				request_capacity as u64,
			),
			notification_capacity: Common::Notice::ContainerCount::New(
				notification_capacity as u64,
			),
		},
	)
}

/// Retained repeat count for one gap method, or zero when not retained.
pub fn Gap_Count(Snapshot: &DiagnosticsSnapshot, Method: &str) -> u64 {
	Snapshot
		.Body
		.gaps
		.iter()
		.find(|Entry| Entry.method == Method)
		.map(|Entry| Entry.count)
		.unwrap_or(0)
}

/// Query methods for canonical diagnostics snapshot rows.
pub trait DiagnosticsSnapshotQuery {
	/// Retained repeat count for one gap method, or zero when not retained.
	fn gap_count(&self, method: &str) -> u64;
}

impl DiagnosticsSnapshotQuery for DiagnosticsSnapshot {
	fn gap_count(&self, method: &str) -> u64 { Gap_Count(self, method) }
}

/// The process-wide inbound diagnostics snapshot.
pub fn Fn() -> DiagnosticsSnapshot { super::Observe::Shared().snapshot() }

use Reactor::Coverage::GapEntry::GapEntry;
use Reactor::Routing::ObservationReport::ObservationReport;
