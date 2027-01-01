//! # LibraryMountain::IPC::StatusReporter::Report::MessageStats: channel counters
//!
//! ## Contract
//!
//! - Declares per-channel message counters inside
//!   `IPCStatusReport::ReportIPCStatusReport`: `channel`, `message_count`,
//!   `last_message_time` and `average_processing_time_ms`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - `Reporter::Generate::Report` currently fills fixed sample values rather
//!   than live counters.

/// Per-channel message counters used for throughput and latency figures.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportMessageStats {
	/// Channel name the counters describe.
	pub channel: String,

	/// Messages observed on the channel.
	pub message_count: u32,

	/// Seconds since the Unix epoch of the last message on the channel.
	pub last_message_time: u64,

	/// Mean processing time in milliseconds.
	pub average_processing_time_ms: f64,
}

use serde::{Deserialize, Serialize};
