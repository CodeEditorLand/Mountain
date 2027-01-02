//! # LibraryMountain::IPC::ReactorParity::Runtime: live route health and parity observations
//!
//! ## Contract
//!
//! - `Shared()` owns one process-wide `Reactor::Routing::Router` built from
//!   `Catalog::Current().plan()`, a failure threshold of three consecutive
//!   failures and a bounded ledger of 256 endpoints.
//! - `Observe::Fn(command, decision, notification, succeeded)` records one
//!   outcome for a coverage decision that actually ran. `Unavailable` records a
//!   gap; `DiscardAck` and a fire-and-forget `Delegate` record a degraded
//!   delivery; a successful other route records delivered; an error records
//!   failed.
//! - Fidelity comes from the catalog's highest-fidelity candidate for the
//!   selected route. Routes outside the catalog are `Unverified`, discards are
//!   always `Degraded`, and unavailable routes are `Incompatible`.
//! - `CircuitOpen::Fn(decision)` reports whether the implementation for a
//!   non-native route has reached the failure threshold. It never gates native
//!   or discard routes.
//! - `Snapshot::Fn()` returns the bounded observation report; health is keyed
//!   by static implementation id and therefore cannot grow with unique method
//!   names.
//!
//! ## Limits
//!
//! - This records coverage fallback decisions only. Native arms that already
//!   ran before the fallback are outside this ledger; their existing OTel spans
//!   remain the transport for those paths.
//! - Observations are in-process and non-durable; health is caller-driven and
//!   never retries a failed operation.

/// Failure threshold before a coverage implementation is considered open.
const FAILURE_THRESHOLD: u32 = 3;

/// Maximum number of distinct endpoints retained by the observation ledger.
const LEDGER_CAPACITY: usize = 256;

/// Process-wide health-aware router and bounded observation ledger.
pub fn Shared() -> &'static Router {
	static SHARED: OnceLock<Router> = OnceLock::new();

	SHARED.get_or_init(|| {
		Router::new(
			Catalog::Current().plan().clone(),
			FAILURE_THRESHOLD,
			LEDGER_CAPACITY,
		)
	})
}

/// Stable health key for a coverage decision.
fn Implementation(Decision: Decision) -> &'static str {
	match Decision {
		Decision::Native => "coverage:native",

		Decision::Alias(target) => target,

		Decision::Generic => "coverage:generic",

		Decision::Delegate => "coverage:delegate",

		Decision::DiscardAck => "coverage:discard",

		Decision::Unavailable => "",
	}
}

/// Catalog fidelity for the selected route, or `Unverified` when unlisted.
fn FidelityFor(Command: &str, Route: Route) -> Fidelity {
	if Route.is_unavailable() {
		return Fidelity::Incompatible;
	}

	if Route.is_discard() {
		return Fidelity::Degraded;
	}

	Catalog::Current()
		.find(Command)
		.and_then(|Entry| {
			Entry
				.candidates
				.iter()
				.filter(|Candidate| Candidate.route == Route)
				.map(|Candidate| Candidate.fidelity)
				.max()
		})
		.unwrap_or(Fidelity::Unverified)
}

/// Whether a non-native route's implementation circuit is open.
pub fn CircuitOpen(Decision: Decision) -> bool {
	match Decision {
		Decision::Native | Decision::Unavailable | Decision::DiscardAck => {
			false
		},

		_ => {
			Shared()
				.health(Implementation(Decision))
				.map(|Health| Health.is_open())
				.unwrap_or(false)
		},
	}
}

/// Record one coverage fallback outcome into health and the bounded ledger.
pub fn Observe(
	Command: &str,

	Decision: Decision,

	Notification: bool,

	Succeeded: bool,
) {
	let Route = Route::from(Decision);

	let Fidelity = FidelityFor(Command, Route);

	let Result = if Decision == Reactor::Coverage::Decision::Decision::Unavailable {
		ResultKind::Gap
	} else if !Succeeded {
		ResultKind::Failed
	} else if Route.is_discard()
		|| (matches!(Route, Route::Delegate) && Notification)
	{
		ResultKind::Degraded
	} else {
		ResultKind::Delivered
	};

	Shared().record(&Observation::new(
		Command,
		Route,
		Implementation(Decision),
		Fidelity,
		Result,
	));
}

/// Record a structured gap because the selected route's circuit is open.
pub fn ObserveOpen(Command: &str, Decision: Decision) {
	let Route = Route::from(Decision);

	let Fidelity = FidelityFor(Command, Route);

	Shared().record(&Observation::new(
		Command,
		Route,
		Implementation(Decision),
		Fidelity,
		ResultKind::Gap,
	));
}

/// Close the circuit for one decision's implementation and clear failures.
pub fn Reset(Decision: Decision) {
	let Implementation = Implementation(Decision);

	if !Implementation.is_empty() {
		Shared().reset_health(Implementation);
	}
}

/// Snapshot the bounded observation report.
pub fn Snapshot() -> ObservationReport { Shared().report() }

use std::sync::OnceLock;

use Reactor::Coverage::Decision::Decision;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Observation::Observation;
use Reactor::Routing::ObservationReport::ObservationReport;
use Reactor::Routing::ResultKind::ResultKind;
use Reactor::Routing::Route::Route;
use Reactor::Routing::Router::Router;

use super::Catalog::Catalog;
