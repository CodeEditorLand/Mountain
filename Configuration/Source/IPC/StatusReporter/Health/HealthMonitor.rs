//! # LibraryMountain::IPC::StatusReporter::Health::HealthMonitor: health snapshot
//!
//! ## Contract
//!
//! - Declares the aggregated health snapshot: `health_score`,
//!   `last_health_check`, `issues_detected` and `recovery_attempts`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - `Reporter::Check::Health` clamps `health_score` at zero and replaces
//!   `issues_detected` on each check; this record does not enforce the range.

/// Aggregated health snapshot with score, findings and recovery count.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthHealthMonitorRow {
	/// Health score from 0 to 100 as last written by a health check.
	pub health_score: f64,

	/// Unix epoch timestamp in milliseconds of the last health check.
	pub last_health_check: u64,

	/// Findings that drove deductions in the last health check.
	pub issues_detected: Vec<HealthIssue::HealthHealthIssueRow>,

	/// Number of automatic recovery attempts recorded.
	pub recovery_attempts: u32,
}

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::Health::HealthIssue;
