//! # LibraryMountain::IPC::StatusReporter::Health::ServiceMetrics: per-service counters
//!
//! ## Contract
//!
//! - Declares `HealthServiceMetrics`: per-service performance counters embedded
//!   in `ServiceInfo::HealthServiceInfoRow`: `response_time`, `error_rate`,
//!   `throughput`, `memory_usage`, `cpu_usage` and `last_updated`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - `Reporter::Discover::Service` fills `response_time`, `error_rate` and
//!   `throughput` with fixed per-service estimates, and
//!   `memory_usage`/`cpu_usage` with process-wide samples; no per-service
//!   counter exists yet.

/// Performance counters for one discovered service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthServiceMetrics {
	/// Estimated response time in milliseconds.
	pub response_time: f64,

	/// Estimated failed-call percentage.
	pub error_rate: f64,

	/// Estimated calls per second.
	pub throughput: f64,

	/// Process-wide resident memory in megabytes.
	pub memory_usage: f64,

	/// Process-wide CPU share as a percentage.
	pub cpu_usage: f64,

	/// Unix epoch timestamp in milliseconds of the last update.
	pub last_updated: u64,
}

use serde::{Deserialize, Serialize};
