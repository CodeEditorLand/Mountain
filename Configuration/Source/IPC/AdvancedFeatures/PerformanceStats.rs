//! # Mountain::IPC::AdvancedFeatures::PerformanceStats
//!
//! ## What this is
//!
//! Cumulative IPC counters returned by `mountain_get_performance_stats`:
//! sent/received totals, average processing time, peak rate, error count,
//! last update and connection uptime.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub total_messages_sent:u64,

	pub total_messages_received:u64,

	pub average_processing_time_ms:f64,

	pub peak_message_rate:u32,

	pub error_count:u32,

	pub last_update:u64,

	pub connection_uptime:u64,
}
