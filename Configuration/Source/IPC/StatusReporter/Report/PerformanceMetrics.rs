//! # LibraryMountain::IPC::StatusReporter::Report::PerformanceMetrics: IPC metrics
//!
//! ## Contract
//!
//! - Declares the cached IPC performance snapshot: `messages_per_second`,
//!   `average_latency_ms`, `peak_latency_ms`, `compression_ratio`,
//!   `connection_pool_utilization`, `memory_usage_mb`, `cpu_usage_percent` and
//!   `last_update`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - `Reporter::Update::Performance` owns every value; memory and CPU are
//!   process-wide samples.

/// Cached sliding-window IPC performance snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportPerformanceMetricsRow {
	/// Messages per second across the five newest reports.
	pub messages_per_second: f64,

	/// Mean processing time in milliseconds across the ten newest reports.
	pub average_latency_ms: f64,

	/// Slowest processing time in milliseconds across the whole report ring.
	pub peak_latency_ms: f64,

	/// Aggregate gzip ratio over compressed IPC batches; `1.0` when nothing
	/// has been compressed yet.
	pub compression_ratio: f64,

	/// Share of connection slots in use; `0.0` when there are none.
	pub connection_pool_utilization: f64,

	/// Resident memory of the Mountain process in megabytes.
	pub memory_usage_mb: f64,

	/// CPU share of the Mountain process as a percentage.
	pub cpu_usage_percent: f64,

	/// Unix epoch timestamp in milliseconds of the last update.
	pub last_update: u64,
}

use serde::{Deserialize, Serialize};
