//! # LibraryMountain::RPC::Service::Telemetry::ServiceMetrics: metric snapshot DTO
//!
//! ## Contract
//!
//! - `TelemetryServiceMetricsRow`: serializable per-service metric snapshot
//!   carrying `name`, `count` and `sum`.
//! - `MUST` round-trip through `serde` unchanged: every field is serialized.
//!
//! ## Limits
//!
//! - Does not validate the metric name, count or sum.
//! - Does not aggregate or compute metrics; it only carries a snapshot.

/// Service metric snapshot: captures a named metric with count and sum.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryServiceMetricsRow {
	/// Metric name.
	pub name: String,

	/// Number of observations in the snapshot.
	pub count: u64,

	/// Sum of the observed values.
	pub sum: f64,
}

use serde::{Deserialize, Serialize};
