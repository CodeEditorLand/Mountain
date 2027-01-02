//! # LibraryMountain::RPC::ReactorRPC::Observe: bounded inbound outcome registries
//!
//! ## Contract
//!
//! - `Registry` MUST hold one bounded `Reactor::Routing::Ledger` for requests,
//!   one bounded `Reactor::Routing::Ledger` for notifications and one bounded
//!   `Reactor::Coverage::GapRing` shared by both directions.
//! - `Shared()` MUST return the process-wide registry built once with
//!   `Capacity::LEDGER` per ledger and `Capacity::GAP` for the gap ring.
//! - `RecordRequest(method, classification, outcome)` MUST record a
//!   `Delivered`/`Failed` observation on the request ledger, a `Gap`
//!   observation for `Unknown`/`Gap` outcomes, and MUST record `Unknown` in the
//!   gap ring with reason `unknown-request` and `Gap` with reason
//!   `generated-gap`; it MUST NOT record `DegradedNotification` as a request
//!   delivery.
//! - `RecordNotification(method, classification, outcome)` MUST record
//!   `Delivered`/`Failed` on the notification ledger, `Degraded` for `Unknown`
//!   and `DegradedNotification`, `Gap` for `Gap`, and MUST record `Unknown` in
//!   the gap ring with reason `unknown-notification` and `Gap` with reason
//!   `generated-gap`.
//! - `snapshot()` MUST return a `DiagnosticsSnapshot` copied from the three
//!   bounded registries without mutating them.
//!
//! ## Limits
//!
//! - In-process and non-durable; capacities are fixed at construction.
//! - Evicted surfaces lose per-surface statistics while cumulative counters in
//!   each `ObservationReport` and in the gap ring stay cumulative.

/// Structured outcome recorded for one inbound request or notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
	/// The dispatcher completed normally.
	Delivered,

	/// A handler or downstream path failed with a structured error.
	Failed,

	/// The method is unknown; requests error and notifications degrade.
	Unknown,

	/// A generated gap row or explicit gap path covers the method.
	Gap,

	/// A known notification handler acknowledged without a verifiable effect.
	DegradedNotification,
}

/// Bounded per-direction observation ledgers and shared gap ring.
pub struct Registry {
	/// Request outcomes.
	requests: Ledger,

	/// Notification outcomes.
	notifications: Ledger,

	/// Gap and unknown methods from both directions.
	gaps: GapRing,
}

impl Registry {
	/// Build an empty registry with the caller's fixed capacities.
	pub fn New(ledger_capacity: usize, gap_capacity: usize) -> Self {
		Self {
			requests: Ledger::new(ledger_capacity),

			notifications: Ledger::new(ledger_capacity),

			gaps: GapRing::new(gap_capacity),
		}
	}

	/// The request observation ledger.
	pub fn requests(&self) -> &Ledger { &self.requests }

	/// The notification observation ledger.
	pub fn notifications(&self) -> &Ledger { &self.notifications }

	/// The shared gap ring.
	pub fn gaps(&self) -> &GapRing { &self.gaps }

	/// Record one request outcome and any matching gap entry.
	pub fn RecordRequest(
		&self,

		method: &str,

		classification: Classification,

		outcome: Outcome,
	) {
		let (route, implementation, fidelity) = match outcome {
			Outcome::Delivered | Outcome::Failed => {
				match classification.kind {
					Kind::Dispatched => {
						(Route::Native, "explicit-route", Fidelity::Exact)
					},

					_ => {
						(
							Route::Legacy,
							"track:passthrough",
							Fidelity::Unverified,
						)
					},
				}
			},

			Outcome::Unknown | Outcome::Gap | Outcome::DegradedNotification => {
				(Route::Unavailable, "", Fidelity::Incompatible)
			},
		};

		self.requests.record(&Observation::new(
			method,
			route,
			implementation,
			fidelity,
			match outcome {
				Outcome::Delivered => ResultKind::Delivered,

				Outcome::Failed => ResultKind::Failed,

				Outcome::Unknown
				| Outcome::Gap
				| Outcome::DegradedNotification => ResultKind::Gap,
			},
		));

		match outcome {
			Outcome::Unknown => {
				self.gaps.record(
					method,
					Decision::Unavailable,
					"unknown-request",
				);
			},

			Outcome::Gap => {
				self.gaps.record(
					method,
					Decision::Unavailable,
					"generated-gap",
				);
			},

			_ => {},
		}
	}

	/// Record one notification outcome and any matching gap entry.
	pub fn RecordNotification(
		&self,

		method: &str,

		classification: Classification,

		outcome: Outcome,
	) {
		let implementation = match classification.kind {
			Kind::Dispatched => "notification-handler",

			_ => "notification-ack",
		};

		let (route, implementation, fidelity, result) = match outcome {
			Outcome::Delivered => {
				(
					Route::Native,
					implementation,
					Fidelity::Exact,
					ResultKind::Delivered,
				)
			},

			Outcome::Failed => {
				(
					Route::Native,
					implementation,
					Fidelity::Exact,
					ResultKind::Failed,
				)
			},

			Outcome::Unknown => {
				(
					Route::DiscardAck,
					"notification-ack",
					Fidelity::Degraded,
					ResultKind::Degraded,
				)
			},

			Outcome::DegradedNotification => {
				(
					Route::Legacy,
					implementation,
					Fidelity::Degraded,
					ResultKind::Degraded,
				)
			},

			Outcome::Gap => {
				(
					Route::Unavailable,
					"",
					Fidelity::Incompatible,
					ResultKind::Gap,
				)
			},
		};

		self.notifications.record(&Observation::new(
			method,
			route,
			implementation,
			fidelity,
			result,
		));

		match outcome {
			Outcome::Unknown => {
				self.gaps.record(
					method,
					Decision::DiscardAck,
					"unknown-notification",
				);
			},

			Outcome::Gap => {
				self.gaps.record(
					method,
					Decision::Unavailable,
					"generated-gap",
				);
			},

			_ => {},
		}
	}

	/// Snapshot the three bounded registries without mutating them.
	pub fn snapshot(&self) -> DiagnosticsSnapshot {
		super::Snapshot::Of(
			self.requests.report(),
			self.notifications.report(),
			self.gaps.entries(),
			self.gaps.total(),
			self.gaps.evicted(),
			self.gaps.capacity(),
			self.requests.capacity(),
			self.notifications.capacity(),
		)
	}
}

/// The process-wide bounded inbound registry.
pub fn Shared() -> &'static Registry {
	static SHARED: OnceLock<Registry> = OnceLock::new();

	SHARED.get_or_init(|| Registry::New(Capacity::LEDGER, Capacity::GAP))
}

use std::sync::OnceLock;

use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::GapRing::GapRing;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Ledger::Ledger;
use Reactor::Routing::Observation::Observation;
use Reactor::Routing::ResultKind::ResultKind;
use Reactor::Routing::Route::Route;

use super::{
	Capacity,
	Classify::{Classification, Kind},
	Snapshot::DiagnosticsSnapshot,
};
