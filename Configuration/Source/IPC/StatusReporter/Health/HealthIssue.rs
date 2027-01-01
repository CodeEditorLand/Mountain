//! # LibraryMountain::IPC::StatusReporter::Health::HealthIssue: one health finding
//!
//! ## Contract
//!
//! - Declares one health-check finding carried in
//!   `HealthMonitor::HealthHealthMonitorRow::issues_detected`: `issue_type`,
//!   `severity`, `description`, `detected_at` and `resolved_at`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - Timestamps are milliseconds since the Unix epoch as stamped by
//!   `Reporter::Check::Health`; that producer always sets `resolved_at` to
//!   `None`.

/// One health-check finding attached to a health snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthHealthIssueRow {
	/// Kind of anomaly detected.
	pub issue_type: HealthIssueType::HealthHealthIssueType,

	/// Severity rating assigned to the finding.
	pub severity: SeverityLevel::HealthSeverityLevelEnum,

	/// Human-readable description of the finding.
	pub description: String,

	/// Unix epoch timestamp in milliseconds when the issue was detected.
	pub detected_at: u64,

	/// Unix epoch timestamp in milliseconds when the issue was resolved, or
	/// `None` while unresolved.
	pub resolved_at: Option<u64>,
}

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::Health::{HealthIssueType, SeverityLevel};
