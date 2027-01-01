//! # LibraryMountain::IPC::StatusReporter::Report::IPCStatusReport: basic IPC report
//!
//! ## Contract
//!
//! - Declares the single-tick IPC status report sent to Sky: `timestamp`,
//!   `connection_status`, `message_queue_size`, `active_listeners`,
//!   `recent_messages`, `error_count` and `uptime_seconds`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - Units and snapshot contents belong to `Reporter::Generate::Report`.

/// Single-tick basic IPC status report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportIPCStatusReport {
	/// Unix epoch timestamp in milliseconds when the report was generated.
	pub timestamp: u64,

	/// Connectivity slice.
	pub connection_status: ConnectionStatus::ReportConnectionStatusRow,

	/// Current IPC message queue depth.
	pub message_queue_size: usize,

	/// Names of active IPC listener channels.
	pub active_listeners: Vec<String>,

	/// Per-channel message counters.
	pub recent_messages: Vec<MessageStats::ReportMessageStats>,

	/// Cumulative failed-operation count at generation time.
	pub error_count: u32,

	/// Seconds since the reporter started.
	pub uptime_seconds: u64,
}

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::Report::{ConnectionStatus, MessageStats};
