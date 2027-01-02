//! # LibraryMountain::IPC::AdvancedFeatures::PerformanceStats: cumulative IPC performance counters
//!
//! ## Contract
//!
//! - `AdvancedFeaturesPerformanceStats`: cumulative IPC counters returned by
//!   `mountain_get_performance_stats`: sent/received totals, average processing
//!   time, peak rate, error count, last update and connection uptime.
//!
//! ## Limits
//!
//! - `peak_message_rate` is never assigned by the current writers; it stays at
//!   its initial `0`.
//! - `connection_uptime` is written by `Features::CalculatePerformanceStats` as
//!   the seconds since the previous update, not as a process lifetime.

/// Cumulative IPC performance counters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedFeaturesPerformanceStats {
	/// Total messages counted as sent.
	pub total_messages_sent: u64,

	/// Total messages counted as received.
	pub total_messages_received: u64,

	/// Running mean processing time, in milliseconds.
	pub average_processing_time_ms: f64,

	/// Peak message rate, in messages per second.
	pub peak_message_rate: u32,

	/// Total errors recorded.
	pub error_count: u32,

	/// UNIX timestamp, in seconds, of the last stats update.
	pub last_update: u64,

	/// Seconds since the previous stats calculation.
	pub connection_uptime: u64,
}

use serde::{Deserialize, Serialize};
