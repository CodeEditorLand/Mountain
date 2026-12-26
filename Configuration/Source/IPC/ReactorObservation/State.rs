//! # LibraryMountain::IPC::ReactorObservation::State: process-wide native outcome state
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
//!     error.
//!   - every notification increments the native notification counter;
//!   - every explicit discard (see `Discard`) is counted in the bounded discard
//!     gap ring and exposed as `discards`, `discard_evicted` and
//!     `discard_gaps`;
//!   - every failure records `(command, Decision::Native, "NativeIpcFailed")`
//!     in a bounded `Reactor::Coverage::GapRing` (capacity 64) and appends a
//!     metadata-only `Failure` to a bounded `FailureRing` (capacity 64).
//! - `Snapshot()` aggregates the routing ledger report with the native
//!   notification counter, explicit-discard totals and entries, failure gap
//!   ring counters and retained failures.
//! - `Reset()` replaces module-local state (notification counter, explicit
//!   discard ring, failure gap ring, failure ring, and the local ledger when
//!   `ReactorParity` is off) and resets `coverage:native` health when
//!   `ReactorParity` is on. The shared `Runtime` ledger is never cleared here.
//! - Every mutex recovers a poisoned guard; nothing panics on lock poisoning.
//!
//! ## Limits
//!
//! - Process-wide and non-durable.
//! - With `ReactorParity` the ledger counters include coverage fallback
//!   observations recorded elsewhere in the shared `Runtime` ledger.

use std::sync::{
	Mutex,
	MutexGuard,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use Reactor::Coverage::{Decision, GapRing};

#[cfg(not(feature = "ReactorParity"))]
use Reactor::Routing::{Fidelity, Ledger, Observation, ResultKind, Route};

use super::{Failure::Failure, FailureRing::FailureRing, Report::Report};

/// Maximum distinct surfaces retained by the local routing observation ledger.
#[cfg(not(feature = "ReactorParity"))]
pub const LEDGER_CAPACITY:usize = 256;

/// Maximum distinct failed commands retained by the native failure gap ring.
pub const FAILURE_CAPACITY:usize = 64;

/// Static reason recorded for a failed native invocation.
pub const FAILURE_REASON:&str = "NativeIpcFailed";

/// Implementation id recorded by the local ledger when `ReactorParity` is off.
#[cfg(not(feature = "ReactorParity"))]
const NATIVE_IMPLEMENTATION:&str = "native:ipc";

/// Cumulative native observations classified as notifications.
static NOTIFICATIONS:AtomicU64 = AtomicU64::new(0);

/// Process-wide bounded native failure gap ring.
static FAILURE_GAPS:OnceLock<Mutex<GapRing>> = OnceLock::new();

/// Process-wide bounded recent failure records.
static FAILURES:OnceLock<Mutex<FailureRing>> = OnceLock::new();

/// Process-wide bounded local ledger used when `ReactorParity` is off.
#[cfg(not(feature = "ReactorParity"))]
static LOCAL_LEDGER:OnceLock<Mutex<Ledger>> = OnceLock::new();

/// Lock the failure gap ring, initializing it once and recovering poisoning.
fn FailureGaps() -> MutexGuard<'static, GapRing> {

	FAILURE_GAPS
		.get_or_init(|| Mutex::new(GapRing::new(FAILURE_CAPACITY)))
		.lock()
		.unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Lock the failure ring, initializing it once and recovering poisoning.
fn Failures() -> MutexGuard<'static, FailureRing> {

	FAILURES
		.get_or_init(|| Mutex::new(FailureRing::new(FAILURE_CAPACITY)))
		.lock()
		.unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Lock the local ledger, initializing it once and recovering poisoning.
#[cfg(not(feature = "ReactorParity"))]
fn LocalLedger() -> MutexGuard<'static, Ledger> {

	LOCAL_LEDGER
		.get_or_init(|| Mutex::new(Ledger::new(LEDGER_CAPACITY)))
		.lock()
		.unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Record one native outcome into the shared or local ledger and failure
/// rings.
pub(super) fn Observe(
	command:&str,

	notification:bool,

	succeeded:bool,

	error:Option<&str>,
) {

	#[cfg(feature = "ReactorParity")]
	crate::IPC::ReactorParity::Runtime::Observe(
		command,

		Decision::Native,

		notification,

		succeeded,
	);

	#[cfg(not(feature = "ReactorParity"))]
	{
		let result =
			if succeeded { ResultKind::Delivered } else { ResultKind::Failed };

		LocalLedger().record(&Observation::new(
			command,

			Route::Native,

			NATIVE_IMPLEMENTATION,

			Fidelity::Unverified,

			result,
		));
	}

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

/// Aggregate the routing ledger with native notifications and failures.
pub(super) fn Snapshot() -> Report {

	#[cfg(feature = "ReactorParity")]
	let Base:Reactor::Routing::ObservationReport =
		crate::IPC::ReactorParity::Runtime::Snapshot();

	#[cfg(not(feature = "ReactorParity"))]
	let Base:Reactor::Routing::ObservationReport = LocalLedger().report();

	let FailureGaps = FailureGaps();

	let Failures = Failures();

	let Discards = super::Discard::Snapshot();

	Report {
		total:Base.total,

		delivered:Base.delivered,

		degraded:Base.degraded,

		failed:Base.failed,

		gaps:Base.gaps,

		evicted:Base.evicted,

		notifications:NOTIFICATIONS.load(Ordering::Relaxed),

		discards:Discards.total,

		discard_evicted:Discards.evicted,

		discard_gaps:Discards.entries,

		failure_gaps:FailureGaps.total(),

		failure_evicted:FailureGaps.evicted(),

		surfaces:Base.surfaces,

		failures:Failures.entries(),
	}
}

/// Clear module-local observation state and native health.
pub(super) fn Reset() {

	let _ = NOTIFICATIONS.swap(0, Ordering::Relaxed);

	*FailureGaps() = GapRing::new(FAILURE_CAPACITY);

	*Failures() = FailureRing::new(FAILURE_CAPACITY);

	super::Discard::Reset();

	#[cfg(feature = "ReactorParity")]
	crate::IPC::ReactorParity::Runtime::Reset(Decision::Native);

	#[cfg(not(feature = "ReactorParity"))]
	{
		*LocalLedger() = Ledger::new(LEDGER_CAPACITY);
	}
}
