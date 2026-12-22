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

use std::time::Instant;

use serde::Serialize;

/// Request/error counters and running average latency for one service.
#[derive(Debug, Clone, Serialize)]
pub struct Struct {

	/// Total requests recorded.
	pub RequestCount:u64,

	/// Total errors recorded.
	pub ErrorCount:u64,

	/// Running mean response time in milliseconds.
	pub AverageResponseTimeMs:f64,

	/// Instant the counters last changed (not serialised).
	#[serde(skip)]
	pub LastUpdated:Instant,
}

impl Struct {

	/// Build a zeroed performance snapshot.
	pub fn new() -> Self {
		Self {
			AverageResponseTimeMs:0.0,

			ErrorCount:0,

			LastUpdated:Instant::now(),

			RequestCount:0,
		}
	}

	/// Record one request and fold its response time into the average.
	pub fn RecordRequest(&mut self, ResponseTimeMs:f64) {
		self.RequestCount += 1;

		if self.AverageResponseTimeMs == 0.0 {
			self.AverageResponseTimeMs = ResponseTimeMs;
		} else {
			self.AverageResponseTimeMs = (self.AverageResponseTimeMs
				* (self.RequestCount - 1) as f64
				+ ResponseTimeMs)

				/ self.RequestCount as f64;
		}

		self.LastUpdated = Instant::now();
	}

	/// Record one error and stamp `LastUpdated`.
	pub fn RecordError(&mut self) {
		self.ErrorCount += 1;

		self.LastUpdated = Instant::now();
	}

	/// Error-to-request ratio, or `0.0` when no request was recorded.
	pub fn ErrorRate(&self) -> f64 {
		if self.RequestCount == 0 {
			return 0.0;
		}

		self.ErrorCount as f64 / self.RequestCount as f64
	}
}

impl Default for Struct {

	/// Equivalent to `Struct::new`.
	fn default() -> Self { Self::new() }
}
