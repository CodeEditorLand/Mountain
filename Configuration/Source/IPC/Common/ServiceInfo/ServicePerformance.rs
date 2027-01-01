//! # LibraryMountain::IPC::Common::ServiceInfo::ServicePerformance: counters
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: zero counters and `0.0` average latency.
//! - `RecordRequest(ResponseTimeMs)`: increments `RequestCount` and folds the
//!   sample into `AverageResponseTimeMs` as `(prev * (n - 1) + sample) / n`.
//! - `RecordError()`: increments `ErrorCount`.
//! - `ErrorRate() -> f64`: `ErrorCount / RequestCount`, or `0.0` when
//!   `RequestCount` is zero.
//! - `Default` constructs the same empty state as `new`.
//!
//! ## Limits
//!
//! - A first sample of `0.0` ms matches the empty sentinel, so the next sample
//!   replaces it instead of averaging with it.
//! - `LastUpdated` is skipped by serde and is not serialised.
//! - The average is a running mean over all requests; there is no time window.

pub mod New;

pub mod RecordRequest;

pub mod RecordError;

pub mod ErrorRate;

pub mod ImplDefault;

/// Request/error counters and running average latency for one service.
#[derive(Debug, Clone, Serialize)]
pub struct ServiceInfoServicePerformance {
	/// Total requests recorded.
	pub RequestCount: u64,

	/// Total errors recorded.
	pub ErrorCount: u64,

	/// Running mean response time in milliseconds.
	pub AverageResponseTimeMs: f64,

	/// Wall-clock epoch milliseconds when the counters last changed (not
	/// serialised).
	#[serde(skip)]
	pub LastUpdated: u64,
}

use serde::Serialize;
