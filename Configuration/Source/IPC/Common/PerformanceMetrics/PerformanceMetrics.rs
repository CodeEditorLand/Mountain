//! # LibraryMountain::IPC::Common::PerformanceMetrics::PerformanceMetrics: aggregate IPC performance snapshot
//!
//! ## Contract
//!
//! - `PerformanceMetricsPerformanceMetrics`: aggregate IPC performance snapshot
//!   with throughput, average and peak latency, compression ratio, pool
//!   utilisation, memory and CPU, and success/failure counters.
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

pub mod New;

pub mod RecordMessage;

pub mod RecordFailure;

pub mod SuccessRate;

pub mod IsLatencyAcceptable;

pub mod SuccessRatePercent;

pub mod ImplDefault;

/// Aggregate IPC performance snapshot.
#[derive(Debug, Clone, Serialize)]
pub struct PerformanceMetricsPerformanceMetrics {
	/// Messages per second; not updated by this module.
	pub MessagesPerSecond: f64,

	/// Running mean latency in milliseconds.
	pub AverageLatencyMs: f64,

	/// Highest latency sample in milliseconds.
	pub PeakLatencyMs: f64,

	/// Compression ratio; starts at `1.0`.
	pub CompressionRatio: f64,

	/// Pool utilisation fraction.
	pub PoolUtilization: f64,

	/// Memory usage in bytes.
	pub MemoryUsageBytes: u64,

	/// CPU usage percentage.
	pub CPUUsagePercent: f64,

	/// Number of latency samples recorded.
	pub TotalMessages: u64,

	/// Number of failures recorded.
	pub FailedMessages: u64,

	/// Wall-clock epoch milliseconds of the last update.
	#[serde(skip)]
	pub LastUpdated: u64,
}

use std::time::Duration;

use serde::Serialize;
