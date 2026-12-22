//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics
//!
//! ## Contract
//!
//! - `Struct`: aggregate IPC performance snapshot with throughput, average and
//!   peak latency, compression ratio, pool utilisation, memory and CPU, and
//!   success/failure counters.
//! - `RecordMessage(&mut self, Duration)`: folds one latency sample into the
//!   running mean and peak, increments `TotalMessages` and stamps
//!   `LastUpdated`.
//! - `RecordFailure(&mut self)`: increments `FailedMessages` and stamps
//!   `LastUpdated`.
//! - `SuccessRate() -> f64`: `1.0 - FailedMessages / TotalMessages`, or `1.0`
//!   when `TotalMessages` is zero; `SuccessRatePercent()` scales it by 100.
//! - `IsLatencyAcceptable(ThresholdMs) -> bool`: average <= threshold and peak
//!   <= threshold * 2.
//!
//! ## Limits
//!
//! - `MessagesPerSecond`, `CompressionRatio`, `PoolUtilization`,
//!   `MemoryUsageBytes` and `CPUUsagePercent` are plain fields; nothing here
//!   samples or updates them.
//! - `FailedMessages` is counted independently of `TotalMessages`, so recording
//!   failures without messages can make `SuccessRate` negative.
//! - `LastUpdated` is skipped by serde.

use std::time::{Duration, Instant};

use serde::Serialize;

/// Aggregate IPC performance snapshot.
#[derive(Debug, Clone, Serialize)]
pub struct Struct {

	/// Messages per second; not updated by this module.
	pub MessagesPerSecond:f64,

	/// Running mean latency in milliseconds.
	pub AverageLatencyMs:f64,

	/// Highest latency sample in milliseconds.
	pub PeakLatencyMs:f64,

	/// Compression ratio; starts at `1.0`.
	pub CompressionRatio:f64,

	/// Pool utilisation fraction.
	pub PoolUtilization:f64,

	/// Memory usage in bytes.
	pub MemoryUsageBytes:u64,

	/// CPU usage percentage.
	pub CPUUsagePercent:f64,

	/// Number of latency samples recorded.
	pub TotalMessages:u64,

	/// Number of failures recorded.
	pub FailedMessages:u64,

	/// Instant of the last update.
	#[serde(skip)]
	pub LastUpdated:Instant,
}

impl Struct {

	/// Create a snapshot with zero counters, zero latencies and compression
	/// ratio `1.0`.
	pub fn new() -> Self {
		Self {
			AverageLatencyMs:0.0,

			CPUUsagePercent:0.0,

			CompressionRatio:1.0,

			FailedMessages:0,

			LastUpdated:Instant::now(),

			MemoryUsageBytes:0,

			MessagesPerSecond:0.0,

			PeakLatencyMs:0.0,

			PoolUtilization:0.0,

			TotalMessages:0,
		}
	}

	/// Fold one latency sample into the running mean and peak, increment
	/// `TotalMessages` and stamp `LastUpdated`.
	pub fn RecordMessage(&mut self, Latency:Duration) {
		let LatencyMs = Latency.as_millis() as f64;

		if self.TotalMessages > 0 {
			self.AverageLatencyMs =
				(self.AverageLatencyMs * self.TotalMessages as f64 + LatencyMs)

					/ (self.TotalMessages + 1) as f64;
		} else {
			self.AverageLatencyMs = LatencyMs;
		}

		if LatencyMs > self.PeakLatencyMs {
			self.PeakLatencyMs = LatencyMs;
		}

		self.TotalMessages += 1;

		self.LastUpdated = Instant::now();
	}

	/// Increment `FailedMessages` and stamp `LastUpdated`.
	pub fn RecordFailure(&mut self) {
		self.FailedMessages += 1;

		self.LastUpdated = Instant::now();
	}

	/// Success fraction; `1.0` when `TotalMessages` is zero.
	pub fn SuccessRate(&self) -> f64 {
		if self.TotalMessages == 0 {
			return 1.0;
		}

		1.0 - (self.FailedMessages as f64 / self.TotalMessages as f64)
	}

	/// True when average latency is at most `ThresholdMs` and peak latency is
	/// at most twice `ThresholdMs`.
	pub fn IsLatencyAcceptable(&self, ThresholdMs:f64) -> bool {
		self.AverageLatencyMs <= ThresholdMs
			&& self.PeakLatencyMs <= ThresholdMs * 2.0
	}

	/// `SuccessRate` expressed as a percentage.
	pub fn SuccessRatePercent(&self) -> f64 { self.SuccessRate() * 100.0 }
}

impl Default for Struct {

	fn default() -> Self { Self::new() }
}
