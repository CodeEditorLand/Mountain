//! # LibraryMountain::IPC::StatusReporter::Report::ComprehensiveStatusReport: combined status
//!
//! ## Contract
//!
//! - Declares the combined status record emitted to Sky as `ipc-status-report`
//!   and returned by `mountain_get_comprehensive_status`: `basic_status`,
//!   `performance_metrics`, `health_status` and `timestamp`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - Snapshot freshness belongs to its producers (`Reporter::Emit::Report` and
//!   `Command::ComprehensiveStatus`); `timestamp` is milliseconds since the
//!   Unix epoch.

/// Combined status report: basic IPC slice, performance metrics, health
/// snapshot and assembly timestamp.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportComprehensiveStatusReport {
	/// Basic IPC status slice (`IPCStatusReport::ReportIPCStatusReport`).
	pub basic_status: IPCStatusReport::ReportIPCStatusReport,

	/// Cached performance snapshot
	/// (`PerformanceMetrics::ReportPerformanceMetricsRow`).
	pub performance_metrics: PerformanceMetrics::ReportPerformanceMetricsRow,

	/// Last health snapshot (`HealthMonitor::HealthHealthMonitorRow`).
	pub health_status: HealthMonitor::HealthHealthMonitorRow,

	/// Unix epoch timestamp in milliseconds when the report was assembled.
	pub timestamp: u64,
}

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::{
	Health::HealthMonitor,
	Report::{IPCStatusReport, PerformanceMetrics},
};
