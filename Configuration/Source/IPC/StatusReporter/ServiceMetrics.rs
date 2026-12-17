//! # Mountain::IPC::StatusReporter::ServiceMetrics
//!
//! ## What this is
//!
//! Per-service performance counters embedded in `ServiceInfo::Struct`:
//! response time, error rate, throughput, memory/CPU usage and last update;
//! currently filled with mock values pending real metric plumbing.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub response_time:f64,

	pub error_rate:f64,

	pub throughput:f64,

	pub memory_usage:f64,

	pub cpu_usage:f64,

	pub last_updated:u64,
}
