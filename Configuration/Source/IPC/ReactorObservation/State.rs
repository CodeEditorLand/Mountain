//! # LibraryMountain::IPC::ReactorObservation::State: process-wide outcome state
//!
//! ## Contract
//!
//! - `Observe(command, notification, succeeded, error)` records one native
//!   outcome:
//!   - with `ReactorParity`: `ReactorParity::Runtime::Observe(command,
//!     Decision::Native, notification, succeeded)`;
//!   - without `ReactorParity`: a module-local `Reactor::Routing::Ledger`
//!     (capacity 256) records `Route::Native`, `Fidelity::Unverified`,
//!     implementation `native:ipc`, `Delivered` on success and `Failed` on
//!     error;
//!   - every observation also stores its structured `SpanAttributes` (route,
//!     fidelity, result, static implementation id and notification flag) in the
//!     bounded `Attributes` table for OTel parity export;
//!   - the attributes are computed by `NativeAttributes`, the same helper
//!     `Record::SpanLabelsForOutcome` uses to project a native call's span
//!     labels before the wrapper's `Record::Invoke` records the observation;
//!   - every notification increments the native notification counter;
//!   - every failure records `(command, Decision::Native, "NativeIPCFailed")`
//!     in a bounded `Reactor::Coverage::GapRing` (capacity 64) and appends a
//!     metadata-only `Failure` to a bounded `FailureRing` (capacity 64).
//! - `ObserveFallback(command, decision, notification, succeeded)` records one
//!   outcome for a command the `ReactorCoverage` fallback actually handled:
//!   - with `ReactorParity`: `ReactorParity::Runtime::Observe(command,
//!     decision, notification, succeeded)`, so the shared ledger attributes the
//!     fallback route and catalog fidelity (`Alias`, `Delegate`, `Generic`,
//!     `DiscardAck` -> `Degraded`, `Unavailable` -> `Incompatible` gap);
//!   - without `ReactorParity`: the module-local ledger records
//!     `Route::from(decision)`, the decision's static implementation id,
//!     route-intrinsic fidelity (`Unavailable` -> `Incompatible`, `DiscardAck`
//!     -> `Degraded`, otherwise `Unverified`) and the same outcome mapping as
//!     `Runtime::Observe`;
//!   - it also stores structured `SpanAttributes` and increments the
//!     notification counter when `notification` is true;
//!   - it remembers the recorded attributes on the active per-invocation token
//!     through `Invocation::Remember`, so the dispatcher's OTLP span carries
//!     this call's own fallback labels before the wrapper's `Record::Invoke`
//!     consumes the receipt;
//!   - it never writes the native failure gap ring or failure ring, so a
//!     fallback failure or gap is never mislabelled `NativeIPCFailed`.
//! - `ObserveFallbackOpen(command, decision)` records one structured gap for a
//!   circuit-open non-native route through `Runtime::ObserveOpen` and stores
//!   attributes with `ResultKind::Gap`; it also remembers them on the active
//!   per-invocation token.
//! - `Snapshot()` aggregates the routing ledger report with the native
//!   notification counter, explicit-discard totals and entries, failure gap
//!   ring counters and retained failures.
//! - `Reset()` replaces module-local state (notification counter, explicit
//!   discard ring, failure gap ring, failure ring, attributes table, and the
//!   local ledger when `ReactorParity` is off) and resets `coverage:native`
//!   health when `ReactorParity` is on. The shared `Runtime` ledger is never
//!   cleared here.
//! - Every mutex recovers a poisoned guard; nothing panics on lock poisoning.
//!
//! ## Limits
//!
//! - Process-wide and non-durable.
//! - With `ReactorParity` the ledger counters include coverage fallback
//!   observations recorded by `ObserveFallback`; they are no longer
//!   native-only, but each invocation is recorded exactly once.
//! - The attributes table retains only the latest observation per command (at
//!   most 256 commands).

use std::sync::{
	Mutex,
	MutexGuard,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use Reactor::Coverage::GapRing::GapRing;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::ResultKind::ResultKind;
use Reactor::Routing::Route::Route;
#[cfg(any(feature = "ReactorCoverage", feature = "ReactorParity"))]
use Reactor::Coverage::Decision::Decision;
#[cfg(not(feature = "ReactorParity"))]
use Reactor::Routing::Ledger::Ledger;
use Reactor::Routing::Observation::Observation;

use super::{
	Attributes,
	Failure::Failure,
	FailureRing::FailureRing,
	Invocation,
	Report::Report,
	SpanAttributes::SpanAttributes,
};

/// Maximum distinct surfaces retained by the local routing observation ledger.
#[cfg(not(feature = "ReactorParity"))]
pub const LEDGER_CAPACITY: usize = 256;

/// Maximum distinct failed commands retained by the native failure gap ring.
pub const FAILURE_CAPACITY: usize = 64;

/// Static reason recorded for a failed native invocation.
pub const FAILURE_REASON: &str = "NativeIPCFailed";

/// Implementation id recorded for a native observation.
#[cfg(feature = "ReactorParity")]
const NATIVE_IMPLEMENTATION: &str = "coverage:native";

/// Implementation id recorded by the local ledger when `ReactorParity` is off.
#[cfg(not(feature = "ReactorParity"))]
const NATIVE_IMPLEMENTATION: &str = "native:ipc";

/// Cumulative native observations classified as notifications.
static NOTIFICATIONS: AtomicU64 = AtomicU64::new(0);

/// Process-wide bounded native failure gap ring.
static FAILURE_GAPS: OnceLock<Mutex<GapRing>> = OnceLock::new();

/// Process-wide bounded recent failure records.
static FAILURES: OnceLock<Mutex<FailureRing>> = OnceLock::new();

/// Process-wide bounded local ledger used when `ReactorParity` is off.
#[cfg(not(feature = "ReactorParity"))]
static LOCAL_LEDGER: OnceLock<Mutex<Ledger>> = OnceLock::new();

/// Lock the failure gap ring, initializing it once and recovering poisoning.
fn FailureGaps() -> MutexGuard<'static, GapRing> {
	FAILURE_GAPS
		.get_or_init(|| Mutex::new(GapRing::new(FAILURE_CAPACITY)))
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
}

/// Lock the failure ring, initializing it once and recovering poisoning.
fn Failures() -> MutexGuard<'static, FailureRing> {
	FAILURES
		.get_or_init(|| Mutex::new(FailureRing::new(FAILURE_CAPACITY)))
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
}

/// Lock the local ledger, initializing it once and recovering poisoning.
#[cfg(not(feature = "ReactorParity"))]
fn LocalLedger() -> MutexGuard<'static, Ledger> {
	LOCAL_LEDGER
		.get_or_init(|| Mutex::new(Ledger::new(LEDGER_CAPACITY)))
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
}

/// Stable implementation id for a coverage decision, mirroring
/// `ReactorParity::Runtime::Observe`.
#[cfg(feature = "ReactorCoverage")]
fn Implementation(Decision: Decision) -> &'static str {
	match Decision {
		Decision::Native => NATIVE_IMPLEMENTATION,

		Decision::Alias(target) => target,

		Decision::Generic => "coverage:generic",

		Decision::Delegate => "coverage:delegate",

		Decision::DiscardAck => "coverage:discard",

		Decision::Unavailable => "",
	}
}

/// Catalog fidelity for `Route` on `Command`, mirroring
/// `ReactorParity::Runtime::FidelityFor`. Without `ReactorParity` there is no
/// catalog, so only route-intrinsic fidelity is known.
fn FidelityFor(Command: &str, Route: Route) -> Fidelity {
	if Route.is_unavailable() {
		return Fidelity::Incompatible;
	}

	if Route.is_discard() {
		return Fidelity::Degraded;
	}

	#[cfg(feature = "ReactorParity")]
	{
		crate::IPC::ReactorParity::Catalog::Catalog::Current()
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

	#[cfg(not(feature = "ReactorParity"))]
	{
		let _ = Command;

		Fidelity::Unverified
	}
}

/// Outcome category for a fallback decision, mirroring
/// `ReactorParity::Runtime::Observe`.
#[cfg(feature = "ReactorCoverage")]
fn FallbackResult(
	Decision: Decision,

	Notification: bool,

	Succeeded: bool,
) -> ResultKind {
	let Route = Route::from(Decision);

	if Decision == Reactor::Coverage::Decision::Decision::Unavailable {
		ResultKind::Gap
	} else if !Succeeded {
		ResultKind::Failed
	} else if Route.is_discard()
		|| (matches!(Route, Route::Delegate) && Notification)
	{
		ResultKind::Degraded
	} else {
		ResultKind::Delivered
	}
}

/// Structured attributes a native observation records for `command` and
/// `succeeded`, without mutating any observation state. Shared by `Observe`
/// and `Record::SpanLabelsForOutcome`, so a span projected before the wrapper's
/// `Record::Invoke` carries exactly the labels that observation records.
pub(super) fn NativeAttributes(
	command: &str,

	notification: bool,

	succeeded: bool,
) -> SpanAttributes {
	SpanAttributes {
		route: Route::Native,

		fidelity: FidelityFor(command, Route::Native),

		result: if succeeded {
			ResultKind::Delivered
		} else {
			ResultKind::Failed
		},

		implementation: NATIVE_IMPLEMENTATION,

		notification,
	}
}

/// Record one native outcome into the shared or local ledger, attributes and
/// failure rings.
pub(super) fn Observe(
	command: &str,

	notification: bool,

	succeeded: bool,

	error: Option<&str>,
) {
	#[cfg(feature = "ReactorParity")]
	crate::IPC::ReactorParity::Runtime::Observe(
		command,
		Decision::Native,
		notification,
		succeeded,
	);

	let Native = NativeAttributes(command, notification, succeeded);

	#[cfg(not(feature = "ReactorParity"))]
	{
		LocalLedger().record(&Observation::new(
			command,
			Route::Native,
			NATIVE_IMPLEMENTATION,
			Fidelity::Unverified,
			Native.result,
		));
	}

	Attributes::Record(command, Native);

	if notification {
		let _ = NOTIFICATIONS.fetch_add(1, Ordering::Relaxed);
	}

	if !succeeded {
		let _ = FailureGaps().record(command, Decision::Native, FAILURE_REASON);

		Failures().push(Failure::New(
			command.to_string(),
			FAILURE_REASON,
			error.map(str::len).unwrap_or(0),
		));
	}
}

/// Record one outcome for a command the coverage fallback actually handled.
#[cfg(feature = "ReactorCoverage")]
pub(super) fn ObserveFallback(
	command: &str,

	decision: Decision,

	notification: bool,

	succeeded: bool,
) {
	let Route = Route::from(decision);

	let Fidelity = FidelityFor(command, Route);

	let Result = FallbackResult(decision, notification, succeeded);

	#[cfg(feature = "ReactorParity")]
	crate::IPC::ReactorParity::Runtime::Observe(
		command,
		decision,
		notification,
		succeeded,
	);

	#[cfg(not(feature = "ReactorParity"))]
	LocalLedger().record(&Observation::new(
		command,
		Route,
		Implementation(decision),
		Fidelity,
		Result,
	));

	let Structured = SpanAttributes {
		route: Route,

		fidelity: Fidelity,

		result: Result,

		implementation: Implementation(decision),

		notification,
	};

	Attributes::Record(command, Structured);

	// Carry this call's own attributes on its invocation token so the
	// dispatcher's OTLP span can attach them before the wrapper's
	// `Record::Invoke` consumes the receipt.
	Invocation::Remember(command, Structured);

	if notification {
		let _ = NOTIFICATIONS.fetch_add(1, Ordering::Relaxed);
	}
}

/// Record one structured gap for a circuit-open non-native coverage route.
#[cfg(all(feature = "ReactorCoverage", feature = "ReactorParity"))]
pub(super) fn ObserveFallbackOpen(command: &str, decision: Decision) {
	let Route = Route::from(decision);

	let Fidelity = FidelityFor(command, Route);

	crate::IPC::ReactorParity::Runtime::ObserveOpen(command, decision);

	let Structured = SpanAttributes {
		route: Route,

		fidelity: Fidelity,

		result: ResultKind::Gap,

		implementation: Implementation(decision),

		notification: false,
	};

	Attributes::Record(command, Structured);

	Invocation::Remember(command, Structured);
}

/// Aggregate the routing ledger with native notifications and failures.
pub(super) fn Snapshot() -> Report {
	#[cfg(feature = "ReactorParity")]
	let Base: Reactor::Routing::ObservationReport::ObservationReport =
		crate::IPC::ReactorParity::Runtime::Snapshot();

	#[cfg(not(feature = "ReactorParity"))]
	let Base: Reactor::Routing::ObservationReport::ObservationReport = LocalLedger().report();

	let FailureGaps = FailureGaps();

	let Failures = Failures();

	let Discards = super::Discard::Snapshot();

	Report {
		total: Base.total,

		delivered: Base.delivered,

		degraded: Base.degraded,

		failed: Base.failed,

		gaps: Base.gaps,

		evicted: Base.evicted,

		notifications: NOTIFICATIONS.load(Ordering::Relaxed),

		discards: Discards.total,

		discard_evicted: Discards.evicted,

		discard_gaps: Discards.entries,

		failure_gaps: FailureGaps.total(),

		failure_evicted: FailureGaps.evicted(),

		endpoints: Base.endpoints,

		failures: Failures.entries(),
	}
}

/// Clear module-local observation state and native health.
pub(super) fn Reset() {
	let _ = NOTIFICATIONS.swap(0, Ordering::Relaxed);

	*FailureGaps() = GapRing::new(FAILURE_CAPACITY);

	*Failures() = FailureRing::new(FAILURE_CAPACITY);

	Attributes::Reset();

	super::Discard::Reset();

	#[cfg(feature = "ReactorParity")]
	crate::IPC::ReactorParity::Runtime::Reset(Decision::Native);

	#[cfg(not(feature = "ReactorParity"))]
	{
		*LocalLedger() = Ledger::new(LEDGER_CAPACITY);
	}
}