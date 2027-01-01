//! # LibraryMountain::FeatureAvailability::Fallback: fallback/degradation telemetry
//!
//! ## Contract
//!
//! - `Notice = Container<FallbackNoticeKind>` (`Row<FallbackNoticeKind>`): one
//!   canonical Container/Notice row whose `Body` (`NoticeFields`) names the
//!   feature, its declared snapshot state, the runtime state and a static
//!   reason.
//! - `Record(Notice)`: appends the notice to the bounded process-wide ledger
//!   (`Capacity` 64, oldest evicted first) and emits the structured OTel
//!   counter `mountain.feature.fallback` and span `mountain:feature:fallback`
//!   with the attributes `feature`, `declared`, `runtime` and `reason`.
//! - `Observe(Feature, Declared, Runtime, Reason)`: convenience for runtime
//!   dispatch sites that fall back or degrade after boot.
//! - `Ledger() -> Vec<Notice>`: snapshot of the bounded ledger, oldest first.
//!
//! ## Limits
//!
//! - OTel emission is compiled out unless `Telemetry` and `debug_assertions`
//!   are both on, matching `otel_span!`/`otel_event!`; the ledger still
//!   records.
//! - The ledger keeps notices, not counts: repeated identical notices are
//!   retained as separate entries up to the bound.

/// Typed body of one fallback or degradation notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoticeFields {
	/// Feature or capability id that fell back or degraded.
	pub Feature: &'static str,

	/// Availability declared by the profile snapshot (or the expected state).
	pub Declared: Availability,

	/// Runtime state actually serving the feature.
	pub Runtime: Availability,

	/// Static reason for the fallback/degradation.
	pub Reason: &'static str,
}

/// Canonical Container subject kind for one fallback notice.
Common::Define_Notice_Kind!(FallbackNoticeKind, "FallbackNotice", NoticeFields);

/// One fallback or degradation notice: canonical
/// `Container<FallbackNoticeKind>` row.
pub type Notice = Common::Notice::Row<FallbackNoticeKind>;

/// Maximum number of retained fallback notices.
pub const Capacity: usize = 64;

static Next_Identity: AtomicU64 = AtomicU64::new(0);

/// Builds one fallback notice row with a unique canonical identity.
pub fn New(
	Feature: &'static str,

	Declared: Availability,

	Runtime: Availability,

	Reason: &'static str,
) -> Notice {
	let Sequence = Next_Identity.fetch_add(1, Ordering::Relaxed);

	Notice::From_Body(
		format!("FallbackNotice:{Feature}:{Sequence}"),
		NoticeFields { Feature, Declared, Runtime, Reason },
	)
}

static Ledger_State: LazyLock<Mutex<VecDeque<Notice>>> =
	LazyLock::new(|| Mutex::new(VecDeque::new()));

/// Records one fallback/degradation notice in the bounded ledger and emits
/// the structured OTel counter and span.
pub fn Record(Notice: &Notice) {
	{
		let mut Guard =
			Ledger_State.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

		if Guard.len() >= Capacity {
			Guard.pop_front();
		}

		Guard.push_back(Notice.clone());
	}

	Emit(Notice);
}

/// Records a runtime fallback from one availability state to another.
pub fn Observe(
	Feature: &'static str,

	Declared: Availability,

	Runtime: Availability,

	Reason: &'static str,
) {
	Record(&New(Feature, Declared, Runtime, Reason));
}

/// Returns the bounded ledger, oldest first.
pub fn Ledger() -> Vec<Notice> {
	Ledger_State
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn)
		.iter()
		.cloned()
		.collect()
}

/// Emits the structured OTel counter and span for one notice.
#[cfg(all(feature = "Telemetry", debug_assertions))]
fn Emit(Notice: &Notice) {
	let Body = &Notice.Body;

	let Attributes = [
		("feature", Body.Feature),
		("declared", Body.Declared.Key()),
		("runtime", Body.Runtime.Key()),
		("reason", Body.Reason),
	];

	crate::Diagnostics::Emit::EmitMetric::Fn(
		"mountain.feature.fallback",
		1,
		1.0,
		&Attributes,
	);

	crate::Diagnostics::Emit::EmitEvent::Fn(
		"mountain:feature:fallback",
		&Attributes,
	);
}

/// Telemetry is compiled out without `Telemetry` plus debug assertions.
#[cfg(not(all(feature = "Telemetry", debug_assertions)))]
fn Emit(_Notice: &Notice) {}

use std::{
	collections::VecDeque,
	sync::{
		LazyLock,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
};

use Common::Domain::FeatureAvailability::Availability::Availability;
