//! # LibraryMountain::IPC::StatusReporter::Report::ConnectionStatus: connection status slice
//!
//! ## Contract
//!
//! - Declares the connectivity slice of
//!   `IPCStatusReport::ReportIPCStatusReport`: `is_connected`, `last_heartbeat`
//!   and `connection_duration`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - Units belong to the producer (`Reporter::Generate::Report`):
//!   `connection_duration` and `last_heartbeat` are seconds, the latter since
//!   the Unix epoch.

/// Connectivity slice of the IPC status report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConnectionStatusRow {
	/// Whether the IPC server reports an active connection.
	pub is_connected: bool,

	/// Seconds since the Unix epoch of the last heartbeat.
	pub last_heartbeat: u64,

	/// Seconds the connection has been open since reporter start.
	pub connection_duration: u64,
}

use serde::{Deserialize, Serialize};
