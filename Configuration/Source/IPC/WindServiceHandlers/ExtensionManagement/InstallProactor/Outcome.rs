//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Outcome: closed outcome vocabulary
//!
//! ## Contract
//!
//! - `Stage` is the closed flight lifecycle vocabulary: `Queued`, `Preparing`,
//!   `Committing`, `Settled`.
//! - `Failure` is a typed stage-tagged error; `Is_Retryable` is true only for a
//!   `Preparing` failure (the commit stage is never retried).
//! - `InstallGap` is a pre-admission refusal: `Overloaded` (prepare pool and
//!   bounded queue full), `WaiterLimit` (single-flight waiter bound reached) or
//!   `Closed` (runtime shut down).
//! - `Outcome` is the closed settlement vocabulary delivered to every waiter:
//!   `Delivered(Value)`, `Failed(Failure)`, `Degraded(Failure)`,
//!   `Gap(InstallGap)`, `TimedOut`, `Cancelled`.
//! - `Into_Result` maps only `Delivered` to `Ok`; every other outcome keeps its
//!   original error message (`Failed`/`Degraded`) or a structured refusal
//!   (`Gap`, timeout, cancellation) and never becomes an empty success.
//! - `OutcomeLabel` is the stable ledger/event/metrics label of an outcome.
//!
//! ## Limits
//!
//! - `Detail` keeps at most 240 characters of an error message for the ledger
//!   and events; the full message stays on `Failure::message` and in the
//!   waiter's `Outcome`.
//! - A `Degraded` outcome is only produced by an opt-in best-effort attempt
//!   policy; this slice keeps `is_best_effort` false, so it is vocabulary
//!   parity with `Reactor::Operation::Outcome` rather than a reachable state
//!   today.

use std::fmt;

use serde_json::Value;

/// Lifecycle stage of one flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {

	/// Waiting in the bounded FIFO queue for a prepare permit.
	Queued,

	/// Prepare/download operation admitted to `Operations` (cancellable,
	/// bounded by the total prepare deadline).
	Preparing,

	/// Non-cancellable commit operation admitted to `Operations` (blocking
	/// VSIX install + post-install state update); it has no deadline.
	Committing,

	/// Terminal; recorded on ledger entries and stale completion events.
	Settled,
}

impl Stage {

	/// Stable lowercase label for snapshots and ledgers.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Queued => "queued",

			Self::Preparing => "preparing",

			Self::Committing => "committing",

			Self::Settled => "settled",
		}
	}
}

/// Typed failure of one stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {

	/// Stage that failed.
	pub stage:Stage,

	/// Human-readable error message; for `Preparing` it is the existing
	/// gallery/checksum/signature error string, for `Committing` it is the
	/// existing install error string.
	pub message:String,
}

impl Failure {

	/// Whether the attempt policy may retry this failure. Only prepare-stage
	/// failures are retryable, and only when the configured attempt bound is
	/// greater than one.
	pub fn Is_Retryable(&self) -> bool { self.stage == Stage::Preparing }
}

impl fmt::Display for Failure {

	fn fmt(&self, formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		write!(formatter, "{}", self.message)
	}
}

/// Pre-admission refusal with no operation started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallGap {

	/// The prepare pool and the bounded queue are both full.
	Overloaded {
		/// Configured prepare in-flight bound.
		max_in_flight:usize,

		/// Configured queue bound.
		max_queue:usize,
	},

	/// The single-flight entry already holds the maximum number of waiters.
	WaiterLimit {
		/// Configured per-flight waiter bound.
		max_waiters:usize,
	},

	/// The runtime was shut down or its coordinator stopped.
	Closed,
}

impl fmt::Display for InstallGap {

	fn fmt(&self, formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Overloaded { max_in_flight, max_queue } => {
				write!(
					formatter,

					"extension operation refused: too many operations in \
					 flight (max_in_flight={max_in_flight}, \
					 max_queue={max_queue})"
				)
			},

			Self::WaiterLimit { max_waiters } => {
				write!(
					formatter,

					"extension operation refused: too many callers waiting \
					 for the same operation (max_waiters={max_waiters})"
				)
			},

			Self::Closed => {
				formatter.write_str(
					"extension operation refused: the install coordinator is \
					 closed",
				)
			},
		}
	}
}

/// Stable label of one settlement, used by events, the ledger and metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutcomeLabel {

	/// Delivered a value (cached URI or installed envelope).
	Delivered,

	/// Failed on its final attempt.
	Failed,

	/// Best-effort attempts were exhausted.
	Degraded,

	/// Refused before admission.
	Gap,

	/// Exceeded the total prepare deadline.
	TimedOut,

	/// Cancelled before commit started.
	Cancelled,

	/// A completion for an unknown or already-settled request key was dropped.
	Stale,
}

impl OutcomeLabel {

	/// Stable lowercase label for ledgers and metrics.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Delivered => "delivered",

			Self::Failed => "failed",

			Self::Degraded => "degraded",

			Self::Gap => "gap",

			Self::TimedOut => "timed_out",

			Self::Cancelled => "cancelled",

			Self::Stale => "stale",
		}
	}
}

/// Closed outcome of one install/download flight.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {

	/// The flight delivered its value: the cached VSIX `file://` URI for a
	/// download, or the `ILocalExtension` envelope for an install.
	Delivered(Value),

	/// The flight failed on its final attempt.
	Failed(Failure),

	/// Best-effort attempts were exhausted; carries the last failure.
	Degraded(Failure),

	/// Refused before any operation was admitted.
	Gap(InstallGap),

	/// The prepare stage exceeded the total deadline.
	TimedOut,

	/// The flight was cancelled before its commit stage started.
	Cancelled,
}

impl Outcome {

	/// Whether this outcome carries a delivered value.
	pub fn Is_Delivered(&self) -> bool { matches!(self, Self::Delivered(_)) }

	/// The delivered value, when this outcome is `Delivered`.
	pub fn Value(&self) -> Option<&Value> {
		match self {
			Self::Delivered(value) => Some(value),

			_ => None,
		}
	}

	/// Convert into the handler's `Result<Value, String>` shape: only
	/// `Delivered` is `Ok`; failures keep their original message and
	/// refusals/timeouts/cancellations become explicit error strings.
	pub fn Into_Result(self) -> Result<Value, String> {
		match self {
			Self::Delivered(value) => Ok(value),

			Self::Failed(failure) | Self::Degraded(failure) => {
				Err(failure.message)
			},

			Self::Gap(gap) => Err(gap.to_string()),

			Self::TimedOut => {
				Err(String::from(
					"extension operation timed out before it settled",
				))
			},

			Self::Cancelled => {
				Err(String::from(
					"extension operation cancelled before it settled",
				))
			},
		}
	}

	/// Stable settlement label.
	pub fn Label(&self) -> OutcomeLabel {
		match self {
			Self::Delivered(_) => OutcomeLabel::Delivered,

			Self::Failed(_) => OutcomeLabel::Failed,

			Self::Degraded(_) => OutcomeLabel::Degraded,

			Self::Gap(_) => OutcomeLabel::Gap,

			Self::TimedOut => OutcomeLabel::TimedOut,

			Self::Cancelled => OutcomeLabel::Cancelled,
		}
	}

	/// Bounded detail text for ledger entries and events.
	pub fn Detail(&self) -> Option<String> {
		let raw = match self {
			Self::Failed(failure) | Self::Degraded(failure) => {
				failure.message.clone()
			},

			Self::Gap(gap) => gap.to_string(),

			_ => return None,
		};

		let mut bounded:String = raw.chars().take(240).collect();

		if raw.chars().count() > 240 {
			bounded.push_str("...");
		}

		Some(bounded)
	}
}
